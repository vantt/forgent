---
id: ds-cedusmond7
title: "Discovery: pi and omp heads have no version source, so session type refuses them as unknown (session-host, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: settled
source:
  - p-gu5u2zrj35
created: 2026-12-24
case: wf-run-1798117807118-163ea44c
---

# Discovery: pi and omp heads have no version source, so session type refuses them as unknown (session-host, priority P2; source: plan 261128-0942 closing report, 2026-11-28)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal is clear, but the item's note that only a live proof is left is likely wrong. Typed wake accepts only omp 18.11.2 and pi 1.3.0, while the repo records omp 18.17.0 (a standalone ELF at ~/.local/bin/omp) and hook measurements on pi 1.4.0. The landed version source finds a version only in a versions/X.Y.Z path or a package.json, which that omp binary is not expected to have. The work is to make the installed pi/omp versions readable and accepted, then type to or wake a live head.

## 4. Quyết định đã chốt

**D1**

> Keep the landed process-based source (1fddd99e7e) and extend it; add no second version probe.

**D2**

> Measure the installed pi and omp versions and layout first. If omp is a standalone binary with no versions/ directory or package.json, take the version from the pane process's own executable (for example a bounded --version run of that exe), not from whatever omp is on PATH.

**D3**

> Accept a new version only after capturing its composer screens as fixtures, then update the terminal profile (pi.rs, omp.rs) and typedNudges together. Do not loosen the exact-version gate.

**D4**

> Done needs one live pi or omp head typed to or woken; tests alone do not close the item. Both pi and omp now resolve on PATH (~/.local/bin), so the live proof should be attempted again.

## Hand-off

**Outcome (the item as written)**

> pi and omp heads have no version source, so session type refuses them as unknown (session-host, priority P2; source: plan 261128-0942 closing report, 2026-11-28)
> 
> 
> # Why
> 
> recipient_version in packages/mailbox/rust/store/src/adapters/version.rs serves only claude, codex and agy. A live pi or omp head is refused unknown by session type and by the mailbox typed wake, although its profile can now judge the composer.
> 
> # Done when
> 
> A live pi or omp head is typed to or woken like a claude head. The version is read from the pane's process, as the claude path does.
> 
> # Notes
> 
> Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 4. It blocked no criterion of that plan.
> 
> Plan 261203-1159 (2026-12-04): code landed in 1fddd99e7e (version source and typed nudges for pi 1.3.0 and omp 18.11.2; full gate green at a85112d263). Stays open: Done-when needs a live pi or omp head typed to or woken, and none existed on this machine. Run `fgos mailbox --wake` against one when it does. Status reset from done (the plan-done commit closed it by mistake).

**Verify command**

> cargo test -p fgos-agent-protocol -p fgos-mailbox -p fgos-session-host

**Evidence**

> packages/mailbox/rust/store/src/adapters/version.rs:43 - pi and omp are answered by process_package_version
> packages/mailbox/rust/store/src/adapters/version.rs:113-130 - a version comes only from a versions/X.Y.Z exe directory or the nearest package.json above a script argument or the exe
> packages/agent-protocol/rust/src/terminal/omp.rs:12 - pinned_version is 18.11.2 and also_tested is empty
> packages/agent-protocol/rust/src/terminal/pi.rs:9 - pinned_version is 1.3.0 and also_tested is empty
> packages/session-host/rust/src/pane_io.rs:102-107 - no version is refused 'unknown', an unlisted one 'untested-cli-version'
> packages/mailbox/rust/store/src/adapters/mod.rs:456-466 - the typed nudge channel needs the exact listed version
> plans/reports/debug-261106-1557-omp-update-banner-seat-foreground-not-agent.md:66 - ~/.local/bin/omp was a 284 MB ELF reporting omp/18.17.0 on 2026-11-06
> packages/mailbox/contracts/adapters.v1.json:133-168 - hook facts were measured on pi 1.4.0 and omp 18.12.6, newer than the typed pins
> apps/fgos/src/wiring/supervision.rs:7013-7038 - session type already reads the version from the pane's foreground process
> plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox/reports/phase-06-261203-2222-report.md:15 - the live wake was never run

Source: p-gu5u2zrj35

discussion: settled
