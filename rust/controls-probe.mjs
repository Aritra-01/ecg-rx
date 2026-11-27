// Clicks every control on both pages and asserts the page actually reacted.
//
//   node rust/controls-probe.mjs
//
// This is the difference between "the buttons are wired" and "the buttons work":
// each step reads back the state the original page changed.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, 'site');
const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 8125;
const DPORT = 9337;
const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.wasm': 'application/wasm', '.png': 'image/png', '.svg': 'image/svg+xml', '.gif': 'image/gif' };

const server = createServer((req, res) => {
  const path = decodeURIComponent((req.url || '/').split('?')[0]);
  const file = join(root, path === '/' ? 'index.html' : path.replace(/^\/+/, ''));
  if (!file.startsWith(root) || !existsSync(file)) { res.writeHead(404).end(); return; }
  res.writeHead(200, { 'content-type': types[file.slice(file.lastIndexOf('.'))] ?? 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise((resolve) => server.listen(PORT, '127.0.0.1', resolve));

const profile = mkdtempSync(join(tmpdir(), 'rxctl-'));
const chrome = spawn(CHROME, ['--headless=new', '--disable-gpu', '--no-first-run', '--autoplay-policy=no-user-gesture-required', `--remote-debugging-port=${DPORT}`, `--user-data-dir=${profile}`, 'about:blank'], { stdio: 'ignore' });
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
const consoleErrors = [];
ws.addEventListener('message', (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) { pending.get(message.id)(message.result); pending.delete(message.id); }
  if (message.method === 'Runtime.exceptionThrown') consoleErrors.push(message.params?.exceptionDetails?.text ?? 'exception');
});
const send = (method, params = {}) => new Promise((resolve) => { const n = ++id; pending.set(n, resolve); ws.send(JSON.stringify({ id: n, method, params })); });
const evaluate = async (expression) => {
  const result = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  if (result?.exceptionDetails) throw new Error(result.exceptionDetails.text + ' :: ' + expression.slice(0, 80));
  return result?.result?.value;
};

await send('Runtime.enable');
await send('Page.enable');

let failures = 0;
const check = async (label, expression, expected) => {
  const actual = await evaluate(expression);
  const ok = typeof expected === 'function' ? expected(actual) : actual === expected;
  if (!ok) failures += 1;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${label.padEnd(46)} ${JSON.stringify(actual)}${ok ? '' : ` (expected ${String(expected)})`}`);
};

// ---------------------------------------------------------------- ECG lab
await send('Page.navigate', { url: `http://127.0.0.1:${PORT}/index.html` });
await sleep(2500);

await evaluate(`document.querySelector('#play').click()`);
await check('ecg play -> label', `document.querySelector('#playLabel').textContent`, 'Play');
await evaluate(`document.querySelector('#play').click()`);
await check('ecg play again -> label', `document.querySelector('#playLabel').textContent`, 'Pause');

await evaluate(`document.querySelector('#speed button[data-sp="0.5"]').click()`);
await check('ecg speed 0.5x pressed', `document.querySelector('#speed button[data-sp="0.5"]').getAttribute('aria-pressed')`, 'true');

await evaluate(`document.querySelector('#beep').click()`);
await check('ecg beep on', `document.querySelector('#beep').textContent`, 'Beep on');

await evaluate(`document.querySelector('#rxTour').click()`);
await check('ecg tour starts', `document.querySelector('#rxTour').textContent`, 'Stop tour');
await evaluate(`document.querySelector('#rxTour').click()`);
await check('ecg tour stops', `document.querySelector('#rxTour').textContent`, 'Auto-tour');

await evaluate(`document.querySelector('#picker .chip[data-id="af"]').click()`);
await check('ecg chip selects AF', `document.querySelector('#monTitle').textContent`, 'Atrial fibrillation');
await check('ecg hash updated', `location.hash`, '#af');
await check('ecg readout filled', `document.querySelectorAll('#readout div').length`, 5);
await check('ecg info filled', `document.querySelector('#info').querySelectorAll('li').length > 2`, true);

await evaluate(`document.querySelector('#leads button[data-l="V1"]').click()`);
await check('ecg lead button', `document.querySelector('#monLead').textContent`, 'V1');

await evaluate(`document.querySelector('#picker .chip[data-id="chb"]').click()`);
await check('ecg bpm badge', `document.querySelector('#rxBpm').textContent`, (value) => value.length > 0);

const before = await evaluate(`document.querySelector('.chip[data-id="normal"]').getAttribute('aria-pressed')`);
await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))`);
await check('ecg ArrowRight steps condition', `document.querySelector('#monTitle').textContent`, (value) => value !== 'Atrial fibrillation' && value.length > 0);

await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: '3', bubbles: true }))`);
await check('ecg key 3 picks lead III', `document.querySelector('#monLead').textContent`, 'III');

const labelBefore = await evaluate(`document.querySelector('#playLabel').textContent`);
await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', bubbles: true }))`);
await check('ecg Space toggles play', `document.querySelector('#playLabel').textContent`, (value) => value !== labelBefore);

// ------------------------------------------------------------- murmur lab
await send('Page.navigate', { url: `http://127.0.0.1:${PORT}/heart-murmur-lab.html` });
await sleep(2500);

await evaluate(`document.querySelector('#play').click()`);
await sleep(700);
await check('murmur listen -> label', `document.querySelector('#playLabel').textContent`, 'Pause');

await evaluate(`document.querySelector('#speed button[data-sp="1"]').click()`);
await check('murmur speed 1x pressed', `document.querySelector('#speed button[data-sp="1"]').getAttribute('aria-pressed')`, 'true');

await evaluate(`document.querySelector('#flowbtn').click()`);
await check('murmur flow toggle label', `document.querySelector('#flowbtn').textContent`, (value) => value.includes('off') || value.includes('off'));

await evaluate(`document.querySelector('#seg button[data-id="insp"]').click()`);
await check('murmur maneuver sets effect', `document.querySelector('#effect').textContent.length > 10`, true);
await check('murmur maneuver pressed', `document.querySelector('#seg button[data-id="insp"]').getAttribute('aria-pressed')`, 'true');

await evaluate(`document.querySelector('#sites circle[data-site="T"]').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
await check('murmur site changes caption', `document.querySelector('#siteName').textContent`, 'Tricuspid area');

await check('murmur valves built', `document.querySelectorAll('#valves line').length`, 8);
await sleep(600);
await check('murmur valves swing', `[...document.querySelectorAll('#valves line')].some((line) => (line.getAttribute('transform') || '').includes('rotate'))`, true);

await evaluate(`document.querySelector('#picker .chip[data-id="mr"]').click()`);
await check('murmur chip selects MR', `document.querySelector('#picker .chip[data-id="mr"]').getAttribute('aria-pressed')`, 'true');
await check('murmur jets rebuilt', `document.querySelectorAll('#jets path').length >= 1`, true);

await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))`);
await check('murmur ArrowRight steps', `document.querySelector('#picker .chip[aria-pressed="true"]').getAttribute('data-id')`, (value) => value !== 'mr');

console.log(failures === 0 ? 'controls: all pass' : `controls: ${failures} failing`);
if (consoleErrors.length > 0) console.log('page exceptions: ' + JSON.stringify(consoleErrors));

ws.close(); chrome.kill(); server.close();
try { rmSync(profile, { recursive: true, force: true }); } catch { /* windows lock */ }
process.exit(failures === 0 ? 0 : 1);
