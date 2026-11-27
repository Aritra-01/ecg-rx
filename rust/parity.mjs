// Captures both labs in headless Chrome over CDP and writes a PNG per state.
// No dependencies: node + the system Chrome, the same approach qa/verify.mjs uses.
//
//   node rust/parity.mjs baseline            -> rust/baseline/<state>.png   (the JS original)
//   node rust/parity.mjs port --root dist    -> rust/port/<state>.png       (the Rust build)
//   node rust/parity.mjs compare             -> pixel diff report, exit 1 on drift
//
// A state is a page, a viewport and an optional interaction. The interactions
// are the ones the app's own tour and controls perform, so a rhythm change and a
// lead change are both covered.
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'node:http';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '..');
const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 8123;
const DPORT = 9334;

const STATES = [
  { name: 'ecg-desktop', page: 'index.html', width: 1440, height: 900, wait: 2500 },
  { name: 'ecg-mobile', page: 'index.html', width: 390, height: 844, wait: 2500 },
  { name: 'ecg-af', page: 'index.html', width: 1440, height: 900, wait: 2500, run: "document.querySelector('#picker .chip[data-id=\"af\"]')?.click()" },
  { name: 'ecg-vf', page: 'index.html', width: 1440, height: 900, wait: 2500, run: "document.querySelector('#picker .chip[data-id=\"vf\"]')?.click()" },
  { name: 'ecg-lead-v1', page: 'index.html', width: 1440, height: 900, wait: 2500, run: "document.querySelector('#leads button[data-l=\"V1\"]')?.click()" },
  { name: 'murmur-desktop', page: 'heart-murmur-lab.html', width: 1440, height: 900, wait: 2500, run: "document.querySelector('#play')?.click()" },
  { name: 'murmur-mobile', page: 'heart-murmur-lab.html', width: 390, height: 844, wait: 2500 },
];

/** Minimal static file server for the repo (or a build root). */
function serve(root) {
  const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.gif': 'image/gif', '.json': 'application/json', '.woff2': 'font/woff2' };
  const server = createServer((req, res) => {
    const path = decodeURIComponent((req.url || '/').split('?')[0]);
    const file = join(root, path === '/' ? 'index.html' : path.replace(/^\/+/, ''));
    if (!file.startsWith(root) || !existsSync(file)) { res.writeHead(404).end('not found'); return; }
    const ext = file.slice(file.lastIndexOf('.'));
    res.writeHead(200, { 'content-type': types[ext] ?? 'application/octet-stream' });
    res.end(readFileSync(file));
  });
  return new Promise((resolve) => server.listen(PORT, '127.0.0.1', () => resolve(server)));
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function captureAll(outDir, root) {
  mkdirSync(outDir, { recursive: true });
  const server = await serve(root);
  const profile = mkdtempSync(join(tmpdir(), 'rxparity-'));
  const chrome = spawn(CHROME, [
    '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
    '--hide-scrollbars', '--force-device-scale-factor=1', '--autoplay-policy=no-user-gesture-required',
    `--remote-debugging-port=${DPORT}`, `--user-data-dir=${profile}`, 'about:blank',
  ], { stdio: 'ignore' });

  let page = null;
  for (let i = 0; i < 80 && !page; i += 1) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${DPORT}/json/list`)).json();
      page = list.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
    } catch { /* chrome not up yet */ }
    if (!page) await sleep(250);
  }
  if (!page) throw new Error('no CDP page target');

  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r, { once: true }));
  let id = 0;
  const pending = new Map();
  const consoleErrors = [];
  ws.addEventListener('message', (event) => {
    const msg = JSON.parse(event.data);
    if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg.result ?? msg.error); pending.delete(msg.id); }
    if (msg.method === 'Runtime.exceptionThrown') consoleErrors.push(msg.params?.exceptionDetails?.text ?? 'exception');
    if (msg.method === 'Runtime.consoleAPICalled' && msg.params?.type === 'error') {
      consoleErrors.push((msg.params.args ?? []).map((a) => a.value ?? a.description ?? '').join(' '));
    }
  });
  const send = (method, params = {}) => new Promise((resolve) => { const n = ++id; pending.set(n, resolve); ws.send(JSON.stringify({ id: n, method, params })); });

  await send('Runtime.enable');
  await send('Page.enable');

  const report = [];
  for (const state of STATES) {
    await send('Emulation.setDeviceMetricsOverride', { width: state.width, height: state.height, deviceScaleFactor: 1, mobile: state.width < 500 });
    await send('Page.navigate', { url: `http://127.0.0.1:${PORT}/${state.page}` });
    await sleep(state.wait);
    if (state.run) { await send('Runtime.evaluate', { expression: state.run }); await sleep(1500); }
    const shot = await send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false });
    if (!shot?.data) throw new Error(`capture failed for ${state.name}`);
    writeFileSync(join(outDir, `${state.name}.png`), Buffer.from(shot.data, 'base64'));
    report.push({ state: state.name, bytes: Buffer.from(shot.data, 'base64').length });
  }

  ws.close();
  chrome.kill();
  server.close();
  await sleep(300);
  try { rmSync(profile, { recursive: true, force: true }); } catch { /* windows lock */ }
  writeFileSync(join(outDir, 'console-errors.json'), JSON.stringify(consoleErrors, null, 1));
  return { report, consoleErrors };
}

const mode = process.argv[2] ?? 'baseline';
if (mode === 'compare') {
  const a = join(here, 'baseline');
  const b = join(here, 'port');
  let drift = 0;
  for (const state of STATES) {
    const fa = join(a, `${state.name}.png`);
    const fb = join(b, `${state.name}.png`);
    const same = existsSync(fa) && existsSync(fb) && readFileSync(fa).equals(readFileSync(fb));
    const sizeA = existsSync(fa) ? readFileSync(fa).length : 0;
    const sizeB = existsSync(fb) ? readFileSync(fb).length : 0;
    if (!same) drift += 1;
    console.log(`${same ? 'same  ' : 'DIFF  '} ${state.name.padEnd(16)} baseline ${String(sizeA).padStart(7)} B  port ${String(sizeB).padStart(7)} B`);
  }
  console.log(drift === 0 ? 'parity: identical PNGs' : `parity: ${drift} state(s) differ â€” inspect rust/baseline vs rust/port`);
  process.exit(drift === 0 ? 0 : 1);
} else {
  const rootIndex = process.argv.indexOf('--root');
  const root = rootIndex === -1 ? repo : join(process.cwd(), process.argv[rootIndex + 1]);
  const outDir = join(here, mode === 'baseline' ? 'baseline' : 'port');
  console.log(`capturing ${mode} from ${root} -> ${outDir}`);
  const { report, consoleErrors } = await captureAll(outDir, root);
  for (const row of report) console.log(`  ${row.state.padEnd(16)} ${String(row.bytes).padStart(7)} B`);
  console.log(consoleErrors.length === 0 ? 'console: clean' : `console: ${consoleErrors.length} error(s)`);
}

