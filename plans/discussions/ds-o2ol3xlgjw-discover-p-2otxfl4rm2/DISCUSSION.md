---
id: ds-o2ol3xlgjw
title: "Discovery: Agents' own cargo calls outside the fgOS commands are not capped on the machine"
status: settled
source:
  - p-2otxfl4rm2
created: 2026-12-24
case: wf-run-1798112755962-c12d2020
---

# Discovery: Agents' own cargo calls outside the fgOS commands are not capped on the machine

discussion: open

## Hand-off

**Kết quả cần có.** Agent chạy trong sandbox gõ `cargo` thì mỗi build chỉ dùng tối đa một phần ba số nhân của máy, mặc định, không ai phải khai; người dùng thấy và đổi được mức này trong cấu hình sandbox của fgOS.

**Ràng buộc.** Không cấp thêm quyền nào cho sandbox. Không tạo thành phần mới. Chủ sở hữu: `agent-confinement`.

**Không làm.** Hàng chờ build cho cargo gõ tay (D3). Cargo chạy ngoài sandbox. Ngôn ngữ khác Rust. Cảnh báo hoặc chặn `--workspace`/`--release` (p-ffyk4lcxxl). Đổi giới hạn của `fgos coding test run`.

**Tiêu chí nghiệm thu.**

1. [core] Không khai gì: agent trong sandbox có `CARGO_BUILD_JOBS` bằng số nhân chia 3, ít nhất 1; một test chứng minh.
2. [core] Khai một số nguyên dương trong cấu hình thì agent nhận đúng số đó; khai `off` thì sandbox không đặt biến. Giá trị khác bị từ chối khi kiểm tra cấu hình.
3. [core] Biến `CARGO_BUILD_JOBS` khai riêng ở `env` của một cách khởi động agent thắng khoá này (hiện biến do sandbox đặt ghi đè biến khai riêng, `packages/execution/engine/src/confinement/driver/bwrap.rs:1174`).
4. [core] Khoá có trong schema và cấu hình chuẩn, kèm lời giải thích để người dùng biết nó tồn tại và đổi thế nào.
5. [debt-ok] Tài liệu Rust của domain coding ghi lý do, số đo và cách đổi; hồ sơ p-2otxfl4rm2 ghi vì sao không lấy chỗ trong hàng chờ.
6. [core][live-proof: lead] Sau khi bản mới được kích hoạt, một agent trong sandbox trên máy 24 nhân build với 8 job.

**Điểm còn mở, không chặn.** Tên chính xác của khoá và nơi đặt công thức chung với `fgos coding test run` (một nguồn duy nhất) do planner chọn. Chưa đo: hơn 3 build gõ tay cùng lúc; phiên ngoài sandbox.

**Nguồn.** p-2otxfl4rm2, ds-o2ol3xlgjw.

## 1. Trạng thái hiện tại

Vòng 7 (2026-12-24, shaper): owner chọn đặt giới hạn trong cấu hình sandbox của fgOS, vì mục cấu hình giúp người dùng nhớ là chỉnh được. Thiết kế ở §6, việc ở §7. Không còn câu hỏi chặn; bước tiếp là owner duyệt.

## 2. Mục tiêu & đề bài

