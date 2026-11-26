// Emits the real-world inputs `record --inputs` needs for the murmur model:
// every condition, every maneuver, every listening site and every valve state,
// on phase and time grids that span a whole cardiac cycle and the boundaries
// where systole turns into diastole (and the AV/SL valves open and close).
//
//   node rust/gen-murmur-inputs.mjs rust/murmur-rs/inputs.jsonl
//
// `record` alone generates type-edge arguments, which only reach the throw
// paths. These reach the physiology. The file is written by node, not through a
// shell redirect: PowerShell's `>` writes UTF-16, which `record --inputs` refuses.
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  conditionIds,
  maneuverIds,
  siteIds,
  valveIds,
} from '../model/murmur-core.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

const SITES = ['A', 'P', 'E', 'T', 'M'];
const MANEUVERS = ['none', 'insp', 'valsalva', 'squat', 'handgrip'];

/** Times from `from` to `to` inclusive, rounded to microseconds. */
const grid = (from, to, step) => {
  const out = [];
  for (let t = from; t <= to + 1e-9; t += step) out.push(Number(t.toFixed(6)));
  return out;
};

// One full cardiac cycle at 68 bpm is 0.88 s and systole ends at 0.32 s, so this
// grid crosses the S1, the ejection phase, S2 and the whole of diastole.
const TIMES = [0, 0.05, 0.15, 0.3, 0.31, 0.32, 0.33, 0.4, 0.6, 0.88, 1.2];
// Phase positions 0-2: systole 0-1, diastole 1-2, with every valve boundary.
const PHASES = [
  0, 0.05, 0.06, 0.08, 0.12, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95,
  0.98, 0.99, 1, 1.01, 1.05, 1.06, 1.07, 1.1, 1.16, 1.2, 1.4, 1.5, 1.7, 1.72,
  1.8, 1.9, 1.93, 1.94, 1.95, 1.98, 2,
];
const PHASES_BRIEF = [0, 0.1, 0.3, 0.5, 0.7, 0.9, 1, 1.1, 1.3, 1.5, 1.7, 1.9];

const lines = [];
const emit = (fn, args) => lines.push(JSON.stringify({ fn, args }));

// The ids the page builds the pickers and the valve diagram from.
emit('conditionIds', []);
emit('maneuverIds', []);
emit('siteIds', []);
emit('valveIds', []);

for (const cond of conditionIds()) {
  // Config at every site with no maneuver: the site weights of every murmur and
  // of S1, A2 and P2 differ at all five.
  for (const site of SITES) emit('config', [cond, 'none', site]);
  // Then every maneuver, heard where it matters: inspiration on the right,
  // Valsalva and handgrip on the left, squatting at the apex.
  for (const man of MANEUVERS.filter((m) => m !== 'none')) {
    for (const site of ['A', 'E', 'M']) emit('config', [cond, man, site]);
  }

  // The per-frame state across both phases, for the resting heart, then with
  // the four maneuvers that move the valves, the jets and the flow gates.
  for (const p of PHASES) emit('frame', [cond, 'none', 'M', p]);
  for (const [man, site] of [['insp', 'P'], ['valsalva', 'A'], ['squat', 'E'], ['handgrip', 'T']]) {
    for (const p of PHASES_BRIEF) emit('frame', [cond, man, site, p]);
  }

  // Time domain at 68 bpm, for the sites that carry different murmurs, and one
  // fast and one slow heart rate to cross the cycle boundaries at other times.
  for (const site of ['A', 'M', 'T']) {
    for (const t of TIMES) emit('state', [cond, 'none', site, t, 68, 1]);
  }
  for (const [man, site] of [['insp', 'P'], ['valsalva', 'A'], ['squat', 'E'], ['handgrip', 'T']]) {
    for (const t of TIMES) emit('state', [cond, man, site, t, 68, 1]);
  }
  emit('state', [cond, 'none', 'M', 0.4, 40, 0.5]);
  emit('state', [cond, 'insp', 'P', 0.2, 150, 2]);
  emit('state', [cond, 'handgrip', 'A', 1.7, 96, 1]);

  // Murmur envelopes over a whole cycle, including the low-pitched rumbles that
  // are sampled once per pixel of the phonocardiogram.
  emit('envelopeSeries', [cond, 'none', 'M', 0, 1.8, 0.02, 68, 1]);
  emit('envelopeSeries', [cond, 'insp', 'P', 0, 1.2, 0.01, 96, 0.5]);
  emit('envelopeSeries', [cond, 'valsalva', 'A', 0, 2, 0.05, 150, 2]);

  // The audio events the page would schedule, at three heart rates and three
  // sample rates, for the resting and the maneuvered heart.
  emit('schedule', [cond, 'none', 'M', 0, 68, 1, 0.4, 48000]);
  emit('schedule', [cond, 'insp', 'P', 1.5, 96, 0.5, 0.7, 44100]);
  emit('schedule', [cond, 'valsalva', 'A', 0.25, 150, 2, 1, 96000]);
  emit('schedule', [cond, 'handgrip', 'T', 2, 40, 0.25, 0, 48000]);
}

