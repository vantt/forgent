---
id: ds-h7e32astdn
title: "Discovery: A pi-backed run keeps no transcript, so a blocked or failed claim cannot be audited afterwards"
status: settled
source:
  - p-1837c4c7
created: 2026-12-25
case: wf-run-1798159346432-462fff77
---

# Discovery: A pi-backed run keeps no transcript, so a blocked or failed claim cannot be audited afterwards

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The pi part of the item is already built: Execution copies the CLI session folder to <runDir>/protected/session before removing the private home, and both pi-herdr-bwrap declarations set sessionDir: sessions. Remaining work against 'for every transport': codex-cli-bwrap, codex-herdr-bwrap, agy-herdr-bwrap and agy-cli-bwrap declare no sessionDir, so they keep no transcript; unconfined invocations have no private home to copy from. The agy session folder has to be observed during the work (fgos dispatch probe-session).

## 4. Quyết định đã chốt

**D1**

> Reuse the existing session-keeping step (finalize-home, protected/session); add no second transcript mechanism.

**D2**

> Keeping the agent CLI's own session log satisfies Done when, which allows it in place of a terminal transcript.

**D3**

> A declared sessionDir must hold only session files, never the login files of the home (for agy the login home is HOME itself).

## Hand-off

**Outcome (the item as written)**

> A pi-backed run keeps no transcript, so a blocked or failed claim cannot be audited afterwards
> 
> 
> # Why
> 
> Seen 2026-10-22 on `unit-run-1792618444653-dbc49199` (openai via the `pi-herdr` invocation): the agent reported plan files absent and went blocked; the pane closed, `stdout.log`/`stderr.log` hold only the last 39 lines (final report and result heredoc), and no pi session file exists under the confined HOME or `~/.pi`, so the commands it ran (its `pwd`, `ls`) are gone and the claim could only be disproved indirectly (`p-6f17c807`).
> 
> # Done when
> 
> A pane run's evidence keeps the agent's full terminal transcript (or the agent CLI's own session log) in the runDir, for every transport, so a reviewer can read the commands behind a claim after the pane closes; a test proves the transcript survives pane close
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-execution-engine --test all finalize_home

**Evidence**

> packages/execution/rust/src/seat_session.rs:13 - a kept session lives at protected/session under the run directory
> packages/execution/engine/src/confinement/request/finalize.rs:148 - the session is copied into the run directory; an undeclared sessionDir only warns session-dir-undeclared
> packages/execution/engine/src/confinement/request/finalize.rs:284 - that copy runs ahead of remove_attempt_home
> core/config-standard/runner.yaml:146 - openai pi-herdr-bwrap declares sessionDir: sessions (line 155)
> core/config-standard/runner.yaml:129 - codex-cli-bwrap has a credentialStore with no sessionDir; codex-herdr-bwrap at line 168 is the same
> core/config-standard/runner.yaml:215 - agy invocations declare no sessionDir, so no agy transcript is kept
> core/config-standard/runner.yaml:28 - claude-cli is an unconfined invocation with no credentialStore
> packages/execution/engine/tests/settlement.rs:1836 - a test asserts protected/session/s1.jsonl survives removal of the home
> docs/platform/runner/contracts/unit-run-result.md:81 - the contract states the session is kept and names probe-session
> .fgos/assignments/head-coach-forgent-4/runs/01/steps/finalize-home.json - a run launched with command pi recorded transcriptPath protected/session

Source: p-1837c4c7

discussion: settled
