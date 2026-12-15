#!/usr/bin/env node
// bin/fgos.mjs — legacy-node payload entry for fgOS.
//
// Ownership boundary: This file is the `legacy-node` payload entry, staged whole
// under a release's `components.legacyNode.root` and exec'd by the Rust host at
// `components.legacyNode.entry` — never relocated, never renamed in the source tree.
// The Rust host resolves this file only through the release manifest's
// `components.legacyNode` fields, never PATH, never cwd, never hardcoded outside
// the manifest. Global npm `bin.fgos` and fallback `node bin/fgos.mjs` remain
// compatibility channels that call this file directly.
//
// bin/fgos.mjs — the fgos CLI: the single door onto `.fgos/` (per D3/D5).
//
// Audience (per CONTEXT.md Terms, single-door): a consumer that cannot be
// assumed to be an agent — so every outcome is a categorized exit code
// (R4), and callers should branch on the code, never on the message text.
//
// Exit codes (R4): The canonical exit-code table lives in src/cli/exit-codes.mjs's
// EXIT_CODES export (codes 2-5, 7-9 for store/preflight; 0=ok, 1=unexpected),
// src/runner/execution/outcome.mjs (execution outcomes: policy-refusal=4, provider-limit=10,
// execution-failure=11, partial-writes=12, blocked=13, findings=14; RUL99),
// plus src/runner/loop.mjs's EXIT_BUSY (code 6, runner-only state).
//
// This file never writes to `.fgos/` itself — every mutation goes through
// src/state/store.mjs, the sole write door.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { listWork, readyWork, footprintConflicts, computedSchedule } from '../src/state/store.mjs';
import { StoreError, categoryOf, withFaultClass } from '../src/util/store-error.mjs';
import { EXIT_CODES } from '../src/cli/exit-codes.mjs';
import { exitCodeOf } from '../src/cli/verb-exit.mjs';
import { knowledgeFindings } from '../src/report/knowledge-lints.mjs';
import { computeDecisionIndex, generateDecisionIndex, staleRoleFieldHolders } from '../src/report/decision-index.mjs';
import { renderLockedDecisionsTable } from '../src/report/context-render.mjs';
import { conflictsFor } from '../src/state/replay.mjs';
import { wrapEnvelope } from '../src/state/envelope.mjs';
import { loadRunnerConfigForDir } from '../src/native/execution-door.mjs';
import { currentDispatchDepth } from '../src/native/dispatch-depth.mjs';

import { resolveInvocationRoot } from '../src/runner/paths.mjs';
import { fgosDirFromRoot } from '../src/convention/fgos-file-registry.mjs';
import { generateEnduserDocsIndex } from '../src/report/enduser-index-generate.mjs';
import { rankImpact } from '../src/state/impact.mjs';
import { runWithEventStoreLifecycle } from '../src/event-store/maintenance.mjs';
import { paginate } from '../src/state/cursor.mjs';
import { runGoalCheck } from '../src/runner/goal-check.mjs';
import { collectOutcomeEntry } from '../src/report/item-trace.mjs';
import { isWorkingTreeClean as isMainTreeClean } from '../src/runner/merge.mjs';
import { unknownFlagMessage } from '../src/cli/flag-check.mjs';
import { parseArgs } from '../src/cli/parse-args.mjs';
import { listUseCase, graphUseCase, staleUseCase, gateStateOfWork } from '../src/verbs/state/read.mjs';
import { isMainWorktree, admitStoreAccess, currentHead, resolveRefSha } from '../src/runner/worktree.mjs';
import { getDomain, effectiveStep } from '../src/state/domain-registry.mjs';
import { COMMAND_REGISTRY, declared, isNativeInvocation } from '../src/cli/command-registry.mjs';
import { recordInvocationFault } from '../src/observe/invocation-fault-log.mjs';
import { readConfig } from '../src/config/facade.mjs';
import { blockedItemsNowResolvable } from '../src/state/cleanup-harness.mjs';

// The root a verb that acts on the main checkout takes, from `cwd` or from the checkout `--dir` names.
// `--dir` is taken as the project root the caller names.
function mainCheckoutRootOf(flags, cwd = process.cwd()) {
  return resolveInvocationRoot({ cwd, dir: flags.dir, policy: 'main-checkout' }).root;
}

// The main checkout of the repository `cwd` sits in (`cwd` itself outside a repository).
function mainCheckoutRootAt(cwd) {
  return mainCheckoutRootOf({}, cwd);
}

// What `rebuild` reads: the project the `.fgos` `dir` belongs to, and the main checkout that owns the store.
function eventStoreContext(dir) {
  const cwd = path.dirname(dir);
  return { cwd, trustedMain: mainCheckoutRootAt(cwd) };
}

// `currentHead`/`resolveRefSha` live in src/runner/worktree.mjs (tsk-49i
// D3) — the merge-cluster use cases need the identical reads, and a use
// case cannot import back up into this entry file.

