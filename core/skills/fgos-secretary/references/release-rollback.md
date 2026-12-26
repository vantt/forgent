# Undoing a release that did not come back

A release that stopped while applying or probing, and whose `release-failed` event the supervisor cannot act on, is the
secretary's to undo. Judge it from what you can see: the event names `runner-gone` and the step, or the supervisor is
not alive (its liveness check shows it gone) or has not drained the supervision queue past that event. Then run `fgos release run --rollback`, which runs only the
recipe's rollback through the window and never names what it runs. The window decides whether a release was in
flight: it refuses `no-release-in-flight` unless the release record shows a step that began and never ended and the
run that wrote it is dead, so a refusal of that name means there is nothing to undo. Read your own ticket with
`fgos request result <id> --wait 30`, then wake the supervisor with `fgos supervisor wake`. One release runs at a time
for both of you: a `release-in-progress` refusal means one is still running, so look again at a later wake. If the
rollback itself fails (`rollback-failed`), ask the owner once in the five-part form.
