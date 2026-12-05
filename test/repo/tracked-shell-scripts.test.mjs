// Owning proof: every tracked shell script outside docs/ and plans/ names its shell by shebang,
// and that shell is sh or bash (never zsh or fish). CI lints each file with the dialect it names.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { REPO_ROOT } from '../../scripts/run-tests.mjs';

const ALLOWED = /^#!\s*(?:\/usr\/bin\/env\s+(?:-S\s+)?(?:sh|bash)|\/(?:usr\/)?bin\/(?:sh|bash))(?:[ \t]|$)/;
const FORBIDDEN = /\b(?:zsh|fish)\b/;

function trackedShellScripts() {
  return execFileSync('git', ['ls-files', '-z', '--', '*.sh'], { cwd: REPO_ROOT, encoding: 'utf8' })
    .split('\0')
    .filter((f) => f && !/^(?:docs|plans)\//.test(f));
}

test('every tracked shell script outside docs and plans names sh or bash in its shebang, never zsh or fish', () => {
  const offenders = [];
  for (const file of trackedShellScripts()) {
    const first = fs.readFileSync(path.join(REPO_ROOT, file), 'utf8').split('\n', 1)[0];
    if (!first.startsWith('#!')) offenders.push(`${file}: no shebang`);
    else if (first.endsWith('\r')) offenders.push(`${file}: shebang line ends in CR (CRLF line endings)`);
    else if (FORBIDDEN.test(first)) offenders.push(`${file}: shebang names zsh or fish (${first})`);
    else if (!ALLOWED.test(first)) offenders.push(`${file}: shebang is not sh or bash (${first})`);
  }
  assert.deepEqual(offenders, [], `shell scripts without an sh/bash shebang:\n${offenders.join('\n')}`);
});
