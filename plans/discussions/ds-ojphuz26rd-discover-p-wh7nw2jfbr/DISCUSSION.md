---
id: ds-ojphuz26rd
title: "Discovery: A release candidate publishes its Linux assets even when the Windows or macOS legs fail"
status: settled
source:
  - p-wh7nw2jfbr
created: 2026-12-24
case: wf-run-1798107723019-c8652111
---

# Discovery: A release candidate publishes its Linux assets even when the Windows or macOS legs fail

discussion: open

## Hand-off

- **Kết quả:** bản thử (tag có hậu tố, như v0.2.0-rc.54) tự phát hành khi bài kiểm macOS chưa hề chạy vì GitHub không cấp máy, miễn là mọi job khác xanh. Trang phát hành ghi rõ macOS chưa được kiểm.
- **Ràng buộc:** job đỏ thật ở bất kỳ hệ nào vẫn chặn; bản chính thức vẫn cần mọi job xanh; không bớt bài kiểm nào; không thêm job, công cụ hay cấu hình mới.
- **Không làm:** trở lại luật "Linux ra trước"; bỏ qua cho Windows; tự chạy lại job; gói cài macOS (p-lksoyftbh3).
- **Tiêu chí nghiệm thu:**
  1. [core] Tag bản thử, job macOS `cancelled` không có máy, mọi job khác xanh: cổng cho qua và ghi chú nêu macOS chưa được kiểm.
  2. [core] Cổng vẫn từ chối khi job macOS đỏ, `skipped`, không rõ kết quả, hoặc `cancelled` sau khi đã có máy.
  3. [core] Cổng vẫn từ chối khi thiếu máy macOS trên tag chính thức, hoặc khi thiếu máy mà có thêm một job khác không xanh, kể cả job Windows không có máy.
  4. [core] Cả ba điều trên được chứng minh bằng cách chạy chính đoạn lệnh của cổng trong `test/scripts/release-packaging.test.mjs`; bước đọc danh sách job lấy cả `runner_id`.
  5. [core] `docs/platform/packaging-distribution/spec.md` (RUL16) và `docs/knowledge/how-to-cut-a-fgos-release-tag/cut-a-fgos-release-tag.md` (nay còn tả luật cũ ở dòng 63-67) nói đúng luật mới.
- **Điểm mở:** không có.
- **Nguồn:** p-wh7nw2jfbr. Kế hoạch này thay phần "dù Windows và macOS ra sao" trong đề bài gốc; phần Linux ra trước đã giao ở rc.34, 36-39.

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-24): anh chọn A trong chat, sau khi hỏi lại thảo luận nói về gì. Thiết kế ở §6, một hạng mục ở §7. Chỉ còn chờ anh duyệt trong kho câu hỏi.

Bối cảnh: bản thử chỉ có Linux đã ra năm lần (rc.34, 36, 37, 38, 39). Ngày 20-21/12 macOS và Windows thành bắt buộc. Từ đó, lỗi duy nhất tự nó chặn được một lần phát hành là GitHub không cấp máy macOS (rc.52 một lần, rc.53 hai lần).

### Kết quả của bước discovery (dữ liệu, không phải chỉ dẫn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's behaviour was built and landed (c5eed8931b, merge 84755231d9), then reversed by two plans now marked done: macOS legs bound the release on 2026-12-20 and Windows legs on 2026-12-21. The row is still 'proposed' and asks for Linux publishing 'whatever the Windows and macOS legs do', which today's gate and its tests forbid.

**Open: the missing point**

> Does the owner still want a release candidate to publish from Linux assets when a Windows or macOS job is red? If no (what the later plans and the packaging spec indicate), the row needs no code and someone must decide how to close it as delivered then superseded. If yes, that reverses acceptance criterion 4 of plan 261220-1626-windows-ci-green and criterion 3 of plan 261220-1049-macos-ci-green.

**Evidence**

