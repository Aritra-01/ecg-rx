// Extracts the murmur lab's pure model out of its page's inline script, verbatim,
// and wraps it in a recordable API.
//
//   node tools/extract-murmur.mjs
//
// The page is the reference: the data tables and helpers are sliced out of
// heart-murmur-lab.html rather than retyped, so the extracted module cannot
// drift from it. `rust/.scratch/murmur-ui.mjs` holds the same inline script,
// byte for byte, for reading without the surrounding markup.
//
// The pure region runs from the first data constant to the marker that begins
// the drawing helpers. `gate()` and `phaseNow()` sit further down, inside a
// section that also touches the DOM and the AudioContext; each is sliced on its
// own. Everything else that follows touches the DOM, a canvas or an AudioContext.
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

// ---------------------------------------------------------------- recording API
// The page keeps its acoustic state in `S` (condition, maneuver, site) and reads
// it through computeE(); the per-frame state is computed inside updateHeart(),
// which also writes the DOM, and the audio events are built inside
// scheduleAudio(), which also creates WebAudio nodes. The wrappers below bind
// `S` from plain ids, and mirror the maths of those two impure functions (the
// page stays the reference for the values they read) as data.
const API = `
// ---------------------------------------------------------------- recording API
// The page keeps its acoustic state in S (condition, maneuver, listening site)
// and reads it through computeE(). updateHeart() and scheduleAudio() compute the
// per-frame state and the audio events but also write the DOM and the
// AudioContext, so their maths is mirrored here as data. Every function takes
// plain arguments and returns plain JSON: no closures or functions cross this
// boundary.

/** JS String(value), the way the page interpolates a value into a message. */
const text = (value) => String(value);

/** A finite number argument. */
function num(name, value) {
  if (typeof value !== 'number' || !Number.isFinite(value)) throw new TypeError(name + ' must be a finite number');
  return value;
}

/** A finite number argument greater than zero. */
function positive(name, value) {
  num(name, value);
  if (value <= 0) throw new RangeError(name + ' must be greater than zero');
  return value;
}

/** Bind the module state to one condition, maneuver and listening site. */
function bind(condId, manId, siteId) {
  const c = CONDS.find((entry) => entry.id === condId);
  if (!c) throw new Error('unknown condition: ' + text(condId));
  if (!MAN.some((entry) => entry.id === manId)) throw new Error('unknown maneuver: ' + text(manId));
  if (typeof siteId !== 'string' || !Object.prototype.hasOwnProperty.call(SITES, siteId)) {
    throw new Error('unknown site: ' + text(siteId));
  }
  S.cond = c;
  S.man = manId;
  S.site = siteId;
  return c;
}

/** Condition ids, in page order. */
export function conditionIds() {
  return CONDS.map((c) => c.id);
}

/** Maneuver ids, in page order. */
export function maneuverIds() {
  return MAN.map((m) => m.id);
}

/** Auscultation site ids, in page order (A, P, E, T, M). */
export function siteIds() {
  return Object.keys(SITES);
}

/** Valve ids, in page order. */
export function valveIds() {
  return Object.keys(VALVES);
}

/** computeE(): the acoustic config for one condition, maneuver and site. */
export function config(condId, manId, siteId) {
  bind(condId, manId, siteId);
  return computeE();
}

/** updatePhase(): the phase name and caption the page shows at phase p. */
function phaseWords(p) {
  if (p < 1) {
    return { name: 'Systole', text: p < .06 ? 'S1: mitral and tricuspid valves close' : 'Ventricles squeeze; aortic and pulmonary valves open' };
  }
  return { name: 'Diastole', text: p < 1.07 ? 'S2: aortic and pulmonary valves close' : (p < 1.72 ? 'Ventricles relax and fill' : 'Atria contract to top up the ventricles') };
}

let lastO = { av: 0, sl: 0, p: 0 };
let cycles = [];

/** phaseNow() over the cycle that contains t: pump() steps T from its origin. */
function clock(t, T, sys) {
  const cycle = Math.floor(t / T);
  cycles = [{ start: cycle * T, T, sys }];
  const ph = phaseNow(t);
  cycles = [];
  return { cycle, start: ph.c.start, T: ph.c.T, sys: ph.c.sys, p: ph.p };
}

/** The clock: cycle index, cycle start, systole/diastole lengths and phase p. */
export function phase(t, hr, speed) {
  const time = num('t', t);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const T0 = 60 / rate;
  return clock(time, T0 / pace, sysDur(T0) / pace);
}

/** updateHeart() and gate(): the valve, jet, murmur and flow state at phase p. */
function frameAt(p) {
  const vs = p < 1 ? 1 - 0.055 * Math.sin(Math.PI * p) : 1;
  const as = p >= 1.72 ? 1 - 0.07 * Math.sin(Math.PI * (p - 1.72) / 0.28) : 1;
  const oAV = ramp(p, 1.06, 1.16) * (1 - ramp(p, 1.94, 2));
  const oSL = ramp(p, .05, .12) * (1 - ramp(p, .9, .99));
  lastO = { av: oAV, sl: oSL, p };
  const e = computeE();
  const clickP = (e.extras.find((x) => x.type === 'click') || { p: .55 }).p;
  const valves = {};
  for (const k in VALVES) {
    const st = S.cond.valves[k] || 'normal';
    const v = VALVES[k];
    const o = v.av ? oAV : oSL;
    const open = v.av ? (st === 'stenosis' ? 24 : 74) : (st === 'stenosis' ? 30 : 80);
    let closed = st === 'regurg' ? 13 : 0;
    if (st === 'prolapse') closed = p < 1 ? -30 * ramp(p, clickP - .08, clickP + .02) : -30 * (1 - ramp(p, 1, 1.05));
    valves[k] = { state: st, open, closed, o, angle: closed + (open - closed) * o };
  }
  const jets = (S.cond.jets || []).map((j) => {
    let a;
    if (typeof j.env === 'number') a = j.env;
    else if (j.env === 'sys') a = (p > .08 && p < .92) ? .8 : 0;
    else { const mu = e.murmurs[0]; a = mu ? envAt(mu.pts, p) * Math.min(1.2, e.manMul) : 0; }
    const jet = { d: j.d };
    if (j.env != null) jet.env = j.env;
    jet.opacity = Math.min(1, a * 1.15);
    return jet;
  });
  const murmurs = e.murmurs.map((mu) => ({ env: envAt(mu.pts, p), gain: mu.gain }));
  const words = phaseWords(p);
  return {
    p,
    phase: words.name,
    phaseText: words.text,
    ventricleScale: vs,
    atriumScale: as,
    clickP,
    valves,
    jets,
    murmurs,
    extras: e.extras,
    flow: { in: gate('in'), av: gate('av'), sl: gate('sl'), slA: gate('slA') },
    manMul: e.manMul,
    shift: e.shift,
  };
}

/** The per-frame state at phase p (0-1 systole, 1-2 diastole). */
export function frame(condId, manId, siteId, p) {
  bind(condId, manId, siteId);
  return frameAt(num('p', p));
}

/** The per-frame state at time t (seconds) for one heart rate and playback speed. */
export function state(condId, manId, siteId, t, hr, speed) {
  bind(condId, manId, siteId);
  const time = num('t', t);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const T0 = 60 / rate;
  const ph = clock(time, T0 / pace, sysDur(T0) / pace);
  const f = frameAt(ph.p);
  return {
    cycle: ph.cycle,
    cycleStart: ph.start,
    T: ph.T,
    sys: ph.sys,
    dia: ph.T - ph.sys,
    ...f,
  };
}

/** The murmur envelopes and synth gains over a time grid. */
export function envelopeSeries(condId, manId, siteId, t0, t1, step, hr, speed) {
  bind(condId, manId, siteId);
  const from = num('t0', t0);
  const to = num('t1', t1);
  const stride = positive('step', step);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const T0 = 60 / rate;
  const T = T0 / pace;
  const sys = sysDur(T0) / pace;
  const e = computeE();
  const count = Math.floor((to - from) / stride + 1e-9);
  if (!(count <= 1000000)) throw new RangeError('envelopeSeries would return more than 1000000 samples');
  const samples = [];
  for (let i = 0; i <= count; i += 1) {
    const t = from + i * stride;
    const ph = clock(t, T, sys);
    samples.push({ t, p: ph.p, env: e.murmurs.map((mu) => envAt(mu.pts, ph.p)) });
  }
  return {
    t0: from,
    t1: to,
    step: stride,
    murmurs: e.murmurs.map((mu) => ({ f: mu.f, q: mu.q, gain: mu.gain })),
    samples,
  };
}

/** scheduleAudio(): one cardiac cycle's audio events as data. */
export function schedule(condId, manId, siteId, start, hr, speed, mvol, sampleRate) {
  bind(condId, manId, siteId);
  const t0 = num('start', start);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const vol = num('mvol', mvol);
  if (vol < 0 || vol > 1) throw new RangeError('mvol must be between zero and one');
  const sr = positive('sampleRate', sampleRate);
  const e = computeE();
  const T0 = 60 / rate;
  const T = T0 / pace;
  const sys = sysDur(T0) / pace;
  const dia = T - sys;
  const tp = (p) => t0 + (p < 1 ? p * sys : sys + (p - 1) * dia);
  const events = [];
  thumpEvents(events, t0, 58, .12, .95 * e.s1g);
  const tS2 = tp(1);
  thumpEvents(events, tS2, 72, .09, .85 * e.a2g);
  if (e.p2g > .02) thumpEvents(events, tS2 + e.split / 1000, 78, .08, .85 * e.p2g);
  e.extras.forEach((x) => {
    const t = tp(x.p);
    if (x.type === 'click') clickEvents(events, t, x.g, 380);
    else if (x.type === 'snap') clickEvents(events, t, x.g, 260);
    else thumpEvents(events, t, 40, .09, x.g * .55);
  });
  e.murmurs.forEach((mu) => murmurEvents(events, mu, tp, vol, sr));
  return { start: t0, T, sys, dia, mvol: vol, sampleRate: sr, events };
}

/** thump(): three swept partials and one low-passed noise burst. */
function thumpEvents(out, t, f, dur, g) {
  if (g < .01) return;
  out.push({
    kind: 'thump',
    time: t,
    f,
    dur,
    gain: g,
    partials: [[f, 1], [f * 2.1, .6], [f * 3.3, .35]].map(([fr, k]) => ({ freq: fr, start: fr * 1.25, gain: g * k })),
    tone: { set: .0001, attack: .008, release: .0001, end: dur },
    noise: { filter: 'lowpass', freq: f * 5, set: .0001, attack: .005, release: .0001, end: dur * .7, gain: g * .35 },
    stop: t + dur + .03,
  });
}

/** click(): one fixed partial and one band-passed noise burst. */
function clickEvents(out, t, g, f) {
  if (g < .01) return;
  out.push({
    kind: 'click',
    time: t,
    f,
    gain: g,
    tone: { set: .0001, attack: .002, peak: g * .8, release: .0001, end: .035 },
    noise: { filter: 'bandpass', freq: f * 2, q: 1, set: .0001, attack: .002, peak: g * .9, release: .0001, end: .025 },
    stop: t + .05,
  });
}

/** murmurSound(): the filtered noise burst and its envelope, as data. */
function murmurEvents(out, mu, tp, mvol, sampleRate) {
  if (mu.gain < .02) return;
  const pts = mu.pts;
  const tA = tp(pts[0][0]);
  const tB = tp(pts[pts.length - 1][0]);
  const norm = .2 * mvol * Math.pow(250 / mu.f, .3) / (.577 * Math.sqrt((Math.PI / 2) * mu.f / mu.q / (sampleRate / 2)));
  const event = {
    kind: 'murmur',
    start: tA,
    stop: tB + .02,
    f: mu.f,
    q: mu.q,
    gain: mu.gain,
    norm,
    envelope: pts.map(([p, a]) => ({ time: tp(p), value: a * mu.gain * norm })),
  };
  if (mu.am) event.am = { rate: mu.am[0], depth: mu.am[1], gain: 1 - mu.am[1] / 2, start: tA, stop: tB + .05 };
  out.push(event);
}
`;

// ---------------------------------------------------------------- murmur lab
const murmurHtml = readFileSync(join(root, 'heart-murmur-lab.html'), 'utf8');
const murmurJs = inlineScript(murmurHtml);

const banner = `// Heart murmur lab signal model — extracted verbatim from heart-murmur-lab.html by tools/extract-murmur.mjs.
// Do not edit by hand: the page is the reference, this file is its pure half.
// Nothing in the sliced region touches the DOM, a canvas or an AudioContext.
`;

const pure = slice(murmurJs, 'const SITES=', '/* ---------- picker ---------- */');
const gate = slice(murmurJs, 'function gate(g){', 'function updateFlow(dt){');
const phaseNow = slice(murmurJs, 'function phaseNow(n){', '/* ---------- phonocardiogram ---------- */');

const text = banner + pure + '\n' + gate + '\n' + phaseNow + API;
const path = join(root, 'model/murmur-core.mjs');
mkdirSync(dirname(path), { recursive: true });
writeFileSync(path, text);
console.log(`wrote model/murmur-core.mjs (${text.length} chars)`);
