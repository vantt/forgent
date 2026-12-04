---
id: p-7e41b0d3
title: The gateway's own dependency tree carries 7 open advisories
status: done
priority: P3
area: fgos-gateway
created: 2026-10-22
---

# Why

`cargo deny --manifest-path apps/fgos-gateway/Cargo.toml check advisories` fails on rustls TLS advisories, an unmaintained `smartstring` and a yanked `chacha20` (measured 2026-10-22 while moving the gateway off `serde_yaml`; identical with that change stashed). The gateway has its own `Cargo.lock` outside the workspace, and CI runs `cargo deny` only on the workspace, so nothing reports them.

# Done when

The gateway's lock passes `cargo deny check advisories bans sources`, or each remaining finding has a recorded reason; CI runs deny on the gateway manifest too.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 8, landed at ee9b296be5 (2026-12-04). The gateway's own lock now passes `cargo deny check advisories bans sources` under the repo config, and CI grew one step to keep it that way: `Audit gateway locked dependencies` runs `cargo deny --manifest-path apps/fgos-gateway/Cargo.toml --config .github/cargo-deny.toml check advisories bans sources`, since the workspace step never sees that lock. The one remaining advisory (`smartstring`, unmaintained, not vulnerable, reached through rhai) carries a recorded reason in `.github/cargo-deny.toml` with the condition for dropping it.
