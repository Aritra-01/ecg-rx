// Emits the real-world inputs `record --inputs` needs: every condition, on the
// leads that carry the diagnosis, over time grids that span whole rhythm loops.
//
//   node rust/gen-inputs.mjs > rust/model-rs/inputs.jsonl
//
// `record` alone generates type-edge args, which mostly reach the throw paths.
// These reach the physiology.
import { writeFileSync } from 'node:fs';
import { conditionIds, leadIds } from '../model/ecg-core.mjs';

const LEADS_KEPT = ['I', 'II', 'III', 'aVF', 'V1', 'V6'];
const grid = (from, to, step) => {
  const out = [];
  for (let t = from; t <= to + 1e-9; t += step) out.push(Number(t.toFixed(6)));
  return out;
};

const lines = [];
const emit = (fn, args) => lines.push(JSON.stringify({ fn, args }));

for (const id of conditionIds()) {
  emit('morphology', [id]);
  emit('rhythm', [id]);
  for (const lead of LEADS_KEPT) {
    // Two beats of monitor time, then a longer stretch where the rhythm's own
    // period and jitter show up.
    emit('sampleSeries', [id, lead, grid(0, 3, 0.02)]);
    emit('baselineSeries', [id, lead, grid(0, 6, 0.1)]);
  }
}

// The RNG drives rhythm jitter and VF's noise: pin its stream for several seeds.
for (const seed of [0, 1, 7, 42, 1234, 2147483647, -2147483648]) {
  emit('rngValues', [seed, 16]);
}

emit('conditionIds', []);
emit('leadIds', []);

// Unknown ids and unknown leads must throw exactly like the original.
emit('morphology', ['nope']);
emit('rhythm', ['nope']);
emit('sampleSeries', ['nope', 'II', [0.5]]);
emit('sampleSeries', ['normal', 'XX', [0.5]]);

// Written from node, not through a shell redirect: PowerShell's `>` encodes
// UTF-16, which `record --inputs` refuses.
const target = process.argv[2];
if (!target) {
  console.log(lines.join('\n'));
} else {
  writeFileSync(target, lines.join('\n') + '\n', 'utf8');
  console.log(`wrote ${lines.length} inputs to ${target}`);
}
