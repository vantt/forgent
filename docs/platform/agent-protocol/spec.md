# Agent Protocol Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the pure per-CLI adapters that read what an agent CLI showed and name what happened, for the run supervisor
Design status: Accepted
Implementation: Built (direct and terminal adapters for claude, codex, agy, pi, omp)
Canonical: Yes
Owner: Agent-protocol component (L3)
Source: packages/agent-protocol/rust (crate fgos-agent-protocol)
Contracts: packages/agent-protocol/contracts/
Provenance: First committed in ea9584116 (2026-10-18)
Writer type: Human + agent coauthor
Canonical for: The pure per-CLI adapters that read what an agent CLI showed and name what happened, for the run supervisor
Use this when: Adding or changing an adapter for claude, codex, agy, pi or omp, or checking what an adapter may and may not decide
Do not use this for: Launching, supervising or retrying a run, picking a model or opening a terminal pane; those belong to the run supervisor, terminal control and the runner
Last reviewed: 2026-10-24
Related:
- docs/platform/run-supervisor/spec.md
- docs/platform/terminal-control/spec.md
- docs/platform/component-boundary.md
- docs/platform/runner/spec.md
- plans/261016-1351-run-supervisor-rust-core-direct-mode/plan.md
- plans/261016-1351-terminal-mode-and-launcher-identity/plan.md
- plans/reports/design-261016-1238-lock-and-run-supervisor-foundation-v3-r6.md
```

## 1. Purpose

An adapter is a pure state machine for one agent CLI in one launch mode. It reads what the agent left behind (a capture tail, an exit, an outbox listing) and names the result. It never opens a tab, picks a model, changes a timeout or decides a retry. It has no dependency on terminal-control, on a lock or on an attempt; the run supervisor wires it.

## 2. Ownership boundary

| Owns | Does not own |
|---|---|
| The named results (section 4) | Argv, model or executor choice (Execution Core; `resolveExecutorCommand` in `src/runner/dispatch/transport.mjs` builds argv from the executor configuration) (retired; last at `85760c6f2`) |
| Reading the outbox: which `result-<N>.json` is the newest and complete (sections 4, 5.1) | Stdin policy (the gate opens stdin from the envelope's `launch.stdinPolicy`; section 6) |
| The activity signal the idle timer counts (section 7) | Timeouts, deadlines, retry, fallback (supervisor, controller); judging the work (Run Result Evaluator) |
| One fixture file of real screen or output tails per CLI and mode | Terminal screens and keys (terminal-control: the supervisor wires `AgentIo` to it) |

## 3. The IO gate

The contract ([agent-protocol.v1.json](../../../packages/agent-protocol/contracts/agent-protocol.v1.json)) gives each adapter one port, `AgentIo`:

| Operation | Meaning | Modes |
|---|---|---|
| `send(text?, keys?, submit)` | Put input in front of the agent | terminal only; in direct mode it answers `Unsupported` |
| `screen()` | The visible screen of the pane | terminal |
| `inspect()` | The screen detector's verdict (`state`, `visible_blocker`, `visible_idle`, `visible_working`, whether a rule matched, the prompt text) | terminal |
| `now_ms()`, `pause(ms)` | The clock and the only way time passes: the supervisor keeps its own watch (deadlines, cancel, carrier) running inside `pause`, and a test drives a virtual clock. Every wait in an adapter goes through `pause`, outbox reads included (the stability wait of a result file), so a stop request cuts it short | terminal |

In direct mode the adapter needs no port at all: the gate gave the brief to the agent at spawn (argv or stdin file) and owns its IO, and the supervisor passes the capture tail, the exit and the outbox listing to the adapter as plain values.

## 4. Named results

| Result | Meaning | Mode |
|---|---|---|
| `completed(resultPath)` | The agent finished and `outbox/result-<N>.json` exists (the newest by number) | both |
| `blocked(reason)` with `login`, `trust-dialog`, `usage-limit`, `provider-error` | The CLI waits for something only a person can do, its quota is used up, or its provider refused the round with an HTTP error (`provider-error`, for example a 404 for the model). `usage-limit` is named in both modes by the same anchored wording rule (below) | both |
| `needs-human` | The agent asked a question only a person can answer | both |
| `exited(code)` | The process exited without a result file | direct |
| `ready` | The CLI shows an empty prompt and can take the brief | terminal |
| `delivered` | The brief is confirmed submitted: the CLI shows it working **and** its composer no longer holds the brief (or it keeps working for 8 s, longer than a paste takes to be ingested), or its composer is empty **and** the brief is echoed in the conversation, or a complete result already exists. A changed screen, or one look at `working` while the TUI takes in the paste, is not proof | terminal |
| `delivery-unknown` | Delivery could not be confirmed, or the prompt never became ready. Nothing is resent blind | terminal |

Rules for direct mode, as implemented:

1. A result file wins over everything else: `completed`, whatever the tail says (a wording quoted inside the agent's own output is not a block).
2. Without a result file the **final words** decide: only the last 5 non-empty lines of the capture are examined (`TAIL_LINES`). A login or quota wording far up a long capture is not a block.
3. Login wordings (for example `oauth refresh failed`, `invalid_grant`, `run /login`, `not logged in`, an API key reported missing, invalid or expired) give `blocked(login)`. Quota wordings (`you've hit your usage limit`, `usage limit has been reached`, `individual quota reached`) give `blocked(usage-limit)`. The wordings are the ones a live round needs, read on the stderr capture. An anchored `<api> api error (429)` line is a quota wording too.
4. A json-mode CLI writes its provider's refusal as an event on stdout: when the stdout tail, read from the newest line back, yields a pi-family event (`message_end`, `turn_end`, or `agent_end`'s last message) with `stopReason: error` (events whose message carries no `stopReason`, such as `agent_settled` or `auto_retry_end`, are skipped, and a newer message with any other `stopReason` stops the walk), an `errorStatus` of 429 or an `errorMessage` whose error body has `"status": "RESOURCE_EXHAUSTED"` gives `blocked(usage-limit)`, and an `errorStatus` of any other 4xx or 5xx except 401 and 403 gives `blocked(provider-error)`. 401 and 403 are a login, named only by a login wording. A pi or OpenRouter 402 (`errorStatus` 402) or an out-of-credits `errorMessage` is a quota wording too and gives `blocked(usage-limit)`, read from that error event on stdout or from stderr.
5. Otherwise `exited(code)`.