// `return`'s per-item gate — scoped to `cwd`'s OWN subtree, never the whole
// real repo (`cwd` is the item's working directory, not necessarily the git
// top-level: STR60 dogfood-fixture has `.fgos` under `repo/dogfood-fixture/`,
// real top-level at `repo/`; an unrelated uncommitted file elsewhere in the
// repo must never block a return for THIS item). Delegates to merge.mjs's
// isWorkingTreeClean (imported above as isMainTreeClean) with `scope:
// 'subtree'` — the single shared implementation `approve`'s whole-repo gate
// also uses, so both gates share one prefix computation and one `.fgos/`
// exclusion rule instead of two.
function isWorkingTreeClean(cwd, ownFileSet = null) {
  return isMainTreeClean(cwd, ownFileSet, { scope: 'subtree' });
}

// The gh binary the GitHub transport shells out to (github-adapter D2). Tests
// substitute a fake executable through FGOS_GH_COMMAND; production leaves it
// unset and the real `gh` on PATH is used.
function ghCommandOpts() {
  return { ghCommand: process.env.FGOS_GH_COMMAND || 'gh' };
}

// A bare `--flag` (no value) parses to boolean `true` (see parseArgs below);
// treat that the same as an empty string — both mean "no value was given"
// and must be refused as validation (exit 4), not passed downstream where a
// lower layer might misclassify it as a different exit category.
function requireField(value, message) {
  if (value === undefined || value === null || value === '' || value === true) {
    throw new StoreError('validation', message);
  }
  return value;
}

// Codes of a malformed head or rotation argument: refused as validation, never as a failed start.

// Same rule as requireField but for a flag that is legitimately optional
// when omitted entirely — only a bare or empty value (given but malformed)
// is refused.
function optionalField(value, message) {
  if (value === undefined) return undefined;
  return requireField(value, message);
}

// tsk-6c2 D3: retry-with-backoff on main-checkout-lock contention is
// default ON for take/pick/approve -- no flag needed. Bare `--wait` (no
// value) is a harmless no-op alias for the default. `--no-wait` is the
// opt-out, restoring today's exact immediate-fail-on-HELD behavior.
//
// tsk-2rf D2/D3: an *explicit* `--wait <ms>` is the true wall-clock
// ceiling for the merge lock wait (`landRunnerItem`'s `lockWaitMs`) --
// not capped by the lock's own remainingTtlMs -- so a caller who
// knows the holder is a legitimate long-running session can outlast it.
// MAX_WAIT_MS bounds that ceiling: a mistyped value must not hang a CLI
// call near-indefinitely against a holder that never actually releases.
const MAX_WAIT_MS = 15 * 60 * 1000; // 900000ms, tsk-2rf D3

function parseWaitFlags(flags, verbName) {
  const noWait = Boolean(flags['no-wait']);
  let waitMs;
  if (flags.wait !== undefined && flags.wait !== true) {
    waitMs = Number(flags.wait);
    if (!Number.isFinite(waitMs) || waitMs <= 0) {
      throw new StoreError('validation', `${verbName} --wait must be a positive number of milliseconds (got "${flags.wait}").`);
    }
    if (waitMs > MAX_WAIT_MS) {
      throw new StoreError('validation', `${verbName} --wait must be at most ${MAX_WAIT_MS}ms (15 min) (got "${flags.wait}").`);
    }
  }
  return { noWait, waitMs };
}

// Shared --timeout/--no-timeout resolution for approve/sync-root
// (tsk-3vo D2/D3/D5): omitting both falls back to the runner
// config's own timeoutMs -- the same value and the same runGoalCheck
// primitive the runner loop already uses at loop.mjs -- instead of
// silently running verify unbounded, which used to leave a hung verify
// command with no diagnosis and the main-checkout lock held until TTL
// expiry. --no-timeout is the only way left to opt into an actually-
// unbounded verify run. Every call site passes `path.dirname(dir)`, not
// `process.cwd()` (tsk-5hv, found by fgos-coding-implement): same
// worktree-blindness fix as `discover`/`decompose` above -- `dir` already
// reflects `--dir` when a skill passes it explicitly, `process.cwd()`
// never does.
// The ONE place the merge cluster's shared flags become a structured
// options object (tsk-49i D3). `merge next` forwards this whole object down
// to `approve`/`sync-root` unchanged rather than re-reading `flags` at each
// hop: the old code passed the raw `flags` bag through a recursive
// `runVerb('approve', flags, ...)` call, and re-enumerating options at each
// new call site is exactly where one gets silently dropped and an
// unattended run quietly changes behavior.
//
// `verb` names the calling verb because two of the parsers below put it in
// their own refusal messages — forwarding from `merge next` therefore
// builds the target verb's options with THAT verb's name, matching what the
// recursive `runVerb` call produced before.
// `resolveTimeoutMs` and `resolveWaitFlags` are thunks, not resolved
// values, and that is load-bearing. Both of the parsers behind them can
// refuse, and `resolveVerifyTimeoutMs` additionally falls through to
// `loadRunnerConfigForDir`, which can refuse a broken config file.
// Resolving either while building the options would move that refusal ahead of every
// guard the use case runs:
//
//   - `sync-root` used to parse both only AFTER its item/worktree/branch/
//     Iron-Law guards, so a refusal there named the real problem and
//     touched nothing.
//   - `merge next` used to reach either one ONLY by actually recursing into
//     `approve`/`sync-root`, so an idle `{picked: null}` turn parsed no
//     flags and wrote nothing. Parsing eagerly turned a stale `--wait` on
//     an idle turn into exit 4, breaking the pool-empty shape merge-loop
//     reads (tsk-2fx); the same eagerness did it for `--timeout` first
//     (tsk-55f).
//
// Each use case calls these at exactly the point its old case block called
// `parseWaitFlags`/`resolveVerifyTimeoutMs`.
function parseMergeClusterOptions(verb, flags, dir, extra = {}) {
  return {
    resolveTimeoutMs: () => resolveVerifyTimeoutMs(verb, flags, path.dirname(dir)),
    resolveWaitFlags: () => parseWaitFlags(flags, verb),
    acknowledgeIronLaw: flags['acknowledge-iron-law'] === true,
    acknowledgeDrift: flags['acknowledge-drift'] === true,
    github: Boolean(flags.github),
    prNumber: flags.pr,
    ...ghCommandOpts(),
    ...extra,
  };
}

