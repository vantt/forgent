# Phase 2 report: mailbox, execution-engine and run-supervisor on macOS

Proof: scratch workflow on a macOS runner (`macos-latest`, `cargo test --locked --no-fail-fast -p fgos-mailbox
-p fgos-execution-engine -p fgos-run-supervisor -p fgos-process -p fgos-identity`, after
`cargo build -p fgos --bin fgos`), run on the final tree, with `TMPDIR=/private/tmp` like `cross-os-macos`:

| run | tree | result |
|---|---|---|
| 50588293222 | final tree (rebased on main 21c17bb875) | green |
| 50587516204, 50587528565 | the same fixes before the rebase (push and dispatch) | green, green |

Earlier reds that the fixes below cleared: 50577673367 (first look: 4 + 66 + 48 failing tests), 50581221179,
50584462869 and 50585028456 (down to 15, 0 and 3).

## Crates now green on macOS (for phase 4 to take off the exclusion list)

- `fgos-mailbox`
- `fgos-execution-engine`
- `fgos-run-supervisor`

`fgos-process` and `fgos-identity` (already in the macOS leg) were touched and stay green there (same runs).
Phase 4 note: two run-supervisor tests (`a_real_git_status_ticket_read...`, `a_forwarded_raise...`) read the `fgos`
host binary from `target/debug/fgos`, so the macOS leg must compile it (`cargo b -p fgos --bin fgos`, the debug profile)
before `cargo test`. The leg excludes `fgos` today, so nothing else produces it, and without it those two tests answer
that the host must be compiled first.

## Causes and fixes (one commit each)

Counts are the failing tests of the first run (50577673367).

| crate | tests | cause | fix |
|---|---|---|---|
| fgos-mailbox | ~50 | Hook facts (shell, head executables, step bound) are measured on Linux and the product uses them only there, so every drain, caller check and nudge test ran "untested" on macOS | `TestedClis` is now judged by a caller-named instance where a verb takes one (`send_with`, `renudge_with`, `nudge_remote_with`; `send`, `renudge`, `nudge_remote` keep their signatures and use the embedded contract). The tests build the contract "as measured here" (`common::tested_here`). Product behaviour on macOS is unchanged: still quiet as untested |
| fgos-mailbox | 5 | tests listed children through `/proc`, used GNU-only start-time arithmetic, assumed `/bin/sh` is the executable macOS reports (it reports `/bin/bash`), and read a socket write after the writer closed (macOS drops it; `SO_RCVTIMEO` then fails with EINVAL) | children from `facts::relations()`, one tick later from the platform's own text form, `/bin/dash` as the hook shell where `/bin/sh` is bash, a reader already accepting before the write |
| fgos-process | (enables 46 + mailbox) | macOS had no free-memory fact, no disk space, no process-table pass (`relations`), no open-file users, no command name | `memory_available_bytes` (Mach VM statistics), `disk_space` (statvfs, shared with Linux), `relations`, `file_users`, `command_name_of` on macOS; `start_ticks_of` converts `sec.usec` to the ticks a `Relation` carries |
| fgos-identity | 3 (via run-supervisor and mailbox) | on macOS the process tree reported no parent (`SessionOnlyTree`), so "does the caller run under the head" and "is the head the gate's direct child" were always false | macOS uses the same `FactsTree` as Linux |
| fgos-run-supervisor | 29+20+10 | no peer pid on a unix socket (`peer_pid` returned `None` off Linux), so every head request was closed | `LOCAL_PEERPID` on macOS |
| fgos-run-supervisor | 6 | a dead runner's session members were matched by the Linux tick form of the start time | `start_ticks_of` |
| fgos-run-supervisor | 8 | tests used `flock(1)`, `setsid(1)` and GNU `date -d`, none of which macOS has; the envelope vector names `linux-pgroup` where macOS names `macos-tree` | `perl` `flock` and `setsid`, `civil_time` for instants, the platform's own containment name |
| fgos-run-supervisor | 1 | no free-memory fact (see fgos-process) | fgos-process fix |
| fgos-execution-engine | 1 | a herdr socket directory `/tmp` and a home under `/private/tmp` were compared by spelling | compare real paths (`/tmp` is a link on macOS) |
| fgos-execution-engine | 1 | fixture root `/tmp/...` against the real path `/private/tmp/...` in a refusal text | the test resolves the root's real path before scrubbing |
| fgos-execution-engine | 2 | the stub supervisor read `/proc/self/fd/3` | `fcntl.F_GETPATH` where `/proc` is absent |
| fgos-execution-engine | 1 | a recorded case holds `a2.md` and `A2.md`, which one directory cannot hold on case-insensitive APFS | on such a filesystem both sides leave out the colliding pair and compare every other entry; Linux compares all |
| fgos-execution-engine | 1 (flaky on a slow runner) | the handover bound (a quarter of the kill wait) counted a cold Python start | bound = measured interpreter start + the same quarter |

Nothing was skipped or weakened: every test that failed runs and passes on macOS, and Linux still runs every case.

## Not done / watch

- The tiebreak cases of the case-insensitive filesystem are proven on Linux only (the pair cannot exist on APFS).
- Hook facts for macOS are not measured. Mailbox hooks and nudges stay quiet-as-untested on macOS in the product;
  measuring them is a separate piece of work.
- `fgos-identity` and `fgos-process` are outside this phase's footprint but are the owners of two causes; each is its
  own commit.
