---
id: p-k264v7n6an
title: "The periodic review unit cannot read or raise on the supervision queue: confined review runs have no request socket"
status: proposed
priority: P1
area: supervision
created: 2026-12-01
createdBy: supervisor:fgos-gdep@fg-server2
---

# Why

Review unit-run-1796109737804-fcd74ebc (2026-12-01 07:25, gemini 4) ran and found four issues, but ended blocked: fgos supervisor plans/queue/raise answer request-socket-unavailable because a confined review Unit has no FGOS_HEAD_REQUEST_SOCKET (apps/fgos/src/routing.rs:772, apps/fgos/src/wiring/supervision.rs:4043), and fgos events status/export fail opening event-append.lock on a read-only mount. Every review now settles blocked and raises a session-no-result event, so its findings never reach anyone.

# Done when

A periodic review Unit reads supervisor plans/queue and delivers each finding with supervisor raise (or another door that lands on the queue), and read-only event-store verbs run under read-only confinement.

# Notes

Follows p-vxklimatrs (that row is the executor failure; this one is delivery after a successful run). Undelivered findings from that run, relayed by the supervisor: two playbook cases open since 2026-11-17 (wf-run-1794890645429-10371a2f, wf-run-1794897734802-4f2b8336); plan-ready-waiting watcher query names plans/261119-1730-supervision-powers-doors but the dir is 261119-1731; 94.9% of 2817 observe faults are event-store-end-trigger.

Supervisor, 2026-12-03 01:15: a third cause on the claude executor. unit-run-1796234917221-f29a1b5b (2026-12-02 18:08Z): gemini (tetnu, mucdong) and deepseek ended provider-limit, glm lease-conflict, and the claude/sonnet fallback (producer/1-fb4) settled blocked because `claude -p` answered "This command requires approval" to every fgos read verb (events --help, supervisor plans/queue --json, workflow records --json). So on claude the review is refused at the CLI permission layer before any request socket is reached; the fix must cover the claude executor's allowed tools, too. It raised 3 session-no-result events for one run.

Supervisor, 2026-12-07 22:50: the claude-side cause is now exact. unit-run-1796658268079-2684fc6a (2026-12-07 15:44Z): deepseek ended provider-limit and the claude/sonnet fallback (producer/1-fb1) settled blocked; its stderr reads "Ignoring 18 permissions.allow entries from .claude/settings.json: this workspace has not been trusted", naming the composed per-run home's `.claude.json` (no `projects[<root>].hasTrustDialogAccepted`). So the per-run Claude home's trust step (the `cleanup-trust` step of p-ate7pcs23w) still writes no trust entry for the project root, and every fgos read verb is then refused "This command requires approval". The review has been blind on every run of 2026-12-05 to 2026-12-07.

Supervisor, 2026-12-08 16:00 (+07): the trust half is fixed and this row is now the whole cause. The release activated 2026-12-08 03:49Z is rc.15 (aa2ddaddc0), which carries the trust fix 0150b67dee, and unit-run-1796720136002-ef3d51a5 (08:55Z; deepseek provider-limit, claude/sonnet fallback producer/1-fb1) shows no "not trusted" warning (stderr empty). Every fgos read verb (`events`, `supervisor plans|queue`, `workflow records`) was still refused "This command requires approval", so the review settled blocked and raised 2 session-no-result events. The review stays blind until the review Unit's claude seat is allowed these read verbs and `supervisor raise`.
