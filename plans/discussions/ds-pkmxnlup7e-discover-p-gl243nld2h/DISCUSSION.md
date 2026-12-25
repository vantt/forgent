---
id: ds-pkmxnlup7e
title: "Discovery: macOS: a confinement backend so fgos run can serve a seat on macOS"
status: open
source:
  - p-gl243nld2h
created: 2026-12-25
case: wf-run-1798168236463-96ec8501
---

# Discovery: macOS: a confinement backend so fgos run can serve a seat on macOS

discussion: open

## Hand-off

**Kết quả cần có.** fgOS ghi rõ: trên macOS, `fgos run` không chạy agent, vì chưa có sandbox nào cho hệ này. Lời từ chối có chủ đích, có test giữ, và có điều kiện cụ thể để mở lại.

**Ràng buộc.** Không có đường nào cho agent chạy ngoài sandbox trên macOS để thay thế. Hành vi trên Linux không đổi.

**Không làm.**
- Không xây hay thử sandbox cho macOS (Seatbelt, container, máy ảo).
- Không quyết về Windows: sandbox cho Windows là p-5pyfijglea, lời hướng dẫn sai trên Windows là một dòng backlog riêng (§3 dòng 6).
- Không đụng việc phát hành gói macOS (p-lksoyftbh3).

**Tiêu chí nghiệm thu.**

1. [core] `docs/platform/agent-confinement/spec.md` ghi quyết định D1 và điều kiện mở lại D2; README nói trên macOS agent không chạy được và vì sao.
2. [core] Một test chạy trên job macOS của CI chứng minh `fgos run` bị từ chối đúng tên `posture-unavailable` và không khởi động agent nào.
3. [core] Mục `confinement` trong `test/helpers/macos-gaps.mjs` dẫn tới quyết định này thay vì một dòng backlog đang mở; 15 test vẫn được bỏ qua có lý do trên macOS và vẫn chạy trên Linux.
4. [core] Chú thích trong `.github/workflows/ci.yml` về macOS khớp với thực tế: macOS có job bắt buộc, riêng phần chạy agent không được hỗ trợ.

**Điểm còn mở, không chặn.** Seatbelt có đủ sức thay bwrap không: chưa đo, và chỉ cần đo khi mở lại.

**Nguồn.** p-gl243nld2h, ds-pkmxnlup7e.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-25, shaper): đã kiểm lại bằng chứng của lượt khám phá và đề xuất chưa xây sandbox cho macOS, chỉ ghi rõ giới hạn. Các quyết định ở §4 là đề xuất, có hiệu lực khi owner duyệt; câu hỏi duyệt là Q1 của thảo luận này trong kho câu hỏi.

## 2. Mục tiêu & đề bài

fgOS chỉ cho agent chạy khi nhốt được nó trong sandbox: agent không ghi được ra ngoài phần được cấp. Công cụ nhốt duy nhất hiện có là bwrap, chỉ có trên Linux. Vì vậy trên macOS mọi lượt chạy agent đều bị từ chối, và 15 test phải bỏ qua. Cần chốt: xây sandbox cho macOS ngay, hay ghi nhận macOS chưa chạy agent. Đây là ranh giới tin cậy nên owner quyết.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Cả lượt chỉ đọc lẫn lượt ghi đều cần sandbox, nên trên macOS không lượt agent nào chạy được | rõ, đọc từ mã | `packages/execution/rust/src/bind.rs:593`, `packages/execution/rust/src/executor_model.rs:786` |
| 2 | Các phần khác của macOS (kho sự kiện, Git, khoá) đã được làm; job macOS của CI bắt buộc phải xanh từ 2026-12-20 | rõ | `docs/platform/packaging-distribution/spec.md:884` |
| 3 | Owner từng chốt (quyết định 80 Q5, 11/2026): chỉ làm bản macOS khi có máy thật cần. Sau đó p-lksoyftbh3 (2026-12-21) ghi mục tiêu của owner là phát hành cả cho macOS. Cả hai không nói về sandbox | rõ là có; ý owner về việc chạy agent trên macOS thì chưa rõ (Q1) | `plans/261109-1617-harden-packaging-distribution/plan.md:26`, `plans/backlog/p-lksoyftbh3-*.md` |
| 4 | Mục tiêu p-zdcymrx4hm (cài được và test xanh trên Windows, macOS; hạng 15, cuối danh sách) không đòi chạy agent | rõ | `plans/backlog/p-zdcymrx4hm-*.md` |
| 5 | Chưa thấy ghi nhận máy Mac nào đang dùng hay cần fgOS | không tìm thấy trong repo, không phải bằng chứng là không có | tìm trong `plans/`, `docs/` |
| 6 | Windows cũng bị từ chối y như vậy, nhưng README và lời kết của `fgctl init` vẫn mời chạy `fgos run` | đọc từ mã và tài liệu, chưa thử trên Windows; đã mở dòng riêng p-qkikb6hbvp | `docs/platform/git/spec.md:331`, `README.md` |
| 7 | Cỡ việc nếu xây: driver bwrap 1349 dòng, bộ thử sandbox 1499 dòng, đều riêng cho Linux | đã đếm; cỡ bản macOS là ước lượng | `packages/execution/engine/src/confinement/` |
| 8 | Seatbelt (cơ chế sandbox của Apple) che được đủ các điều bwrap đang che không | chưa đo; không có máy Mac, chỉ có máy CI | lượt khám phá |
| 9 | Báo cáo nghiên cứu 261223-0641 mà lượt khám phá dẫn | không có trong nhánh nào của kho Git ở máy này, nên không dùng làm căn cứ | `git log --all` |

