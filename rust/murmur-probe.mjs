// Does the murmur lab actually do anything? Loads it the way a visitor does (no
// autoplay override), counts the audio nodes the app creates, and checks the trace
// redraws when a condition changes.
//
//   node rust/murmur-probe.mjs
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, 'site');
const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 8126;
const DPORT = 9338;
const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.wasm': 'application/wasm', '.png': 'image/png', '.svg': 'image/svg+xml', '.gif': 'image/gif' };

const server = createServer((req, res) => {
  const path = decodeURIComponent((req.url || '/').split('?')[0]);
  const file = join(root, path === '/' ? 'heart-murmur-lab.html' : path.replace(/^\/+/, ''));
  if (!file.startsWith(root) || !existsSync(file)) { res.writeHead(404).end(); return; }
  res.writeHead(200, { 'content-type': types[file.slice(file.lastIndexOf('.'))] ?? 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise((resolve) => server.listen(PORT, '127.0.0.1', resolve));

const profile = mkdtempSync(join(tmpdir(), 'rxmur-'));
const chrome = spawn(CHROME, ['--headless=new', '--disable-gpu', '--no-first-run', '--autoplay-policy=no-user-gesture-required', `--remote-debugging-port=${DPORT}`, `--user-data-dir=${profile}`, 'about:blank'], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let page = null;
for (let i = 0; i < 80 && !page; i += 1) {
  try {
    const list = await (await fetch(`http://127.0.0.1:${DPORT}/json/list`)).json();
    page = list.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
  } catch { /* not up */ }
  if (!page) await sleep(250);
}
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0;
const pending = new Map();
const problems = [];
ws.addEventListener('message', (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) { pending.get(message.id)(message.result); pending.delete(message.id); }
  if (message.method === 'Runtime.exceptionThrown') {
    problems.push('exception: ' + (message.params?.exceptionDetails?.exception?.description ?? message.params?.exceptionDetails?.text));
  }
  if (message.method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(message.params?.type)) {
    problems.push(message.params.type + ': ' + (message.params.args ?? []).map((a) => a.value ?? a.description ?? '').join(' '));
  }
});
const send = (method, params = {}) => new Promise((resolve) => { const n = ++id; pending.set(n, resolve); ws.send(JSON.stringify({ id: n, method, params })); });
const evaluate = async (expression, userGesture = false) => {
  const result = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true, userGesture });
  if (result?.exceptionDetails) return { error: result.exceptionDetails.text };
  return result?.result?.value;
};

await send('Runtime.enable');
await send('Page.enable');
// Count the audio nodes the page builds, without touching its code.
await send('Page.addScriptToEvaluateOnNewDocument', {
  source: `window.__audio = { ctx: 0, osc: 0, src: 0, gain: 0, filter: 0 };
    const OC = window.AudioContext;
    window.AudioContext = class extends OC {
      constructor(...args) { super(...args); window.__audio.ctx += 1; window.__audio.last = this; }
      createOscillator() { window.__audio.osc += 1; return super.createOscillator(); }
      createBufferSource() { window.__audio.src += 1; return super.createBufferSource(); }
      createGain() { window.__audio.gain += 1; return super.createGain(); }
      createBiquadFilter() { window.__audio.filter += 1; return super.createBiquadFilter(); }
    };
    window.__starts = [];
    const SP = AudioScheduledSourceNode.prototype;
    const startFn = SP.start;
    SP.start = function (when, ...rest) { window.__starts.push(when); return startFn.call(this, when, ...rest); };`,
});

await send('Page.navigate', { url: `http://127.0.0.1:${PORT}/heart-murmur-lab.html` });
await sleep(2500);

const canvasHash = `(() => {
  const cv = document.querySelector('#pcg');
  const g = cv.getContext('2d');
  const data = g.getImageData(0, 0, cv.width, cv.height).data;
  let hash = 0;
  for (let i = 0; i < data.length; i += 997) hash = (hash * 31 + data[i]) % 2147483647;
  return hash;
})()`;

console.log('initial trace hash :', await evaluate(canvasHash));
console.log('listen button label:', await evaluate(`document.querySelector('#playLabel').textContent`));

await evaluate(`document.querySelector('#play').click()`, true);
await sleep(1200);
console.log('after Listen label :', await evaluate(`document.querySelector('#playLabel').textContent`));
const clockA = await evaluate(`({ state: window.__audio.last.state, time: window.__audio.last.currentTime })`);
await sleep(1000);
const clockB = await evaluate(`({ state: window.__audio.last.state, time: window.__audio.last.currentTime })`);
console.log('audio clock        :', JSON.stringify(clockA), '->', JSON.stringify(clockB));
console.log('scheduled times    :', JSON.stringify(await evaluate(`(() => {
  const now = window.__audio.last.currentTime;
  const starts = window.__starts.slice(-30);
  if (starts.length === 0) return { count: 0 };
  return {
    count: window.__starts.length,
    min: Math.min(...starts).toFixed(2),
    max: Math.max(...starts).toFixed(2),
    now: Number(now).toFixed(2),
    inPast: starts.filter((when) => when < now).length,
  };
})()`)));
console.log('audio nodes        :', JSON.stringify(await evaluate(`({ ...(window.__audio || {}), state: window.__audio?.last?.state, time: window.__audio?.last?.currentTime })`)));

await evaluate(`document.querySelector('#picker .chip[data-id="mr"]').click()`);
await sleep(900);
console.log('trace hash (MR)    :', await evaluate(canvasHash));
console.log('phase caption      :', await evaluate(`document.querySelector('#phaseName').textContent + ' / ' + document.querySelector('#phaseText').textContent`));
console.log('audio nodes (MR)   :', JSON.stringify(await evaluate(`window.__audio`)));

await evaluate(`document.querySelector('#sites circle[data-site="A"]').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
await evaluate(`document.querySelector('#seg button[data-id="valsalva"]').click()`);
await sleep(900);
console.log('site + maneuver    :', await evaluate(`document.querySelector('#siteName').textContent + ' | ' + document.querySelector('#effect').textContent.slice(0, 40)`));
console.log('audio nodes (final):', JSON.stringify(await evaluate(`window.__audio`)));

console.log(problems.length ? 'problems:\n  ' + problems.slice(0, 8).join('\n  ') : 'problems: none');

ws.close(); chrome.kill(); server.close();
try { rmSync(profile, { recursive: true, force: true }); } catch { /* windows lock */ }
