---
id: p-5fzp3btqy2
title: "semantic-search as a kernel capability: pkm behind a port the host wires, like the reader's lock"
status: proposed
area: semantic-search
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

semantic-search is declared kernel / T0-native (owner decision 2026-12-10, ds-gp3bqjquhs, q-ptc7phxteh = A) but links pkm directly, opens index databases and runs a worker, so its declared tier and what it does disagree. H2 step 2 (plan 261127-1003-h2-step2-core-write-door) hit it: the reader's shared lock made it depend on holder-lock (T1) and failed `fgos coding authority check` with two new order-downward violations. That was fixed the kernel way: the crate declares a ReadLock port (inputs.rs, beside WorkerLauncher) and apps/fgos implements it (HostReadLock). Other core crates do the same (store/core ports/lock.rs, scheduler Locks, supervision TickLock, execution ApplyLock); only infra crates call fgos_holder_lock directly. The owner's view: the crate provides a capability, so it is kernel (or another core ring, never infra), and done properly pkm sits behind a port too, with the adapter that links pkm in its own crate. Today pkm-core, pkm-lifecycle and pkm-embed are linked in this crate, and its spec says it is the only crate that links pkm.

# Done when

A shaped and approved decision says: (1) the right hexagon ring and stack tier of semantic-search, with the spec lines that name T0 (docs/platform/semantic-search/spec.md lines 10, 64, 346) and components.yaml updated by a new decision, not edited in place; (2) whether pkm moves behind a port declared by semantic-search with a separate adapter crate that is the only one linking pkm, what the port covers (session, lifecycle, locate, model check and fetch, profile), and what the architecture test that keeps pkm in one crate becomes; (3) the shape of ReadLock (takes an open file now; or an acquire-shared(path) that returns a guard like store/core). The build plan that follows leaves `fgos coding authority check` with no semantic-search violation and every consumer (agent-context-engine, documentation, apps/fgos, domains/coding) on the port.

# Notes

Not part of H2 step 2: that plan only needed the lock port. Owner question to settle in the shaping: whether the tier decision of 2026-12-10 stands; moving pkm behind a port changes the one-door sentence of the spec (the only crate that links pkm). Prior art to read first: plan 261127-1003-h2-step2-core-write-door phase 9 (reader.rs, ReadLock) and its commit f9d266c8cc on branch h2-step2-core-write-door/plan; docs/platform/semantic-search/spec.md decision history; packages/component-authority/model/components.yaml row semantic-search. Per RUL104 (better, not bigger): the port is a change of shape, not a new feature.