Khi agent tự gõ `cargo` trong shell của nó, bản build đó dùng cả 24 nhân của máy và không ai điều tiết, nên một build nhỏ chạy cạnh nó có thể chậm từ khoảng 15 giây lên 93-234 giây. Cargo do lệnh fgOS khởi động thì đã được giới hạn. Kết quả cần có: cargo agent gõ tay không còn làm nghẽn build của người khác, hoặc hồ sơ ghi rõ vì sao không làm, kèm số đo.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Cái cứu build nhỏ là giới hạn job, không phải hàng chờ. Với 8 job mỗi build, build nhỏ mất 16,4 và 18,7 giây; các lần đo này gọi cargo trần, không lấy chỗ nào. | rõ | `plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md` mục 7 |
| 2 | Giới hạn 8 job không làm chậm build chạy một mình: 200,8 giây so với 209,5 giây (trung vị 3 lần, nằm trong độ dao động). | rõ | cùng mục 7 |
| 3 | Shell trong sandbox không lấy được chỗ trong hàng chờ: thư mục khóa của máy chỉ đọc, mở `full-suite.lock` và `full-suite-1.lock` để ghi đều báo `Read-only file system`, mà cửa khóa luôn mở để ghi. Muốn lấy chỗ phải cấp thêm quyền ghi cho sandbox. | rõ (thử trong sandbox của shaper; loại seat khác chưa thử) | `packages/holder-lock/rust/src/port.rs:893` |
| 4 | Sandbox đã đặt sẵn biến môi trường cho cargo khi gắn cache toolchain (`CARGO_HOME`, `CARGO_NET_OFFLINE`), nên thêm `CARGO_BUILD_JOBS` là đi qua cửa có sẵn, cho mọi agent CLI. | rõ | `packages/execution/engine/src/confinement/policy/resolver.rs:603` (`toolchain_cache_resources`) |
| 5 | Phiên chạy ngoài sandbox (terminal của owner, agent mở tay) không nhận giới hạn này. Có bao nhiêu phiên như vậy: chưa đo. | chưa rõ, không chặn | - |
| 6 | Nhiều hơn 3 build gõ tay cùng lúc vẫn vượt số nhân (5 build là 40 job thay vì 120). Mức nghẽn khi đó chưa đo. | chưa rõ, không chặn | mục 7, "Not measured" |
| 7 | Tải máy lúc 21:38 ngày 2026-12-24 khoảng 91-117 trên 24 nhân; sandbox không thấy tiến trình ngoài nó nên không biết bao nhiêu là do cargo gõ tay. | chưa rõ, không chặn | `/proc/loadavg` |
| 8 | Row p-ffyk4lcxxl (cảnh báo hoặc chặn `cargo --workspace` và `--release` gõ tay) đã có discussion settled, còn chờ owner chọn chế độ lúc lập plan. Hai việc bổ sung nhau: việc kia bớt build lớn, việc này giới hạn mọi build còn lại. Không gộp. | rõ | `plans/discussions/ds-cdrcak465m-discover-p-ffyk4lcxxl/DISCUSSION.md` |
| 9 | Chọn hướng nào | rõ: khoá trong cấu hình sandbox (D1) | §4 |
| 10 | Code hay cấu hình: sandbox do code Rust của fgOS dựng. Cấu hình cũng có mục `env` cho từng executor, không cần code, nhưng phải khai ở từng executor và là số cố định, không tự tính theo số nhân. Chưa kiểm tra `env` đó có tới phiên head hay không. | rõ, trừ phần chưa kiểm tra | `core/config-schema/runner.schema.yaml:706`, `packages/execution/engine/src/confinement/request/launch.rs:1101` |
| 11 | File cấu hình cargo của máy: `[build] jobs = 8` cho mọi cargo trên máy, trong và ngoài sandbox, mọi project. Thử bằng crate nhỏ: không có file thì `NUM_JOBS=24`, có file thì 8, biến `CARGO_BUILD_JOBS=5` thắng file (5), `-j 24` thắng file (24). Sandbox gắn `~/.cargo` chỉ đọc nên đọc được file; hiện file chưa có. Mỗi máy đặt một lần. | rõ (chưa thử với file thật) | thử ngày 2026-12-24 |
| 12 | Khai `env` theo executor trong config của project hoặc của máy: danh sách `invocations` không gộp giữa các tầng, nên phải chép cả danh sách và không còn nhận thay đổi của bản fgOS mới. Khai ở config chuẩn của fgOS thì mọi nơi có mặc định, nhưng là số cố định cho mọi máy, lặp ở từng cách khởi động agent, và phải ra bản mới. | rõ, không đề xuất | `docs/platform/config/spec.md:71`, `core/config-standard/runner.yaml` |
| 13 | Kiến thức nằm ở lời giải thích của khoá và tài liệu Rust của domain coding. | rõ | `domains/coding/instructions/coding-rust-compile-loop.md` |
| 14 | Khoá cấu hình mới cạnh `seatTarget` trong `runner.confinement`: mặc định `auto` (số nhân chia 3), đổi bằng một dòng config; sandbox đặt `CARGO_BUILD_JOBS` ở chỗ đã đặt biến cho cargo. Cần một ít code Rust vì config chỉ chứa chuỗi cố định, không tính được theo số nhân. Lưu ý cho planner: biến do sandbox đặt hiện ghi đè biến khai ở `env` của executor. | rõ: chọn (D1, D2) | `core/config-schema/runner.schema.yaml:170`, `packages/execution/engine/src/confinement/driver/bwrap.rs:1174` |
| 15 | Bằng chứng còn hẹp: đo trên một máy, một repo, tối đa 2 build cùng lúc. Vì vậy mức mặc định phải đổi và tắt được. Lý do làm trong fgOS là owner muốn người dùng thấy mục cấu hình này. | rõ (D1, D2) | §5 vòng 7 |