The same wording rule holds in both modes and on every path that judges a stop:

- A wording joins the matchers only with a recorded vector (a real capture under `packages/agent-protocol/contracts/fixtures/`) that shows it.
- On a terminal screen, login and quota wordings match from the **start of the line**, after an optional `error` (login also `warning` or `fatal`) label. The screen also carries the agent's own text, so a wording in the middle of a sentence is not the CLI speaking. Direct mode reads the last 5 capture lines (`TAIL_LINES`) and matches a login wording anywhere on one of them (a glog line carries it mid-line); quota is anchored in both.
- A provider's API error on a terminal screen (omp: `✘ Cloud Code Assist API error (404): {...`) is a line that starts, after a marker symbol and an `error` label, with at most four words naming the API and then `api error (<status>)`, the status 4xx or 5xx other than 401, 403 and 429; it gives `blocked(provider-error)`. A 429 on that same line gives `blocked(usage-limit)`. An agent's sentence that mentions such an error is not the CLI speaking.
- The line that ends omp's retries (`Error: Retry failed after <n> attempts: <why>`) is the CLI saying it gave up, and is read with the same anchoring. When `<why>` starts `Provider requested <ms> wait, exceeds retry.maxDelayMs`, the provider asked for a longer pause than omp will wait, so it gives `blocked(usage-limit)`; a give-up whose `<why>` is an `api error (429)` is a usage limit too; any other give-up gives `blocked(provider-error)`. A retry still in progress shows the agent working, which stops no one. Both reasons settle as `provider-limit`, so the seat walk moves to the next account or candidate at once, instead of at the seat's timeout.
- A provider wait longer than the CLI's `retry.maxDelayMs` is treated as a usage limit and the seat walks on. That also covers a short rate limit whose requested wait sits just above the cap, not only exhausted quota: the line names the wait, never the cause, and the account is quarantined for the default quota window.
- The terminal paths that already know the agent stopped use one rule: the detector said `blocked` (at the ready gate or after delivery), or the screen is idle after delivery. All three call the same classification (trust dialog, login, quota, then provider API error). The screen-only checks that run before any stop is known (start banner, the ready gate's own screen look, the unruled wait) skip quota and provider API errors, so such text left in scrollback never stops a launch.

The provider's own signal is a separate pure read, never a verdict: `provider_signal(lines)` (`direct/mod.rs`), exposed as `Direct::provider_signal(stderr_tail, stdout_tail)` (the same 5-line tails and last-event rule as `classify`, the last event's `errorStatus` winning for `status`) and `Terminal::stop_signal(screen)` (the same bottom-12 window as the stop reading). It returns `None` when no field is found, else any of `status` (an `api error (<n>)` or `errorStatus`, 100-599), `statusWord` (the error body's `"status"`, `[A-Z_]{1,64}`), `requestedWaitMs` (`provider requested <n>ms wait`) and `resetHint` (a `resets in <dur>` or `try again at <h:mm am|pm>` phrase, at most 80 characters), newest line first. A working pane is never judged and a quoted sentence still matches nothing, because the reason is decided by the anchored rules above; the signal only adds facts to a stop already named.

`trust-dialog` and `needs-human` exist in the contract; the direct adapters have no output pattern for them (they belong to the interactive prompt). Only the terminal adapters return them (section 5.1). 

Receipt reasons the protocol renders (`TerminalOutcome::receipt_reason` and the `REASON_*` constants in `packages/agent-protocol/rust/src/terminal/mod.rs`; the full list with their meanings is `toReceiptReason` in [terminal-outcomes.v1.json](../../../packages/agent-protocol/contracts/terminal-outcomes.v1.json)): `terminal:blocked:<login|trust-dialog|usage-limit|provider-error>`, `terminal:needs-human`, `terminal:delivery-unknown`, and the five early ends the supervisor itself names, `terminal:foreground-not-agent`, `terminal:agent-not-started`, `terminal:result-unreadable`, `terminal:completed-no-exit`, and `terminal:needs-setup` (a `needs-human` wait whose screen is the CLI's first-run setup). The direct mode's `direct:blocked:<reason>` arm arrives when the supervisor's settle step calls `Direct::classify` (not wired yet; the Node settle step still re-reads the screen, section 8).

## 5. Adapter per CLI and mode

| CLI | `direct` | `terminal` |
|---|---|---|
| claude | landed | landed: exit `/exit` + Enter; folder-trust dialog; Enter gap 300 ms |
| codex | landed | landed: exit `/quit` + Enter; trust dialog (v0.163 words it "Trust this folder?" and opens it about a second after the first prompt screen); brief delivered through the prompt door (one `agent prompt` send, text plus submit; typed text then Enter loses its first Enters to a long paste, 4 to 6 or more); Enter gap 600 ms still applies to the typed path; a draft that stays in the composer gets Enter again every 2.5 s, six times at most; chip wording `[Pasted Content N chars]`; launch argv carries `-c shell_environment_policy.set={FGOS_SESSION_ID="<id>"}` |
| agy | landed | landed: exit `/exit` + Enter; trust dialog; Enter gap 300 ms |
| pi | landed | landed: exit Ctrl-D on empty input; no trust dialog observed; brief delivered through the prompt door (one `agent prompt` send, text plus submit; a 4 KB brief typed raw takes 7 to 25 s and its final Enter is sometimes lost); a draft that stays in the composer gets Enter again every 2.5 s, six times at most |
| omp | landed | landed: exit Ctrl-D on empty input; no trust dialog observed; attachment chip that Enter submits; brief delivered through the prompt door, as for pi (a stop that landed while the brief was still being typed sent the rest of it into the pane's shell); first-run setup wizard (`Ctrl+C exit setup`) gives `needs-human`, which the supervisor names `terminal:needs-setup` in the receipt: a person runs omp once on that profile |

An unknown CLI name (matching is case-insensitive) in `envelope.agentProtocol.cli` gets the **generic** adapter in direct mode: exit and outbox only, no output patterns, no block detection. In terminal mode an envelope naming a CLI without a terminal adapter is refused before launch (`agent-protocol-unsupported`). Today the five direct adapters are one behavior (`Direct`; a known CLI name only turns block detection on); each has its own fixture file under `packages/agent-protocol/contracts/fixtures/direct/<cli>/vectors.json` with the same six cases (completed with outbox, exited without outbox, blocked login, blocked usage limit, a login wording far up is not a block, an outbox beats a quoted wording).

### 5.1 Terminal adapters

Contract: [terminal-outcomes.v1.json](../../../packages/agent-protocol/contracts/terminal-outcomes.v1.json); code `packages/agent-protocol/rust/src/terminal/` (`mod.rs` the state machine, `common.rs` the shared matchers and timings, one profile per CLI: exit command, Enter gap, trust wording, start banners, setup-screen wording). The order of outcomes is `ready` then one of `blocked`, `delivered`, `delivery-unknown`, then `completed` or `needs-human`; `completed` only after `delivered`, which the supervisor enforces.

| Step | Rule |
|---|---|
| Ready | Wait for the CLI's own rule to say idle (claude, codex), or, where no rule exists (agy, pi, omp), for the screen to be drawn and to hold still; a process that never draws is typed at after a bounded wait (15 s). After the settle wait the detector is asked once more, so a dialog that opened over a prompt that already looked ready still blocks. A trust dialog or login screen gives `blocked`; an unrecognised blocking dialog gives `needs-human`; so does a setup screen the profile names (`setup_markers`: omp's first-run wizard, footer `Ctrl+C exit setup`, opens when a copied profile's setup is older than the CLI), with nothing typed and the matching line written to `supervisor.log`; it is not a login, so the settle step never moves the seat to another account for it; a readiness timeout gives `delivery-unknown` with nothing typed. **Start banner**: a profile can list start banners (marker wording in lowercase plus the dismiss key); while one is on the bottom 20 screen lines the adapter presses its key (a key press, never text) before any verdict is believed, whatever the detector says (idle, working or no verdict). The step comes after the blocked classification: a trust dialog or login screen on the same screen is never answered with a key. At most 2 presses per wait, one per changed screen (a stale frame after a press earns none); a banner that stays gives `delivery-unknown` with nothing typed once the wait runs out, and a banner that opens during the settle wait keeps the wait going. Only agy has an entry (`meet gemini`, key `esc`; the ready screen's own `esc to dismiss` footer is not the marker); its wording comes from the backlog description, so a real capture with other wording replaces the data with no code change |
| Brief | Typed as text, then the CLI's Enter gap, then Enter as a key (codex, pi, omp: one prompt-door send that submits itself, so a stop cannot split the brief between a typing call and an Enter). A draft left in the composer (paste chip, history above the composer, or a composer that grew to show a window of a long paste: two or more of the brief's own lines in the last six) is recognised by the matchers ported from the old controller (`PASTE_CHIP_RE`, the working-tail wording, `isDraftStillInComposer`). The detector's prompt text is not trusted alone: codex reports its window title there, so the screen is always looked at |
| Delivered | Section 4. Typing is repeated only when the typing call itself failed **and**, after one render interval, the pane equals its screen from before the send, is idle and shows no draft; at most 2 resends. A typing call that succeeded is never repeated |
| Completed | A result counts only when `outbox/result-<N>.json` parses as a JSON object and keeps its bytes and modified time over 20 ms (the wait goes through `pause`; a wait the run cut short is not stable); temporary names (`*.tmp.*`) are ignored. The file is read at most 16 MiB (`MAX_RESULT_BYTES`), through a no-follow open that accepts regular files only: on Unix `fgos-durable-file` (`open_beneath`), on other targets the opened file's type and size are checked. A link, a FIFO or an oversized file is as good as absent, and a read never blocks on a FIFO. A result number with a leading zero (`result-007.json`) or a sign is not a name the protocol issues and is ignored; `result-0.json` is accepted. Measured: claude renames a full file into place, codex, agy and omp write in place, pi shows the name empty first |
| Exit | The CLI's exit command (the envelope's `terminal.exitCommand` overrides it) |

