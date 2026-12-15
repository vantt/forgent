// graph-metrics.mjs — the read-only graph facts over a work view that the store's remaining consumers still ask for:
// the connected components (impact ranking), the stale-claim grace windows (claim liveness) and the pairwise
// footprint overlap (merge readiness, the fan-out overlap script). PURE: no fs, no writes. The graph facts and the
// footprint-overlap rule are the `graph` and `write-scope` packages' answers, asked through graph-adapter.mjs
// (native addon). Order, ready, what-if, stale-blocked and top-unblock are `fgos backlog query`'s.

import { collidingFootprints, workComponents } from './graph-adapter.mjs';

/**
 * Connected components of the UNDIRECTED unified graph (blocks + parent-child
 * edges treated as undirected). Each component is a set of work items that are
 * transitively linked through any dependency or lineage edge — i.e. an
 * INDEPENDENT PARALLEL TRACK: two items in different components share no
 * dependency and no lineage, so they can be worked fully in parallel. An item
 * with no edges is its own singleton component.
 *
 * Only ids actually present in `view.work` are grouped: an edge to an unknown
 * id (a dangling `parent`/`dep` — the live gap noted in dep-graph.mjs) is
 * skipped rather than materialized as a phantom node, so the component set is
 * always over real work items.
 *
 * Deterministic (so the C1 envelope's `data_hash` is stable across rebuilds):
 * items within a component are in `view.work` declaration order, and the
 * components themselves are ordered by their first member's declaration index.
 *
 * @returns {{ componentCount: number, components: Array<{ size: number, items: string[] }> }}
 */
export function connectedComponents(view) {
  return workComponents(view?.work ?? {});
}

// Advisory grace windows per owner type (S8). A person's claim gets a far
// longer grace than an agent's — human >> agent — mirroring the runner reap,
// which reclaims only its OWN crashed claims and never a human/session's. Both
// are advisory defaults, fully overridable by the caller.
export const STALE_DOING_DEFAULTS = Object.freeze({
  agentMs: 15 * 60 * 1000, // 15 minutes
  humanMs: 24 * 60 * 60 * 1000, // 24 hours
});

// The options a footprint conflict can be resolved by — surfaced as data, never
// applied. `sequence` = add a dependency so the two run in order not in
// parallel; `hoist` = extract the shared file's work into a prerequisite both
// depend on; `re-slice` = split so the footprints no longer overlap.
const FOOTPRINT_CONFLICT_SUGGESTIONS = Object.freeze(['sequence', 'hoist', 're-slice']);

/**
 * Pairwise declared-footprint overlap over an explicit candidate list (D4-
 * revised, docs/history/merge-standardization/CONTEXT.md): the comparison
 * itself, with no opinion on WHICH items are candidates — merge-readiness
 * ranking (`src/state/graph-harness.mjs`) supplies the proposed-and-dep-clear
 * set for the merge-ordering case. Every pair whose
 * declared `footprint`s may touch the same path (the `write-scope` package's
 * rule: a directory contains its files, a glob meets what it matches) is
 * flagged with the shared paths and the resolution OPTIONS (sequence / hoist / re-slice) — the
 * detector suggests, it never re-slices. Deterministic: pairs follow the
 * candidate list's own order (i < j), shared paths keep the first item's
 * order. An item with no footprint never conflicts; an item with an entry that
 * cannot be read conflicts with every other candidate. A truncated scan throws
 * (graph-adapter.mjs).
 */
export function footprintOverlapAmong(candidates) {
  return collidingFootprints(candidates).map((pair) => ({ ...pair, suggestions: [...FOOTPRINT_CONFLICT_SUGGESTIONS] }));
}
