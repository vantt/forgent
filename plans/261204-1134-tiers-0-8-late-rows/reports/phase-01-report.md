# Phase 1 report: the process judge never equates two unknown namespaces

## Changed
- `packages/process/rust/src/facts.rs`: added `UNREADABLE_PID_NS` ("unknown", what the Linux reader writes on a failed read) and `same_pid_ns(a, b)`, which is false for two unreadable ids. `judge` uses it, so two unreadable namespaces take the "other namespace" branch: `Unknown` unless the anchor judges `Dead`.
- `packages/process/rust/src/control.rs`: `out_of_scope` uses the same `same_pid_ns`, so two unreadable namespaces give `IdentityUnknown`.
- `packages/process/contracts/process-facts.judge.v1.json`: new vector `both-pidns-unreadable` (row `t1.other-host-or-pidns`, expect `unknown`). It would have judged `alive` before.
- `judge_vectors.rs` needed no edit: it is driven by the contract file, so the new vector runs in `every_vector_judges_as_the_table_says`.

## Verify
`cargo test -p fgos-process`: every test binary reports ok, no failures (the unit suite shows 76 passed).

Status: DONE
Summary: Two unreadable pid namespaces are no longer equal in `judge` or `out_of_scope`; a contract vector pins it.
