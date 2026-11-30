# Phase 7: Written diagnoses: lost request sockets, and the secretary's silent ticks

Rows p-tep6reiuef and p-dgs2lsfudr (tick half), §3 R3 and R6 of
`plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md`. Acceptance criteria 10 and 11 (`[debt-ok]`).
Report only: no code changes. A sweep fix or a secretary fix is a follow-up backlog row, opened through the secretary,
only if the report proves its cause.

## Inputs

- Socket loss: `packages/run-supervisor/rust/src/controller/runtime_dir.rs` (`remove_orphan_attempt_sockets`, called
  from every `fgos run` via `packages/run-supervisor/rust/src/unit_run/machine_reads.rs`); the request socket's name
  shape (`<16hex>.sock` beside the attempt socket, `supervise/terminal.rs`); OOM evidence in
  `plans/discussions/ds-rig5dsai5l-head-run-own-failure-domain/DISCUSSION.md` (2026-11-26 17:00-19:37).
- Secretary: `core/skills/fgos-secretary/SKILL.md` (the `/loop 15m` tick, the `question-relayed` metric).
- OS evidence (kernel log, `$XDG_RUNTIME_DIR/fgos` listing, secretary transcripts) is outside every confined head; it
  comes from the owner's batch of `q-` listed in plan.md, Beyond the rule (`q-s3a3jmspt4` A: the owner runs the
  three reads if they can; the lead asks for them in the same question as phase 9's sleep command). Without it the report states what code
  alone proves and names the missing evidence.

## Footprint

`plans/261129-0719-stop-wake-never-fire/reports/diagnosis-socket-loss-and-secretary-tick.md` (new).

## Steps

1. From code: can the orphan sweep unlink a live request socket (it reads the bound table after listing the
   directory; is a request socket ever absent from the table while its supervisor lives, for example bound in another
   network namespace or by a path the table prints differently)? Can a stuck supervisor `tick()` stop serving its
   socket without unlinking it? Answer each with file:line evidence.
2. With the owner's evidence, when given: tie each known socket loss (the ds-que32ftgg6 shaper, 2026-11-26 evening,
   and any other) to OOM, the sweep, or a stuck loop, or say it stays unexplained.
3. Secretary: why tick generations went silent for hours (session rotation dropping the `/loop`, a crash, the loop
   firing with nothing relayed) and why relay records are missing; with transcripts when given.
4. End with: proven causes, ruled-out causes, open ones, and the follow-up rows to open (title and done-when each).

## Verify

The report exists and every claim carries file:line or a dated evidence reference; the plan's closing report lists any
unproven part as named debt on criteria 10 and 11.

## Rollback

Delete the report.