## 4. Quyết định đã chốt

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Giới hạn job của cargo gõ tay là một khoá trong cấu hình sandbox của fgOS (`runner.confinement`), sandbox áp cho mọi agent chạy trong nó. | Owner nghiêng về cấu hình từ vòng 3, về chỗ sandbox từ vòng 5, chốt ở vòng 7: người dùng nhìn thấy mục cấu hình thì nhớ là chỉnh được. |
| D2 | Mặc định tự tính bằng số nhân chia 3; đổi được thành số cố định hoặc tắt. | Số cố định không hợp mọi máy; owner không muốn con số viết cứng. |
| D3 | Không bắt cargo gõ tay lấy chỗ trong hàng chờ build. | Mức cải thiện đã đo có được chỉ nhờ giới hạn job; lấy chỗ cần cấp thêm quyền ghi cho sandbox (§3 dòng 1, 3). |

## 5. Q&A log

- 2026-12-24, vòng 1: shaper hỏi owner Q1 (q-gxx77ijvka): cargo agent gõ tay thì giới hạn cách nào. Lựa chọn: A sandbox đặt giới hạn job (đề xuất); B lệnh cargo bọc ngoài, vừa xếp hàng vừa giới hạn job; C ghi giới hạn vào cấu hình cargo của repo; D không giới hạn, ghi lý do.
- 2026-12-24, vòng 2: owner trả lời trong chat: "đồng ý A. nhưng sandbox này là mình code hay cấu hình mà thêm 30 dòng". Shaper trả lời: là code của fgOS; cấu hình làm được một phần (§3 dòng 10), vẫn đề xuất code.
- 2026-12-24, vòng 3: owner: "vậy thì chỉnh cấu hình thôi, hard code chi", rồi "config có default không", "có mà". Shaper: đúng là config của fgOS có mặc định (`core/config-standard`); đề xuất file cấu hình cargo của máy (§3 dòng 11).
- 2026-12-24, vòng 4: owner hỏi cấu hình cargo hay sandbox đúng hơn, và làm vậy có mất kiến thức không, hay đây là kiến thức riêng của Rust. Shaper: cấu hình cargo của máy đúng hơn; kiến thức là của Rust, nên ghi ở tài liệu Rust của domain coding (§3 dòng 13).
- 2026-12-24, vòng 5: owner: nếu cấu hình này tối ưu cho mọi agent và fgOS đã có cơ chế áp config khi bật sandbox thì sao không dùng luôn chỗ đó. Shaper: đồng ý; đổi đề xuất sang §3 dòng 14.
- 2026-12-24, vòng 6: owner: "nghĩ kỹ đi, cái gì cũng đúng". Shaper nhận đã đổi đề xuất theo từng câu hỏi; giữ một kết luận: cấu hình cargo của máy cộng tài liệu, chưa thêm tính năng vào fgOS (§3 dòng 15).
- 2026-12-24, vòng 7: owner: "không thể làm trong cấu hình của sandbox à, anh thấy cấu hình đó cũng là 1 thứ quan trọng giúp người dùng nhớ là có thể cấu hình." Shaper: làm được; đây là lý do mới, chốt hướng này (D1, D2, D3).

## 6. Thiết kế đã chốt {#design}

Khi mở một agent trong sandbox, fgOS đã đặt sẵn vài biến cho cargo. Thiết kế thêm một biến nữa, `CARGO_BUILD_JOBS`, với giá trị lấy từ một khoá mới trong nhóm `runner.confinement`, cạnh `seatTarget`.

- `auto` (mặc định): số nhân của máy chia 3, ít nhất 1. Máy 24 nhân ra 8, máy 4 nhân ra 1.
- Một số nguyên dương: dùng đúng số đó.
- `off`: không đặt biến; cargo trở lại dùng hết nhân.

Thứ tự ưu tiên, từ cao xuống: `-j` người gõ; biến khai riêng cho một cách khởi động agent; khoá này; file cấu hình của cargo. Nhóm `runner.confinement` là vùng khoá, agent không tự sửa được. Công thức trùng với công thức `fgos coding test run` đang dùng nên phải ở một nguồn chung. Cần một ít code Rust vì cấu hình chỉ chứa giá trị cố định; phải phát hành một lần, sau đó chỉ sửa cấu hình.

```mermaid
flowchart LR
  K["runner.confinement: auto, số, off"] --> S["Sandbox mở agent"]
  E["env khai riêng của cách khởi động"] -->|thắng| S
  S -->|CARGO_BUILD_JOBS| C["cargo agent gõ"]
  J["-j gõ tay"] -->|thắng| C
```

