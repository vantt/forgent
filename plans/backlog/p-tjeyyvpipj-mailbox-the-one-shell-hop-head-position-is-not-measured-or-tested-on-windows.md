---
id: p-tjeyyvpipj
title: "Mailbox: the one-shell-hop head position is not measured or tested on Windows"
status: proposed
priority: P3
area: mailbox
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

The adapters contract states Claude's hook facts as measured on linux (hookShell /bin/sh, one shell hop). Three process tests of the head position (tests/head.rs) run real POSIX shells and canonicalize /bin/sh, so they cannot run on Windows; the contract itself parses there and its facts are used only on the platform they were measured on, so on Windows the Claude drain stays quiet as untested.

# Done when

Claude Code's hook topology and shell are measured on Windows (version, shell path, ancestry), recorded in adapters.v1.json with platform windows, and the three head-position tests run there over that shell.

# Notes

Named gap of the Windows CI plan; tests: head::only_the_shell_the_cli_invokes_for_hooks_is_accepted_as_the_hop_and_a_login_zsh_is_refused, head::the_hop_shell_is_matched_by_resolved_executable_and_invoked_path_not_by_comm, head::the_caller_check_accepts_only_the_same_complete_record_at_the_topologys_head_position.