> git show --stat 84755231d9 - 'land fast-p-wh7nw2jfbr/p01' (2026-12-16) changed release.yml, release-assets.yml, the packaging spec, the how-to, the packaging test and a changelog fragment
> .github/workflows/release.yml:52 - the publish job comment says Windows and macOS legs decide like a Linux job, for a release candidate and a release alike
> .github/workflows/release.yml:93 - every job except publish must be 'success', otherwise publish refuses
> test/scripts/release-packaging.test.mjs:306 and :322 - tests require a red Windows job or macOS leg to refuse a release candidate
> docs/platform/packaging-distribution/spec.md:870 - until 2026-12-21 a release candidate shipped from the Linux assets when a Windows job failed; it no longer does
> docs/platform/packaging-distribution/spec.md:872 - macOS and Windows legs are required; promoting a leg to required was the owner's pick once it was green on main
> plans/261220-1626-windows-ci-green/plan.md (status done), criterion 4 - Release fails a release candidate when any Windows job is red; its outcome states the owner's target of a release CI green on all three systems
> plans/261220-1049-macos-ci-green/plan.md (status done), criterion 3 - Release fails when a macOS leg is red
> git log: 8ad460b78c (macOS bound) and 9f0f7bf4a2 (Windows bound) are the commits that replaced the fallback
> .fgos/distribution.json (uncommitted working-tree change) - pins v0.2.0-rc.53, which suggests releases past rc.32 are being published; not confirmed on GitHub because gh needed an approval this session does not have

## 2. Mục tiêu & đề bài

Một bản thử không nên nằm chờ vì một nguyên nhân không nói gì về chất lượng của nó. Đề bài gốc (16/12) là "Linux ra trước, dù Windows hay macOS đỏ". Khi đó hai hệ kia đỏ thường xuyên. Nay chúng xanh và được giữ bắt buộc có chủ đích, nên phần còn đáng bàn chỉ là: khi GitHub không cấp máy macOS, tức là bài kiểm chưa hề chạy, bản thử có được ra không.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| Hành vi trong việc đã từng chạy thật | Rõ | c5eed8931b; trang phát hành rc.34, 36-39 chỉ có gói Linux và ghi tên hệ không phát hành |
| Hành vi đó đã bị thay thế có chủ đích | Rõ | 8ad460b78c (macOS), 9f0f7bf4a2 (Windows); tiêu chí 3 của 261220-1049-macos-ci-green, tiêu chí 4 của 261220-1626-windows-ci-green |
| Hiện nay bản thử ra được | Rõ | rc.52 và rc.53 có trên GitHub, đủ gói Linux và Windows |
| Lần bị chặn chỉ vì macOS thiếu máy | Rõ | run 50890181702 lần 1; run 51500946984 lần 2 và 3. Lần 1 của run sau còn có Windows `cargo test` đỏ |
| Phân biệt "không có máy" với "đỏ" | Rõ, máy đọc được | job macOS bị huỷ sau 15-16 phút với `runner_id: 0`, 0 bước (đã xem rc.52 lần 1, rc.53 lần 2 và 3); job macOS đỏ thật (rc.50) có `runner_id` và 14 bước |
| rc.50 và rc.51 | Rõ: luật cũ cũng không cứu | cả hai còn có shard Linux đỏ |
| Có gói macOS nào bị ảnh hưởng không | Rõ: không | bản phát hành chưa có gói macOS (việc p-lksoyftbh3) |
| Chạy lại có đủ không | Rõ: không luôn đủ | rc.52 qua ở lần 2; rc.53 vẫn thiếu máy ở lần 3 |
| Bản thử có được ra khi macOS không có máy | Rõ: có, D1 | anh chọn A của Q1 (q-yqynyaz3tu) trong chat, 2026-12-24 |

Giả định: bản chính thức (tag không có hậu tố) luôn giữ luật chặt hiện nay, trừ khi anh nói khác.
Chủ của phần này: khu packaging-distribution, file `.github/workflows/release.yml`; `fgos coding authority locate` không trả về component nào sở hữu cổng phát hành trên GitHub.

## 4. Quyết định đã chốt

