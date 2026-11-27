// Samples the conduction diagram's lamp opacities over a second, to prove the glow
// is actually driven by the rhythm rather than sitting dark.
//
//   node rust/diag-probe.mjs
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, 'site');
const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 8124;
const DPORT = 9336;
const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.wasm': 'application/wasm', '.png': 'image/png', '.svg': 'image/svg+xml', '.gif': 'image/gif' };

const server = createServer((req, res) => {
  const path = decodeURIComponent((req.url || '/').split('?')[0]);
  const file = join(root, path === '/' ? 'index.html' : path.replace(/^\/+/, ''));
  if (!file.startsWith(root) || !existsSync(file)) { res.writeHead(404).end(); return; }
  res.writeHead(200, { 'content-type': types[file.slice(file.lastIndexOf('.'))] ?? 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise((resolve) => server.listen(PORT, '127.0.0.1', resolve));

const profile = mkdtempSync(join(tmpdir(), 'rxdiag-'));
const chrome = spawn(CHROME, ['--headless=new', '--disable-gpu', '--no-first-run', `--remote-debugging-port=${DPORT}`, `--user-data-dir=${profile}`, 'about:blank'], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let page = null;
for (let i = 0; i < 80 && !page; i += 1) {
  try {
    const list = await (await fetch(`http://127.0.0.1:${DPORT}/json/list`)).json();
    page = list.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
  } catch { /* not up yet */ }
  if (!page) await sleep(250);
}
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0;
const pending = new Map();
ws.addEventListener('message', (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) { pending.get(message.id)(message.result); pending.delete(message.id); }
});
const send = (method, params = {}) => new Promise((resolve) => { const n = ++id; pending.set(n, resolve); ws.send(JSON.stringify({ id: n, method, params })); });

await send('Page.enable');
await send('Page.navigate', { url: `http://127.0.0.1:${PORT}/index.html` });
await sleep(2500);

const lamps = ['gAtr', 'gTract', 'gSA', 'gAV', 'gHis', 'gRB', 'gVen'];
const probe = `(() => {
  const read = (id) => Number(getComputedStyle(document.getElementById(id)).opacity);
  return JSON.stringify(Object.fromEntries(${JSON.stringify(lamps)}.map((id) => [id, read(id)])));
})()`;

const samples = [];
for (let i = 0; i < 24; i += 1) {
  const result = await send('Runtime.evaluate', { expression: probe, returnByValue: true });
  samples.push(JSON.parse(result.result.value));
  await sleep(50);
}

for (const lamp of lamps) {
  const values = samples.map((sample) => sample[lamp] ?? 0);
  const peak = Math.max(...values);
  const lit = values.filter((value) => value > 0.02).length;
  console.log(`${lamp.padEnd(7)} peak ${peak.toFixed(2)}  lit in ${lit}/${values.length} samples`);
}

ws.close(); chrome.kill(); server.close();
try { rmSync(profile, { recursive: true, force: true }); } catch { /* windows lock */ }
