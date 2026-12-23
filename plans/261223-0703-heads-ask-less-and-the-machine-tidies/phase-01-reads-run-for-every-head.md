# Phase 1: Every read runs for every head

Parked: the run frame and the validateApprove grant need the owner's answer to q-xa6uyitb4b. Lifts: q-xa6uyitb4b.

Capability: code:implement

## Inputs

- `plan.md`: criteria 1 and 2, section "Reads".
- `packages/session-host/rust/src/permissions.rs` (`decide`, `route_of`), `forwarder.rs` (`can_i`, `plan`).
- `packages/host-runtime/contracts/command-manifest.json`, `test/cli/fgos-manifest.test.mjs`.
- `packages/session-host/rust/tests/permissions.rs`: the owning proof of the table.

## Files

The footprint of phase 1 in `plan.md`. In `head_request.rs` only tests that used a read as their example of an asked verb.

## Steps

1. In the manifest give every leaf (a sub-verb, or a command without sub-verbs) `"effect": "read"` or `"write"`. A leaf that
   can write under any flag or word is `write` (`metrics prune`, `metrics case`, `metrics eval`, `worktree targets`,
   `dispatch recover`, `dispatch reconcile`, `mailbox inbox`, `doctor`). `coding` is `write` here: its pack rows decide it.
   Extend the manifest test so a leaf without `effect` fails.
2. In the permission table add `closedReads`: `session read` and `friction show`, each with a one-line reason. State the new
   rule in its `matching` text.
3. In `decide`, when the persona has no matching row: a leaf the manifest marks `read` and `closedReads` does not name is
   allowed with a forwarded rule marked `read`. A closed read, or a read row only another persona holds, stays refused
   `read-not-granted`. Everything else stays `ask`. A persona's own row always wins. A flag before a verb word stays denied.
4. Leave `route_of` alone: a read no persona has a row for keeps running in the cage, with no reply size cap.
5. Remove rows that the rule makes redundant only where no other persona's route depends on them. Remove the secretary's deny
   row on `git status`. Mark `metrics query` as `read`.
6. Move the tests that pinned the old answers (`metrics query`, `git status`, `slots`, `supervisor queue`,
   `workflow propose`) to the new rule in place. Add one test over the whole manifest: for every persona, each read leaf is
   `allow` or a closed read, and no read leaf is `ask`. Keep a write no row allows as `ask`.
7. Update the session-host spec paragraph "Read rows ask nobody" and add one decision entry.

## Verify

`cargo test -p fgos-session-host` and `node scripts/run-tests.mjs test/cli/fgos-manifest.test.mjs` pass, then
`fgos coding test run --base <branch point>` shows no new red. The reviewer reads the `effect` list verb by verb.

## Rollback

`git revert` of the phase commit.