Real screens were recorded from herdr panes (`contracts/fixtures/terminal/<cli>/*.txt`, the detector verdict beside each as `*.insp.json`) and replayed on a virtual clock, 17 to 19 vectors per CLI. The Node tests of the old controller's wait logic became vectors (the mapping is in the P04 report). The working screens of codex, omp, pi and agy (a start-up spinner and a mid-turn screen) were recorded on herdr in the integration round, with the long-paste window and the late folder dialog of codex. Known limits: omp's detector never says `working` (its `⎋ Working…` footer is read from the screen), so an omp that is already working when its brief arrives cannot be told from an idle one; pi and omp have no composer rule, so a short brief echoed in the last six lines of a finished turn reads as a draft (the outcome is then `delivery-unknown` unless a result exists, which is the safe direction).

## 6. Design decision: argv stays in the executor configuration

The adapter does not build argv. The controller resolves the command through `resolveExecutorCommand` from the executor configuration and writes `launch.command`, `launch.args`, `launch.env` and `launch.stdinPolicy` into the immutable envelope; the gate runs exactly that. Reason: moving argv rendering to Rust would move the ProviderAdapter binder (`transport.mjs`) to Rust, which a run that survives a dead controller does not need (owner decision 2026-10-16, plan decision D4). If that rendering ever moves, this spec and the contract change together.

