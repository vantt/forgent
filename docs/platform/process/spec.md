# Process Facts And Control Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the single authority for "is this process tuple alive, dead or unknown" and for signalling a process by identity
Design status: Accepted
Implementation: Implemented (judge vectors, the crate, the domain primitives and the Node door)
Canonical: Yes
Owner: Process component (facts + control, L0)
Source: packages/process/rust (crate fgos-process); Node door src/native/door.mjs and thin client src/native/process-identity.mjs
Contracts: packages/process/contracts/
Provenance: First committed in 0e377d7b6 (2026-10-16)
Writer type: Human + agent coauthor
Canonical for: Whether a process tuple is alive, dead or unknown, and signalling or containing a process by identity
Use this when: Changing the judge table, boot id and start time reads, lock-holder scans or the domain primitives
Do not use this for: Which lock anyone holds, writer identity, or what to do with a holder or scanned process
Last reviewed: 2026-10-21
Related:
- docs/platform/holder-lock/spec.md
- docs/platform/run-supervisor/spec.md
- docs/platform/component-boundary.md
- docs/platform/identity/spec.md
- docs/platform/runner/spec.md
- plans/261016-1104-holder-lock-kernel-lock-foundation/plan.md
- plans/reports/design-261016-1238-lock-and-run-supervisor-foundation-v3-r6.md
- plans/reports/council-261021-1507-harden-t0-arbitration.md
```

## 1. Purpose

The process component is the lowest layer (L0) under every lock, supervisor and gate. It owns two things and nothing else:

- **Facts.** `judge(tuple, observer) → alive | dead | unknown` for a normalized process tuple `{host, bootId, pidNs, pid, startTime}`; the boot id, the start time and the pid namespace of a process; the list of processes holding a lock description; the CPU seconds (user plus system) of the caller's waited children, whose delta around one waited child is that child tree's CPU (`children_cpu_seconds`, unix; the `fgos coding test run` line's `cargoCpuSeconds`); and the read-only scan the stop-everything cutover uses.
- **Control.** Spawning with an explicit fd mapping, signalling a process by identity (never by bare pid), and the two domain primitives the predecessor rule of holder-lock needs: is a domain empty, kill a whole domain.

Facts are almost never on the lock decision path any more (the kernel decides); they serve binding a supervisor or gate to its process, the temporary hot path, display, and the `linux-gate` domain. Control knows nothing about a run, an envelope, a lock or a pane.

## 2. Ownership boundary

| Owns | Does not own |
|---|---|
| The judge table and its shared vectors ([contract](../../../packages/process/contracts/process-facts.judge.v1.json)) | Which lock anyone holds (holder-lock) |
| Boot id, start time, pid namespace of a process, read without spawning | Writer identity (Session Identity) |
| `lock_holders(dev, ino)` and the quiescence `scan` | Deciding what to do with a holder or a scanned process |
| `spawn_mapped`, `signal_by_identity`, `arm_parent_death_signal` (Linux: `PR_SET_PDEATHSIG(SIGKILL)` on the caller, refused when the visible parent changed while arming) | The other gate primitives (subreaper, a new PID namespace, the tty foreground group) and when a gate arms the death signal: the run supervisor |
| `domain_is_empty`, `domain_kill_all` for a declared domain | The attempt, envelope and lock that use the containment port (run supervisor); the port itself is section 10 |
| The OS-neutral `ProcessPlatform` trait and one driver per OS | mtime of anything; a boot time derived from a clock |

The reconcile planner runs in the host (`packages/execution/engine/src/planning/reconciliation.rs`); it starts no process and reads lock holders through the run supervisor's controller. The component-boundary entry is [Process Facts & Control (L0)](../component-boundary.md#4-current-high-level-components).

## 3. Facts: the judge table

The tuple is `{host, bootId, pidNs, pid, startTime}`. A record written before the tuple existed carries `processStartTime`; the adapter reads it as `startTime`. Rules are evaluated in order; the first that applies decides.

| Event | Result |
|---|---|
| Other host, or other pid namespace without a decisive anchor | unknown |
| Same host, recorded boot id differs from the running kernel's | dead |
| No pid in the record (missing, corrupt, not a positive integer) | unknown (the former Node judge answered `dead` here; a record without a pid proves nothing) |
| pid does not exist (`ESRCH`) | dead |
| pid exists in state `Z` or `X` in `/proc/<pid>/stat` | dead (`kill(pid, 0)` still succeeds for a zombie; the stat state decides) |
| pid exists, start time matches | alive |
| pid exists, start time differs (pid reused) | dead |
| Start time cannot be read (driver missing, permission, timeout) | unknown |

A process inside an attempt's PID namespace has no pid the host can read, and the reverse. The gate sets `FGOS_PIDNS_ANCHOR` (its own host tuple) for every process in the namespace; a record written inside carries `{pidNs, pid, startTime, anchor}`.

| Event | Result |
|---|---|
| Record pid namespace differs from the observer's, the record has an anchor, and the anchor is dead | dead (when a namespace's init dies the kernel has killed the whole namespace) |
| Record pid namespace differs; anchor alive, unknown or absent | unknown: hold (never judge a holder you cannot see dead) |
| The observer is not in the initial PID namespace and the record has no `pidNs` (an old `{pid, startTime}` record) | unknown: hold (an agent in a sandbox running `fgos` must not clean a host holder's record) |

Consequence: a holder inside an attempt that dies while holding a hot lock keeps it until the attempt ends (bounded by the hard ceiling), never for ever; a process inside a namespace never steals a host process's lock.

Authoritative boot id: Linux `/proc/sys/kernel/random/boot_id`; macOS `sysctl kern.bootsessionuuid`; Windows has no boot id and uses the process creation time (`FILETIME`), which does not repeat when a pid is reused. Boot is never inferred from a clock minus uptime, and mtime is never used. The reader never spawns, and a missing start time is `unknown`. Boot id and pid namespace are read once per process (`platform/linux.rs`); no fgOS process that judges ever unshares its pid namespace after it starts, so the cached values stay true.

Node does not judge. The Node payload's door (`src/native/process-identity.mjs` and the loader leaf `src/native/door.mjs`, (deleted after a28dd8a668)) is gone; repository tooling reaches the judge through `scripts/lib/native-door.mjs`, a thin client (`judge`, `observe`, `selfRecord`, `signalByIdentity`, `scan`) with no `/proc` read and no `process.kill`, over the combined native addon; the addon is the same crate cargo runs, so the vectors have one table and one runner. Calls are synchronous and never throw on a judgement: an unjudgeable record answers `unknown` (`judge`) or `unreadable` (`observe`), and a process that is gone answers `dead` or `absent`.

Two caller policies, both from the verdict and nothing else:

- **P1, reclaim only on `dead`.** `resolveHolderLiveness(record)` is the one adapter: `dead → 'dead'`, `alive | unknown → 'held'`. A record this observer cannot disprove is never reclaimed, cleaned or overwritten.
- **P2, signal only on `sent`.** `signalByIdentity(record, signal)` signals only while the process still matches the record, and answers `sent`, `identity-mismatch`, `identity-unknown`, `not-found`, `unsupported`, `denied` or `failed`. A caller counts a process as stopped only after it judges `dead`; `identity-mismatch` and `not-found` are re-judged, `identity-unknown` signals nothing, `unsupported` escalates to the next signal, `denied` and `failed` are errors. No site signals a bare pid.

`unknown` maps the same way everywhere: hold the record, signal nothing, and say what could not be read (the gateway refuses to stop with `gateway-stop-identity-unknown`, a lock fence refuses with `lock-fence-identity-unknown`).

Loader errors are named and fail closed, each with its next step: `process-door-unavailable` (the addon is missing, a symlink, of another target or ABI, or fails its digest; restage the active release with `fgctl init`) and `process-door-not-shipped` (this channel carries no addon, as the npm install does not: onboard the project with `fgctl init`). There is no JavaScript fallback.

Verification of the addon is per process: the loader hashes the `.node` file once per file identity (digest key of the manifest and addon, `dev`, `ino`, size, `mtimeNs`, `ctimeNs`), loads it lazily on the first door call, refuses a symlinked addon, and refuses a second, different file in one process (`git-addon-second-load`). Nothing is recorded across processes: `activation.json` has no addon field, and the cross-process verification of the original request stays open as a hand-off to the Host & Surface plan.

The Node budget is 60 lines of client; the Node judge, its `/proc` and `ps` readers and every private liveness copy are deleted. The internal host route that once answered a single pid is deleted too: no route answers a process question, and the exports of the door are the only Node surface.

### Machine facts

Two facts about the machine itself sit beside the memory, disk and load readers. Both follow one rule: a part that cannot be read is absent ("unknown"), never zero.

- **Pressure** (`machine_pressure`). For disk, memory and CPU each, the `some` line of the kernel's pressure accounting (`/proc/pressure/{io,memory,cpu}`): the mean percent of the last 300 seconds during which at least one task waited, and the total waited microseconds since boot. Two totals and the time between them give the exact mean of that time (`mean_pressure_percent`); a zero interval or a total that went backwards is unknown. Absent off Linux, when the kernel has the accounting off, and when a line does not parse.
- **Hardware** (`hardware`). Logical processors, CPU model, total memory, and the model and size of the whole disk holding a given path. Linux only; a filesystem without a block device of its own (for example btrfs or an overlay) has no disk part.

The process component only reads them. What a level of pressure means is supervision's (`machine_level`), and the files they are kept in are the run supervisor's (`machine_capacity`).

## 4. Control

- **Signal by identity.** Linux: `pidfd_open`, check the start time, `pidfd_send_signal`, so there is no pid-reuse window. Other platforms: the tuple is checked right before `kill`, and the remaining window is stated.
- **Spawn with an explicit fd mapping.** `spawn_mapped(request, fd_map)` closes every fd above 2 that is not in the map (`posix_spawn` on glibc Linux and macOS, `close_range` + gap cloexec on non-glibc Linux); a mapped fd is `dup2`'d in the child and is not `CLOEXEC` only there (holder-lock description rule 1). The leak test: a child spawned with `{3: fd}` has the inode at fd 3, a grandchild spawned without a map does not, and a child spawned with no map at all does not either.
- **Directory sweep.** `sweep::ProcSweeper` (trait `DirSweeper`) stops every process other than the caller and its parent whose executable or working directory is inside a directory, before the caller deletes it: it scans, signals each process by its recorded identity (SIGTERM, then SIGKILL after a grace window), and answers the pids still alive or with no readable identity. The scan is Linux-only; elsewhere it finds nothing and stops nothing. The worker home removal and the confinement cleanup use it.
- **Domain primitives.** `DomainWatch::kill_all(within)` takes the caller's wait bound for an empty domain (`linux-pgroup`, `macos-tree`; `linux-gate` and `windows-job` return at once), and the one-shot `domain_kill_all` waits the default 5 s. `domain_is_empty(domain) → Empty | NotEmpty | Unknown` and `domain_kill_all(domain) → Ok | Refused`. In this track only `linux-gate` is implemented: empty iff `judge(tuple) == dead` (the kernel kills and reaps every task of the namespace before its init becomes a zombie), and `kill_all` is `signal_by_identity(tuple, SIGKILL)`. `windows-job` is judged by the Windows domain functions of `windows_job.rs`; `macos-tree` by the `macos-tree` containment driver (group plus descendant scan, with a second scan after 500 ms when judged from the record alone). Each answers `Unknown` and `Refused` on the other platforms.

Public types carry no raw fd or `pid_t`: `ProcId(u32)`, `FdSlot(u32)`, with `#[cfg(unix)]` inside the driver.

