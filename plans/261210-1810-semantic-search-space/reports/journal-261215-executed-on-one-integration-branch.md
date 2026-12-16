---
title: Semantic search space plan executed on one integration branch
date: 2026-12-15
summary: Nine phases of plan 261210-1810-semantic-search-space built in parallel on plan/semantic-search-space; the verbatim-copy duplicate miss traced to git-ignored mirror files; branch pushed for the land machine.
---

# Semantic search space plan executed on one integration branch

## What happened

Plan `plans/261210-1810-semantic-search-space` (nine phases, three waves) was executed with parallel sub-agents on
branch `plan/semantic-search-space`. One crate, `fgos-semantic-search`, is now the only code that links pkm
(`v0.9.0`) and names an index path; `fgos doc locate`, the rules check, the backlog near-duplicate check and
`fgos authority locate` ask declared search spaces; `fgos search-space` replaces `fgos doc index`.

## Root causes found

- **A verbatim copy of an open backlog row was not refused.** On main the rows mirror lies under `.fgos/`, which every
  fgOS project git-ignores, and the index leaves out ignored files, so the index was empty and the search answered no
  hit. Probed with the real model: 0 hits in a repository that ignores `.fgos/`, score 1.0 in one that does not. It
  was not the suspected race with the embedding worker.
- **An empty answer read as "no duplicate".** The engine answers a note it does not hold with no hits. A question by
  note now refuses with `[index-incomplete]`.
- **A host refused its own verb.** `operation 'search-space.lifecycle' not found in catalog`: the host had linked a
  stale `fgos-host-runtime` from the cargo target directory shared between checkouts. `touch` of the catalog source
  and a rebuild cleared it; the source was right throughout.

## What slowed the run

- The shared cargo target grows about 12 GB per worktree path; with 9 GB free, wave 2 ran in one worktree with
  path-scoped commits instead of one worktree per phase.
- `/tmp` is a tmpfs with a per-user quota that was full; the affected-test run never came out green here
  (`Disk quota exceeded`, sandbox spawn failures under load), and a temp root outside `/tmp` breaks many fixtures.
- Running builds, the recall gate and the affected tests at once pushed the load above 100 and produced timing
  failures; serial runs on a quiet machine were clean.
- A `pkill -f` pattern matched its own shell and killed the command that ran it.

## Decisions

- Merge `origin/main` into the branch during the work instead of once at the end (owner instruction).
- Rows threshold stays `0.93 | provisional`: no value separates duplicates from related rows on 72 labelled pairs.
- Authority recall below its phase bar is named debt: reaching the bar would push contract and door rows out of
  the top three.

## Next steps

- Land machine: `fgos release check --worktree`, then `fgos land plan/semantic-search-space`; classify any red
  against branch point `e40cf6d761`.
- Named debt and follow-ups are listed in `plans/261210-1810-semantic-search-space/reports/integration.md`.

> Historical work record — not durable authority. Prefer docs/specs/ADRs for current decisions.
