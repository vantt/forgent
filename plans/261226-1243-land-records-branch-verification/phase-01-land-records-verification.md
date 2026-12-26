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
   the prose that lists the manifest's readers (the contract's `description`, the header of `packs.rs`).
2. **The coding pack.** Declare `verificationRecords: .fgos/runtime/coding/verify` in `domains/coding/pack.yaml` and name
   it in the header comment. In `domains/coding/rust/tests/verify.rs`, assert that the shipped manifest's value equals
   `EVIDENCE_DIR`.
3. **The tip.** Give `LandRun` a field `source: Option<Oid>`: the branch tip the last attempt resolved, set in
   `branch_attempt` right after the resolve, kept when the attempt then refuses, `None` for a paths land or a land that
   never read the branch. In `packages/land/rust/tests/land.rs`, extend one delivered and one refused branch land.
4. **The tree.** Add a read to `packages/git/rust/src/inspect.rs` beside `resolve_commit_ref` that answers the tree `Oid`
   of a commit `Oid`. Prove it in `packages/git/rust/tests/inspect.rs`.
5. **The state.** Write `apps/fgos/src/wiring/land/verification.rs`: an enum of the four words and a function from
   (main checkout, declared directories, tree) to it, following the state table. Read files with
   `fgos_durable_file::read_capped` and `AGENT_FILE_READ_CAP`; compare `at` with `civil_time::parse_rfc3339_millis`. It
   returns no `Result`. Unit tests in the module, on plain directories: every row of the table, the tie, a bad file
   beside a passing one, two declared directories.
6. **The wiring.** In `run_land`, take the declared directories from the existing `shipped` walk; after `land_with`,
   and before the refusal is mapped, put the state in `Reached` when a directory is declared and `source` is set. Add it
   to the answer as `verification`. `record_land_attempt` writes it as `fgos.land.verification`, declared in
   `packages/land/rust/observe-kinds.json` with its four values. The text answer gets the line `verification: <state>`.
7. **The proof of a real land.** In `pack_release.rs`, with a manifest that declares the key: for a passing, a failing, a
   missing and an unreadable record, and for a branch with one more commit after its passing record, the land is
   delivered, the JSON answer carries the state and `metrics query --kind fgos.land.attempt --by fgos.land.verification`
   returns it; one of them also checks the text answer; the stub pack was not started. A manifest without the key, and a
   `--paths` land with it, show no field in either place. A land refused on a base overlap records its state.
8. **The words.** `docs/platform/land/spec.md`: section 1 (the land reads one more thing and still trusts its caller),
   the `Land attempt` row, one paragraph in section 3 with the state table, what the number does not mean, and a decision
   history entry. `command-manifest.json`: one sentence in the description of `land`. The changelog fragment (`Added`).

## Verify

```bash
cargo test -p fgos-host-runtime --test all packs
cargo test -p fgos-git --test all inspect
cargo test -p fgos-land
cargo test -p fgos-coding --test all verify
cargo test -p fgos --bin fgos wiring::land
cargo test -p fgos --test all pack_release
fgos coding test run --base <branch point>
```

Pass: all green, and `fgos coding authority check --diff <branch point>` reports no new problem. The real lands in
`pack_release.rs` skip inside a sandbox and print `skip:`; they count as proven only from the host, in
`fgos coding verify` or the closing gate. The lead checks there that they ran.

## Rollback

`git revert` of the phase's commits. Nothing outside the worktree is touched before the land.
