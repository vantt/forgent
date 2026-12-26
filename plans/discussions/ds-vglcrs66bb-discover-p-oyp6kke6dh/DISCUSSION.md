---
id: ds-vglcrs66bb
title: "Discovery: F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan"
status: settled
source:
  - p-oyp6kke6dh
created: 2026-12-24
case: wf-run-1798152840845-f65ecb00
---

# Đổi tên vật lý của case, unit và lượt chạy theo D-ADR0073 (một chữ cho một tầng)

discussion: open

## Hand-off

**Kết quả cần có.** Mỗi tầng chạy việc có đúng một tên, trong mã, thư mục, cấu hình và tài liệu: `case`, `unit`, `run`, và phần chạy
agent tên là `execution` thay cho `runner`. Không project nào mất cài đặt hay bản ghi vì việc đổi tên. Kết quả này **thay** điều kiện
hoàn thành đang ghi trên p-oyp6kke6dh.

**Ràng buộc.**

- Không đổi lệnh nào: `fgos run`, `fgos workflow …` giữ nguyên.
- Không có tình huống nào mà cài đặt bị bỏ qua trong im lặng, nhất là cài đặt sandbox: hoặc đọc đúng, hoặc từ chối và nêu cách sửa.
- Việc đổi tên không mở rộng quyền của agent ở bất kỳ thời điểm nào, kể cả lúc đang chuyển.
- Lịch sử không sửa: bản ghi, báo cáo và kế hoạch cũ giữ chữ cũ.
- Người dùng chỉ chuyển đổi một lần: mọi thay đổi tên nằm trong cùng một bản phát hành.

**Không làm.** Đổi tên trường trong bản ghi (`unitRunId`, `workflowRunId`), cú pháp `unit-run:`, trường `runner:` của file workflow,
trường `runner` của phiếu yêu cầu, `runnerNote`; đổi giá trị cài đặt; thêm tính năng cấu hình.

**Tiêu chí nghiệm thu.**

1. [core] Case mới mang mã `case-…`, unit mới mang mã `unit-…`; mã cũ vẫn mở, tổng hợp, chạy tiếp và dọn được. Có test cho từng nơi đọc tiền tố.
2. [core] Case nằm ở `.fgos/cases/`. Nâng cấp chuyển thư mục cũ sang mà không mất case nào; khi còn case đang được lái, hoặc cả hai
   thư mục đều có dữ liệu, nâng cấp từ chối và nêu tên. Worker `hostRead: blind` không đọc được cả hai tên thư mục.
3. [core] Chữ `attempt` chỉ một lượt chạy của agent được đổi thành `run`. Không lúc nào hai tiến trình cùng giữ một lượt chạy chỉ vì
   một bên nhìn tên khoá cũ, một bên nhìn tên mới.
4. [core] Nhóm cấu hình tên là `execution` ở bản chuẩn, project, máy và file tài khoản. Giá trị có hiệu lực trước và sau chuyển đổi
   bằng nhau, chứng minh bằng phép so tương đương sẵn có của `fgos config migrate`.
5. [core] File chưa chuyển vẫn được bản mới đọc đúng, kèm cảnh báo. File đã chuyển làm bản cũ từ chối thay vì bỏ qua. File có cả hai
   nhóm cùng giá trị thật thì bị từ chối. Mỗi trường hợp có test.
6. [core] Mọi đường dẫn trong `protectedConfigPaths` được bảo vệ dưới cả tên cũ và tên mới; có test cho cả khoá sandbox.
7. [core] Unit cũ có `configSnapshot.runner` vẫn `--resume` được với đúng cấu hình đã chụp.
8. [core] Tài liệu nằm ở `docs/platform/execution/`; không file đang bảo trì nào còn trỏ tới đường dẫn cũ; bảng phạm vi ở
   `docs/platform/governance.md` dẫn được tên cũ sang nơi mới; các kiểm tra tài liệu xanh.
