# Phase 12: review fixes (third unit brief)

A review of branch `domain-agnostic-item-component/p12` (committed and uncommitted work) against
`phase-12-integration-kit.md` and criterion 9. The lead accepts every item below. Fix each one, and append a
"Third unit" section to `reports/phase-12-integration-kit.md` saying what you did per item and which tests you ran.

## Schema `packages/work-item/contracts/backlog-door.v1.json`

S1. Every `answer` shape must be what the door returns. Read it from the code, not from the plan:
- add: `{id, path, version, pending, warnings}` (`backlog_door.rs` ~288, `portfolio.rs` ~1868).
- set and link: `{target, versions:[...]}`, with no `stage`. When `link` gets several relation flags, it writes each
  under the key `<key>@<n>` and answers only the last relation. Say so.
- show: the item's fields at top level plus `version`, `claimed` and `pendingFile`; for an artifact, its fields plus
  `version` (`backlog_door.rs` ~687-708).
- query: the answer key differs per word: `ready`, `layers`/`cyclic`/`cycleMembers`, `unblocks`, `staleBlocked`,
  `picks`, `scope` and `goals` (`backlog_door.rs` ~714-776).
- import: `{id, fields:[{field, verdict}]}`, where `verdict` is `import`, `refused:<code>` or `both-sides`.

S2. Each verb's refusal list must hold only the codes the door can return for that verb as a refusal of the call:
- Remove `both-sides-changed` (it is a per-field verdict) and `writer-unresolved` (nothing emits it).
- Remove the claim codes from set, but keep `claim-not-held` for `set plan:… --status running`.
- Remove the per-field verdict codes from import, and the stage, layer-c and ceiling codes from add.
- Check `cycle` under link against `check_link`.
- Add the missing ones:
  - query: `unknown-item`, `cycle`, `unknown-query`.
  - add: `input-invalid`, `section-missing`, `text-over-cap`, `status-not-proposed`, `priority-owner-only`,
    `near-duplicate`, `item-exists`, `pending-file-write-failed`.
  - set, link and import: `nothing-to-set`, `unknown-relation`, `invalid-field`.
  - every verb: `lock-busy`, `caller-unresolved`, `door-unavailable`, the `event-store-*` codes, `bad-args`.

  Register every code the door emits but `packages/work-item/contracts/work-item-refusals.v1.json` lacks, with its
  `when`, so the registry and the door agree. Do not drop a code from the schema just because it is unregistered.

S3. `--base` and `--key` are per-verb flags, not common ones. They apply to set, link and import only; add ignores
them. Express the `--active|--inactive` pair as two real flags. Note that `set` on a `plan:` or `discussion:` address
reads only `--status`, `--reason` and `--lifts`.

## Drift test `apps/fgos/tests/backlog_door_schema.rs`

T1. Also check each verb's argument names against the flag names the parser reads (`LINK_FLAGS`, `set`'s flag list,
add's `--input`). If those lists are not reachable from the test, make them reachable, widening visibility only.
Mutate one side by hand once, confirm the test fails, and say so in the report.

## Guide `core/instructions/work-item-door.md` and its identical block in `AGENTS.md`

G1. Drop "refuses a hand-written stage". Say instead that stage is derived and has no flag: `set` takes none, and a
hand edit of `stage` in frontmatter is refused at import.

G2. Drop the stray space inside the `set` backticks. Move "`--base`/`--key`" so it names set and link, not add.

G3. Keep the reverse-load sentence (phase 9 lands before this phase). Keep the guide and the `AGENTS.md` block
byte-identical.

Do not touch `.fgos/instructions/effective/rules.json`: the land regenerates it together with the `AGENTS.md` block.
Run `cargo test -p fgos --test backlog_door_schema` and `cargo fmt --all -- --check`.