// Phase clock: two cycles of t at four heart rates and three playback speeds,
// including the exact boundary where systole ends.
for (const hr of [40, 68, 96, 150]) {
  for (const speed of [0.25, 1, 2]) {
    for (const t of [0, 0.05, 0.2, 0.4, 0.6, 0.8, 0.88, 1.2, 1.76, 2.5]) {
      emit('phase', [t, hr, speed]);
    }
  }
}
emit('phase', [-0.25, 68, 1]);
emit('phase', [0.321, 68, 1]);

// The id lists must keep the page's order: they are the picker's order.
if (valveIds().join(',') !== 'tricuspid,mitral,pulmonary,aortic') throw new Error('valve order changed');
if (maneuverIds().join(',') !== MANEUVERS.join(',')) throw new Error('maneuver order changed');

// ---------------------------------------------------------------- throw paths
// Unknown ids, wrong types and impossible numbers: every one is an error the
// original raises on purpose, so gate needs a recorded failing case for each.
emit('config', ['nope', 'none', 'M']);
emit('config', [0, 'none', 'M']);
emit('config', [null, 'none', 'M']);
emit('config', [true, 'none', 'M']);
emit('config', [[], 'none', 'M']);
emit('config', [['a', 1], 'none', 'M']);
emit('config', [{ a: 'b' }, 'none', 'M']);
emit('config', [{ $undefined: true }, 'none', 'M']);
emit('config', ['mr', 'nope', 'M']);
emit('config', ['mr', ['insp'], 'M']);
emit('config', ['mr', 'none', 'Q']);
emit('config', ['mr', 'none', ['M']]);
emit('config', ['mr', 'none', { $undefined: true }]);

emit('frame', ['mr', 'none', 'M', 'x']);
emit('frame', ['mr', 'none', 'M', { $num: 'NaN' }]);
emit('frame', ['mr', 'none', 'M', null]);
emit('frame', ['mr', 'none', 'M', 0.5, 1]);

emit('phase', ['x', 68, 1]);
emit('phase', [{ $num: 'NaN' }, 68, 1]);
emit('phase', [0, 'x', 1]);
emit('phase', [0, 0, 1]);
emit('phase', [0, -68, 1]);
emit('phase', [0, 68, 'x']);
emit('phase', [0, 68, 0]);

emit('state', ['mr', 'none', 'M', 'x', 68, 1]);
emit('state', ['mr', 'none', 'M', 0, 'x', 1]);
emit('state', ['mr', 'none', 'M', 0, 68, 'x']);
emit('state', ['mr', 'none', 'M', 0, 68, 0]);
emit('state', ['mr', 'none', 'M', 0, 68, -1]);
emit('state', ['mr', 'nope', 'M', 0, 68, 1]);
emit('state', ['mr', 'none', 'Z', 0, 68, 1]);

emit('envelopeSeries', ['mr', 'none', 'M', 0, 1, 0, 68, 1]);
emit('envelopeSeries', ['mr', 'none', 'M', 0, 1, -1, 68, 1]);
emit('envelopeSeries', ['mr', 'none', 'M', 0, 1, 1e-300, 68, 1]);
emit('envelopeSeries', ['mr', 'none', 'M', 0, 1, 1, 0, 1]);
emit('envelopeSeries', ['mr', 'none', 'M', 'x', 1, 0.1, 68, 1]);

emit('schedule', ['mr', 'none', 'M', 0, 68, 1, -0.1, 48000]);
emit('schedule', ['mr', 'none', 'M', 0, 68, 1, 1.5, 48000]);
emit('schedule', ['mr', 'none', 'M', 0, 68, 1, 0.4, 0]);
emit('schedule', ['mr', 'none', 'M', 'x', 68, 1, 0.4, 48000]);
emit('schedule', ['mr', 'nope', 'M', 0, 68, 1, 0.4, 48000]);

// Fallback for a caller that only gives a target path.
const target = process.argv[2] ?? join('rust', 'murmur-rs', 'inputs.jsonl');
writeFileSync(join(root, target), lines.join('\n') + '\n', 'utf8');
console.log(`wrote ${lines.length} inputs to ${target}`);
