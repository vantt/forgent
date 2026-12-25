---
id: ds-dppgmamgbt
title: "Discovery: fgOS hooks fail open in agy when the account wrapper sets HOME: the shim looks for the active release under the account home"
status: settled
source:
  - p-yb3bs5bfdc
created: 2026-12-24
case: wf-run-1798120208398-b02b7f20
---

# Discovery: fgOS hooks fail open in agy when the account wrapper sets HOME: the shim looks for the active release under the account home

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The workspace sh shim picks the store from FGOS_STATE_ROOT, FGOS_STATE_HOME, XDG_STATE_HOME, then HOME. With HOME set to an agy account home it looks under that home, exits 3, and agy runs the tool call anyway. The shim must find the machine store without relying on HOME, keep the explicit overrides first, and keep refusing a release inside the project.

## 4. Quyết định đã chốt

**D1**

> Keep the trust rule: the release is chosen by artifactDigest only; releasePath from activation.json is not used to locate or run it. 'The activation names the release' is met by the digest.

**D2**

> Change the shim's state-root resolution, not the hook rows. Planning chooses between two candidates: a fallback to the account home from the password database when the HOME-derived store lacks the release (recommended), or a state root written into the shim by fgctl.

**D3**

> When the shim resolves a store that HOME would not give, it should pass that root to the entry as FGOS_STATE_ROOT, because the Rust host derives its state root from HOME too.

**D4**

> The .cmd shim has the same HOME order; whether it changes is left to planning, since the observed failure is agy on Linux.

## Hand-off

**Outcome (the item as written)**

> fgOS hooks fail open in agy when the account wrapper sets HOME: the shim looks for the active release under the account home
> 
> 
> # Why
> 
> Live probe 2026-12-05 20:40 (plans/261204-1306-agent-shell-pinned-bash/reports/live-probe-out; agy log ~/.agy-homes/tetcu72/.gemini/antigravity-cli/log/cli-20261205_203958.log): the person's agy wrapper runs agy with HOME=~/.agy-homes/<account>; every fgOS hook (delete guard, dispatch guard) then fails with 'fgos: active release entry not found: <account home>/.local/state/fgos/releases/...' and agy runs the tool call anyway, so both guards are silently off for agy in normal use. codex uses CODEX_HOME, not HOME, and its hook worked.
> 
> # Done when
> 
> An agy session started through the account wrapper (HOME set to the account home) has its fgOS PreToolUse hooks reach the activated release and judge the call, observed live; the shim's release resolution does not depend on HOME when the project's activation names the release; one test owns the behaviour.
> 
> # Notes
> 
> Error raised from packages/distribution/rust/src/shim.rs (and src/util/host-bin-path.mjs). Hook rows are project files (.agents/hooks.json); the activation is the project's .fgos/installation/activation.json. Found by the lead of plan 261204-1306-agent-shell-pinned-bash.

**Verify command**

> cargo test -p fgos-distribution --lib shim

**Evidence**

> packages/distribution/rust/src/shim.rs:79-85 - store order is FGOS_STATE_ROOT, FGOS_STATE_HOME, XDG_STATE_HOME, HOME, USERPROFILE, relative
> packages/distribution/rust/src/shim.rs:119 - a missing entry prints 'active release entry not found' and exits 3
> plans/261204-1306-agent-shell-pinned-bash/reports/live-proof.md:233-236 - agy log shows the entry looked up under the account home and the delete-guard hook failing
> .agents/hooks.json - PreToolUse rows exec the project shim; the rows answer allow only when the shim file is not executable
> packages/holder-lock/rust/src/state_root.rs:110-125 - the host uses the same HOME-based formula
> docs/platform/packaging-distribution/spec.md:875 - the launcher runs nothing from the project and does not use releasePath
> packages/distribution/rust/src/shim.rs:503-545 - ShimScene and run_shim run the shim with a cleared environment, so one test there can own the behaviour

Source: p-yb3bs5bfdc

discussion: settled