## 7. Danh mục hạng mục / task {#tasks}

### Giới hạn job cargo qua cấu hình sandbox {#task-cargo-jobs-key}

- Mục tiêu: các tiêu chí nghiệm thu ở phần Hand-off. Quyết định: D1, D2, D3. Item: p-2otxfl4rm2. Anh em: p-ffyk4lcxxl, độc lập.
- Nơi chạm dự kiến: `core/config-schema/runner.schema.yaml`, `core/config-standard/runner.yaml`, `packages/execution/engine/src/confinement/`, `domains/coding/rust/src/test/run.rs` (chỉ nguồn công thức), `domains/coding/instructions/coding-rust-compile-loop.md`, spec agent-confinement, `changelog.d/`.
- Ước tính: 30-60 dòng kèm test. Lệnh kiểm tra nháp: `cargo test -p fgos-execution-engine confinement_policy`.

## Kết quả của vòng discovery (trích, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The mechanism to reuse and the contention numbers are known, but the row requires an owner choice among options that each change shared shell or global config, and no recorded choice was found.

**Open: the missing point**

> Which option the owner picks: (A) a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS, (B) a sandbox or shell rule doing the same, (C) a global CARGO_BUILD_JOBS only, which bounds jobs but takes no seat, or (D) no cap, with the reason and numbers recorded in the row. The choice should be taken together with p-ffyk4lcxxl (warn or block heavy cargo in agent shells), which touches the same agent-shell configuration.

**Evidence**

> plans/backlog/p-ffyk4lcxxl-a-shell-hook-warns-or-blocks-cargo-build-test-workspace-and-cargo-build-release-in-agent-shells.md:16 - the related row is also waiting for an owner question on changing agent-shell configuration (block, warn only, or doctrine only)
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:19 - an agent's own cargo goes through no fgOS command and gets no seat or job bound
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:61 - a narrow build beside a workspace build took 93.2 s and 233.8 s uncapped, 16.4 s and 18.7 s capped, about 15 s quiet (2 pairs)
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:57 - a workspace build alone went from 209.5 s at 24 jobs to 200.8 s at 8 jobs (median of 3, inside the spread)
> domains/coding/rust/src/test/run.rs:39 - CARGO_SLOTS is 3: one suite seat plus two build seats
> domains/coding/rust/src/test/run.rs:89 - cargo_build_jobs is available cores divided by 3 (8 on this 24-core machine)
> domains/coding/rust/src/test/run.rs:462 - full_suite_queue hands out the kernel-lock seats; FGOS_FULL_SUITE_QUEUE=off or FGOS_FULL_SUITE_QUEUE_HELD=1 skips it
> domains/coding/rust/src/cli.rs:243 - the only production caller of the queue found is coding test run, so a wrapper or shell rule would need a way to take a seat from a shell
> .claude/settings.json:141 - the project already runs PreToolUse hooks on Bash; this covers Claude Code only, not the other agent CLIs
> packages/distribution/contracts/agent-hooks.v1.json:7 - per-CLI shell settings are declared here (shellPin), a candidate place for option B
> .cargo/config.toml:1 - the repository cargo config sets only [net]; it has no jobs bound

### Item gốc (trích)

**Outcome (the item as written)**

> Agents' own cargo calls outside the fgOS commands are not capped on the machine
> 
> 
> # Why
> 
> Plan 261218-2353 phase 8 (0a9b55a09d) caps only cargo that fgOS starts (full-suite queue seats, CARGO_BUILD_JOBS = cores/3). It measured that an uncapped build next to a workspace build makes a 15 s build take 93-234 s. Agents' own cargo in their shells still runs with all cores and no seat. Options: a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS; a sandbox or shell rule doing the same; or a global CARGO_BUILD_JOBS. Each changes shared shell or global config, so it needs its own owner question.
> 
> # Done when
> 
> The owner has chosen an option, and a raw cargo test typed in an agent shell either takes a seat of the full-suite queue with a bounded job count, or the row records why not, with measured numbers.
> 
> # Notes
> 
> Debt-ok criterion 3 of phase 8. Related: p-ffyk4lcxxl (hook on workspace and release builds in agent shells). Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md.

**Open point**

> Which option the owner picks: (A) a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS, (B) a sandbox or shell rule doing the same, (C) a global CARGO_BUILD_JOBS only, which bounds jobs but takes no seat, or (D) no cap, with the reason and numbers recorded in the row. The choice should be taken together with p-ffyk4lcxxl (warn or block heavy cargo in agent shells), which touches the same agent-shell configuration.

Source: p-2otxfl4rm2