function resolveVerifyTimeoutMs(verb, flags, repoRoot) {
  const timeoutFlag = optionalField(
    flags.timeout,
    `${verb} --timeout requires a numeric millisecond value (omit both --timeout and --no-timeout to use the configured default; pass --no-timeout for no limit)`,
  );
  const noTimeout = flags['no-timeout'] !== undefined;
  if (noTimeout && timeoutFlag !== undefined) {
    throw new StoreError('validation', `${verb}: --timeout and --no-timeout are mutually exclusive -- pass at most one.`);
  }
  if (noTimeout) {
    return undefined;
  }
  if (timeoutFlag !== undefined) {
    const timeoutMs = Number(timeoutFlag);
    if (!Number.isFinite(timeoutMs) || timeoutMs <= 0) {
      throw new StoreError('validation', `${verb} --timeout must be a positive number of milliseconds (got "${timeoutFlag}").`);
    }
    return timeoutMs;
  }
  // The config is the main checkout's; a session worktree reaches it only through a `.fgos` link, which the door refuses.
  return loadRunnerConfigForDir(mainCheckoutRootAt(repoRoot)).timeoutMs;
}

// Pagination opt-in (str46-io-contract D5/D35): `ready`/`triage`/`evolve`
// (bare)/`list` each accept --cursor/--limit. Reads both flags and validates
// --limit shape; the caller decides whether to actually paginate (see
// paginateVerbResult below) — this only parses.
function readPaginationFlags(flags, verbLabel) {
  const cursor = optionalField(flags.cursor, `${verbLabel} --cursor requires a non-empty cursor value`);
  const rawLimit = optionalField(flags.limit, `${verbLabel} --limit requires a positive integer value`);
  if (rawLimit === undefined) return { cursor, limit: undefined };
  const limit = Number(rawLimit);
  if (!Number.isInteger(limit) || limit <= 0) {
    throw new StoreError('validation', `${verbLabel} --limit requires a positive integer value`);
  }
  return { cursor, limit };
}

// Wraps `items` (an array of {id, ...} objects already in the verb's own
// order) through cursor.mjs's paginate() ONLY when the caller actually passed
// --cursor or --limit — omitting both returns `items` completely unchanged
// (per D35: the four paginated verbs' default output stays byte-identical to
// before this cell). `order` is this verb's own literal order tag (e.g.
// 'ready-v1'), named once at the call site.
// Additive-only projection — never mutates `item`, never touches `workflowStep`
// itself (stays absent when never explicitly set, per the lazy-default contract
// `test/state/frontier.test.mjs`/`test/state/backward-compat.test.mjs` lock at the
// storage layer). Read-verb print sites spread this onto whatever they already
// return so a reader can tell "explicitly at this step" from "defaulted here"
// instead of seeing an absent field with no explanation either way.
function withStepEffective(item) {
  return { ...item, workflowStepEffective: effectiveStep(item, getDomain(item.domain)) };
}

function paginateVerbResult(items, flags, order, verbLabel) {
  const { cursor, limit } = readPaginationFlags(flags, verbLabel);
  if (cursor === undefined && limit === undefined) return items;
  return paginate(items, { cursor, limit, order });
}

// Settlement report cap — same "always CAP, never unbounded" rule as
// friction's cap above (porting lesson predicted-actual-feedback-store).
const SETTLEMENT_DISPLAY_CAP = 5;

// Settlement channel data (kênh 1 của capture 2 kênh — Phase 3
// S3-closeout, vision §8): per-kind/role counts over ALL matching records,
// plus the newest records capped at SETTLEMENT_DISPLAY_CAP. `settlements` is
// a lazy view key (replay.mjs) — a log with no settling event has no key and
// this returns null, keeping `check`'s data shape byte-identical to
// pre-settlement logs.
function collectSettlementData(view, id) {
  const settlements = view.settlements ?? {};
  const records = (id ? [id] : Object.keys(settlements)).flatMap((itemId) =>
    (settlements[itemId] ?? []).map((r) => ({ ...r, id: itemId })),
  );
  if (records.length === 0) {
    return null;
  }
  const byKindRole = {};
  for (const r of records) {
    const key = `${r.kind}/${r.role ?? 'unknown'}`;
    byKindRole[key] = (byKindRole[key] ?? 0) + 1;
  }
  const recent = records
    .sort((a, b) => ((a.ts ?? '') < (b.ts ?? '') ? -1 : 1))
    .slice(-SETTLEMENT_DISPLAY_CAP)
    .reverse();
  return { count: records.length, byKindRole, recent };
}