Stdin is not the adapter's decision either: the envelope's `launch.stdinPolicy` (`null` or `brief-file`) is the only statement of it, and the gate (`packages/run-supervisor/rust/src/gate.rs`) opens stdin from it. Why a policy exists at all: codex probes piped stdin ("Reading additional input from stdin...") and blocks for ever on an open pipe nothing writes to, so whoever builds the envelope gives it the null device.

What the adapter does decide for direct mode:

| Decision | Rule |
|---|---|
| Activity for idle | Section 7 |
| Completion | The agent exited (reported by `gate-exit.json`) and `outbox/result-<N>.json` exists; the newest result is the one with the highest number, and a name with a sign, a leading zero or a non-numeric part is ignored |
| Named blocks | Section 4 |

## 7. Activity source for idle

The supervisor tails the stdout and stderr capture files (up to 64 KiB per tick) and asks the adapter to judge each new chunk:

| Chunk | Activity |
|---|---|
| Empty or only whitespace | `Quiet`: the idle timer keeps running |
| Anything else, a JSON line included | `Output` |

`Output` resets the idle timer. The supervisor then stops the agent after `idleMs` of `Quiet` (cause `idle`).  Heartbeat files are for display and never count as activity.

## 8. Boundaries

- No dependency on terminal-control, locks, attempts or envelopes: the supervisor passes in the tail, the exit and the outbox directory. The outbox is the one piece of filesystem layout the adapter knows (`result-<N>.json`).
- No stdin policy: the envelope states it and the gate applies it (section 6).
- One dependency outside the crate: the L0 leaf `fgos-durable-file`, for the outbox's no-follow bounded read. Nothing else below terminal-control, locks or attempts.
- The protocol is the one place that names an outcome. The settle step in Node still re-reads the screen to classify it again; deleting that re-read is the run-supervisor work that wires `Direct::classify` and the `direct:blocked:<reason>` receipt arm, not this component's.
- No retry decision: `blocked(login)`, `blocked(usage-limit)` and `blocked(provider-error)` are facts the controller turns into provider-capacity behavior (fail over to another account, lock a dead login) elsewhere.
- The terminal adapters read screens through the supervisor's `AgentIo` over terminal-control, by key; they never call terminal-control themselves.

