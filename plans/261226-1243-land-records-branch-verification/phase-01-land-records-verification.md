# Phase 1: The land records the state the pack's records hold

Capability: `code:implement`. Decisions: D1, D2, D3, D4 of `ds-k67yflabxj`.

## Inputs

- `plan.md` of this directory: Approach (the state table is the rule), Acceptance criteria.
- `apps/fgos/src/wiring/land.rs`: `Reached`, `run_land`, `record_land_attempt`, `answer`; `wiring/land/refusal.rs` as the
  pattern for a side module.
- `packages/land/rust/src/land.rs`: `LandRun`, `land_with`, `SlotClock` (`outside`), `branch_attempt`.
- `packages/host-runtime/rust/src/packs.rs`: `generated_files`, `plan_model`.
- `domains/coding/rust/src/verify.rs`: the evidence it writes. Read only.
- `apps/fgos/tests/pack_release.rs`: `land_scene`, a real land with a shipped stub pack.

## Files this phase may write

The footprint in `plan.md`.

## Steps

1. **The key.** Add optional `verificationRecords` to `packs.rs` (`PackManifest.verification_records: Option<String>`) and
   to `domain-pack.v1.json`, with the record layout in its description. The value is a repository-relative path with no
   wildcard, `.` or `..` segment, empty segment, backslash or leading slash; anything else is `pack-manifest-invalid`.
   Extend the existing test in `packages/host-runtime/rust/tests/packs.rs`: absent, valid, each malformed form. Correct
   the prose that lists the manifest's readers (the contract's `description`, the headers of `packs.rs`
   and `apps/fgos/src/pack_exec.rs`).
2. **The coding pack.** Declare `verificationRecords: .fgos/runtime/coding/verify` in `domains/coding/pack.yaml` and name
   it in the header comment. In `domains/coding/rust/tests/verify.rs`, assert that the shipped manifest's value equals
   `EVIDENCE_DIR`, and that a file `verify` really wrote has the declared layout: `<tree>/*.json`, `tree`, `mergeBase`,
   a boolean `passed`, the `moment` it was given, and an `at` that `parse_rfc3339_millis` reads.
3. **The tip.** Give `LandRun` a field `source: Option<(Oid, Oid)>`: the branch tip the last attempt resolved and its
   merge base with the target, set in `branch_attempt` right after `merge_base`, kept when the attempt then refuses, `None` for a paths land or a land refused
   before that point. It lives beside `outside`, and a retry's reset does not clear it. In `packages/land/rust/tests/land.rs`, extend one delivered and one refused branch land,
   and add a case where the branch gains a commit between two attempts: `source` names the second tip.
4. **The tree.** In the host, read the commit with `GitDriver::read_objects` and take its `tree` line, as `tree_of` in
   `domains/coding/rust/src/authority/git.rs` does. A commit that cannot be read gives `unreadable`. No new Git function.
5. **The state.** Write `apps/fgos/src/wiring/land/verification.rs`: an enum of the four words and a function from
   (main checkout, declared directories, tree, merge base) to it, following the state table and its rule for which records
   count. Read files with
   `fgos_durable_file::read_capped` and `AGENT_FILE_READ_CAP`; compare `at` with `civil_time::parse_rfc3339_millis`. It
   returns no `Result`. Unit tests in the module, on plain directories: every row of the table (a file in place of the
   tree directory, an entry that is not a regular file and 65 entries included), the tie, a bad file beside a passing one,
   a newer pass of another moment or another merge base beside a failed record that counts (`failed`), either of them alone
   (`none`), a `moment` that is not a string, two declared directories.
6. **The wiring.** In `run_land`, take the declared directories from the existing `shipped` walk; after `land_with`,
   put the state in `Reached` when a directory is declared and `source` is set. A refused land reads it before the refusal
   is mapped and adds `verification: <state>` to its detail, beside `steps reached`. A delivered land reads it after the
   "main moved" notice and after `returned` is taken, so its time counts in `build-result`. Add it to the answer as
   `verification`. `record_land_attempt` writes it as `fgos.land.verification`, declared in
   `packages/land/rust/observe-kinds.json` with its four values. The text answer gets the line `verification: <state>`.
7. **The proof of a real land.** In `pack_release.rs`, with a manifest that declares the key: for a passing, a failing, a
   missing and an unreadable record, and for a branch with one more commit after its passing record, the land is
   delivered, the JSON answer carries the state and `metrics query --kind fgos.land.attempt --by fgos.land.verification`
   returns it; one of them also checks the text answer; the stub pack was not started. A manifest without the key, and a
   `--paths` land with it, show no field in either place. A land refused on a base overlap records its state and
   names it in its refusal.
8. **The words.** `docs/platform/land/spec.md`: section 1 (the land reads one more thing and still trusts its caller),
   the `Land attempt` row, one paragraph in section 3 with the state table, what the number does not mean (`passed` allows red
   the branch point has too, a verify on another machine or for another base or moment, a local
   main that lagged at verify, a land onto another branch, a refused land of an already merged branch), and a decision history entry.
   `docs/platform/host-invocation-routing/spec.md`: one sentence where it says what a pack may declare. `command-manifest.json`: one sentence in the description of `land`. The changelog fragment (`Added`).

## Verify

```bash
cargo test -p fgos-host-runtime --test all packs
cargo test -p fgos-land
cargo test -p fgos-coding --test all verify
cargo test -p fgos --bin fgos wiring::land
cargo test -p fgos --test all pack_release
fgos coding test run --base <branch point>
```

Pass: all green, and `fgos coding authority check --diff <branch point>` reports no new problem. The real lands in
`pack_release.rs` skip inside a sandbox and print `skip:`; they count as proven only outside a cage. The
pre-land verify (`fgos coding verify`, the lead's ticket) runs the affected tests unconfined on the host.

## Rollback

`git revert` of the phase's commits. Nothing outside the worktree is touched before the land.
