import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execSync } from 'node:child_process';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

function setupGitRepoWithStore() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-skill-test-'));
  // The registry opens only in a repository the Store can use: a machine id and the activation fence.
  initializeWorkRepository(tmpDir);

  const readme = path.join(tmpDir, 'README.md');
  fs.writeFileSync(readme, '# Test Repo\n', 'utf8');
  execSync('git add README.md && git commit -m "initial commit"', { cwd: tmpDir, stdio: 'ignore' });

  return { tmpDir };
}

// The skill's default path: a unit that already carries the claim gains one
// evidence line and an attestation; the writer opens no topic and reserves no
// slot. The verbs keep their own proofs in apps/fgos/tests/knowledge_verbs.rs, and
// the fold of an attestation into the unit's capture ids is the documentation
// crate's (packages/documentation/rust/src/knowledge/fold.rs); here the counts
// `fgos knowledge status` reads show the writer opened nothing new.
test('fgos-coding-knowledge grows an existing unit with an evidence line and attests it, without opening a topic or slot', { skip: macosGap('store') }, async () => {
  const { tmpDir } = setupGitRepoWithStore();

  // The existing unit that already carries the claim.
  const docPath = 'docs/worktree-reclaim/guide.md';
  const fgos = (...args) => {
    const out = spawnFgos([...args, '--json'], { cwd: tmpDir, encoding: 'utf8' });
    assert.equal(out.status, 0, `fgos ${args.join(' ')}: ${out.stderr}`);
    return JSON.parse(out.stdout).data;
  };
  fgos('topic', 'register', 't1', '--purpose-slug', 'worktree-reclaim');
  fgos('doc', 'reserve', 't1', 'guide', docPath);
  const fullPath = path.join(tmpDir, docPath);
  fs.mkdirSync(path.dirname(fullPath), { recursive: true });
  fs.writeFileSync(fullPath, '---\nframework: diataxis\nmode: how-to\n---\n# Guide\n\nReclaim a worktree only after its run has exited.\n', 'utf8');
  execSync(`git add ${docPath} && git commit -m "add guide"`, { cwd: tmpDir, stdio: 'ignore' });
  const before = fgos('knowledge', 'status');

  // grow: append the evidence section, commit by pathspec, then attest.
  fs.appendFileSync(fullPath, '\n## Evidence\n\n- 2026-11-13 tsk-skill-flow: reclaim refused while the run was still alive.\n', 'utf8');
  execSync(`git commit -m "docs(knowledge): guide gains evidence" -- ${docPath}`, { cwd: tmpDir, stdio: 'ignore' });
  const attestResult = fgos('knowledge', 'attest', '--doc-path', docPath, '--capture-id', 'tsk-skill-flow');
  assert.equal(attestResult.attested, true);

  const after = fgos('knowledge', 'status');
  assert.equal(after.topics.total, before.topics.total);
  assert.equal(after.totalDocs, before.totalDocs);
  const committed = execSync(`git show HEAD:${docPath}`, { cwd: tmpDir, encoding: 'utf8' });
  assert.match(committed, /^## Evidence\n\n- 2026-11-13 tsk-skill-flow: /m);
});

// The host window refuses a named file under `.fgos`, so neither the shared door procedure nor the skill may tell
// an agent to pass one: every file the procedure names sits in the slip directory.
test('the doc-writer-door fragment and the knowledge skill name no file under .fgos for a verb to read', () => {
  const root = path.resolve(import.meta.dirname, '../..');
  for (const file of ['core/skills/_shared/doc-writer-door.md', 'domains/coding/skills/fgos-coding-knowledge/SKILL.md']) {
    const text = fs.readFileSync(path.join(root, file), 'utf8');
    const named = text.match(/--(?:draft|locate|material|input|answer)-?(?:file)?\s+["']?\S*\.fgos\/\S*/g) ?? [];
    assert.deepEqual(named, [], `${file} passes a file under .fgos`);
    assert.doesNotMatch(text, /`\.fgos\/runtime\/tmp\/<id>-/, `${file} writes a draft under .fgos`);
  }
});
