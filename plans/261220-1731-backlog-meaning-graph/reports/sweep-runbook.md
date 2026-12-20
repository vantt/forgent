# Sweep runbook: lazy review and the one sweep

Owner of the sweep: the supervisor, on a release that carries this plan. Nothing here is a service; every step is one `fgos` argv through the link door, so each edge is undone by `--remove`.

## Lazy review (every admission and claim)

1. `fgos backlog show <source-row>` for each source row of the plan; read the proposed edges and their `stale` marks.
2. Keep: `fgos backlog link <row> --accept --<relation> <id> --evidence "<one line why>"`.
3. Drop: `fgos backlog link <row> --remove --<relation> <id>`.
4. A `stale` proposal is re-read (both rows' titles) before it is kept.

## The sweep

1. `fgos backlog query health` and save the output (before).
2. `fgos backlog query suggest` for the open rows (no id), then per row of interest `fgos backlog query suggest <row>`.
3. For each non-blocking candidate that helps a reader: `fgos backlog link <row> --related <id> --evidence "<why>"`.
4. For each blocking candidate (`blocking: true`): `fgos backlog link <row> --waits-for <id> --proposed --evidence "<why>"` (or `--depends-on` / `--supersedes` as the relation says). Never without `--proposed`.
5. `fgos backlog query health` again (after).
6. Write both outputs and the list of written edges in `reports/sweep-261220-<time>.md` of this plan, then `fgos backlog checkpoint` once.

## Not in this runbook

The model-judged pass over existing rows is dropped (phase 03: 1.7% of sampled rows had a missed blocking dependency, bar 10%). The wide closed-row space (phase 07) is built but not yet wired into `backlog add`; row `p-avf5zciyua`.