## 5. OS-neutral port

`ProcessPlatform` (facts + control) has one driver per OS. Linux is complete. macOS and Windows are real drivers for the parts that have clear semantics: macOS reads the boot id through `sysctl`, scans running processes through `libproc` (`proc_listallpids`, `proc_pidinfo`, `proc_pidpath`) and `sysctl` `KERN_PROCARGS2`, and lists `lock_holders` through `libproc` (`proc_listallpids`, `PROC_PIDLISTFDS`, then `PROC_PIDFDVNODEPATHINFO` per vnode descriptor: a description holds a `flock` while the `FHASLOCK` bit (`0x4000`) is set in its open flags, measured on `macos-latest` in run 50479201721 of `holder-lock-cross-platform.yml`: the holder shows `0x4001`, a `LOCK_NB` contender that was refused shows `0x1`, a `fork`ed copy of the holder's description shows `0x4001` in both pids, and a lock released by `LOCK_UN` shows the bit clear; a process of another user, or one that exited mid-read, reads as "does not hold", as on Linux); Windows uses the creation time in place of a boot id, scans processes through Toolhelp snapshots and per-handle reads (`effective_uid` as a 32-bit SID digest, `environ` unread), and reports `lock_holders` as `Unlistable`. `cargo check` for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` is part of the crate's acceptance.

The containment port (`create`, `spawn_in`, `is_empty`, `kill_all`, `guarantee`) with the Linux `bwrap-pidns` and `linux-pgroup` drivers, the Windows `windows-job` driver and the macOS `macos-tree` driver is specified in section 10; the holder-lock track shipped only the two domain primitives above. Measured levels, for the record: Linux kernel (PID namespace when a user namespace is available, else best-effort process group), Windows kernel (Job Object, asynchronous kill, hence the predecessor rule), macOS best-effort (a `setsid` + double-fork escapee survives a group kill, measured on macOS 26.6).

## 6. Quiescence scan

`scan(filter) → Vec<ProcView{effective_uid, pid, tuple, exe, cmdline, cwd, env_subset, unreadable}>` reads `/proc/*/{status,exe,cwd,cmdline,environ}` on Linux, `libproc` (`proc_listallpids`, `proc_pidinfo`, `proc_pidpath`) plus `sysctl` `KERN_PROCARGS2` on macOS, and Toolhelp snapshots plus per-handle reads on Windows (`environ` is not read on Windows, and macOS marks `environ` unreadable when a protected binary hides its environment block). An entry or field that cannot be read (permission, vanished) stays in the scan with the failed read named in `unreadable`, never skipped silently, because the stop-everything check must not report clean on a partial view. On Linux, a live same-user process whose argv is still empty after the settle window (`read_settled`) while its image is readable counts the same way, with reason `argv empty (still starting?)`, never as "not fgOS"; an empty argv with no readable image is a zombie or kernel thread and is not counted. The route `fgos internal quiesce-scan` exposes it ([holder-lock spec, section 10](../holder-lock/spec.md#10-internal-routes)) on Linux and Windows (macOS still answers `unavailable` at that route until enabled there); on platforms without a scan, the answer is `unavailable` and a person confirms that no fgOS process is left.

## 7. Known limits

- A start time that cannot be read is `unknown`, so a holder whose process entry is hidden (another user, a hardened `/proc` mount, or a cross-user `PROC_PIDTBSDINFO` / handle refusal) is held, never cleaned; in `scan`, such a process stays in the list with `tuple: None` and the failed read named in `unreadable` (on macOS, `PROC_PIDT_SHORTBSDINFO` still supplies `effective_uid` across users).
- The Windows driver cannot list lock holders; diagnostics there say `unlistable`. macOS lists the holders among the caller's own processes.
- Without a user namespace the Linux containment level is best-effort; that is reported by the run supervisor's doctor check, not here.
- The Observe store lock reader remains outside this crate until its owner moves; the run supervisor (`gate/unix.rs`, `supervise/terminal.rs`) no longer parses `/proc` itself. The Identity process-tree adapter reads through `facts::relation_of` (`Relation` carries `session`, `tty_nr` and `tty_foreground_group`).

## 8. Lịch sử quyết định

- **2026-10-15 — Thiết kế nền bản 3: facts rời khỏi đường quyết định lock.** Kernel lock quyết ai giữ; facts chỉ còn cho binding supervisor/gate, fast path nóng tạm thời và hiển thị. Tuple chuẩn `{host, bootId, pidNs, pid, startTime}`; boot id từ nguồn có thẩm quyền, không từ đồng hồ, không mtime. Design r6 §5.1.
- **2026-10-16 — Phản biện vòng 1 (gemini R3-3): zombie và record thiếu pid.** `kill(pid, 0)` thành công với zombie nên zombie bị coi là sống; record thiếu pid bị `process-identity.mjs` coi là chết. Sửa: trạng thái `Z`/`X` → dead; thiếu pid → unknown (giữ). Design §14 vòng 1.
- **2026-10-16 — Phản biện vòng 2 (Argon R4-1) và vòng 3 (kongming N3, N4): PID namespace.** pid trong namespace không có nghĩa với host; gate đặt `FGOS_PIDNS_ANCHOR`, record trong namespace mang anchor; anchor chết → dead, còn lại → unknown; người phán ngoài init namespace gặp record không `pidNs` → unknown (agent trong sandbox không dọn record của holder host). "Miền rỗng" của attempt là `judge(gate) == dead`, quét inode namespace chỉ để chẩn đoán. Design §5.1, §14.
- **2026-10-16 — Plan 4.2 (Lead decisions on the Process Facts leaf boundary and the domain-control consumer boundary): phạm vi của crate trong track này.** Không có primitive cho gate (subreaper, PDEATHSIG, PID namespace, tty) vì 4.2 không có consumer; chỉ hai primitive miền `domain_is_empty`/`domain_kill_all` với `linux-gate` cài thật, `windows-job`/`macos-tree` trả `Unknown`/`Refused` tới khi driver tương ứng có. Leaf Node `process-identity.mjs` đọc cùng vector, `resolveHolderLiveness` thành adapter của `judge`, thêm `pidExists` để các phase cutover thay mọi bản chép `isPidAlive` (leaf và `pidExists` đã bị thay thế bởi mục 2026-10-21 bên dưới). [Plan](../../../plans/261016-1104-holder-lock-kernel-lock-foundation/plan.md).
- **2026-10-19 — `arm_parent_death_signal` và đọc `/proc/locks` tới EOF.** Primitive PDEATHSIG cho gate terminal nằm ở crate này (gate gọi trước HELLO; run supervisor đóng cửa sổ monitor chết trước khi cài, xem [run-supervisor spec](../run-supervisor/spec.md) mục 16). `lock_table_entries` đọc hết một seq_file mở tới EOF thay vì một prefix: bảng không atomic, nên vắng mặt vẫn chỉ là lý do chạy probe shared-lock, không phải bằng chứng đã nhả.
- **2026-10-21 — T0 hội đồng: Node vào cửa in-process, bỏ leaf và route.** Thay thế mục **2026-10-16 — Plan 4.2 (Lead decisions on the Process Facts leaf boundary and the domain-control consumer boundary)** ở trên theo tên: leaf Node `process-identity.mjs` đọc cùng vector và `pidExists` bị gỡ; Node không còn phán, chỉ gọi judge Rust qua cửa `src/native/door.mjs` (deleted after a28dd8a668) (client mỏng sáu export), route nội bộ quan sát một pid bị xoá, các bản `isPidAlive`/`kill(pid, 0)` và `signalByIdentity` thứ hai của lock fence bị xoá. Chính sách P1 (chỉ thu hồi khi `dead`) và P2 (chỉ coi là dừng khi đã `sent` rồi judge `dead`); `unknown` luôn là giữ. Xác minh addon giữ theo từng process (không thêm trường `activation.json`, không kênh npm: chỉ `fgctl init` được hỗ trợ), theo quyết định của anh ngày 2026-10-21 (12:05, 17:43). Containment: `linux-pgroup` không đặt subreaper lên caller, `is_empty` trả `unknown` khi bất kỳ thành viên nào không phán hoặc không đọc được. Phân xử, [plan](../../../plans/261021-1547-harden-t0-process-facts-door/plan.md).
- **2026-10-22 — Hội đồng containment theo thao tác: sửa trong hình dạng hiện có.** Port không thêm thao tác. `control::exit_descriptor` (pidfd) chuyển từ holder-lock xuống crate này để Git và holder-lock dùng chung một bản; marker môi trường của lượt chạy được theo dõi (`containment::WATCH_ENV`, `watch_token`) cũng chuyển xuống đây. `environment_marked` trả rỗng ngoài Linux, nên `macos-tree` không theo dõi được escapee. Domain theo thao tác (anchor pid-1) đã thiết kế nhưng hoãn tới khi có điều kiện kích hoạt. Phân xử, [plan](../../../plans/261022-1335-opc-phase-a-containment-fixes/plan.md).
- **2026-10-22 — HARDEN T1 phase 6: adapter process-tree của Identity đọc qua crate này.** `Relation` thêm `session` và `tty_nr` (trường 6 và 7 của `/proc/<pid>/stat`, cùng một parser `parse_stat`); `proc_tree.rs` của `fgos-identity` bỏ parser riêng và gọi `facts::relation_of`. Còn lại ngoài crate: Observe store lock reader và hai parser của run supervisor (T3, T4).
- **2026-11-06 — `Relation` thêm `tty_foreground_group`.** Trường 8 (`tpgid`) của `/proc/<pid>/stat`, cùng parser `parse_stat`; macOS đọc `e_tpgid`. Run supervisor ghi nó vào `supervisor.log` khi một `send` thấy agent không còn giữ foreground của pane, để lần lỗi sau có bằng chứng ai đã lấy terminal.
- **2026-11-24 — Cửa "run a bounded child and find a program on the search path": gom bản sao tra PATH và dò version, phân loại lại phần còn lại.** Các tra cứu search-path trong `detect.rs`, `init.rs`, git `driver.rs`, `attempt_step.rs` và `windows_spawn.rs` chuyển sang `resolve_program` ở `2855f7ecb`; dò version codex trong mailbox `version.rs` chuyển sang `run_bounded_command` ở `ce90c714f`; SHA cuối còn giữ các bản cũ là `40d148843`. Các file chỉ canh một child sống lâu do chính nó khởi chạy (`try_wait` trên service, supervisor hay child được containment) hoặc nằm trong crate của cửa nay là `allowed` kèm count đo được, vì canh child sống lâu nằm ngoài cửa này; `init.rs` chỉ kiểm tra thư mục launcher có trong PATH, không tra chương trình. Còn ba nợ có tên: `packages/git/rust/src/driver.rs` (cần hook containment và giới hạn output), `packages/mailbox/rust/adapters/src/nudge.rs` (cần spawn đóng descriptor), `packages/run-supervisor/rust/src/steps.rs` (cần Job Object do caller sở hữu và giới hạn output); cả ba gỡ khi một phần mở rộng `spawn.rs` (containment do caller sở hữu, giới hạn output, đóng descriptor) được owner chọn làm tính năng. Báo cáo dừng: `plans/261121-2110-component-authority-doors/reports/unit-261124-1035-p12b-bounded-child-stop.md`.

## 9. Related files

| Relationship | File |
|---|---|
| defines (judge vectors) | [process-facts.judge.v1.json](../../../packages/process/contracts/process-facts.judge.v1.json) |
| consumed by | [holder-lock/spec.md](../holder-lock/spec.md) |
| sibling L0/L1 authority | [identity/spec.md](../identity/spec.md) |
| boundary | [component-boundary.md](../component-boundary.md) |
| Node door and its callers | [native-door.mjs](../../../scripts/lib/native-door.mjs), [runner spec](../runner/spec.md) |
| plan | [plan.md](../../../plans/261016-1104-holder-lock-kernel-lock-foundation/plan.md) |
| design and evidence | design r6 |

## 10. Containment port

Added by the run supervisor ([run-supervisor spec](../run-supervisor/spec.md)); source `packages/process/rust/src/containment/`, [contract](../../../packages/process/contracts/containment.port.v1.json). The port is an OS-neutral process domain per attempt that can be proven empty. L0: it knows no attempt beyond the id that names a domain, and no envelope, lock or pane. The supervisor never calls bwrap, a Job Object or a process group directly.

| Operation | Meaning |
|---|---|
| `create(attemptId) -> domain` | A domain with no process yet |
| `spawn_in(domain, spec) -> root tuple` | Start the gate inside the domain with an explicit fd map (`spawn_mapped`, every other fd from 3 up is closed) and an exact environment; the domain id is complete afterwards. The id is identical to the `domainId` of the holder-lock predecessor record, so it can be declared as is |
| `is_empty(domain) -> empty \| not-empty \| unknown` | The OS's real state; a caller never treats `unknown` as empty |
| `kill_all(domain, graceMs) -> ok \| refused` | SIGTERM (or job terminate), then SIGKILL after `graceMs` (0 means at once), then wait for empty; `refused` when the driver cannot act (identity mismatch, unsupported) |
| `guarantee() -> {driver, level, escapes}` | `kernel`, `best-effort` or `unsupported`, with the named escape routes the doctor prints |

2026-10-24: contained children start without forking the caller: every driver's `spawn_in` on unix goes through `mapped::spawn_mapped` (`posix_spawn` on Linux with glibc, the bwrap `--info-fd` slot and the caller's stdio files as its file actions, `POSIX_SPAWN_SETSID` for the session the `linux-pgroup` gate leads), so its cost no longer grows with the caller's memory; macOS and other non-glibc unix take the same door's `Command` fallback, which still forks.

2026-11-14: a pid read right after `spawn` returns may still be inside `exec`: Rust's spawn (posix_spawn / vfork-style clone) returns once the child has left the parent's image but before the new image publishes itself, so `/proc/<pid>` can show an empty argv or environ, or still the parent's argv, environ, comm and exe. The facts door settles what it can tell apart (an empty argv or environ of a process whose exe is readable is reread for up to 250 ms, `read_settled`), but a parent image cannot be told from a real process of that name. A caller that needs the new image's identity therefore waits for a handshake from it (a first output line, a marker, a ready file) before it reads the process. Three cases, all seen as intermittent CI reds: the empty argv (quiesce scan, 2d4c066a0), the empty environ (mailbox nudge, 06543c0c0) and the parent image (identity `omp` head tests, which now read their shell's first line before resolving it).

2026-11-13: bwrap's `--info-fd` report goes into an unnamed `O_TMPFILE` in the system temp directory (not a `memfd`: fsnotify does not fire on a memfd), never a pipe. bwrap writes the report before it releases the namespace's init, and a write to a pipe nobody reads (the caller was killed in the few milliseconds before the report) kills bwrap with SIGPIPE there; the init then waits for that release for good, a stranded `bwrap ... -- git ...` that no tuple names, with or without `--die-with-parent`. With a file the write cannot fail, the namespace starts and `direct` mode's rule holds: it outlives its caller. The driver reads the file by position until the pid parses and reads bwrap's exit from the child handle, so bwrap ending first is still `bwrap ended without reporting a gate pid`.

Driver selection: Linux uses `bwrap-pidns` when bwrap with user and PID namespaces works (probed once per process and path), else `linux-pgroup`; Windows `windows-job`; macOS `macos-tree`; anything else `unsupported-platform`. Port errors have stable names: `unsupported-platform`, `driver-unavailable`, `spawn-failed`, `namespace-unavailable`, `invalid-bwrap-prefix`, `io`.

| Driver | Mechanism | `is_empty` | Level | Named escapes |
|---|---|---|---|---|
| `bwrap-pidns` (Linux) | `bwrap --unshare-pid --as-pid-1 --proc /proc`; the gate is pid 1 of the namespace. `--die-with-parent` only in terminal mode, refused in direct mode | `judge(gate host tuple) == dead`: the kernel kills and reaps every task of the namespace before its init becomes a zombie. No `ns/pid` inode scan (doctor diagnostics only) | `kernel` | Processes created by a daemon outside the namespace on the agent's request (herdr, systemd, docker) |
| `linux-pgroup` (Linux, no user namespace) | Own session and process group for the gate; `kill_all` is `killpg` by identity of the root plus a descendant scan. The driver sets no subreaper on its caller (the run supervisor owns that, section 2) | `judge(root) == dead`, no process in the `/proc` row scan of the group, and no descendant seen by an earlier scan still alive. `unknown`, never `empty`, when any seen or listed member cannot be judged or read, or the table cannot be listed | `best-effort` | `setsid` descendants leave the group; a group scan after the leader died can meet a reused pgid; daemons outside the domain |
| `windows-job` | A named Job Object (`KILL_ON_JOB_CLOSE`, no breakaway); the gate is a member from its first instruction. The job functions belong to the Windows domain code of this crate (`windows_job.rs`) | The job view and contender view of the predecessor contract; never `ActiveProcesses == 0` alone, never an unopenable job read as empty | `kernel` | Processes created outside the job by a service or COM server on the agent's request |
| `macos-tree` (`pgroup-tree`) | Own session and group for the agent; `killpg` plus a scan of the descendant tree (`proc_listchildpids`) | No process in the group and none in the scanned tree; judged from the record alone, a second scan runs after 500 ms | `best-effort` | `setsid` plus a double fork reparents a descendant to launchd, out of the group and the tree (measured: it survives `killpg`); a group or tree scan after the root died can meet a reused pgid; launchd or XPC services |

**Guarantee level.** `kernel` means the OS itself keeps the domain: a PID namespace, a Job Object. `best-effort` means the driver finds and kills what it can see; on a best-effort platform a free attempt lock does not prove that no writer remains, so adopt waits and scans again, and the attempt's binding records the level. No platform is refused for being best-effort; the level is said out loud (doctor `process-containment`, `fgos run --json`, `dispatch inspect`).

**Escapes stated explicitly** (beyond the table):

1. *Reused pgid.* On `macos-tree` and on `linux-pgroup` (best-effort), a pgid scan made after the leader died can meet a pgid the kernel has since given to an unrelated group. The drivers signal a group only while the leader still matches its recorded identity and otherwise fall back to the descendant list gathered earlier; a window remains where a scan after the leader's death cannot tell a stranger's group from the domain's.
2. *Environment marker (`linux-pgroup`, 2026-10-20, phase 07 unit 22, owner decision).* `containment::environment_marked(name, value)` lists the live processes of the user whose environment carries `name=value`. A borrower that must not report plain success past a `setsid` or double-fork escapee (Git spec section 15 E4) plants a per-run value in the borrowed child's environment and asks this function after its own cleanup; descendants inherit the value through every reparenting, so the answer does not depend on the group, the session or the parent chain. It is a best-effort observation: a descendant that clears its environment, or another user's process, is not found. It never kills, and it does not change `is_empty`, which stays judged from the record alone.
3. *Windows kill wait.* `kill_all` on `windows-job` terminates the job at once and ignores `graceMs` (Windows has no polite stop for a tree), then waits a fixed 5 seconds (`EMPTY_WAIT` in `containment/windows.rs`) for the job to be empty; if it is not, the answer is `refused`. Open: this bound is separate from the lock layer's fixed 2000 ms kill wait.

Domain primitives of section 4 are what the port uses underneath: `linux-gate` and `windows-job` and `macos-tree` records are judged by `domain_is_empty` / `domain_kill_all` or their watchers; `linux-pgroup` is a `domainKind` of the predecessor record.

- **2026-10-18 — Fast-exit containment:** Successful spawn remains successful when the child exits before identity capture. Linux process-group and macOS tree roots retain an unreaped child's start time, including zombies; group members still determine emptiness. A bwrap `child-pid` reported under `--unshare-pid --as-pid-1` names namespace init: if already absent, its `linux-gate` tuple carries reserved start time `exited-before-identity`, an empty-domain tombstone whose kill is a no-op (including record-only checks); the monitor still yields the actual exit status. Missing namespace reports remain `namespace-unavailable`, and unreadable identity is never evidence of emptiness.

2026-10-20 (Git phase 06 unit 12): `facts::file_users(device, inode)` is a read-only Linux diagnostic snapshot over the existing `/proc` pid enumeration and descriptor inode matching. It returns visible users' rechecked process identities and executable paths, including descriptors without advisory kernel locks; unsupported platforms return unavailable. Hidden/unreadable processes are omitted. Descriptor reuse and concurrent close/open remain possible: the snapshot never grants ownership or proves quiescence, and no file is moved or signalled by this primitive. Process knows no Git paths or lock policy.
