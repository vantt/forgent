---
id: p-btoie4ybcx
title: The land merge-consent refusal does not say the answer must copy the option label exactly, so a translated label records nothing and the owner answers twice
status: proposed
area: human-gate
workType: bug
created: 2026-12-28
createdBy: agent:shell-gkqg@fg-server2
---

# Why

One merge waited for the owner twice. A branch land stopped on merge consent and the consent question reached the owner through the in-session prompt with its option labels translated into Vietnamese, so the click was not matched to the ask, the store answered question-unclear, and the owner had to answer a second time. The refusal text of the land door names the answer command and the label but never says the label has to be copied from the ask exactly, so the person relaying the gate has no way to know that translating it silently produces an answer that records nothing. Evidence: friction record rnd:9516010af384946fb8ad9a3b2e0e0c61 (2026-12-28T10:47Z, plan 261228-1700-close-heads-and-land-fix-rows, producer supervisor-rescue) and the refusal text at packages/human-gate/rust/src/ops.rs:364-380. The cost lands on the owner: 43 of the 43 gate questions answered in the store are approve and none is a decline, so a second ask buys no information and only spends the owner's attention.

# Done when

A translated or reworded option label either still records the owner's answer, or the refusal text that asks for it says in one line that the label must be copied from the ask exactly and shows the exact string, and a test covers the case: an answer carrying a reworded label is matched, or the refusal's text names the label verbatim before the person relays it.

# Notes

Found by the coach run of 2026-12-29 00:23 (+07). Related to p-cyozl74xji, which owns the other half of the same door (the AskUserQuestion PostToolUse hook drops mismatched session ids and swallows refusals silently): the hook side loses an answer whose session id does not match, this side loses an answer whose label does not match. Both leave a merge waiting with no visible cause. The gate door itself is not the defect: fgos gate show reads 189 subjects, 172 merges, 212 policy grants and 87 answer grants with 2 pending, so asking is rare and mostly answered, and the approved-scope mechanism (777fcb15b7, 2026-12-18) is what removes the asks that remain.
