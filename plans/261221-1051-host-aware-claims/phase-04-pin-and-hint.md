# Phase 04 — Pin and hint through the work-item door

Discussion task T4 (§7 `#task-takeover`, the pin and hint parts); owner decisions V20 (pin is hard) and V21 (hint is
soft). Criteria 8 and 9 (door and admission parts).

## Inputs

- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 V20, V21, §6 component 4.
- `packages/work-item/contracts/backlog-door.v1.json` (`set` flags), `apps/fgos/src/wiring/backlog_door.rs`.
- `packages/supervision/rust/src/portfolio.rs` (plan `host` parsed from frontmatter, `admission_hold`, placement),
  `packages/supervision/rust/src/wake.rs` (`admit_on_record`).
- `apps/fgos/src/wiring/backlog_checkpoint.rs` (the render of plan frontmatter).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Two item facts on rows and plans: `host` (pin) and `preferHost` (hint), each a valid Identity machine id. Set and
   clear with `fgos backlog set <id|plan:<dir>> --host <machine-id>` / `--no-host` and `--prefer-host <machine-id>` /
   `--no-prefer-host`. On a `plan:` address the door today accepts only `--status`, `--reason` and `--lifts`
   (`backlog-door.v1.json`, verb `set`): widen that rule to these four flags. An unknown machine id is a warning, an invalid one is refused `host-invalid`. Changing `host`
   on a running plan held by another machine stays refused `host-change-refused`.
2. The pin follows the item into its claim: a claim of a pinned item from another machine is refused
   `held-other-machine:<host>` through phase 01's one builder; a plan made from a pinned row inherits the pin.
3. Admission reads `host` from the record (the frontmatter `host` becomes its render, written by the checkpoint;
   `preferHost` is a record fact only, shown by `fgos backlog show`, never rendered into frontmatter, so the plan
   check needs no new key);
   `admission_hold` keeps `held-other-machine:<host>` for a pin.
4. Hint in admission: a ready plan whose `preferHost` is another machine is held `held-preferred:<host>` only while
   that machine's presence is fresh (phase 02's judge through a port) and it is not busy. Assumption, pinned
   here: "busy" means the record holds at least this machine's `supervisor.maxLeads` running plans claimed by that
   machine (another machine's config cannot be read); otherwise this machine admits it. A hint never produces a refusal
   at any door.
5. Tests: set/clear on a row and a plan, pin refused elsewhere, pin inherited by the plan, hint held while preferred
   machine fresh, admitted when stale or full.

## Verify

`fgos coding test run --base <branch point>`; pass when the affected tests and the new tests above are green.

## Rollback

Revert the phase commit; facts written by its tests live only in test records.