// Learning report cap — same "always CAP, never unbounded" rule as
// friction/settlement's caps above (porting lesson predicted-actual-feedback-store).
const LEARNING_DISPLAY_CAP = 5;

// Câu-6 tự động data (per Phase 3 S3-closeout (c), six-questions L5): one
// record per item that has reached `done`, composed mechanically by
// store.mjs at close time (never here — this only reads and collects).
// `learnings` is a lazy view key (replay.mjs) — a log with no item ever
// closed has no key and this returns null, mirroring the friction/settlement
// data's own "absent data -> null" rule.
function collectLearningData(view, id) {
  const learnings = view.learnings ?? {};
  const records = (id ? [id] : Object.keys(learnings)).flatMap((itemId) =>
    (learnings[itemId] ?? []).map((r) => ({ ...r, id: itemId })),
  );
  if (records.length === 0) {
    return null;
  }
  const recent = records
    .sort((a, b) => ((a.ts ?? '') < (b.ts ?? '') ? -1 : 1))
    .slice(-LEARNING_DISPLAY_CAP)
    .reverse();
  return { count: records.length, recent };
}


// Rollup view (P24): direct children only (`w.parent === id`) — decompose
// (P16) is a single-level split, a root's own children never carry further
// `parent` chains of their own in current data, so walking deeper would add
// complexity with nothing real to show yet (YAGNI over frontier.mjs's
// multi-level `hasOpenDescendant` walk, which exists for a different job —
// gating the frontier, not reporting progress).
function childrenOf(view, id) {
  return Object.values(view.work).filter((w) => w.parent === id);
}

// The second membership edge a rollup has to read (tsk-1ug): `targets`
// (str67-goal-directed-planning D2, src/state/work.mjs:567-588) is the set
// of items an item considers part of it. Unlike `parent`
// it never goes through `resolveRoot`, so each target keeps its own root
// and merges independently onto main -- a genuinely DIFFERENT relationship
// from a decomposed root's children, not a second way of spelling the same
// one, which is why the two stay separate arrays with separate counts
// rather than being folded into one (execution-fanout CONTEXT.md D4; the
// same split `edit --verify-from-children`/`--verify-from-targets` already
// keeps below).
//
// A target id with no matching work item is reported as a row with null
// `title`/`status` rather than dropped: `targets` deliberately skips
// validateDeps (work.mjs:571-575), so a typo'd id is reachable, and
// silently dropping it would let a milestone read as complete when one of
// its targets does not exist at all. Such a row counts toward
// `targetTotalCount` and never toward `targetDoneCount`.
//
// Single level, same as `childrenOf` above: a target that is itself a
// milestone is reported as one row, never recursed into.
// `graph-metrics.mjs`'s `targetsClosure` already exists for the transitive
// job (a different one -- scoping a goal, not reporting progress).
function targetsOf(view, item) {
  const ids = Array.isArray(item.targets) ? item.targets : [];
  return ids.map((targetId) => {
    const target = view.work?.[targetId];
    return {
      id: targetId,
      title: target?.title ?? null,
      status: target?.status ?? null,
    };
  });
}

function collectRollupData(view, id) {
  const item = view.work?.[id];
  if (!item) {
    throw new StoreError('validation', `rollup: work "${id}" not found.`);
  }
  const children = childrenOf(view, id);
  const done = children.filter((w) => w.status === 'done').length;
  const targets = targetsOf(view, item);
  return {
    id,
    title: item.title,
    status: item.status,
    workflowStepEffective: effectiveStep(item, getDomain(item.domain)),
    // Children-only, unchanged by tsk-1ug: every already-published
    // consumer of these two fields keeps reading exactly the number it
    // read before. A milestone's own progress lives in the `target*` pair
    // below instead of changing what these two mean.
    doneCount: done,
    totalCount: children.length,
    children: children.map((c) => ({
      id: c.id,
      title: c.title,
      status: c.status,
      workflowStepEffective: effectiveStep(c, getDomain(c.domain)),
    })),
    targetDoneCount: targets.filter((t) => t.status === 'done').length,
    targetTotalCount: targets.length,
    targets,
  };
}

