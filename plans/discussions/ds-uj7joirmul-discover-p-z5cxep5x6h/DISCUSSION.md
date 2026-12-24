---
id: ds-uj7joirmul
title: "Discovery: The session type confirm proof runs on a static fake screen (testing, priority P3; source: plan 261128-0942 closing report, 2026-11-28)"
status: settled
source:
  - p-z5cxep5x6h
created: 2026-12-24
case: wf-run-1798083202591-bdd1db47
---

# Discovery: The session type confirm proof runs on a static fake screen (testing, priority P3; source: plan 261128-0942 closing report, 2026-11-28)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The wiring proof in supervision_verbs serves one fixed screen whose history already holds `> continue`, so brief_echoed confirms submission without any screen change. Extend that proof so the fake pane shows the typed line still in the composer after the first Enter, then shows it submitted after the resent Enter. No production change is needed.

## 4. Quyết định đã chốt

**D1**

> Extend the existing wiring test in apps/fgos/tests/supervision_verbs.rs, which the item names, rather than adding a new test.

**D2**

> Stage the screens in the shared fake herdr by what has been sent: draft while sent.jsonl holds text plus one Enter, submitted once the second Enter is logged; assert that the second Enter was sent.

**D3**

> Keep the initial screen an empty composer so the two pre-typing observations still pass, and keep other users of the fake herdr unchanged.

## Hand-off

**Outcome (the item as written)**

> The session type confirm proof runs on a static fake screen (testing, priority P3; source: plan 261128-0942 closing report, 2026-11-28)
> 
> 
> # Why
> 
> The supervision_verbs wiring proof confirms on a static fake screen (brief_echoed). The live check covered the real confirm timing once. No automated proof watches a screen change.
> 
> # Done when
> 
> An automated proof watches the screen change from draft to submitted.
> 
> # Notes
> 
> Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 6. It blocked no criterion of that plan.

**Verify command**

> cargo test -p fgos --test supervision_verbs session_type_takes_the_cli_version_from_the_process_in_the_pane

**Evidence**

> apps/fgos/tests/supervision_verbs.rs:1599 - the fake screen is written once as `> continue`, tool output, then an empty composer
> apps/fgos/tests/supervision_verbs.rs:3385 - the proof asserts submitted:true for the text `continue`, then checks only the first text and Enter
> packages/agent-protocol/rust/src/terminal/mod.rs:744 - with no draft on screen, delivery is decided by brief_echoed, which the pre-existing history line satisfies
> packages/agent-protocol/rust/src/terminal/mod.rs:749 - a draft in the composer makes the confirm loop press Enter again
> packages/run-supervisor/rust/tests/fixtures/fake-herdr-pane.py:198 - the fake switches screens only once, at two sent entries, so a draft-then-submitted sequence needs one more stage
> packages/session-host/rust/tests/typed_wake.rs:164 - the operation's own proof goes from an empty composer to working, never through a draft
> packages/agent-protocol/contracts/fixtures/terminal/claude/vectors.json:141 - a protocol vector covers a paste chip draft then working, on the brief delivery path, not through session type
> apps/fgos/tests/supervision_verbs.rs - the test returns early and passes when confined_by_os() is true, so the verify command proves something only outside a cage

Source: p-z5cxep5x6h

discussion: settled
