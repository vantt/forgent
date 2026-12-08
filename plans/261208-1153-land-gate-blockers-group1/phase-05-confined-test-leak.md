# Phase 5: The confined mailbox test removes its base

Capability: `code:implement`. Row: `p-inh62ci72t` (the `/tmp/mbx-confined-*` leak, 8 GB). Acceptance criterion 5.

## Inputs

- `test/scripts/mailbox-live-confined.test.mjs`: `world({root})` (line about 90) makes
  `fs.mkdtempSync(path.join(root, 'mbx-confined-'))`; a test that must see `/tmp` the way a live run does passes
  `root: '/tmp'`, which the run-tests per-run temp root and its leak check do not cover. Only the project secret
  directory is removed at exit.
- `scripts/run-tests.mjs` leak report (`test suite leaked unexpected files`): read only.
- Current evidence on this machine: two `/tmp/mbx-confined-*` directories exist now.

## Footprint

`test/scripts/mailbox-live-confined.test.mjs`.

## Steps

1. Prior art: `git log -S'mbx-confined-'` for earlier cleanup attempts.
2. Make every base `world()` creates removable: register its removal with the owning test (`t.after`) or, for the
   shared case, one `after` of the file and a `process.once('exit')` fallback, the way the secret directory already
   is. Kill the base's confined processes first where a test leaves one (the file already has an ending helper).
3. Add one `after` assertion at file level: none of the bases this process made still exists.

## Verify

Owning proof: the file's own `after` assertion (no leftover base) under `node --test
test/scripts/mailbox-live-confined.test.mjs`, then `ls -d /tmp/mbx-confined-* | wc -l` unchanged before and after the
run. Why no other proof owns it: the run-tests leak check covers only the per-run temp root.

## Rollback

Revert the commit.