async function runVerb(verb, flags, positional, dir, rawArgv = process.argv.slice(3)) {
  switch (verb) {
    case 'list': {
      const id = flags.id !== undefined
        ? requireField(flags.id, 'list --id requires a non-empty work id')
        : undefined;
      const { cursor, limit } = readPaginationFlags(flags, 'list');
      return listUseCase({ dir }, {
        id,
        fields: flags.fields,
        all: Boolean(flags.all),
        cursor,
        limit,
      });
    }

    // Request-class per D1 (same contract as `list`): a pure read — never
    // appends an event, never touches state.json. Unlike `list --id`,
    // which only scopes the `work` map and leaves every per-item log
    // global, `show` scopes ALL of them to this one id -- the true
    // full-detail view of a single task
    // (docs/history/fgos-show-scoped-detail/CONTEXT.md D1). Reuses
    // `check`'s own per-item collectors (collectOutcomeEntry/
    // collectFrictionData/collectSettlementData/collectLearningData,
    // lines 335-440) for outcome/friction/settlement/learning so the two
    // verbs render identical shapes for identical data, rather than
    // reimplementing the slice.
    case 'show': {
      const id = requireField(positional[0] ?? flags.id, 'show requires an id: fgos show <id>');
      const rawView = listWork(dir);
      const item = rawView.work[id];
      if (!item) {
        throw new StoreError('validation', `show: work "${id}" not found.`);
      }
      return {
        work: withStepEffective(item),
        discovery: rawView.discovery?.[id] ?? [],
        decisions: rawView.decisionsById?.[id] ?? [],
        gates: rawView.gates?.[id] ?? null,
        // The human gate door's state of the item; display only.
        gate: gateStateOfWork(dir, id)?.get(id) ?? { pending: [], granted: [] },
        outcome: collectOutcomeEntry(id, rawView.outcomes?.[id]),
        friction: null,
        settlement: collectSettlementData(rawView, id),
        learning: collectLearningData(rawView, id),
        // Events recorded as conflicts: acknowledged on their machine, never applied to this view.
        conflicts: conflictsFor(rawView, id),
      };
    }

    // Request-class per D1: a pure read — never appends an event, never
    // touches state.json, never creates `.fgos/` if it's missing. Goes
    // through store.readyWork only; this file never imports frontier.mjs
    // directly (per this cell's key_links).
    // `--step` (tsk-4so, docs/history/execution-fanout/CONTEXT-tsk-4so.md):
    // which domain step's frontier to read (`Clarify`/`Divide`/`Execute`);
    // omitted, readyWork's own default (`Execute`) applies, byte-identical
    // to every pre-existing caller.
    case 'ready': {
      return paginateVerbResult(readyWork(dir, flags.phase ? { phase: flags.phase } : undefined).map(withStepEffective), flags, 'ready-v1', 'ready');
    }

    // Request-class per D1 (same contract as `ready`/`list`): a pure read —
    // never appends an event, never touches state.json. work-graph-intelligence
    // S5: mechanical graph metrics (connected components = independent parallel
    // tracks) folded from the view. Reaches the Domain compute core through the
    // store facade only (graphMetrics), never importing it here — same rule the
    // `ready` verb follows for `frontier`.
    case 'graph': {
      // S7: an optional `--what-if <id>` narrows the read to a single item's
      // unblock impact ("complete X -> unblocks N"); no flag returns the full
      // metrics umbrella. Both are pure reads through the store facade.
      if (flags['what-if'] !== undefined) {
        const id = requireField(flags['what-if'], 'graph --what-if requires a non-empty work id');
        return graphUseCase({ dir }, { whatIfId: id });
      }
      return graphUseCase({ dir });
    }

    // Request-class per D1 (same contract as `ready`/`list`/`graph`): a pure
    // read. work-graph-intelligence S8: the evidence-classifier advisory over
    // items stuck in `doing` — classifies stale-by-owner-type (human >> agent)
    // and SUGGESTS; it never moves or reclaims anything (the runner reap is the
    // only role, and it never reclaims a person's claim).
    case 'stale': {
      // tsk-1bl (CONTEXT.md D4/D7): `postDelivery` is additive alongside the
      // existing `stale`/`thresholds` fields `staleDoingAdvisory` already
      // returns — same one-verb surface, no new CLI command, per this
      // item's own scope note. ttlDays resolution mirrors `case 'cleanup'`
      // above exactly (shared-config value, never guessed).
      const repoRoot = process.cwd();
      const { ttlDays } = readConfig({ projectRoot: repoRoot, sections: ['cleanup'] }).value.cleanup;
      return staleUseCase({ dir, repoRoot, cleanupTtlDays: ttlDays }, { reconcile: Boolean(flags.reconcile) });
    }

    // Request-class per D1 (same contract as `ready`/`graph`/`stale`): a pure
    // read. work-graph-intelligence S9: the footprint-intersection advisory —
    // pairs of ready items whose declared file footprints overlap, so a
    // parallel dispatch would risk a file conflict. Suggests sequence/hoist/
    // re-slice; never mutates anything.
    case 'conflicts': {
      // tsk-4zj D7: footprintConflicts' candidate set now spans multiple
      // stages (tsk-4so's frontierAcrossSteps), so stageEffective is real
      // information here, not a constant -- wrapped in a side-map (same
      // pattern as graph's/merge's stageByItem) rather than adding fields
      // to each {a,b,shared,suggestions} pair, which would break the same
      // exact-shape tests either way.
      const conflicts = footprintConflicts(dir);
      const conflictsView = listWork(dir);
      const ids = new Set();
      for (const { a, b } of conflicts) {
        ids.add(a);
        ids.add(b);
      }
      const stepByItem = Object.fromEntries(
        [...ids].map((id) => [id, effectiveStep(conflictsView.work[id], getDomain(conflictsView.work[id].domain))]),
      );
      return { conflicts, stepByItem };
    }


    // Read-only, report-only (tsk-597z): re-runs checkMergeStillResolves
    // LIVE against every current status:blocked item, never trusting the
    // stored `reason` text, and reports which ones would now pass their own
    // park-causing ancestry check. Never transitions anything.
    case 'recheck-blocked': {
      const recheckView = listWork(dir);
      const repoRoot = path.dirname(dir);
      return blockedItemsNowResolvable({ view: recheckView, repoRoot });
    }

    // Read-only (tsk-3c7): which frontier items can dispatch in parallel
    // right now, packed into waves by declared-footprint conflict, plus a
    // dep-graph cycle check over the whole work map. Wraps `computedSchedule`
    // (src/state/store.mjs) — never reimplements the layering/cycle logic
    // here.
    case 'schedule': {
      // Optional --candidates <id1,id2,...> flag scopes schedule to specified items
      const candidateIds = flags.candidates ? String(flags.candidates).split(',').map((s) => s.trim()).filter(Boolean) : undefined;
      return computedSchedule(dir, candidateIds);
    }



    // Request-class per D1 (same contract as `ready`/`triage`/`conflicts`): a
    // pure read. Merge-readiness ranking (docs/history/merge-standardization/
    // CONTEXT.md/plan.md): "list" surfaces which `proposed` items are
    // actually ready to merge right now (dependency-wait gate clear, no
    // footprint conflict), ordered by `rankImpact`, alongside which ones are
    // still waiting on an unmerged dep and which are footprint-conflicted.
    // Wraps `mergeReadiness` (`src/state/graph-harness.mjs`) — never
    // reimplements the ranking here.
    case 'merge': {
      const sub = requireField(positional[0], 'merge requires a sub-verb: fgos merge <list|next>');
      if (sub === 'list') {
        const { mergeList } = await import('../src/verbs/merge/merge.mjs');
        return mergeList({ dir, cwd: process.cwd() });
      }
      if (sub === 'next') {
        // Same `--trust-dir` resolution `approve`/`sync-root` apply to
        // themselves — `merge next` used to reach them by re-dispatching
        // through runVerb with the raw flags, which re-derived exactly
        // this value on the way in.
        const mergeRepoRoot = flags['trust-dir'] === true ? path.dirname(dir) : process.cwd();
        // Both option blocks are built here, once, and forwarded whole:
        // that is the whole point of parseMergeClusterOptions (tsk-49i
        // D3). Building them only on this branch keeps `merge list` free
        // of the timeout/wait parsing it never did before.
        const { mergeNext } = await import('../src/verbs/merge/merge.mjs');
        return await mergeNext(
          { dir, cwd: process.cwd(), repoRoot: mergeRepoRoot },
          {
            acknowledgeIronLaw: flags['acknowledge-iron-law'] === true,
            approveOptions: parseMergeClusterOptions('approve', flags, dir),
            syncRootOptions: parseMergeClusterOptions('sync-root', flags, dir),
          },
        );
      }
      throw new StoreError('validation', `merge: unknown sub-verb "${sub}" (known: list, next).`);
    }

    case 'rebuild': {
      const { rebuildStoreUseCase } = await import('../src/verbs/events/rebuild.mjs');
      return rebuildStoreUseCase(eventStoreContext(dir));
    }

    // Rollup view theo bộ (P24, request-class per D1: a pure read — never
    // appends an event, never mutates state.json, same contract as
    // `check`/`ready`/`list`). Prints one root item (title/status) plus a
    // done/total count over its direct children (via `parent`, dựng từ P16
    // decompose) and each child's own status — the "việc tôi nộp tới đâu
    // rồi" answer without a human filtering `list` by hand.
    case 'rollup': {
      const id = requireField(positional[0] ?? flags.id, 'rollup requires an id: fgos rollup <id>');
      return collectRollupData(listWork(dir), id);
    }

    case 'approve': {
      const id = requireField(positional[0] ?? flags.id, 'approve requires an id: fgos approve <id> [--timeout <ms>|--no-timeout]');
      // repoRoot: process.cwd() by default -- the use case's guards then
      // refuse outright when cwd is any linked/session/ad-hoc worktree,
      // catching a merge that would otherwise land on that worktree's own
      // (possibly stale) checkout or a goal-check that verifies stale code
      // while claiming "verified on main" (the P44/review-260718 incident
      // history this file's own comments already document). --trust-dir
      // (tsk-4uj) opts into deriving repoRoot from --dir instead, the same
      // substitution as --dir elsewhere
      // -- but gated behind this explicit flag, never the unconditional
      // default, given approve's own incident history: the caller must say
      // it knows --dir is trustworthy rather than getting the relaxed
      // behavior silently. Byte-identical to today when the flag is
      // omitted.
      const repoRoot = flags['trust-dir'] === true ? path.dirname(dir) : process.cwd();
      const { approveUseCase } = await import('../src/verbs/merge/approve.mjs');
      return await approveUseCase(
        { dir, repoRoot },
        parseMergeClusterOptions('approve', flags, dir, { id }),
      );
    }

    // sync-root (tsk-50i, docs/history/tsk-3bn-merge-conductor-harness-v2/):
    // merges fgw/<root-id>'s current tip into its real target — `main`, or
    // fgw/<parentId> for a nested root — WITHOUT touching the root item's
    // own status/stage (CONTEXT.md's locked contract: this replaces the
    // ad-hoc `git merge` tsk-3bn's own origin incident required by hand).
    // Reuses `landRunnerItem`'s exact Land/verify path (constraint #1,
    // fgos-coding-validating's gate) — never a second bespoke merge mechanism.
    // Unlike `approve`'s root-into-main path, this never deletes fgw/<id>
    // afterward: the root stays open for further leaf merges.
    case 'sync-root': {
      const id = requireField(positional[0] ?? flags.id, 'sync-root requires a root-id: fgos sync-root <root-id>');
      // repoRoot: process.cwd() by default -- the use case's isMainWorktree
      // guard then refuses outright when cwd is any linked worktree,
      // catching a merge that would otherwise land on that worktree's own
      // (possibly stale) checkout. --trust-dir (tsk-4uj) opts into deriving
      // repoRoot from --dir instead -- but gated behind this
      // explicit flag here, never the unconditional default: sync-root's
      // guard is deliberate (mirrors approve's own discipline), so the caller must say it knows --dir is trustworthy
      // rather than getting the relaxed behavior silently. Byte-identical
      // to today when the flag is omitted.
      const repoRoot = flags['trust-dir'] === true ? path.dirname(dir) : process.cwd();
      const { syncRootUseCase } = await import('../src/verbs/merge/sync-root.mjs');
      return await syncRootUseCase({ dir, repoRoot }, parseMergeClusterOptions('sync-root', flags, dir, { id }));
    }

    // Gate A — candidate ranking (self-improve-loop P13 Slice 1, D1/D3/D6):
    // Backlog-triage impact ranking (P21) — separate from P14's intake-time
    // risk/lane classification: this ranks open work by blocking fan-out
    // (how many other open items it unblocks), not by how risky it is.
    case 'triage': {
      return paginateVerbResult(rankImpact(listWork(dir), { includeDone: Boolean(flags.all) }), flags, 'triage-v1', 'triage');
    }


    default:
      throw new StoreError('validation', `unknown verb "${verb ?? ''}". Usage: fgos <${COMMAND_REGISTRY.map((e) => e.name).join('|')}> ...`);
  }
}