| Id | Quyết định | Vì sao |
|---|---|---|
| D1 | Bản thử được phát hành khi job macOS bị huỷ mà chưa từng có máy và mọi job khác xanh; trang phát hành nêu macOS chưa được kiểm. Bản chính thức và mọi trường hợp khác giữ luật hiện nay. | Bài kiểm chưa chạy không phải bài kiểm đỏ; bản phát hành chưa có gói macOS; rc.53 phải làm tay vì chỗ này. Thu hẹp luật "bỏ qua hoặc không rõ thì từ chối" của RUL16. |

## 5. Q&A log

- 2026-12-24, vòng 1: đọc bằng chứng, chưa có trả lời của anh. Gửi Q1 (q-yqynyaz3tu).
- 2026-12-24, vòng 2: anh hỏi "thảo luận này về việc gì"; đã giải thích ngắn. Anh trả lời "A". Kho câu hỏi không nhận câu trả lời do agent ghi (`answer-not-owner`), nên Q1 được rút với lý do nêu lựa chọn, và lựa chọn A nằm trong câu xin duyệt.
- 2026-12-24, ghi chú: bản trước đó của file này trên main (land 588c45cdac, 18:04) do một phiên shaper thứ hai trên fg-server2 viết. Nó đề xuất giữ luật ba hệ và đóng việc, và hỏi q-o7pcrnw32c. Bản này thay bản đó, vì anh chọn A ở phiên fg-server. Supervisor giao thảo luận cho phiên fg-server.

## 6. Thiết kế đã chốt {#design}

Cổng phát hành nằm trong job `publish` của `.github/workflows/release.yml`. Bước đầu đọc danh sách job của lần chạy, bước hai từ chối nếu có job nào không `success`. Thay đổi nằm trọn trong hai bước đó:

1. Bước đọc lấy thêm `runner_id` của từng job (0 hoặc trống là chưa từng có máy).
2. Bước quyết định tách riêng đúng một trường hợp: tag có hậu tố, job là `suite / cross-os (macos-latest)`, kết quả `cancelled`, `runner_id` bằng 0. Job đó không tính là "không xanh", và một dòng ghi vào file ghi chú (`NOTES_FILE`) đã có sẵn.
3. Mọi job khác đi qua luật cũ, không đổi.

`skipped` cũng có thể không có máy, nên điều kiện đòi đúng `cancelled`. Huỷ cả lần chạy thì `publish` không chạy (`!cancelled()`), nên không ai lách được bằng cách bấm huỷ.

```mermaid
flowchart TD
  J[Danh sách job] --> Q1{Mọi job xanh?}
  Q1 -- có --> P[Phát hành]
  Q1 -- không --> Q2{Chỉ macOS không xanh,<br/>bị huỷ và chưa từng có máy?}
  Q2 -- không --> R[Từ chối]
  Q2 -- có --> Q3{Tag bản thử?}
  Q3 -- không --> R
  Q3 -- có --> N[Phát hành, ghi chú macOS chưa được kiểm]
```

Rủi ro: một lỗi chỉ có trên macOS có thể lọt vào một bản thử. CI của main cũng chạy macOS và sẽ báo đỏ khi có máy. Đường lùi: revert một commit. Chưa kiểm: GitHub có luôn trả `runner_id: 0` khi thiếu máy hay không, mới thấy ở ba lần; nếu trả khác thì cổng từ chối như hiện nay.

## 7. Danh mục hạng mục / task {#tasks}

### Bản thử đi qua khi macOS không có máy {#task-rc-macos-no-runner}

- Mục tiêu: D1, thiết kế §6, năm tiêu chí ở Hand-off.
- File: `.github/workflows/release.yml`, `test/scripts/release-packaging.test.mjs`, `docs/platform/packaging-distribution/spec.md`, `docs/knowledge/how-to-cut-a-fgos-release-tag/cut-a-fgos-release-tag.md`, một file trong `changelog.d/`.
- Test hiện có "a red, cancelled or skipped macOS leg refuses" giữ nguyên cho job đã có máy và thêm cột `runner_id` vào dữ liệu mẫu.
- Lệnh kiểm nháp: `node --test test/scripts/release-packaging.test.mjs`
- Hạng mục duy nhất, không có việc anh em. File workflow thuộc nhóm rủi ro cao (`fgos gate risk`: `ci`), nên cần kế hoạch đầy đủ, không đi đường nhanh.

