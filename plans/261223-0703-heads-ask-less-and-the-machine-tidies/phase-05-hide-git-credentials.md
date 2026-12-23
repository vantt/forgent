# Phase 5: Hide the owner's git credentials, or record who uses them

Parked: the run frame and the validateApprove grant need the owner's answer to q-xa6uyitb4b. Lifts: q-xa6uyitb4b.

Capability: code:implement

## Inputs

- `plan.md`: criterion 6 (`debt-ok`), section "Credentials".
- `packages/execution/engine/src/confinement/policy/roots.rs`: `MACHINE_PRIVATE_ROOTS`.
- `docs/platform/agent-confinement/spec.md` sections 3.2 and 9.3, which say both directories are reachable today.

## Steps

1. Find out who uses them. That list hides a directory from every confined seat, workers as well as heads, so look at both:
   skills, agent files, instructions, hooks, executor launch commands, and the release and verify commands of
   `.fgos/config.yaml` that run inside a cage. Host processes do not count.
2. Write the finding to `reports/` of this plan: each use with its file, or that there is none, and what was not checked.
3. If anything confined uses either directory, change no code: record the use in spec section 9.3 and in the closing report
   as named debt. The phase is done.
4. If nothing does, add `{home}/.ssh`, `{home}/.config/gh` and `{xdgConfigHome}/gh` to the list and re-record the contract
   vectors that hold it. Extend the owning test: a confined seat cannot read a file in each, and an absent directory is not
   an error.
5. Bring both spec sections to the result.

Print no file name or content from the owner's real directories; tests use a scratch home.

## Verify

`cargo test -p fgos-execution-engine --test all confinement` and
`cargo test -p fgos-execution-engine --test confinement_cleanup` pass, then `fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
