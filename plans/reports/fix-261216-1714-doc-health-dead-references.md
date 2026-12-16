# Doc-health dead references

Branch fix/doc-health-dead-references. 38 dead-reference findings (about 14 docs) plus 2 unknown-verb findings fixed.

Cause: most retired-file lines already carried a `(retired; last at <sha>)` pin, but the shas (68bf1a0b5c, 504f57e768, 26653f91c1, 414bfbaf0a, aca0323971, 227aec0be, 0fefe7397c) do not resolve in this repository (rebased history), so the rule did not accept them.
Fix: replaced each with the real last-holding commit (3fda0e6433, e12649b6f1, a482fdae7f, 29b49ae11f, 6bbec642cd, 76b541552d, 51df4becd8). Added pins for refs that had none (intake/plan, intake/classify, state/porting*, bin/fgos-runner, src/runner/loop). The `submit` and `src/session-host/` findings cleared once the line carried a resolving pin; the rule is unchanged.
Not fixed: line numbers cited next to retired files (for example case-admission.mjs:168) are from the older revision; left as is.
Residual in a nested worktree only: related link in docs/platform/proposals/documentation-system-unification.md fails because checkPlatformLinks tries the bare repo-relative path with exists(), and from a worktree under .claude/worktrees the path ../../../plans resolves into the main checkout. Not a main-checkout failure. Latent rule weakness: the Related bare-path probe is not bounded to the repo root.
