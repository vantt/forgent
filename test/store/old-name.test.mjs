// The component "Event Store" is named Store. The old name stays only where the list below says why, in file
// contents and in paths, and a line that matches nothing is removed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const OLD = /event[-_ ]?store/i;
const git = (...args) => execFileSync('git', ['-C', root, ...args], { encoding: 'utf8', maxBuffer: 256 << 20 });

// A line without `text` allows the old name anywhere in its files; a line with `text` allows only what that matches.
// `passes` marks a line whose files are consumed by a later release and may then match nothing.
const ALLOW = [
  { files: /^(?:plans|archive|docs\/history|docs\/decisions|docs\/distillery)\/|^docs\/platform\/(?:[^/]+\/)*history\/|^CHANGELOG\.md$/, why: 'historical text' },
  { files: /^changelog\.d\//, why: 'changelog fragments of other changes and of the rename itself', passes: true },
  { files: /[\s\S]/, text: /(?:\.\.\/)*plans\/[\w./*-]+|[\w./-]*\d{6}-\d{4}-[\w./-]*[\w-]|changelog\.d\/[\w.-]+/g, why: 'the file name of a historical record' },
  { files: /^docs\/[\s\S]*\.md$/, text: /^(#{1,6}) [^\n]*(?:Lịch sử quyết định|[Dd]ecision history|Decision record)[^\n]*\n(?:(?!\1 |#{1,2} )[^\n]*\n)*/gm, why: 'dated entries of a decision history' },
  { files: /^packages\/store\/rust\/git\/src\/commit\.rs$|^docs\/platform\/store\/spec\.md$/, text: /fgOS Event Store|event-store@fgos\.invalid/g, why: 'the commit author of published events' },
  { files: /^packages\/store\/rust\/git\/src\/lib\.rs$/, text: /"event-store-sync"/g, why: "the writer name Git's recovery journal hashes into each operation" },
  { files: /^packages\/store\/rust\/git\/tests\/place\.rs$/, text: /`event-store-sync`|"event-store-sync"/g, why: 'the test of a chain an older release published under that writer name' },
  { files: /^packages\/config\/rust\/src\/old_section\.rs$/, why: 'the one place that reads the old configuration key and keeps it' },
  { files: /^packages\/config\/rust\/tests\/store_section\.rs$|^apps\/fgos\/src\/wiring\/scheduler\.rs$/, text: /eventStore/g, why: 'tests of the configuration move' },
  { files: /^packages\/config\/(?:rust\/src\/(?:repair|doctor)\.rs|contracts\/doctor-rows\.v1\.json)$|^docs\/platform\/store\/spec\.md$|^docs\/how-to\/install-fgos-in-a-project-and-use-doctor\.md$/, text: /`eventStore`|eventStore(?![\w.])/g, why: 'the upgrade and the warning that name the old key' },
  { files: /^packages\/config\/contracts\/migration\.v1\.json$|^docs\/platform\/(?:work-state|store)\/spec\.md$/, text: /eventStore\.rebuild[\w.]*|The event store stopped reading the rebuild limit/g, why: 'a retired configuration path' },
  { files: /^docs\/platform\/store\/spec\.md$/, text: /eventStoreId/g, why: 'a field of stored converted records' },
  { files: /^packages\/run-supervisor\/rust\/src\/head_request\.rs$/, text: /"event-store-lock-timeout"/g, why: 'the head test of the other spelling' },
  { files: /^packages\/component-authority\/model\/doors\/retired-node-(?:git-and-event-store-doctor-rows|init-code)\.yaml$/, why: 'a guard against retired symbols' },
  { files: /^test\/architecture\.test\.mjs$/, text: /'[^'\n]*'|retired Node Git and Event Store doctor rows/g, why: 'a guard against retired symbols' },
  { files: /^core\/config-(?:schema\/mailbox\.schema|standard\/mailbox)\.yaml$/, text: /through the Event Store/g, why: 'a doc line the committed .fgos/config.yaml renders; renamed with that file' },
  { files: /^scripts\/check-decision-citation-drift\.baseline\.json$/, why: 'quotes of lines from decision histories' },
  { files: /^packages\/agent-protocol\/contracts\/fixtures\//, why: 'captured terminal output' },
  { files: /^\.fgos\/config\.yaml$/, why: 'holds both keys until a release that reads the new one is activated' },
  { files: /^\.fgos\/instructions\/effective\/rules\.json$/, why: 'generated from core/instructions, which the pre-land verify regenerates', passes: true },
  { files: /^test\/store\/old-name\.test\.mjs$/, why: 'this list' },
];

// Every file as it is in the working tree, new ones included; `.fgos/` as the index holds it, because a linked
// worktree does not check it out.
function* sources() {
  const listed = git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split('\0').filter(Boolean);
  for (const file of new Set(listed)) {
    if (file.startsWith('.fgos/')) {
      yield [file, () => git('show', `:${file}`)];
      continue;
    }
    const full = path.join(root, file);
    if (!fs.lstatSync(full, { throwIfNoEntry: false })?.isFile()) continue;
    yield [file, () => fs.readFileSync(full, 'utf8')];
  }
}

test('the old name of the store is left only where the allow list says why', () => {
  const used = new Set();
  const found = [];
  for (const [file, read] of sources()) {
    let text = read();
    if (text.includes('\0')) text = '';
    if (!OLD.test(file) && !OLD.test(text)) continue;
    const lines = ALLOW.filter((line) => line.files.test(file));
    const whole = lines.find((line) => !line.text);
    if (whole) {
      used.add(whole);
      continue;
    }
    for (const line of lines) {
      text = text.replace(line.text, (match) => {
        if (!OLD.test(match)) return match;
        used.add(line);
        return ' ';
      });
    }
    if (OLD.test(file)) found.push(`${file}: path`);
    text.split('\n').forEach((line, i) => {
      if (OLD.test(line)) found.push(`${file}:${i + 1}: ${line.trim().slice(0, 160)}`);
    });
  }
  assert.deepEqual(found, [], 'occurrences of the old name outside the allow list');
  assert.deepEqual(ALLOW.filter((line) => !used.has(line) && !line.passes).map((line) => line.why), [], 'allow lines that match nothing');
});
