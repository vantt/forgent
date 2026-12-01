# Phase 11: global default executor's launch fields dropped on fg-server2 (2026-11-30 13:30 +07)

Done. The launch fields of the global `runner.executor` are gone, and the bindings are unchanged.

- **Activation:** the release built from main `ac53353c1a` is active (`sha256:1aa76b93e3c8`). `8a230fb22c`, the land of phase 9, is an ancestor of `ac53353c1a`, so the mount is live.
- **Unset:** lead:SUPERVISOR ran `fgos config unset runner.executor --global --acknowledge-comment-loss`. Backup: `/var/tmp/r/global-config.yaml.bak-261130-1328`.
- **Global config:** `grep -nE "^  executor:|^  providers:" ~/.fgos/config.yaml` prints nothing.
- **`fgos config check --json`:** 58 findings, down from 60 after phase 7, with no new finding. The two `config-redundant-value` are `runner.executors.gemini.description` and `mailbox.enabled`, both outside this plan.
- **Bindings:** the six bindings (first executor and invocation) equal the phase 7 baseline:
  - review: gemini/agy-cli-bwrap
  - code:implement: gemini/agy-herdr-bwrap
  - code:review: openai/codex-cli-bwrap
  - code:test: gemini/agy-cli-bwrap
  - advise: claude/claude-cli-bwrap
  - execute: gemini/agy-cli-bwrap
- **The old `--allowedTools` grants:** no capability on fg-server2 binds to the default executor, because every agent capability names a family. So the `--allowedTools` grants of the old global default served no binding. Their loss is recorded here and changes no binding.
- **Smoke test:** a read-only unit with `--provider claude` passed. deepseek still fails with `credential refresh-ahead for thehive/thehive (pi): skipped (unexpected-shape)`, the same failure as before phase 9, so this phase did not cause it.

The baseline reads were not taken immediately before the unset. The baseline used is the phase 7 "After" reads (03:45 UTC). The only change between that baseline and the unset was the activation of the phase 9 release. Phase 9 does not change bindings: `explain.rs` never applies the mount.