## 9. Lịch sử quyết định

- **2026-10-16 — D4: cấu hình executor là nguồn duy nhất của argv.** Adapter `direct` không dựng argv; chỉ quyết stdin, nguồn hoạt động, nhận xong và kết quả có tên. Chuyển binder ProviderAdapter sang Rust thêm khoảng 8 giờ và một phase riêng, không cần cho mục tiêu sống qua controller chết.
- **2026-10-18 — Adapter `direct` đọc đuôi 5 dòng, outbox thắng.** Lời login hay hết quota nằm xa phía trên không phải một lần chặn; kết quả trong outbox được quyết bất kể đuôi nói gì.

- **2026-10-18 — Adapters `terminal` portable từ vòng canh của controller.** Regex và logic chờ cũ (`PASTE_CHIP_RE`, `isDraftStillInComposer`, `MAX_RESENDS`) chuyển nguyên sang Rust; test Node cũ thành vector màn hình thật. Gõ lại chỉ khi lời gõ lỗi và pane không đổi; một lời gõ thành công không bao giờ lặp. Kết quả chỉ tính khi file parse được và kích thước ổn định (đo: pi tạo file rỗng rồi mới điền).

- **2026-10-24 — Một cơ quan định danh kết quả cho cả hai mode.** `blocked(usage-limit)` được đặt tên ở `terminal` như ở `direct`; cách ghi lời (neo đầu dòng trên màn hình, chỉ thêm khi có vector thu thật) là một quy tắc cho mọi đường. Bỏ khỏi protocol những gì không ai đọc hoặc thuộc nơi khác: `read()`/`activity()` của `AgentIo`, `Activity::Event`, `StdinPolicy` (stdin là của envelope và gate), sáu adapter `direct` giống nhau (thành một struct). Outbox đọc có chặn trên (16 MiB), no-follow, chỉ file thường, và mọi lần chờ đi qua `pause`. Nguồn: phiên chốt `plans/reports/council-261024-1947-harden-t3a-arbitration.md` §2 và quyết định chủ 30 trong `plans/261021-1118-harden-low-layers-bottom-up/plan.md`. Bước settle của Node vẫn đọc lại màn hình; nối `classify` của `direct` và xoá đoạn đọc lại đó thuộc tầng run-supervisor.

