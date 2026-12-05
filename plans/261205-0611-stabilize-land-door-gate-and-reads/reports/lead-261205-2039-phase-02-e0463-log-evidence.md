# Phase 2: E0463 log evidence (excerpts for the unit)

Copied by the lead from the two release-check logs, which the unit sandbox cannot read. Raw data, no conclusions.

## Ticket c-22634-1796397172317 (.fgos/runtime/head-tickets/lead-forgent-261204-0825-tier-8-3db8d/c-22634-1796397172317.log)

```text
Running as unit: fgos-gate-c-22634-1796397172317-6.scope; invocation ID: 1e57f78949964d81993a8f10fa0d9f4a

> forgent@0.2.0 test
   Compiling fgos-durable-file v0.2.0 (/home/vantt/projects/forgent-worktrees/release-check-chk-c-22634-1796397172317/packages/durable-file/rust)
   Compiling fgos-event-store v0.2.0 (/home/vantt/projects/forgent-worktrees/release-check-chk-c-22634-1796397172317/packages/event-store/rust)
   Compiling fgos-agent-context-engine v0.2.0 (/home/vantt/projects/forgent-worktrees/release-check-chk-c-22634-1796397172317/packages/agent-context-engine/rust)
warning: hiding a lifetime that's elided elsewhere is confusing
    --> packages/yaml-doc/third-party/arraydeque-0.5.1/src/lib.rs:1291:17
...
11432:     Running unittests src/lib.rs (/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps/fgos_agent_context_engine-61ef7a5a36f84a8a)
18440:   Doc-tests fgos_agent_context_engine
18446:   Doc-tests fgos_agent_protocol
18452:   Doc-tests fgos_agent_start_context
...
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests fgos_agent_start_context
error[E0463]: can't find crate for `fgos_agent_context_engine`
 --> packages/agent-start-context/rust/src/ace.rs:7:5
  |
7 | use fgos_agent_context_engine::set::EffectiveSet;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^ can't find crate

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0463`.
error: doctest failed, to rerun pass `-p fgos-agent-start-context --doc`

Caused by:
  process didn't exit successfully: `/home/vantt/.rustup/toolchains/1.99.0-x86_64-unknown-linux-gnu/bin/rustdoc --edition=2021 --crate-type lib --color auto --crate-name fgos_agent_start_context --test packages/agent-start-context/rust/src/lib.rs --test-run-directory /home/vantt/projects/forgent-worktrees/release-check-chk-c-22634-1796397172317/packages/agent-start-context/rust -L native=/home/van
note: test exited abnormally; to see the full output pass --no-capture to the harness.
```

Full rustdoc argv of the failing doc-test, one token per line:

```text


