// The publish unit of marketing/content-publish carries a shell guard; this runs that exact command.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const compiled = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, '../../domains/marketing/compiled.json'), 'utf8'));
const verify = compiled.workflows['content-publish'].steps
  .flatMap((step) => step.units ?? [])
  .find((unit) => unit.id === 'publish-content').template.verify;

test('content publish refuses a new piece with no source_piece or one derived from a derived piece', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'publish-guard-'));
  execFileSync('git', ['init', '-q', dir]);
  const put = (name, text) => {
    fs.mkdirSync(path.join(dir, path.dirname(name)), { recursive: true });
    fs.writeFileSync(path.join(dir, name), text);
  };
  put('original.md', '---\nsource_piece: none\n---\nOriginal\n');
  put('derived.md', '---\nsource_piece: original.md\n---\nShort\n');
  const run = (frontmatter) => {
    put('content/published/bài-mới.md', `---\ntitle: x\n${frontmatter}---\nBody\n`);
    return spawnSync('sh', ['-c', verify], { cwd: dir, encoding: 'utf8' });
  };
  for (const accepted of ['source_piece: none\n', 'source_piece: "original.md"\n']) {
    assert.equal(run(accepted).status, 0, accepted);
  }
  for (const refused of ['', 'source_piece: missing.md\n', 'source_piece: derived.md\n']) {
    assert.equal(run(refused).status, 1, refused || '(no source_piece)');
  }
});
