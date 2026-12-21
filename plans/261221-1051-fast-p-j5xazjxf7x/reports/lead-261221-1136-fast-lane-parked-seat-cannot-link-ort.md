# Lead report: fast plan p-j5xazjxf7x parked on seat-cannot-link-ort

**Status:** phase 1 parked; the plan is still `running`. The fix is written and its tests pass, but no confined write seat can link the `fgos-coding` tests, so the change cannot be committed through the case.

## What ran
- Widen to three paths (ticket c-19550-1797826321913): `domains/coding/rust/src/host.rs`, `domains/coding/rust/tests/authority_verb.rs`, `changelog.d/261221-1115-authority-declare-discussion-id-form.md`.
- Case `wf-run-1797826369914-1d7b67d7`:
  - The judge passed.
  - The second validate pass reached `plan-validated` (READY WITH CONSTRAINTS). The first pass lacked the `realityGate` shape.
- Implementation unit `unit-run-1797827005988-3c9958f7` wrote the fix and the test. It settled `blocked` because `ort-sys` could not link inside the seat.
- Fix unit `unit-run-1797827543052-031d047c` corrected the test stub: its `--type` match also refused the short id. It settled `blocked` for the same link reason.

## Root cause of the row
Work-item records of discussions are normally keyed by the short id (`discussion:ds-<id>`). `ds-hdz2aqwonh` is keyed by its full directory name. The old code used the given string verbatim for the status lookup and as a `<given>-` prefix for the file lookup, so neither form worked for that discussion.

The fix resolves the discussion once (`find_discussion`):
1. It asks the convention door with the short id only.
2. It matches the single directory that equals the given id or starts with `<given>-`.
3. It takes the short id from the frontmatter `id:`.
4. It reads the status by the short id, falling back to the full name on `unknown-item`.

## Evidence
Run in the worktree with `ORT_LIB_LOCATION=~/.cache/fgos/ort-static/1.31.1/`:
- `cargo test -p fgos-coding --test all authority_verb`: 11 passed, including the new owning test `a_declare_approved_by_a_settled_discussion_accepts_the_short_id_and_the_full_directory_name_for_either_record_key`.
- `cargo test -p fgos-coding --lib host`: 2 passed.

Impact: the only caller of `HostApprovals::decision` is `require_approval` (`domains/coding/rust/src/authority/declare.rs:328`).

## Validate findings and their dispositions
- **Footprint lacks the files:** rejected. The widen is pending until the next checkpoint, and the run door admitted the writes.
- **Authority row unproven:** rejected. `host.rs` is in the `fgos-coding` crate, so it belongs to `coding-domain`.
- **Impact posture missing:** accepted. It is recorded above.

## What lifts the park
Either of these works:
- Write seats get read access to `~/.cache/fgos/ort-static` and the environment variable `ORT_LIB_LOCATION`.
- The supervisor commits the three widened paths in the worktree.

Then set `plan:261221-1051-fast-p-j5xazjxf7x#phase-1` back to ready. The lead then reviews, runs `fgos coding verify --base main`, and lands `fast-p-j5xazjxf7x/plan`.

Friction recorded as `seat-cannot-link-ort` (`rnd:1ef847259c90d727de62003e6a0fd5af`). Coordination-help event `a54b631ce409f868`.

## Unresolved questions
None for the owner.