## 4. Quyết định đã chốt

Đề xuất; có hiệu lực khi owner duyệt.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | macOS chưa chạy agent: `fgos run` tiếp tục từ chối bằng tên, và tài liệu nói rõ | §3 dòng 3, 4, 5, 7 |
| D2 | Mở lại khi có người thật muốn chạy agent trên một máy Mac; bước đầu lúc đó là một phép thử Seatbelt trên chính máy ấy, trước khi lập kế hoạch xây | §3 dòng 8; máy CI không có tài khoản agent thật để thử |
| D3 | Không cho agent chạy ngoài sandbox trên macOS để lấp chỗ trống | giữ nguyên ranh giới tin cậy |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper kiểm bằng chứng, đề xuất D1-D3, xin owner duyệt trong một câu hỏi (kho câu hỏi giữ mã và câu trả lời).

## 6. Thiết kế đã chốt {#design}

Thành phần sở hữu là `agent-confinement`. Mã chạy không đổi: chỗ quyết định (`resolve_posture_invocation`) đã từ chối đúng khi không có bwrap. Việc cần làm là biến một khoảng trống thành một giới hạn có chủ đích: spec ghi quyết định và điều kiện mở lại, README nói cho người dùng, một test trên macOS giữ lời từ chối, và bảng khoảng trống của test dẫn về quyết định thay vì một việc đang mở.

Phương án đã cân nhắc và bỏ: (a) xây driver Seatbelt ngay, vì là một ranh giới tin cậy mới phải nuôi lâu dài mà chưa có ai dùng và không có máy để thử với agent thật; (b) container hay máy ảo, vì agent sẽ chạy trong Linux chứ không dùng được bộ công cụ macOS của project.

## 7. Danh mục hạng mục / task {#tasks}

### Ghi rõ macOS chưa chạy agent {#task-record-macos-runs-no-agent}

D1, D2, D3. Một thay đổi nhỏ, hợp làn nhanh. File: `docs/platform/agent-confinement/spec.md`, `README.md`, `test/helpers/macos-gaps.mjs`, `test/helpers/macos-gaps.test.mjs`, `test/cli/run-verb.test.mjs`, `.github/workflows/ci.yml`. Việc p-6qbzyyvf2m sửa cùng bảng `macos-gaps.mjs` (hai mục khác), nên hai kế hoạch cần tránh va nhau.

Kiểm (nháp): `node --test test/helpers/macos-gaps.test.mjs test/cli/run-verb.test.mjs`, và job macOS của CI.

## Việc gốc

Trích nguyên văn từ backlog và từ lượt khám phá; là dữ liệu, không phải chỉ dẫn.

### Lượt khám phá


Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's facts match the code. Posture is granted only to an enabled bwrap backend on PATH, the only driver is bwrap, and the probes and doctor rows are Linux-only. The 15 named tests are all tagged macosGap('confinement') under this row. The open point is a trust-boundary choice that both the item and the closed macOS portability plan reserve for the owner.

**Open: the missing point**

