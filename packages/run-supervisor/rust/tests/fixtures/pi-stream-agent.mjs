// An agent that streams like pi: the sample's lines, then many more thinking_delta lines, then `--real-bytes`
// of ordinary output, then a short pause before it exits.
//   node pi-stream-agent.mjs --sample <jsonl> --deltas N [--real-bytes N]
import { readFileSync } from 'node:fs';

const argv = process.argv.slice(2);
const option = (name, fallback) => {
  const at = argv.indexOf(name);
  return at === -1 ? fallback : argv[at + 1];
};
const lines = readFileSync(option('--sample'), 'utf8').split('\n').filter(Boolean);
const delta = lines.find((l) => l.includes('thinking_delta'));
if (!delta) throw new Error('sample has no thinking_delta line');
for (const line of lines) process.stdout.write(`${line}\n`);
for (let i = 0; i < Number(option('--deltas', '0')); i += 1) process.stdout.write(`${delta}\n`);
const real = Number(option('--real-bytes', '0'));
for (let left = real; left > 0; left -= 100) process.stdout.write(`${'x'.repeat(Math.min(99, left - 1))}\n`);
setTimeout(() => process.exit(0), 3000);
