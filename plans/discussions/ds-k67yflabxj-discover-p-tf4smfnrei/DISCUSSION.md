---
id: ds-k67yflabxj
title: "Discovery: LTTO AC9: the land checks that the verified tree equals the landed tree"
status: settled
source:
  - p-tf4smfnrei
created: 2026-12-24
case: wf-run-1798078074122-68f2ddac
planner: head:planner-ds-k67yflabxj
host: fg-server2-jdp2bv
---

# Discovery: LTTO AC9: the land checks that the verified tree equals the landed tree

discussion: open

## Hand-off

- **Outcome:** each branch land records whether the exact tree of the branch it lands was verified: `passed`, `failed` or
  `none`. No land is refused for it. The owner can then read how often code reaches main unverified, and decide about
  refusing with numbers. This replaces the "refuses by name" of the source row (owner's answer to `q-w3jvzqtp4m`).
- **Constraints:**
  - The land door stays domain-free and starts no pack process and no command. Which records exist is declared by the
    coding pack, the way it already declares `generatedFiles` and `planModel` (D3).
  - Reading the record never refuses, delays noticeably or changes a land. An unreadable record is recorded as
    `unreadable`, never as `passed` (D1).
  - The compared tree is the branch tip's, never the merged candidate's (D2).
- **Non-goals:** refusing a land; changing `fgos coding verify`, `verify.checks` or what a pass means; telling the branch's
  own red from red already on main; sharing records between machines; verifying main after a land (`p-ch3ylgdvwj`); letting
  a confined lead record a verify (plan `261223-2330-lead-verify-ticket`, running); counting `fgos release check` as a
  verify record (D4).
- **Acceptance criteria:**
  1. [core] A branch land writes the verification state of the branch tip's tree on its `fgos.land.attempt` record. Tests
     prove `passed`, `failed`, `none` and `unreadable`.
  2. [core] A branch changed after its passing verify is recorded `none`, not `passed`. A test proves it.
  3. [core] In each of those cases the land still ends as it would have without the record. A test proves it.
  4. [core] The answer of `fgos land` for a branch shows the same state, so the caller sees it at once.
  5. [core] Where no shipped pack declares verification records, and for a `--paths` land, the field is absent, not `none`.
  6. [core] The land spec and the domain pack contract describe the field and the declaration. The spec still says that a
     land trusts its caller's verification.
  7. [core][live-proof: secretary] 14 days after the release that carries this is activated, the secretary reads the share
     of `passed` among landed branches other than `discussion/*`, per machine, and reports it to the owner. When it is over
     half, the secretary asks the owner whether a land should now refuse.
- **Open points that block only part:** none.
- **Source ids:** `p-tf4smfnrei` (this work); `p-ch3ylgdvwj` (related, not a dependency); plan
  `261223-2330-lead-verify-ticket` (not a dependency, but the share of `passed` stays near zero until it is live).

## 1. Trạng thái hiện tại

Chủ đã chọn ở câu Q1: khi đưa nhánh lên main thì ghi lại nhánh đó đã kiểm đạt hay chưa, và chưa từ chối nhánh nào.
Bản thiết kế ở mục 6 theo hướng đó. Còn đúng một việc mở: chủ duyệt phần Hand-off ở đầu tệp.

## 2. Mục tiêu & đề bài

Từ 2026-12-16, bước đưa code lên main (land) không còn chạy kiểm tra; nó tin rằng người gọi đã kiểm. Việc này muốn land tự
từ chối khi cây mã đã kiểm khác cây mã sắp đưa lên. Bản ghi kiểm tra (`fgos coding verify`) được lưu theo mã băm của cây,
nên một cây đã đổi sẽ không có bản ghi, chứ không có bản ghi "khác". Vì vậy câu hỏi thật là: land làm gì khi không có bản
ghi đạt, và với nhánh nào.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Lần land nào có bản ghi đạt | Rõ (chỉ fg-server) | 62 lần land nhánh không phải thảo luận trong 8 ngày tới 2026-12-24: 0 có bản ghi đạt, 2 có bản ghi không đạt, 60 không có bản ghi. Bản ghi nằm trên từng máy, nên lần kiểm chạy ở fg-server2 không thấy được từ đây |
| Tỉ lệ kiểm đạt | Rõ (chỉ fg-server) | 77 bản ghi từ 2026-12-17 tới 2026-12-22: 13 đạt; 64 không đạt, trong đó 41 dừng ở bước test, 19 ở bước kiểm trích dẫn. Chưa tách lỗi của nhánh với lỗi có sẵn trên main |
| `verify` có so với lỗi có sẵn trên main không | Rõ: không | `domains/coding/rust/src/verify.rs`: một bước thoát khác 0 là không đạt. Chỉ `fgos release check` trả lời `noNewRed` |
| Agent dẫn việc (lead) tự ghi bản ghi được chưa | Chưa, đang làm | `plans/261223-2330-lead-verify-ticket`, trạng thái running trên fg-server2 |
| Có lỗi thật nào do cây đổi sau khi kiểm không | Chưa tìm ra | Mới tìm lướt lịch sử commit và tài liệu, chưa rà từng lần main bị đỏ |
| Kiểm main sau khi land | Có việc riêng, chưa làm | p-ch3ylgdvwj |
| Land làm gì khi không có bản ghi đạt | Rõ: ghi lại, chưa từ chối | Chủ trả lời q-w3jvzqtp4m ngày 2026-12-24 |
| `fgos release check` có thay được bản ghi kiểm không | Rõ: không | Nó trả lời câu hỏi khác (không thêm lỗi mới so với main) và chỉ lưu trong phiếu của từng phiên. Đếm lại riêng các commit gộp có tiêu đề `land ...` từ 2026-12-16 12:00 UTC: 31 lần, 0 có bản ghi `verify` đạt, 2 có `release check` đạt; phiếu chỉ còn từ 2026-12-22 nên số 2 là mức tối thiểu |

## 4. Quyết định đã chốt

Có hiệu lực khi chủ chọn `Approve` cho phần Hand-off ở đầu tệp.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Land ghi lại trạng thái kiểm của nhánh và không từ chối vì nó | Chủ chọn ở Q1. Chưa lần land nào đo được có bản ghi đạt, nên từ chối lúc này sẽ chặn việc đưa code lên main |
| D2 | So với cây ở đầu nhánh, không so với cây đã gộp | Cây gộp là nhánh cộng main mới nhất, nên thường không trùng cây nào đã kiểm |
| D3 | Gói coding khai báo nơi để bản ghi; land chỉ đọc theo khai báo | Land không được biết riêng về coding. Gói đã khai báo `generatedFiles` và `planModel` theo đúng cách này |
| D4 | Chỉ tính bản ghi của `fgos coding verify` | Đó là bản ghi gắn với đúng cây mã. `release check` trả lời câu hỏi khác |

## 5. Q&A log

- 2026-12-24, vòng 1: đo bản ghi kiểm tra so với các lần land; gửi chủ câu hỏi Q1 (q-w3jvzqtp4m). Hướng (A) của lượt discovery
  (bắt buộc có bản ghi đạt) không còn là khuyến nghị, vì số đo ở mục 3.
- 2026-12-24, vòng 2: chủ trả lời Q1 (q-w3jvzqtp4m): "Ghi lại, chưa từ chối". Soạn D1 tới D4, mục 6, mục 7 và phần
  Hand-off. D2, D3, D4 là lựa chọn kỹ thuật của người soạn, không hỏi riêng.
- Kết quả lượt discovery và đề bài gốc, chép nguyên văn làm dữ liệu:

### Kết quả lượt discovery

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The verification record now exists (fgos coding verify, filed by the branch HEAD tree), and the tree to compare is the branch tip's, not the merged candidate. But because records are filed by tree, a changed tree just has no record, so the refusal only works if land refuses a branch with no passing record. That makes verification mandatory at land, against the current 'land trusts its caller' contract, and no decision says for which lands.

**Open: the missing point**

> Which lands must carry a passing verification record for the branch tip's tree, and what land does when there is none. Options for shaping: (A, recommended) branch lands of changes the coding domain verifies require it, while --paths lands, discussion branches and projects without coding verification are exempt; cost: a domain-declared way for land to read the record, and confined leads must be able to record it first. (B) every branch land requires it; blocks discussion and non-code branches. (C) refuse only when the caller names a verified tree that differs from the tip; catches nothing when none is named.

**Evidence**

> plans/backlog/p-tf4smfnrei-ltto-ac9-the-land-checks-that-the-verified-tree-equals-the-landed-tree.md - Done when: refuse by name when the tree hash recorded at verification differs from the tree about to land; says nothing of a missing record or which lands
> domains/coding/rust/src/verify.rs:129 - the recorded tree is that of the verified worktree's HEAD
> domains/coding/rust/src/verify.rs:193 - evidence is filed under .fgos/runtime/coding/verify/<tree>/, so a changed tree has no record rather than a differing one
> plans/261215-1220-land-trunk-transaction-only/plan.md:210 - Q4 deferred the check: it needs a record format and a writer land would read; wording is 'a tree that differs from the tip the closing gate checked'
> plans/261215-1327-coding-pack-test-and-verify/plan.md:294 - AC10 leaves land checking verify evidence against the landed tree as a follow-up
> packages/land/rust/src/land.rs:1766 - the landed candidate is a merge of the branch onto the current target, so it need not equal any verified tree
> packages/land/rust/src/land.rs:1886 - land's own evidence is the candidate alone; it reads no verification record
> docs/platform/land/spec.md:43 - 'A land trusts its caller's verification'; line 60 puts verification under must-not-own
> plans/261223-2330-lead-verify-ticket/plan.md:42 - a confined lead recording verify evidence is a separate plan

**Outcome (the item as written)**

> LTTO AC9: the land checks that the verified tree equals the landed tree
> 
> 
> # Why
> 
> AC9 of land-trunk-transaction-only was marked debt-ok: the land no longer verifies, so nothing proves the tree the domain verified is the tree that lands.
> 
> # Done when
> 
> A land refuses by name when the tree hash recorded at verification differs from the tree it is about to land; a test proves the refusal.
> 
> # Notes
> 
> Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

## 6. Thiết kế đã chốt {#design}

Khi đưa một nhánh lên main, land lấy mã băm của cây ở đầu nhánh rồi tìm bản ghi kiểm của đúng cây đó, ở nơi gói coding
khai báo (hiện là `.fgos/runtime/coding/verify/<tree>/` của thư mục làm việc chính). Kết quả được ghi thêm vào bản ghi
`fgos.land.attempt` đã có và hiện trong câu trả lời của lệnh. Không có kho dữ liệu mới.

| Tìm thấy | Ghi |
|---|---|
| Bản ghi mới nhất của cây là đạt | `passed` |
| Bản ghi mới nhất của cây là không đạt | `failed` |
| Không có bản ghi, kể cả khi nhánh đổi sau lúc kiểm | `none` |
| Có tệp nhưng không đọc được | `unreadable` |
| Không gói nào khai báo, hoặc land bằng `--paths` | không ghi trường này |

```mermaid
flowchart LR
  V[fgos coding verify] -->|bản ghi theo cây| R[(runtime/coding/verify)]
  L[fgos land nhánh] -->|cây ở đầu nhánh| Q{Có bản ghi?}
  R --> Q
  Q --> A[fgos.land.attempt + câu trả lời]
  Q -.không bao giờ chặn.-> M[main]
```

**Giới hạn đã biết.** Bản ghi nằm trên từng máy: kiểm ở máy này rồi land ở máy kia sẽ ra `none`. Agent dẫn việc bị nhốt
chưa tự tạo được bản ghi cho tới khi kế hoạch `261223-2330-lead-verify-ticket` chạy thật, nên số `passed` lúc đầu sẽ gần 0.
`failed` có thể do lỗi có sẵn trên main, không chỉ do nhánh. Nhánh chỉ sửa tài liệu cũng được đếm; chỉ `discussion/*` bị loại
khi tính tỉ lệ.

## 7. Danh mục hạng mục / task {#tasks}

### Một task: land ghi lại trạng thái kiểm của nhánh {#task-land-records-verification}

- **Mục tiêu:** tiêu chí 1 tới 7. **Quyết định:** D1, D2, D3, D4. **Việc liên quan:** `p-ch3ylgdvwj`, làm độc lập.
- **Tệp có khả năng đụng tới** (planner lần đủ): `apps/fgos/src/wiring/land.rs`, `packages/land/rust/observe-kinds.json`,
  `packages/host-runtime/contracts/domain-pack.v1.json`, `packages/host-runtime/rust/src/packs.rs`,
  `packages/host-runtime/rust/tests/packs.rs`, `domains/coding/pack.yaml`, `docs/platform/land/spec.md`, một tệp trong
  `changelog.d/`. Kế hoạch `261223-2330-lead-verify-ticket` đang sửa bốn tệp trong số này (hai tệp `packs.rs`,
  `domain-pack.v1.json`, `pack.yaml`), nên planner phải xếp thứ tự với nó.
- **Lệnh kiểm dự thảo:** `cargo test -p fgos --bin fgos wiring::land`, `cargo test -p fgos-host-runtime --test packs`,
  `cargo test -p fgos-land`, rồi `fgos coding test run --base <branch point>`.