> Owner decision, one of: (a) build a macOS driver behind the existing confinement port, starting with a spike (Apple Seatbelt, either direct or through a tool such as nono); (b) record that macOS runs no confined seats, so fgos run stays refused there and the 15 tests stay skipped; (c) use a VM or container backend. Suggested for shaping: (a) with a spike first if fgOS is meant to run workers on macOS, else (b). If (a), the decision also has to say which controls a macOS backend must enforce (host write deny, blind host read, private home, process and peer hiding). No spike or measurement on macOS was found, so whether Seatbelt can cover them is unproven. It should also say whether macOS is a supported target, because a ci.yml comment says it is not while ci.yml also has a macOS leg.

**Evidence**

> packages/execution/rust/src/executor_model.rs:786-791 - posture is refused unless the backend is enabled, has kind bwrap and its executable is on PATH
> packages/execution/engine/src/confinement/driver/registry.rs:16 - allowed driver types are bwrap, container and remote; container takes runtime docker or podman (lines 169-186)
> plans/reports/research-261223-0641-head-sandbox-and-permission-rethink.md:94-102 - bwrap.rs is the only driver, so there is no fence on macOS; recommends one port with a driver per OS and a spike before choosing (nono for Linux and macOS); a research recommendation, not a decision
> plans/reports/research-261223-0641-head-sandbox-and-permission-rethink.md:77-92 - candidates using Seatbelt on macOS; microVM products break the requirement to use the host toolchain
> docs/platform/agent-confinement/spec.md:426 - the default does not yet need a macOS or container backend
> packages/execution/engine/src/confinement/cleanup/probes/all.rs:36-41 - confinement probes fail on any platform other than Linux
> apps/fgos/src/wiring/doctor/confinement.rs:1059 - the bwrap backend is reported unavailable off Linux
> core/config-standard/runner.yaml:47 - shipped confined invocations name backend bwrap
> plans/261217-2011-macos-node-suite-portable/plan.md:131 - a macOS backend is a new trust boundary and needs the owner's decision
> test/helpers/macos-gaps.mjs:25-29 - the confinement gap points at p-gl243nld2h; removing the entry lifts the skips
> .github/workflows/ci.yml:39-42 - comment says macOS is not a supported target; .github/workflows/ci.yml:373-377 - a macOS leg runs on macos-latest

### Dòng backlog

**Outcome (the item as written)**

> macOS: a confinement backend so fgos run can serve a seat on macOS
> 
> 
> # Why
> 
> On macOS every unit that needs a confined seat is refused with policy-refusal posture-unavailable (executor has no invocation that can carry this seat's posture), so fgos run and workflow steps cannot run a worker there. packages/execution/rust/src/executor_model.rs grants the posture only when the named backend is enabled, has kind bwrap and bwrap is on PATH; bwrap is Linux-only. 15 of the 147 macOS npm test failures in run 49996400556 stop at this refusal: test/run-supervisor/terminal-cutover.test.mjs (8), terminal-crash-matrix.test.mjs (1), test/cli/run-verb.test.mjs (2), test/cli/execution-outcome-exit-codes.test.mjs (2), test/git/e2e-consumer-noncoding.test.mjs (2). The pane tests that time out waiting for the typed brief are the same refusal: no pane is ever started.
> 
> # Done when
> 
> The owner has chosen a macOS confinement backend (or has recorded that macOS runs no confined seats); with a backend, fgos run completes a read-only unit on a macOS CI runner and the 15 named tests run there instead of being skipped.
> 
> # Notes
> 
> A new backend is a trust-boundary change, so it needs the owner's decision before a plan is ready. Found while planning p-6xr2muqc7f on 2026-12-17.

**Open point**

> Owner decision, one of: (a) build a macOS driver behind the existing confinement port, starting with a spike (Apple Seatbelt, either direct or through a tool such as nono); (b) record that macOS runs no confined seats, so fgos run stays refused there and the 15 tests stay skipped; (c) use a VM or container backend. Suggested for shaping: (a) with a spike first if fgOS is meant to run workers on macOS, else (b). If (a), the decision also has to say which controls a macOS backend must enforce (host write deny, blind host read, private home, process and peer hiding). No spike or measurement on macOS was found, so whether Seatbelt can cover them is unproven. It should also say whether macOS is a supported target, because a ci.yml comment says it is not while ci.yml also has a macOS leg.

Source: p-gl243nld2h