// ─── --help: the host answers it, this channel only hands the call over ─────────────────────────────────
// The verb manifest is rendered once, by the native host (apps/fgos/src/help.rs, from
// packages/host-runtime/contracts/command-manifest.json). An exact `--help` or `-h` token anywhere on the line is
// help, even where the parser would take it as a flag's value, and help never runs a verb. Without a host this
// direct-node channel has nothing to render, so it refuses with a pointer instead of printing a second copy.
const HELP_TOKENS = ['--help', '-h'];

async function forwardHelp() {
  const { runHostInherited } = await import('../src/native/host-bin.mjs');
  const result = runHostInherited(process.argv.slice(2));
  if (result.status !== undefined) {
    process.exitCode = result.status;
  } else if (result.code === 'host-unavailable') {
    process.stderr.write('fgos: help is served by the native fgOS host, which was not found. Use the installed `fgos`, or `npm run fgos:dev -- <verb> --help` from a checkout.\n');
    process.exitCode = 4;
  } else {
    process.stderr.write(`fgos: could not run the native fgOS host for help: ${result.message}\n`);
    process.exitCode = 4;
  }
}

// What a verb does about the `.fgos/` store (refuse when missing, warn, open the Event Store, guard against a
// disconnected snapshot, run Land) is declared once on its registry entry: `store`, `mutatesStore`, `landsWork`
// (src/cli/command-registry.mjs). Nothing here keeps a verb list of its own.
//
// A worktree made outside fgOS's own lifecycle (a plain `git worktree add`, an external harness's worktree tool;
// never one fgOS made, which strips `.fgos/` per ADR0020) inherits
// a real but frozen-at-branch-point `.fgos/`. Because it exists, the `store: 'require'` refusal never fires and
// `dataDir()`'s cwd-strict resolution accepts the snapshot as the live store. Every invocation that writes the
// shared store says so with `mutatesStore` and is refused from there. Left unmarked on purpose: `doctor`,
// `uninstall` and `git` (they resolve the main checkout themselves), `tool` (writes only the local status overlay),
// and the verbs with a worktree guard of their own (`init`, `approve`, `sync-root`).
// Every hook kind is served by the native host; this channel only names them.
async function handleHook(rest) {
  const [kind] = rest;
  const kinds = COMMAND_REGISTRY.find((e) => e.name === 'hook').native;
  if (!kind) {
    process.stdout.write(
      `Usage: fgos hook <${kinds.join('|')}> [--format=standard|agy]\n\n` +
        'Execute managed hook guards for supported coding agents (Claude, Codex, AGY, OMP, Pi).\n',
    );
    process.exit(0);
  }

  if (kinds.includes(kind)) {
    process.stderr.write(`Error: hook kind "${kind}" is served by the native fgos host; this direct-node channel does not run it. Run it through the project shim (.fgos/installation/bin/fgos hook ${kind}).\n`);
    process.exit(1);
  }
  process.stderr.write(`Error: Unknown hook kind "${kind}". Allowed kinds: ${kinds.join(', ')}\n`);
  process.exit(1);
}

