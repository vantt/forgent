# Phase 1: Turn the copy into a pointer

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: the facts under Outcome and the acceptance criteria.
- `docs/knowledge/decisions-index/decision-record.md`, the stale copy.
- `docs/decisions/index.md` (read only), the live index.
- `.agents/skills/fgos-indexing/SKILL.md`: how the end-user index is regenerated.

## Files this phase may write

`docs/knowledge/decisions-index/decision-record.md`, `docs/enduser-docs-index.json`.

## Steps

1. Replace the whole copy with this text:

   ```markdown
   ---
   type: explanation
   title: Decisions index (moved)
   ---

   # Decisions index

   This page is not the decisions index. The one index of platform decisions is
   [docs/decisions/index.md](../../decisions/index.md), written by `fgos decision-index`.
   ```

   Add no `mode`: a page with one is listed in the end-user index.
2. In the worktree, run `fgos docs-index`. It rewrites `docs/enduser-docs-index.json`; do not edit that file by hand.
3. Run `fgos doc check docs/knowledge/decisions-index/decision-record.md` and fix what it names.

## Verify

Run in the worktree after the commit, with `<base>` the branch point:

```bash
grep -cE '^\||^generated:|^mode:' docs/knowledge/decisions-index/decision-record.md
grep -c '](../../decisions/index.md)' docs/knowledge/decisions-index/decision-record.md
node -e 'const {execFileSync:x}=require("child_process"),f="docs/enduser-docs-index.json";const p=s=>JSON.parse(s).map(e=>e.docPath);const a=p(x("git",["show",process.argv[1]+":"+f],{maxBuffer:1e8})),b=p(require("fs").readFileSync(f));console.log("removed",a.filter(e=>!b.includes(e)),"added",b.filter(e=>!a.includes(e)),"live",b.includes("docs/decisions/index.md"))' <base>
git diff --name-only <base> HEAD -- docs
node --test test/scripts/doc-health.test.mjs
fgos coding test run --base <base>
```

Pass, in order: `0`; `1`; removed holds only `docs/knowledge/decisions-index/decision-record.md`, added is empty and live
is `true`; exactly the two files of this phase; the tests pass; the last exits 0 or has only red that also fails at
`<base>`. `grep -c` exits 1 when it prints `0`, which is the expected answer of the first command.

## Rollback

Revert the phase commit.
