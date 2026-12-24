---
id: ds-3psqvpfgdu
title: "Discovery: fgos coding plan check cannot read a question state from inside a confined head, so no plan with an owner question can pass --as ready there"
status: settled
source:
  - p-tnzd2tweod
created: 2026-12-24
case: wf-run-1798145985196-217a7e78
---

# Discovery: fgos coding plan check cannot read a question state from inside a confined head, so no plan with an owner question can pass --as ready there

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Root cause established by reading the code, with no live reproduction. The confined client prints the socket reply's data with no fgos.v1 envelope, and HostApprovals::state reads only envelope["data"]["question"], so a forwarded question reads as state null. The item allows either fix; accepting the bare shape in the pack's reader is the smaller change and leaves what every head reads from --json as it is.

## 4. Quyết định đã chốt

**D1**

> Fix the reader in domains/coding/rust/src/host.rs to take `data` when present and the whole document otherwise (the rule read_answer already applies at forwarder.rs:575); do not change the confined client's output.

**D2**

> Put the owning test where the real HostApprovals adapter runs (tests/authority_verb.rs stub host, or host.rs), covering an open and an answered question in the bare shape; tests/plan_check.rs uses a fake port and cannot observe the parse.

**D3**

> The same file reads `backlog show` (data.status) and `convention path` (data.path) the same way; unwrap them through the same helper so the pack has one reader.

## Hand-off

**Outcome (the item as written)**

> fgos coding plan check cannot read a question state from inside a confined head, so no plan with an owner question can pass --as ready there
> 
> 
> # Why
> 
> domains/coding/rust/src/host.rs reads data.question from fgos questions show --json, but inside a confined head the forwarded answer is the bare object {"question":...} with no envelope. On 2026-12-20 plan check --as ready of plans/261220-0011-head-grants-and-confinement-gaps reported "questions show q-...: unknown state null" for five open questions; an answered question would read the same, so the plan could never go ready from a planner head.
> 
> # Done when
> 
> plan check reads a question state through the same reader inside and outside a head (one shape, or the reader accepts the forwarded shape by contract), with an owning test in domains/coding/rust for the forwarded shape; plan check --as ready from a confined planner names an open question as open and passes an answered one.
> 
> # Notes
> 
> Found while validating plan 261220-0011-head-grants-and-confinement-gaps; folded into its phase 01.

**Verify command**

> cargo test -p fgos-coding

**Evidence**

> domains/coding/rust/src/host.rs:57-59 - the question reader parses stdout and reads envelope["data"]["question"] only
> domains/coding/rust/src/host.rs:142-144 - discussion_status reads envelope["data"]["status"] the same way
> domains/coding/rust/src/host.rs:163-165 - a third host answer is read as envelope["data"]["path"]
> apps/fgos/src/wiring/supervision.rs:7869 - the confined client prints the reply data bare with println!("{data}")
> packages/session-host/rust/src/forwarder.rs:575 - read_answer strips the host's data wrapper before the reply is sent
> apps/fgos/src/wiring/questions.rs:515 - the data of `questions show` is {"question": ...}
> apps/fgos/tests/questions_head.rs:533-575 - a head's `questions show --json` goes to the request socket
> domains/coding/rust/tests/authority_verb.rs:548-570 - the existing stub host prints only the enveloped shape

Source: p-tnzd2tweod

discussion: settled
