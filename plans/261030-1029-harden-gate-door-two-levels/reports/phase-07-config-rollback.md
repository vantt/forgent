# Phase 7 step 1: does the previous release refuse a `riskPaths` section?

Measured 2026-12-14 with the activated release of the main checkout
(`sha256:ed1a416ba903e2a28387bbe4582a0b76e53ad118aa4d3702a0a7de717f0b8589`, its `bin/fgos` host run directly,
because the scratch project has no `.fgos/installation`).

Scratch project under `/var/tmp/gate-p7/` (a bare `git init`), `.fgos/config.yaml`:

```yaml
riskPaths:
  classes:
    migrations:
      risk: high
      ironLaw: false
      patterns:
        - "**/migrations/**"
```

`fgos config check --json` answered `ok: true`, exit 0. The section is reported as a warning only:

- `config-unknown-key` (warn) at `riskPaths`;
- `config-comment-missing-why` (warn) on each value (the scratch file carried no `@fgos:why`).

Verdict: **warns, does not refuse.** The rollback step that removes `riskPaths` before re-activating the previous
release is not mandatory; phase 13 need not name it as a refusal.
