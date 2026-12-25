---
id: ds-mmzt6mqlkp
title: "Discovery: A confined worker still reaches abstract unix sockets and localhost services"
status: settled
source:
  - p-x4qeqdvfl5
created: 2026-12-24
case: wf-run-1798144486880-5d094f4f
---

# Discovery: A confined worker still reaches abstract unix sockets and localhost services

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The bwrap driver builds argv with no --unshare-net and accepts only networkEgress: allow, although the policy schema already has deny and filtered with a dns/cidr allow list. Both built-in policies set allow. Planning chooses the mechanism that reaches the provider from a private network namespace and which capabilities keep egress.

## 4. Quyết định đã chốt

**D1**

> The rule for who loses egress is the item's own: a capability that needs nothing beyond its provider runs in its own network namespace; a capability that needs egress keeps it.

**D2**

> How the provider stays reachable (proxy, pasta/slirp link or allow list) is a planning design question, as the item states.

**D3**

> For planning to prove before choosing: each confined agent CLI (claude, codex, pi, omp) still reaches its provider through the chosen mechanism; this was not tested here.

**D4**

> For planning: capabilities that fetch from the worker host, such as research with web fetch, need to be classified before any default is narrowed; this was not measured here.

**D5**

> For planning: probe host-read-network-not-overclaimed and the spec wording that says network is not isolated must change with the behaviour.

## Hand-off

**Outcome (the item as written)**

> A confined worker still reaches abstract unix sockets and localhost services
> 
> 
> # Why
> 
> bwrap shares the host network namespace, so a worker under a read-only policy can connect to abstract sockets (seen on fg-server2: `@/tmp/.X11-unix/X1048`, `X1049`) and to services listening on the host (mdview `0.0.0.0:7700`, skillstation `:7420`); egress is open too. Path masks cannot cover an abstract socket or a TCP port. Found by the HARDEN T5 red-team seat (P-2, [report](../plans/reports/council-261104-1840-harden-t5-seat-redteam.md)), addition A6 of the T5 [arbitration](../plans/reports/council-261104-1854-harden-t5-arbitration.md); owner 2026-11-06: record it as its own item, outside T5.
> 
> # Done when
> 
> A worker under a policy whose capability needs no egress beyond its provider runs in its own network namespace: no abstract socket or localhost service of the host is reachable, and the provider endpoint still is (how is the design question: a proxy, a pasta/slirp link or an allow list); policies that need egress keep it; the owning proof runs a real bwrap worker that tries an abstract socket and a localhost port and is refused; the confinement spec threat list names what remains reachable
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-execution-engine --test all confinement_network -- --list | grep -q ': test' && cargo test -p fgos-execution-engine --test all confinement_network

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:965 - sandbox argv is --ro-bind / /, --dev, --proc, private /tmp and --unshare-pid; no --unshare-net
> packages/execution/engine/src/confinement/driver/bwrap.rs:738 - only networkEgress: allow is supported; anything else is a mismatch
> packages/execution/engine/src/confinement/policy/shape.rs:54 - built-in policy controls set networkEgress allow
> packages/execution/engine/src/confinement/policy/shape.rs:192 - a networkFilter schema with defaultAction deny and dns or cidr allow rules already exists
> packages/execution/engine/src/confinement/cleanup/probes/basic.rs:271 - a probe asserts the network is available, and its falsifier is --unshare-net
> docs/platform/agent-confinement/spec.md:714 - abstract sockets and localhost TCP are listed as still reachable, pointing to this item
> plans/reports/council-261104-1840-harden-t5-seat-redteam.md:145 - red team found the shared network namespace with live host listeners

Source: p-x4qeqdvfl5

discussion: settled