async function main() {
  const [, , verb, ...rest] = process.argv;
  // Same rule as the Rust host: any exact `--help`/`-h` token asks for help, `hook` included.
  if (verb === '--help' || verb === '-h' || HELP_TOKENS.some((token) => rest.includes(token))) {
    await forwardHelp();
    return;
  }
  if (verb === 'hook') {
    await handleHook(rest);
    return;
  }

  // tsk-5z0: the catch below tells a malformed CALL apart from a verb's own refusal without reading `err.message`: an
  // error that carries a `faultClass` is a malformed call of that class, anything else is the verb answering
  // correctly. Each pre-handler stage marks its own errors through `withFaultClass` (a StoreError may also carry the
  // class from where it is thrown). `parseArgs` sits inside the try for exactly this reason: outside it, an arg-parse
  // fault never reached this catch at all and could not be recorded.
  let dir;
  // Set once the verb is known: whether it is itself a seal or publish child, and its sub-verb (the only argument the
  // fault record keeps by value).
  let sub;
  try {
    const { flags, positional } = withFaultClass('arg-parse', () => parseArgs(rest));

    const flagEntry = COMMAND_REGISTRY.find((e) => e.name === verb);
    withFaultClass('unknown-flag', () => {
      const unknownFlag = flagEntry && flagEntry.native !== true ? unknownFlagMessage(flagEntry, flags, positional) : null;
      if (unknownFlag) throw new StoreError('validation', unknownFlag);
    });

    dir = withFaultClass('dir-invalid', () => resolveInvocationRoot({ cwd: process.cwd(), dir: flags.dir, policy: verb === 'init' ? 'strict-cwd' : 'caller-tree' }).fgosDir);
    const entry = COMMAND_REGISTRY.find((e) => e.name === verb);
    if (isNativeInvocation(entry, positional)) {
      const served = entry.native === true ? verb : `${verb} ${positional[0]}`;
      process.stderr.write(`fgos: "${served}" is only available in the native fgOS host. Install a release with "fgctl init" (https://github.com/vantt/forgent#install).\n`);
      process.exit(4);
    }
    // Whether this verb may touch the store from here (missing store, disconnected snapshot, `init` in a worktree, an
    // empty-looking view) is one decision, `admitStoreAccess`; its refusals carry their own fault class.
    const { warning } = withFaultClass('dir-invalid', () => admitStoreAccess({
      verb, store: entry?.store, mutates: declared(entry?.mutatesStore, positional, flags), dir, cwd: process.cwd(), explicitDir: flags.dir !== undefined,
    }));
    if (warning) process.stderr.write(warning);
    // Past this line the verb's own handler runs, and its refusals ("work X
    // not found", an Iron Law trip, a held lock) are correct answers rather
    // than misuse — so nothing there is recorded. The one exception is an
    // unknown verb: its error is thrown deep inside `runVerb`, where nothing
    // else would file it as a malformed call, but the registry lookup above
    // already answers it, so the stage below marks it. The error itself still
    // comes from `runVerb` unchanged.
    // The Event Store lifecycle (spec §16) wraps the verb, its answer and its exit code; the verb's own registry entry
    // says whether it opens the store, ran Land, or is itself a seal or publish child.
    sub = entry?.subcommands && Object.hasOwn(entry.subcommands, positional[0]) ? positional[0] : undefined;
    await withFaultClass(entry ? null : 'unknown-verb', () => runWithEventStoreLifecycle({
      cwd: path.dirname(dir),
      // Resolved only for a verb that opens the store, and only once: it runs Git.
      trustedMain: () => mainCheckoutRootAt(path.dirname(dir)),
      dispatched: currentDispatchDepth() > 0,
      opensStore: !!entry && entry.store !== 'none',
      creating: verb === 'init',
      landed: declared(entry?.landsWork, positional),
      recordFault: (triggerFaultClass, message) => recordInvocationFault({ fgosDir: dir, cwd: process.cwd(), verb, sub, faultClass: triggerFaultClass, message, argv: process.argv.slice(2) }),
      releaseLand: async (trustedMain) => {
        const { releaseRecordedLand } = await import('../src/runner/merge.mjs');
        for (const warning of releaseRecordedLand(trustedMain).warnings) process.stderr.write(`fgos: warning: Land candidate release: ${warning}\n`);
      },
    }, async () => {
      const data = await runVerb(verb, flags, positional, dir, rest);
      process.stdout.write(`${JSON.stringify(wrapEnvelope(data), null, 2)}\n`);
      // The exit code is the verb's own call (`exitCodeOf` (src/cli/verb-exit.mjs)): outcome verbs map to the canonical execution
      // codes (RUL99), `doctor --strict` on a failing check. The default is 0.
      process.exitCode = exitCodeOf(verb, data, { positional, flags });
    }));
  } catch (err) {
    // tsk-5z0: record before reporting, and only say the record exists when
    // one actually landed — `recordInvocationFault` returns null when the
    // fault is a verb's own refusal, when there is no store to write to, or
    // when the write itself failed. It never throws, so the two statements
    // below stay exactly what they were.
    const recorded = recordInvocationFault({
      fgosDir: dir,
      cwd: process.cwd(),
      verb,
      sub,
      faultClass: err.faultClass ?? null,
      message: err.message,
      argv: process.argv.slice(2),
    });
    process.stderr.write(`fgos: ${err.message}\n`);
    if (recorded) {
      process.stderr.write(`fgos: invocation fault recorded to ${recorded}\n`);
    }
    const { DispatchError } = await import('../src/native/dispatch-error.mjs');
    if (err instanceof DispatchError) {
      process.exitCode = 1;
    } else {
      process.exitCode = EXIT_CODES[categoryOf(err)] ?? 1;
    }
  }
}

main();