- **2026-11-06 — Lỗi API của provider là một lý do chặn riêng, `provider-error`.** omp gặp `Cloud Code Assist API error (404)` rồi ngồi yên ở prompt, nên lượt chạy chỉ dừng khi hết giờ. Không lý do sẵn có nào khớp: `usage-limit` là hết quota (cách ly theo giờ reset), `login` là hỏng đăng nhập (khoá tới khi người đăng nhập lại), còn 404 là lỗi phía provider. Tên mới `provider-error` (settle: `provider-limit`, cause `provider`) cho vòng chọn ghế chuyển sang ứng viên khác. Màn hình: dòng neo đầu `<tối đa bốn từ> api error (<4xx|5xx>)`; headless: sự kiện JSON cuối trên stdout có `stopReason: error` và `errorStatus`. 401/403 không bao giờ là `provider-error`.

- **2026-11-12 — Dòng omp bỏ cuộc khi hết lượt thử lại cũng là một điểm dừng.** Ghế omp trên tài khoản gemini hết quota in `Retry failed after 1 attempts: Provider requested 1800000ms wait, exceeds retry.maxDelayMs` rồi ngồi yên ở prompt, nên lượt chạy chờ tới hết giờ ghế (9-15 phút). Không thêm lý do hay vòng quét mới: dòng đó đọc bằng cùng bộ khớp neo đầu dòng (`retry_gave_up` trong `direct/mod.rs`), chờ quá giới hạn thì `blocked(usage-limit)`, bỏ cuộc vì lý do khác thì `blocked(provider-error)`; cả hai settle thành `provider-limit` và vòng chọn ghế chuyển tiếp ngay. Dòng lỗi 429 phía trên nằm ngoài 12 dòng cuối màn hình nên không đủ để dừng.

- **2026-11-13 — 429 là hết quota, và protocol đọc tín hiệu của chính provider.** Bốn lượt chạy (#8 #10 #17 #19) trong bảng của báo cáo sức khoẻ tài khoản kết thúc bằng 429 / `RESOURCE_EXHAUSTED` nhưng bị đặt tên `provider-error`, nên tài khoản không bị cách ly và ghế kế tiếp lại đập vào cùng tài khoản. 429 là `usage-limit` ở mọi đường (sự kiện JSON cuối, dòng màn hình neo đầu, dòng bỏ cuộc mà lý do là 429); các 4xx/5xx khác vẫn là `provider-error`. Hàm thuần `provider_signal` (status, statusWord, requestedWaitMs, resetHint) đọc lời cuối của CLI để tầng trên khỏi đọc lại văn bản; nó không đổi `Outcome`/`BlockedReason`, nên không caller nào của enum phải đổi. Bằng chứng: các vector `blocked-usage-limit-429-resource-exhausted`, `an-api-error-429-on-an-idle-screen-is-blocked-usage-limit`, `omp-giving-up-on-a-429-that-names-no-wait-is-blocked-usage-limit` và `plans/reports/research-261113-0009-account-health-check-quota-vs-infra.md`.

## 10. Related files

| Relationship | File |
|---|---|
| defines | [agent-protocol.v1.json](../../../packages/agent-protocol/contracts/agent-protocol.v1.json) |
| consumer | [run-supervisor/spec.md](../run-supervisor/spec.md) |
| boundary | [component-boundary.md](../component-boundary.md) |
| plans | [direct mode](../../../plans/261016-1351-run-supervisor-rust-core-direct-mode/plan.md), [terminal mode](../../../plans/261016-1351-terminal-mode-and-launcher-identity/plan.md) |
| design | design r6, section 8 |
