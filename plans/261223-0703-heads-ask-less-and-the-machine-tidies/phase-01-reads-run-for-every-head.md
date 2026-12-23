# Phase 1: Every read runs for every head

Capability: code:implement

## Inputs

- `plan.md`: criteria 1 and 2, section "Reads".
- `packages/session-host/rust/src/permissions.rs` (`decide`, `route_of`), `forwarder.rs` (`can_i`, `plan`).
- `packages/host-runtime/contracts/command-manifest.json`, `test/cli/fgos-manifest.test.mjs`.
- `packages/session-host/rust/tests/permissions.rs`: the owning proof of the table.

## Files

The footprint of phase 1 in `plan.md`. In both `head_request.rs` files (`src/` and `tests/`) only tests that used a read as their example of an asked verb.

## Steps

1. In the manifest give every leaf (a sub-verb, or a command without sub-verbs) `"effect": "read"` or `"write"`. A leaf that
   can write under any flag or word is `write` (`metrics prune`, `metrics case`, `metrics eval`, `worktree targets`,
   `dispatch recover`, `dispatch reconcile`, `mailbox inbox`, `doctor`). `coding` has no sub-verbs here, so it is `write`;
   its reads are marked at their one source, the pack: each leaf of `domains/coding/pack.yaml` gets the same `effect`
   (`authority check` can write with `--record`, `authority render` writes and `authority locate` builds an index, so all
   three are `write`). `domain-pack.v1` and
   its reader `packs.rs` accept and check the field, and `load_pack_rows` hands the read leaves over in `PackRows`.
   A pack leaf without `effect` counts as `write`, so packs written before this field still load; any other value is
   refused. Extend the manifest test so a leaf without `effect` fails, and prove that every leaf of the coding pack has one.
2. In the permission table add `closedReads`: `session read` and `friction show`, each with a one-line reason. State the new
   rule in its `matching` text. `friction show` has no row today, so it never reaches the host: it runs in the caller's
   cage, where the private store is readable. Give the coach, whose skill uses it, an `allow` row marked `read`. That row
   makes `route_of` send every head's call to the host, which refuses it to the others.
3. In `decide`, when the persona has no matching row, in this order: a closed read is refused `read-not-granted`; any other
   leaf marked `read` is allowed, also when only another persona has a row for it, with a rule marked `read` that carries
   the `policy` of the `route_of` row, or `forward` when there is none; everything else stays `ask`. So `closedReads` is the
   only thing that closes a read. A persona's own row always wins, a `deny` included. A flag before a verb word stays denied.
   The leaf is found from the host's positional words, longest match first, in one reader in `permissions.rs`: the embedded
   command manifest plus the read leaves of the packs. `decide` does not read the manifest today.
4. Leave `route_of` alone: a read no persona has a row for keeps running in the cage, with no reply size cap.
   Two reads open files their caller names, and `metrics query` also reads transcripts: `metrics query` and `workflow
   propose`. List them in the table as `cageReads`. A persona with its own row reaches the host as today; any other persona
   is allowed too, but the call runs in its own cage, and the host refuses it. The client may read its persona to pick the
   route; only the host's check protects.
5. Remove rows that the rule makes redundant only where no other persona's route depends on them. Remove the secretary's deny
   row on `git status`. Mark `metrics query` as `read`.
6. Move the tests that pinned the old answers (`metrics query`, `git status`, `slots`, `supervisor queue`,
   `workflow propose`) to the new rule in place. Add one test over the whole manifest: for every persona, each read leaf is
   `allow`, a closed read or that persona's own `deny` row, and no read leaf is `ask`; the pack test proves the same for a
   pack's read leaf. Prove that `friction show` is routed to the host, allowed to the coach and refused to a lead. Keep a
   write no row allows as `ask`.
7. Refuse a pack whose read leaf stands over a compiled row or a core verb, as its rows already are.
8. Bring `head-request.v1.json` and `core/skills/fgos-secretary/SKILL.md` to the new rule. Name in the spec the one exception
   of a read that writes: `supervisor plans`, `footprint` and `records` may refresh the machine-presence cache.
9. Update the session-host spec paragraph "Read rows ask nobody" and add one decision entry.

## Verify

`cargo test -p fgos-session-host`, `cargo test -p fgos-host-runtime`, `cargo test -p fgos-run-supervisor head_request` and `node scripts/run-tests.mjs test/cli/fgos-manifest.test.mjs` pass, then
`fgos coding test run --base <branch point>` shows no new red. The reviewer reads the `effect` list verb by verb.

## Rollback

`git revert` of the phase commit.