9. [core] Hàng khoá `runner` bị xoá; bốn câu báo lỗi ghi `fgos-runner` đổi thành `fgos`; danh sách nhận diện bản cài cũ giữ nguyên.
10. [core][live-proof: head:supervisor] Sau khi kích hoạt trên fg-server: `forgent`, `pkm` và `_demo-ps` có giá trị cấu hình như trước,
    một unit thật chạy trong sandbox, và một case cũ đọc được.
11. [core][live-proof: head:supervisor] Như tiêu chí 10 trên fg-server2.
12. [debt-ok] Tên module và kiểu nội bộ trong mã Rust (`runner_config`, `assignment_runner`, `RunnerConfigError`) đổi theo.

**Điểm còn mở, không chặn.** fg-server2 chưa được khảo sát: planner khảo sát trước khi chốt bước chuyển đổi. Kế hoạch nháp
`261127-1003-h2-step2-core-write-door` và `261201-2353-verification-eval-engine` nhắc nhiều tên cũ: planner xem có đụng nhau không.

**Nguồn.** p-oyp6kke6dh, ds-vglcrs66bb. Bản song sinh ds-bgbsashskw được discussion này thay.

## 1. Trạng thái hiện tại

Owner chọn B trong chat ngày 2026-12-25: đổi tên case, unit, attempt, và đổi cả `runner` trong cấu hình và tài liệu thành `execution`.
Owner đã duyệt thiết kế ở §6 (q-q5mhxirpit, #Q2: `Approve`, 2026-12-25). Chưa có mã nào thay đổi. Bước tiếp theo là lập kế hoạch từ
phần Hand-off.

## 2. Mục tiêu & đề bài

D-ADR0073 (bộ từ workflow / case / unit / pattern / run) chốt mỗi tầng một chữ, nhưng mã trong máy vẫn mang tên cũ, nên chữ "run" đang
gọi cả ba tầng: `wf-run-…` là case, `unit-run-…` là unit, `runs/NN` là một lượt. Cùng lúc, phần chạy agent có mã tên `execution` nhưng
cấu hình và tài liệu vẫn tên `runner`, một chữ còn được dùng cho người lái workflow và cho tiến trình chạy phiếu yêu cầu. Việc này đưa
tất cả về một bộ tên. Lợi ích là dễ đọc và một tên cho một thứ; chưa thấy sự cố nào do tên cũ. Cái khó không nằm ở việc thay chữ mà ở
việc chuyển mọi máy và mọi project sang tên mới mà không lặng lẽ mất cài đặt sandbox, bản ghi hay lượt chạy đang sống.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Phạm vi | owner chọn B trong chat ngày 2026-12-25: đổi cả `runner` trong cấu hình và tài liệu; owner duyệt thiết kế cùng ngày | §5 |
| Ba nghĩa cũ của "runner" | rõ: đã hết, cả ba là mã Node đã xoá | `docs/platform/workflow/spec.md:102`; `git ls-files src bin` rỗng |
| Các nghĩa khác của "runner" còn sống | rõ, **sửa kết luận trước**: ngoài cấu hình và tài liệu, chữ này còn là trường `runner:` của file workflow (ai lái workflow: `role` hoặc `case`), trường `runner` của phiếu yêu cầu (tiến trình đang chạy phiếu) và trường `runnerNote` của kết quả. Đề xuất: giữ (D7) | 8 file `domains/coding/workflows/*.yaml`; `packages/workflow/rust/src/definition/validate.rs:867`; `packages/run-supervisor/rust/src/head_request.rs:3019`; `docs/platform/runner/spec.md:74` |
| Tên trường trong bản ghi (`unitRunId`, `workflowRunId`) | đề xuất: không đổi | D-ADR0073 chỉ nêu mã, thư mục và "attempt"; trường nằm trong contract có phiên bản: khoảng 138 file có `unitRunId`/`unit_run_id`, 28 file có `workflowRunId`/`workflow_run_id` |
| Mã cũ trong lịch sử | đề xuất: giữ nguyên, vẫn đọc được; chỉ mã mới mang tiền tố mới | 1118 file được git theo dõi đang nhắc mã cũ; sửa lại sẽ làm hỏng trích dẫn. `is_case_id` nhận mọi tiền tố (`packages/execution/rust/src/case_paths/mod.rs:28`) |
| Chuyển thư mục `.fgos/workflow-runs/` | đề xuất: chuyển cả thư mục, không sửa nội dung | tìm trong 212 case trên fg-server: chỉ một case chứa đường dẫn thư mục, và đó là phần trích lời của chính dòng này |
| Tên `attempt` trong bản ghi cũ | rõ: bản ghi cũ giữ nguyên và vẫn đọc được; riêng khoá đang sống xem D3 | khoảng 76 file mã và contract có các tên này |
| Câu báo lỗi còn ghi `fgos-runner` | đề xuất: sửa bốn câu thành `fgos`; giữ `fgos-runner` ở các danh sách nhận diện hoặc dọn bản cài cũ | sửa: `apps/fgos/src/wiring/dispatch_decide.rs:273`, `:278`, `:284`, `packages/execution/checkout/src/work_remove.rs:252`, cùng bản ghi mẫu `packages/execution/contracts/execution-contract/effective.json`; giữ: `packages/distribution/rust/src/shim.rs:27`, `git_gate.rs:180`, `release_rows.rs:704`, `packages/holder-lock/rust/src/origin.rs:14` |
| Tham chiếu `unit-run:` trong đầu vào của bước workflow | đề xuất: không đổi, cùng lý do với tên trường | là cú pháp của contract, không phải mã; đọc ở `packages/workflow/rust/src/definition/validate.rs:120`, `packages/execution/rust/src/unit/mod.rs:328` và vài nơi khác |
| Hàng khoá `runner` | rõ: không mã nào lấy khoá này; xoá thay vì đổi tên (D6) | `packages/holder-lock/contracts/lock-registry.v1.json:32`, `packages/holder-lock/rust/tests/scope_rank.rs:25` |

Các con số là số file chứa từ khoá, tính cả test, và có file trùng giữa các nhóm.

**Chỗ mã phụ thuộc hình dạng mã** (tìm trong mã không phải test):

- Nơi sinh mã: case `apps/fgos/src/wiring/workflow_start.rs:447`, unit `packages/execution/engine/src/unit_run/start.rs:581`.
- Nơi đọc tiền tố `unit-run-`, phải hiểu cả mã cũ và mã mới: `packages/run-supervisor/rust/src/controller/sweep.rs:88` (rút gọn mã),
  `packages/run-result/rust/src/unit_summary.rs:194` (lọc thư mục unit; sót chỗ này thì unit mới biến mất khỏi bảng tổng hợp mà
  không báo lỗi), `packages/supervision/rust/src/keeper.rs:426` (phân biệt lượt chạy với phiên; sót thì keeper coi mã unit mới là
  một phiên).

**Chỗ mã nêu thư mục `workflow-runs`:** đường dẫn được dựng ở một nơi, `packages/execution/rust/src/case_paths/mod.rs:38`, nhưng bốn
chỗ khác ghi thẳng tên và phải đổi cùng lúc:

- `packages/execution/engine/src/confinement/policy/roots.rs:22` cùng contract `confinement-policy`: danh sách thư mục bị che với
  worker chạy `hostRead: blind`. Sót chỗ này thì worker đó đọc được hồ sơ của các case khác.
- `packages/questions/rust/src/refcheck.rs:158`: kiểm tra tham chiếu `case:` khi hỏi owner.
- `packages/component-authority/model/doors/list-run-directories.yaml:7`: luật tìm chỗ dựng lại thư mục case theo đúng chữ
  `workflow-runs`. Sót chỗ này thì luật không còn bắt được gì mà không báo.
- `.gitignore:28`: thư mục không được git theo dõi, nên việc chuyển diễn ra ở từng checkout trên từng máy, không đi theo commit.

**Chưa kiểm tra:**

- Bản ghi trên fg-server2. Trên fg-server, `pkm` (4 mục) và `_demo-ps` (3 mục) có cùng thư mục và không bản ghi nào chứa đường dẫn
  thư mục đó.

**Đã kiểm tra, `.gitignore` với thư mục mới `.fgos/cases/`** (`git check-ignore`, fg-server, 2026-12-25): `pkm` và `_demo-ps` đã bỏ
qua sẵn; `forgent` chưa, phải thêm dòng mới cùng lúc đổi thư mục; `skillstation` không bỏ qua cả tên cũ lẫn tên mới và chưa có case
nào, nên việc đổi tên không làm nó khác đi. Không project nào trong bốn project này có case được git theo dõi.

**Ràng buộc cho planner về lúc chuyển thư mục:** ngày 2026-12-25 trên fg-server có 12 case mà sự kiện cuối trong sổ không phải là
kết thúc (11 `binding`, 1 `unit.started`), sự kiện mới nhất cách khoảng 8 giờ; chưa kiểm tra case nào còn tiến trình sống. Việc chuyển phải xử lý được case chưa đóng, và một tiến trình của
bản phát hành cũ còn chạy sẽ ghi tiếp vào đường dẫn cũ.

**Khảo sát thêm cho phạm vi B** (`origin/main` tại `432e69e156`, 2026-12-25):

- **Bản fgOS cũ lặng lẽ bỏ qua nhóm cài đặt đã đổi tên.** Thử với bản đang kích hoạt trên fg-server, trong project tạm: file chỉ có
  `execution:` thì `fgos config check` chỉ cảnh báo `config-unknown-key`, còn `fgos dispatch decide` vẫn chạy với giá trị chuẩn. Đổi
  dòng đầu thành `@fgos:v2` cũng không chặn được. Khi để lại `runner: "moved to execution; upgrade fgOS"` thì `decide` từ chối, nêu
  file và dòng: `config-key-out-of-scope project:config.yaml:3:1 runner`.
- **Bảng quyền chặn theo tên cũ:** `protectedConfigPaths` có 7 hàng `runner.*` (`packages/session-host/contracts/head-permissions.v1.json:11`).
  Sót chỗ này thì agent sửa được cài đặt sandbox. Test hiện có chỉ duyệt các khoá chứa lệnh
  (`packages/session-host/rust/tests/permissions.rs:716`), không bao `confinement`.
- **Nơi có nhóm `runner` trên fg-server:** `~/.fgos/config.yaml`; tài khoản ở `~/.fgos/private/accounts.yaml` (theo spec Config, chưa
  mở file); project `forgent` (git theo dõi file này), `pkm`, `_demo-ps` (không theo dõi).
- **Bản ghi unit chụp lại cấu hình:** 637 bản ghi có `configSnapshot.runner`; `fgos run --resume` đọc lại phần đó
  (`packages/execution/engine/src/unit_run/start.rs:905-945`).
- **File mã nhắc khoá `runner.*`:** apps 11, packages 74, core 10, domains 1 (đếm theo tên khoá, gồm test trong các thư mục đó); thêm test Node.
- **Tài liệu:** thư mục `docs/platform/runner/` có 21 file; 460 file nhắc tới nó, trong đó 214 là lịch sử (`plans/`, `docs/history`,
  `docs/distillery`) và 246 là file đang bảo trì.
- **Tên mới không đụng ai:** chưa có nhóm cấu hình nào tên `execution`, chưa có `docs/platform/execution/`. Component sở hữu đã tên
  `execution-core`, mã ở `packages/execution`.
- **Case trên fg-server:** 284; sự kiện cuối trong sổ là `case.closed` ở 165, `settle` ở 100, `workflow.fail` ở 8, `binding` hoặc
  `unit.started` ở 11. Chưa kiểm tra case nào còn tiến trình sống.
- **Đường dẫn thư mục case trong bản ghi unit:** 9 file JSON dưới `.fgos/assignments/` có chữ `workflow-runs/`; planner kiểm tra có file
  nào được đọc lại khi chạy tiếp unit cũ hay không.

**Chưa kiểm tra:** cấu hình và bản ghi trên fg-server2, và mọi máy khác có dùng fgOS.

## 4. Quyết định đã chốt

Có hiệu lực từ khi owner duyệt ngày 2026-12-25 (q-q5mhxirpit). Nền: D-ADR0073 (owner, 2026-10-24).

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Mã mới `case-<ms>-<hex>` và `unit-<ms>-<hex>`; mã cũ giữ nguyên, mọi nơi đọc hiểu cả hai | sửa mã cũ làm hỏng trích dẫn trong hơn một nghìn file |
| D2 | `.fgos/workflow-runs/` thành `.fgos/cases/`, chuyển lúc nâng cấp; sandbox che cả hai tên | thư mục không nằm trong git nên từng máy phải tự chuyển |
| D3 | `attempt` thành `run` trong Run Supervisor và Execution; khoá của lượt đang sống phải được cả hai phía nhìn thấy, hoặc nâng cấp đợi lượt đó xong | bản cũ còn chạy qua lúc nâng cấp |
| D4 | Nhóm cấu hình `runner` thành `execution`; các khoá con giữ tên | trùng tên component `execution-core` và mã `packages/execution` |
| D5 | Bản mới đọc được file chưa chuyển, dịch tên ở đúng một chỗ khi nạp file; file đã chuyển để lại dòng `runner: "moved to execution; upgrade fgOS"` | §3: thiếu dòng này thì bản cũ bỏ qua cài đặt mà không báo |
| D6 | `docs/platform/runner/` thành `docs/platform/execution/`; xoá hàng khoá `runner` | không mã nào lấy khoá đó, đổi tên một thứ chết là thừa |
| D7 | Giữ trường `runner:` của file workflow, trường `runner` của phiếu và `runnerNote` | nghĩa khác (ai lái, tiến trình nào chạy) và là trường của contract; sau D4 không còn trùng với tên một phần của hệ thống |

## 5. Q&A log

- 2026-12-25, shaper: hỏi owner phạm vi (q-h6gb62hxua). Khuyến nghị: đổi case, unit, attempt; giữ `runner`. Lựa chọn khác: đổi cả
  `runner` trong cấu hình và tài liệu; hoặc không đổi gì trong máy và đóng việc. Không có trả lời thì discussion để mở.
- 2026-12-25, shaper (phiên tiếp theo): q-h6gb62hxua vẫn mở. Trong lúc chờ đã kiểm tra các điểm không phụ thuộc phạm vi: hàng khoá
  `runner` không còn ai lấy; thêm hai nơi đọc tiền tố `unit-run-` và ba nơi ghi thẳng tên thư mục, trong đó có danh sách che của
  worker `blind`. Không điểm nào làm đổi các lựa chọn hay khuyến nghị đã gửi owner.
- 2026-12-25, shaper (phiên thứ ba): q-h6gb62hxua vẫn mở. Đã kiểm tra `.gitignore` của bốn project trên fg-server: chỉ `forgent` cần
  thêm dòng cho thư mục mới. Không làm đổi các lựa chọn hay khuyến nghị đã gửi owner.
- 2026-12-25, owner yêu cầu quét lại mã. Quét `origin/main` tại `432e69e156`, 350 commit sau điểm gốc của nhánh này: số file có tên cũ
  không đổi (mã case 12, mã unit 117, thư mục 23, attempt 76), chưa phần nào của việc đổi tên được làm. Thêm một nơi ghi thẳng tên
  thư mục (luật `list-run-directories`) và phân rõ chỗ nào của `fgos-runner` sửa, chỗ nào giữ. Lựa chọn và khuyến nghị của
  q-h6gb62hxua không đổi.
- 2026-12-25, owner trong chat, sau khi hỏi vì sao đổi `runner` và có đáng đổi thành `execution` không: "B. làm thật kỹ đi". Shaper đã
  khuyên A và nêu chi phí của B trước khi owner chọn; tên `execution` là tên đã nêu kèm lựa chọn B.
- 2026-12-25, shaper: khảo sát phạm vi B và viết §6. Hai điều trước đây nói chưa đúng, nay sửa: (1) "runner" không chỉ còn nói về phần
  chạy agent, còn ba trường khác (D7); (2) số file mã phải đổi cho cấu hình là khoảng 96 trong `apps`, `packages`, `core`, `domains`,
  không phải 115.
- 2026-12-25, shaper: xin duyệt thiết kế bằng q-q5mhxirpit, thay q-h6gb62hxua.
- 2026-12-25, owner trả lời q-q5mhxirpit: `Approve` (ghi qua secretary). Phạm vi được phép: lập kế hoạch và làm đúng thiết kế ở §6, gồm
  đổi tên các khoá cấu hình được bảo vệ, chuyển cấu hình của máy và project khi nâng cấp, và thay điều kiện hoàn thành của
  p-oyp6kke6dh. Không được: đổi giá trị cài đặt, nới quyền hay sandbox của agent, đổi tên lệnh, sửa lịch sử.

## 6. Thiết kế đã chốt {#design}

**Bảng tên.**

| Thứ | Tên cũ | Tên mới | Dữ liệu cũ |
|---|---|---|---|
| Mã case | `wf-run-…` | `case-…` | giữ, vẫn đọc |
| Mã unit | `unit-run-…` | `unit-…` | giữ, vẫn đọc |
| Thư mục case | `.fgos/workflow-runs/` | `.fgos/cases/` | chuyển cả thư mục, không sửa nội dung |
| Một lượt chạy | `attempt` | `run` | giữ, vẫn đọc |
| Nhóm cấu hình | `runner.*` | `execution.*` | chuyển, có sao lưu |
| Tài liệu | `docs/platform/runner/` | `docs/platform/execution/` | file lịch sử giữ đường dẫn cũ |
| Hàng khoá | `runner` | không còn | xoá |

**Chuyển cấu hình.** Bản mới có một chỗ dịch duy nhất, lúc Config nạp từng file: nhóm `runner` trong file được hiểu là `execution`, kèm
cảnh báo. Mọi mã phía sau chỉ biết `execution`. Nhờ vậy thứ tự "đưa mã lên main" và "kích hoạt bản mới" không làm hệ thống đang chạy
dừng lại: bản cũ vẫn đọc file cũ, bản mới đọc được cả hai.

```mermaid
flowchart TD
  F[File cấu hình] --> N{Trong file có gì?}
  N -->|chỉ runner| A[Bản mới: đọc như execution, cảnh báo]
  N -->|execution và dòng đã dời| B[Bản mới: đọc bình thường]
  N -->|execution và runner có giá trị| C[Từ chối, nêu cả hai dòng]
  B --> O[Bản cũ gặp file này: từ chối, nêu file và dòng]
  A --> M[Nâng cấp hoặc fgos config migrate: sao lưu, đổi tên, so giá trị, để lại dòng đã dời]
  M --> B
```

- File của máy, file tài khoản và file project không được git theo dõi: `fgos init` (chạy ở cuối mỗi lần nâng cấp) tự chuyển.
- File project được git theo dõi: `init` không tự sửa, vì một file đang sửa dở ở checkout chính chặn mọi lần đưa mã lên main. Người của
  project chạy `fgos config migrate` rồi commit, sau khi mọi máy dùng project đó đã lên bản mới. Với `forgent` là fg-server và fg-server2.
- Dùng lại sao lưu, phép so tương đương và khoá ghi của `packages/config/rust/src/migrate.rs`, không xây cơ chế thứ hai.
- Chỗ dịch là đường tạm: nó được xoá bằng một việc riêng khi mọi máy và project đã chuyển. Planner ghi việc đó thành follow-up có hạn.

**Quyền.** `protectedConfigPaths` liệt kê cả `runner.…` và `execution.…` trong cùng commit đổi tên nhóm, và giữ tên cũ tới khi chỗ dịch bị
xoá: chừng nào tên cũ còn được đọc thì sửa được nó cũng là sửa được sandbox.

**Chuyển thư mục case.** Diễn ra lúc nâng cấp, dưới khoá, khi không case nào đang được lái. Case chưa đóng nhưng không ai lái thì chuyển
bình thường. Một tiến trình bản cũ ghi lại vào thư mục cũ sau đó phải bị phát hiện và nêu tên, không bị bỏ qua. Bốn chỗ ghi thẳng tên thư
mục (§3) đổi cùng lúc.

**Lượt chạy đang sống.** Khoá `attempt.lock` do một tiến trình sống giữ. Bản mới phải thấy khoá dưới tên cũ trước khi coi một lượt là vô
chủ. Planner chọn: nhìn cả hai tên, hoặc bắt nâng cấp đợi các lượt cũ xong.

**Cách chia.** Một kế hoạch, một bản phát hành. Lý do: mỗi bản phát hành đổi tên là một lần mọi máy phải chuyển đổi. Đường lùi: bản sao
lưu cấu hình, và chuyển ngược tên thư mục; quay về bản cũ cần khôi phục hai thứ này trước, nếu không bản cũ sẽ từ chối cấu hình.

**Mức rủi ro: cao.** Việc này chạm bảng quyền, danh sách che của sandbox và cấu hình của mọi project.

## 7. Danh mục hạng mục / task {#tasks}

Các việc 1, 2, 3, 5 tách được với nhau; planner quyết định thứ tự theo file dùng chung. Kiểm nháp cho mọi việc:
`fgos coding test run --base <branch point>`, rồi `fgos release check --worktree <path>`.

### 1. Mã case, mã unit và thư mục case {#task-ids-and-cases}

Mục tiêu: tiêu chí 1, 2. Quyết định: D1, D2. Điểm chạm: các danh sách ở §3.

### 2. `attempt` thành `run` {#task-attempt-to-run}

Mục tiêu: tiêu chí 3. Quyết định: D3. Điểm chạm chính: `packages/run-supervisor`, `packages/execution/engine/src/assignment_runner`,
`packages/workflow/rust/src/proposer.rs`, `packages/holder-lock/rust/src/status.rs`, `apps/fgos/src/wiring/doctor/run_supervisor.rs`.
Không đổi chữ `attempt` mang nghĩa thường (thử lại, `fgos.land.attempt`, số lần gặp trở ngại).

### 3. Nhóm cấu hình `execution` {#task-config-section}

Mục tiêu: tiêu chí 4, 5, 6, 7. Quyết định: D4, D5. Điểm chạm chính: `core/config-schema/runner.schema.yaml`,
`core/config-standard/runner.yaml`, `packages/config`, `packages/session-host/contracts/head-permissions.v1.json`, mọi nơi đọc khoá.
Bảng quyền đi cùng commit với tên nhóm.

### 4. Chuyển đổi khi nâng cấp {#task-upgrade-steps}

Mục tiêu: phần nâng cấp của tiêu chí 2, 4, 5; chuẩn bị tiêu chí 10, 11. Phụ thuộc việc 1, 2, 3. Điểm chạm chính:
`apps/fgos/src/wiring/init.rs`, `packages/config/rust/src/migrate.rs`, `packages/config/rust/src/relocate.rs`.

### 5. Thư mục tài liệu và các tên còn lại {#task-docs-and-leftovers}

Mục tiêu: tiêu chí 8, 9, 12. Quyết định: D6, D7. Các file sinh ra từ `core/` (skill, `AGENTS.md`) được dựng lại bằng lệnh, không sửa tay.
