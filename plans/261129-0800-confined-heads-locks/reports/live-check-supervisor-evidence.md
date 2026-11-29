# Live check evidence from the supervisor (phase 7 step 4)

These are the supervisor's notes for the lead, which writes `live-check.md` from them. Each line gives what each probe printed, read through `fgos session read`, on 2026-11-29 between 16:09 and 16:16 (+07).

## Release

- lead:SUPERVISOR activated `sha256:02d807bb` from main `d41f2d74fc` by hand (event `044d490af9339b61`). That release holds phases 1-7, so host step 1 was already met.
- The supervisor's own `fgos release run` (`c-1437100-1795942312362`) ended `checks-failed`. Its only red was the known temp-sweep flake `p-pn4q63tcf5` in `test/direct/fgos-edit.test.mjs:487`, not code from this plan.

## Probe lead `head:lead-forgent-261129-0800-confined-hea` (handle worker-6eu4)

- The name `probe-confined-locks` was refused, because a lead name must be a prefix of a plan directory that is not done. The probe was started under the 32-character plan prefix instead.
- `fgos session type` answered `no-cli-profile` and the mailbox answered `unknown-name`: the head registered with cli `worker`. So the probe could not be steered. It ran the live check on its own reading of phase 7.
- (a) It submitted two lands at 09:13:05Z. Lands A and B each answered with a ticket and both settled `done`: A at 09:13:20Z, then B at 09:13:31Z after A's merge, so B queued behind the held slot. **Pass.** The supervisor's slot-holder lands (`a3b78ca698`, then the second hold, ticket `c-3142751-1795943434741`) ran around the same time.
- (b) `fgos questions` and `fgos questions show` printed nothing to stderr with `.fgos` read-only. **Pass.**
- (c) `fgos supervisor raise` was accepted (event `ffc28c98bc304e36`), and `fgos friction record` was accepted. **Pass.**
- (c) A plain `fgos slots` was **refused**. The permission check answers `ask` for a lead, and that ask then fails with `ref-invalid` on its own `case:head-window-<ticket>` ref.
- The probe started a full gate, ticket `c-6700-1795943635363`, on the main tip. It was still running when the probe was stopped at about 16:17. Read it with `fgos request result c-6700-1795943635363`.

## Probe secretary `head:secretary-probe-confined-locks` (handle claude-6wbw)

- (d) `fgos questions ask`, then `fgos questions answer --option A`, then `fgos questions cancel` on the probe question `q-ioxovzwqu4`: all three recorded. **Pass.**
- (d) `fgos answer probe-nonexistent --text probe` exited 1 and wrote nothing tracked under `.fgos`: `git status --short .fgos` was the same before and after. It refused with the same `ref-invalid: "case:head-window-c-3323828-1795943637177"` as the `fgos slots` refusal, not with a not-found for the item. It wrote nothing, as AC6 requires, but the refusal names the wrong cause.

Both probes were stopped by `fgos session stop` at about 16:17.

## What remains for the lead

- AC8: `fgos slots` from a confined lead is refused, because the ask route builds an invalid `case:head-window-*` ref. Fix it inside the plan if it is in scope, or record it as debt.
- AC6: the wrong refusal cause from `fgos answer` has the same root as the `fgos slots` refusal.