process
didn't
exit
successfully:
`/home/vantt/.rustup/toolchains/1.99.0-x86_64-unknown-linux-gnu/bin/rustdoc
--edition=2021
--crate-type
lib
--color
auto
--crate-name
fgos_agent_start_context
--test
packages/agent-start-context/rust/src/lib.rs
--test-run-directory
/home/vantt/projects/forgent-worktrees/release-check-chk-c-22634-1796397172317/packages/agent-start-context/rust
-L
native=/home/vantt/.cache/ort.pyke.io/dfbin/x86_64-unknown-linux-gnu/02aac0d3b4927026292088986d7a377c657c88761b1c068be217a67b35447678
-L
native=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/build/libsqlite3-sys-a4c9c959fe63e34e/out
-L
native=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/build/ring-a69b0a0a551652fe/out
-L
native=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/build/sqlite-vec-7adeb6614a3d6de0/out
--extern
fgos_agent_context_engine=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps/libfgos_agent_context_engine-4d9e8d155e7b601d.rlib
--extern
fgos_agent_start_context=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps/libfgos_agent_start_context-4b23bedfcbb2bfa8.rlib
--extern
fgos_yaml_doc=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps/libfgos_yaml_doc-01476e6a6aa1b896.rlib
--extern
serde=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps/libserde-c75da3dd7d0b5636.rlib
--extern
serde_json=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps/libserde_json-cc782788ed42e2e0.rlib
-L
dependency=/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/deps
-C
embed-bitcode=no
--check-cfg
'cfg(docsrs,test)'
--check-cfg
'cfg(feature,
values())'
--error-format
human`
(exit
status:
1)
```

## Ticket c-26359-1796400543184 (.fgos/runtime/head-tickets/lead-forgent-261204-0825-tier-8-3db8d/c-26359-1796400543184.log)

```text
10832:    Blocking waiting for file lock on build directory
19286:   Doc-tests fgos_agent_context_engine
19292:   Doc-tests fgos_agent_protocol
19298:   Doc-tests fgos_agent_start_context
19299:error[E0463]: can't find crate for `fgos_agent_context_engine`
19307:For more information about this error, try `rustc --explain E0463`.
```

## Shared target state seen at 2026-12-05T20:39:27+07:00

```text
-rw-rw-r-- 1 vantt vantt      2026 2026-12-05 20:37:09.611195267 +0700 fgos_agent_context_engine-082f79e204af9447.d
-rw-rw-r-- 1 vantt vantt      2219 2026-12-05 19:31:35.439943750 +0700 fgos_agent_context_engine-4d9e8d155e7b601d.d
-rwxrwxr-x 1 vantt vantt   8240560 2026-12-05 19:31:39.063002453 +0700 fgos_agent_context_engine-61ef7a5a36f84a8a
-rw-rw-r-- 1 vantt vantt      1625 2026-12-05 19:31:37.724980774 +0700 fgos_agent_context_engine-61ef7a5a36f84a8a.d
-rw-rw-r-- 1 vantt vantt      2219 2026-12-05 20:37:23.827428470 +0700 fgos_agent_context_engine-f6e374f5d2df1501.d
-rwxrwxr-x 1 vantt vantt  41912840 2026-12-05 19:31:39.462008918 +0700 fgos_agent_start_context-27bfa40d7d8edd1b
-rw-rw-r-- 1 vantt vantt      2042 2026-12-05 19:31:37.698216665 +0700 fgos_agent_start_context-27bfa40d7d8edd1b.d
-rw-rw-r-- 1 vantt vantt      2774 2026-12-05 20:37:24.392437738 +0700 fgos_agent_start_context-33bc5816fd01e408.d
-rw-rw-r-- 1 vantt vantt      2774 2026-12-05 19:31:36.347958462 +0700 fgos_agent_start_context-4b23bedfcbb2bfa8.d
-rw-rw-r-- 1 vantt vantt      2774 2026-12-05 20:37:09.955200910 +0700 fgos_agent_start_context-538c8bf3a2f48a3f.d
-rw-rw-r-- 1 vantt vantt  16084148 2026-12-05 20:37:10.206205028 +0700 libfgos_agent_context_engine-082f79e204af9447.rlib
-rw-rw-r-- 2 vantt vantt    426761 2026-12-05 20:37:09.860352844 +0700 libfgos_agent_context_engine-082f79e204af9447.rmeta
-rw-rw-r-- 1 vantt vantt  15796292 2026-12-05 19:31:37.156971570 +0700 libfgos_agent_context_engine-4d9e8d155e7b601d.rlib
-rw-rw-r-- 2 vantt vantt    488617 2026-12-05 19:31:36.301781893 +0700 libfgos_agent_context_engine-4d9e8d155e7b601d.rmeta
-rw-rw-r-- 1 vantt vantt  15789204 2026-12-05 20:37:24.808444562 +0700 libfgos_agent_context_engine-f6e374f5d2df1501.rlib
-rw-rw-r-- 2 vantt vantt    487814 2026-12-05 20:37:24.359264106 +0700 libfgos_agent_context_engine-f6e374f5d2df1501.rmeta
-rw-rw-r-- 1 vantt vantt   4417816 2026-12-05 20:37:24.847445202 +0700 libfgos_agent_start_context-33bc5816fd01e408.rlib
-rw-rw-r-- 2 vantt vantt    202665 2026-12-05 20:37:24.702389789 +0700 libfgos_agent_start_context-33bc5816fd01e408.rmeta
-rw-rw-r-- 1 vantt vantt   4422672 2026-12-05 19:31:37.151971489 +0700 libfgos_agent_start_context-4b23bedfcbb2bfa8.rlib
-rw-rw-r-- 2 vantt vantt    203467 2026-12-05 19:31:36.869229508 +0700 libfgos_agent_start_context-4b23bedfcbb2bfa8.rmeta
-rw-rw-r-- 1 vantt vantt   5596442 2026-12-05 20:37:10.320206898 +0700 libfgos_agent_start_context-538c8bf3a2f48a3f.rlib
-rw-rw-r-- 2 vantt vantt    204288 2026-12-05 20:37:10.185044139 +0700 libfgos_agent_start_context-538c8bf3a2f48a3f.rmeta
```
