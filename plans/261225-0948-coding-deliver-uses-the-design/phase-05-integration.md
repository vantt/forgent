# Phase 5: integration and closing

Capability: code:test.

## Steps
1. On the plan branch, run `npm run build:skills` and `fgos coding authority render`; commit what they change.
2. Add the changelog fragment.
3. In the closing report name the live proof (five delivered plans against the 2026-12-24 figures), its owner
   (secretary) and its due instant.

**Verify:** `fgos release check --worktree <path>` answers `noNewRed`.

**Rollback:** revert the plan's merge commit.
