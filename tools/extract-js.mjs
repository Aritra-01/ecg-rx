// Extracts the pure model out of a page's inline script, verbatim, and wraps it
// in a recordable API. Slicing rather than retyping means the extracted module
// cannot drift from the page it came from.
//
//   node tools/extract-js.mjs            (writes model/*.mjs)
//
// The pure region of each page starts at its first data constant and ends at
// the marker that begins the drawing helpers; everything after that marker
// touches the DOM, canvas or WebAudio.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

/** Inline <script> blocks of a page, concatenated in document order. */
function inlineScript(html) {
  const blocks = [...html.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/g)];
  if (blocks.length === 0) throw new Error('no inline script found');
  return blocks.map((m) => m[1]).join('\n');
}

/** Text from `start` (inclusive) up to the line just before `end`. */
function slice(source, start, end) {
  const from = source.indexOf(start);
  if (from === -1) throw new Error(`start marker not found: ${start}`);
  const to = source.indexOf(end, from);
  if (to === -1) throw new Error(`end marker not found: ${end}`);
  return source.slice(from, to).replace(/\s+$/, '') + '\n';
}

function banner(title, page) {
  return `// ${title} — extracted verbatim from ${page} by tools/extract-js.mjs.
// Do not edit by hand: the page is the reference, this file is its pure half.
// Nothing here touches the DOM, a canvas or an AudioContext.
`;
}

function write(relative, text) {
  const path = join(root, relative);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
  console.log(`wrote ${relative} (${text.length} chars)`);
}

// ---------------------------------------------------------------- ECG lab
const ecgHtml = readFileSync(join(root, 'index.html'), 'utf8');
const ecgJs = inlineScript(ecgHtml);
const ecgPure = slice(ecgJs, 'const LEADS=', '/* ---------- drawing helpers ---------- */');

write(
  'model/ecg-core.mjs',
  banner('ECG RX signal model', 'index.html') +
    ecgPure +
    `
// ---------------------------------------------------------------- recording API
// The page keeps its model in module state (MORPH, VM, RH) and reads it from
// sig(). These wrappers set that state from a condition id, so a recording can
// drive the model with plain arguments and plain JSON answers.

/** Bind the module state to one condition, exactly as setCond() does. */
function bind(condId) {
  const c = CONDS.find((entry) => entry.id === condId);
  if (!c) throw new Error('unknown condition: ' + condId);
  const [m, v] = buildMorph(c);
  MORPH = m;
  VM = v;
  RH = genRhythm(c);
  return c;
}

/** Condition ids, in page order. */
export function conditionIds() {
  return CONDS.map((c) => c.id);
}

/** Lead names, in page order. */
export function leadIds() {
  return LEADS.slice();
}

/** The page's own RNG, as a list of values. */
export function rngValues(seed, count) {
  const next = rng(seed);
  const out = [];
  for (let i = 0; i < count; i += 1) out.push(next());
  return out;
}

/** Morphology and ventricular-morph tables for one condition. */
export function morphology(condId) {
  const c = CONDS.find((entry) => entry.id === condId);
  if (!c) throw new Error('unknown condition: ' + condId);
  const [m, v] = buildMorph(c);
  return { morphology: m, ventricular: v };
}

/** Rhythm event lists for one condition, with the baseline kind named. */
export function rhythm(condId) {
  const c = bind(condId);
  return {
    type: c.r.type,
    atrial: RH.A.map((a) => ({ t: a.t, c: a.c })),
    ventricular: RH.V.map((v) => ({ t0: v.t0, kind: v.kind, pr: v.pr, qt: v.qt, D: v.D, amp: v.amp ?? 0 })),
    hasBaseline: RH.base !== null,
  };
}

/** sig(L, t) for every lead and time given, after binding one condition. */
export function sampleSeries(condId, lead, times) {
  bind(condId);
  return times.map((t) => sig(lead, t));
}

/** The rhythm baseline contribution alone, for the rhythms that have one. */
export function baselineSeries(condId, lead, times) {
  bind(condId);
  if (!RH.base) return times.map(() => 0);
  return times.map((t) => RH.base(lead, t));
}
`,
);

// ------------------------------------------------------------- murmur lab
const murmurHtml = readFileSync(join(root, 'heart-murmur-lab.html'), 'utf8');
const murmurJs = inlineScript(murmurHtml);
write('model/.murmur-raw.mjs', banner('Heart murmur lab (raw inline script)', 'heart-murmur-lab.html') + murmurJs);
console.log('murmur inline script dumped for inspection; pure region wired in a later wave');
