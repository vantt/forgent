---
id: p-bqpxhurrxl
title: "A short account command: list, add, enable and disable login accounts without typing a config path and a YAML value"
status: proposed
area: config
workType: task
created: 2026-12-31
createdBy: shaper:fgos-cljt@fg-server
---

# Why

Accounts are among the settings a user changes most (owner, 2026-12-31, shaper chat of ds-7hwyqa42ms). They already live in their own machine file, ~/.fgos/private/accounts.yaml, but the only door is `fgos config set runner.llmAccounts.<pool>.<id> '{label: ..., credentialStore: {...}}' --reason ...` (docs/how-to/install-fgos-in-a-project-and-use-doctor.md:563): the user must know the key path, the YAML shape and the login directory. Serves Ship Faster and Release con người.

# Done when

A user can list the accounts of this machine, add one, and take one out of or back into rotation with one short command each, without knowing the config path or its YAML shape; the values are still written only through the Config write door into the accounts file, and no secret value is printed.

# Notes

Proposed by the shaper of ds-7hwyqa42ms-config-changes-land-themselves as separate from that design; the accounts file stays where it is. Needs shaping: verb names, and whether add also starts the CLI login. A thin client of the Config door, not a second writer.