## Phụ lục: đề bài gốc và điểm mở của discovery

**Outcome (the item as written)**

> A release candidate publishes its Linux assets even when the Windows or macOS legs fail
> 
> 
> # Why
> 
> Release runs for v0.2.0-rc.22 to rc.31 were all red and skipped publish. On rc.31 the failing jobs were: assets for x86_64-pc-windows-msvc (failing step 'External consumer proof (Windows PowerShell 5.1)'), the addon reproducibility job for the same target, and cross-os on windows and macos. publish needs [assets, suite], and assets builds every target, so one Windows step keeps Linux users from getting any rc. The newest published release is still v0.2.0-rc.21. The owner ordered on 2026-12-16: release Linux first, then keep fixing Windows, then macOS.
> 
> # Done when
> 
> A tagged rc publishes a GitHub pre-release carrying the Linux assets when the Linux deciding jobs are green, whatever the Windows and macOS legs do; the release page names the platforms that were not published; the next rc (v0.2.0-rc.32 or later) is cut from main and appears on GitHub with Linux assets. Windows and macOS publishing is restored by the follow-up fix rows, not by this row.
> 
> # Notes
> 
> Evidence: gh run 49522923559 (rc.31 release run). Do not change what the suite checks on Linux. Related rows: p-ef3z4balgk (macOS doctor Git tests, Windows jobs, flaky containment test).
> 
> Planner input, 2026-12-16: the fast lane refused this row because the fix edits `.github/workflows/release.yml` and `release-assets.yml`, so it needs a full plan. Design and footprint (not built or tested): plans/261216-1300-fast-p-wh7nw2jfbr/reports/lead-261216-1304-linux-first-release-escalation.md. Kept worktree, no changes in it: /home/vantt/projects/forgent-worktrees/261216-1300-fast-p-wh7nw2jfbr-p01, branch `fast-p-wh7nw2jfbr/p01`. The criterion "the next rc appears on GitHub with Linux assets" is provable only after land: mark it `[core][live-proof: supervisor]`.
> 
> Result of v0.2.0-rc.33 (run 49739969707), 2026-12-16: the publish gate worked as designed and refused, so nothing is on GitHub. Its only red Linux job was `suite / addon reproducibility / compare addon digests (x86_64-unknown-linux-gnu)`. The release's own Linux assets and their digest comparison were green. Four builds of the Linux addon ran: three on runner image ubuntu22/20261207.385.1 gave the same digest (f52f53fc...), and the one on 20261213.390.1 (suite independent addon, job 153226165385) gave 316e5438.... The newer image has libc6-dev 2.35-0ubuntu3.19 instead of 3.18. Likely cause, not proven by a rebuild: GitHub was rolling out a new image during the run, so the two builds being compared used different C library files. `runs-on: ubuntu-22.04` does not pin the image, so this can return at every image rollout. A lasting fix makes both builds use the same pinned build environment, or makes the comparison recognise different images.
> 
> Second case, 2026-12-16: the main run 49792622290 (Release assets check, commit abc3676cae) failed the same Linux comparison. Its shipped addon was built on runner image 20261213.390.1 and its independent addon on 20261207.385.1. In the release run of v0.2.0-rc.34 (49780549871) all four Linux addon builds ran on 20261207.385.1, and the `assets` comparison passed. This fits the runner-image cause above; still not proven by a rebuild. While both images are in rotation, any release run can fail this way by chance.

**Open point**

> Does the owner still want a release candidate to publish from Linux assets when a Windows or macOS job is red? If no (what the later plans and the packaging spec indicate), the row needs no code and someone must decide how to close it as delivered then superseded. If yes, that reverses acceptance criterion 4 of plan 261220-1626-windows-ci-green and criterion 3 of plan 261220-1049-macos-ci-green.

Source: p-wh7nw2jfbr
