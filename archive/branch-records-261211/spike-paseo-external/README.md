# Record of branch `spike/paseo-external`

Verdict: ARCHIVED (code stays reachable through a tag)

- Tip: `20cc430b0d80bdf4a26ec59a6da18f16c32573e6`
- Dates: 2026-11-11 to 2026-11-12
- Commits not on main: 7 (9 counting merge commits)

An external-launcher spike for Paseo: `run-supervisor` external launch mode behind `fgos exec`, the `paseo-spawn` dispatch adapter, the `paseo-executors` doctor registry row and live-run notes. Nothing on main or in the backlog shows Paseo is still a target, and the run supervisor was reworked since, so the code is not ported. The code change is about 1900 lines, over the size kept inline, so only the plans, the spike scripts and the research report are copied here; the code lives on the tag.
The tip stays reachable through the annotated tag `archive/spike-paseo-external`.

Files here: `external-launch-spike-plan.md`, `spawn-adapter-plan.md`, `spike-live.sh`, `start-external-attempt.py`, `research-agent-message-delivery.md`.

## Commit subjects (oldest first)

- `16dad7a124` 2026-11-11 feat(run-supervisor): external launch mode behind fgos exec
- `2b5d94765c` 2026-11-11 fix(run-supervisor): fgos-exec-<cli> name so host version probes see the CLI
- `a4fe3e136f` 2026-11-11 docs(plan): external launch behind bwrap passes live with paseo
- `33969c02d7` 2026-11-11 feat(runner): paseo-spawn adapter runs an attempt in external mode
- `a7081d1a55` 2026-11-12 refactor(run-supervisor): the external launcher is fgos internal exec, with the route contract's exit codes
- `c4978581b0` 2026-11-12 docs(packaging): the doctor registry lists paseo-executors
- `20cc430b0d` 2026-11-12 docs(plan): paseo-spawn gates pass; review notes and the open host environment filter
