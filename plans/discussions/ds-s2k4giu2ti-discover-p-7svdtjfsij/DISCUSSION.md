---
id: ds-s2k4giu2ti
title: "Discovery: A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory"
status: paused
source:
  - p-7svdtjfsij
created: 2026-12-24
case: wf-run-1798115018000-bc84dbbb
---

# Discovery: A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory

## 1. Trạng thái hiện tại

**Vòng 1 (2026-12-24).** Tác hại trong tên việc (RAM cạn vì `/tmp` của head) đã hết: `/tmp` nằm trên đĩa từ
`dee0cfb63d` (có trong `v0.2.0-rc.24`). Phần còn lại của "Done when" là dọn đầu ra tác vụ của agent CLI và một trần
dung lượng. Đo thật cho thấy đầu ra tác vụ không phải thứ làm đầy `/tmp`.

**Vòng 2 (2026-12-24).** Chủ dự án chọn A trong chat của phiên này: đóng việc, bỏ hai phần còn lại. Thảo luận tạm dừng,
không có gì để lập kế hoạch. Còn hai bước tay, không phải quyết định: ghi câu trả lời vào kho câu hỏi (cửa từ chối
shaper, `answer-not-owner`), và đóng dòng `p-7svdtjfsij`.

### Bằng chứng của vòng 1 (đo trên fg-server, 2026-12-24 khoảng 19:40)

- `/tmp` của chính head này là ext4, bind từ `~/.cache/fgos-confinement/<dispatch>/tmp`.
- Head lead `261222-1321`, sống 8 giờ 20 phút: `/tmp` 6,1 MB, trong đó đầu ra tác vụ 20 KB. Đây là một mẫu, đo bằng `du`
  trên thư mục đĩa, không phải trên `/proc/<pid>/root/tmp`.
- Tám sandbox có thư mục của agent CLI: đầu ra tác vụ mỗi cái từ 0 đến 20 KB.
- `/tmp` vẫn có thể lớn: sandbox của lead `261224-0022` trên fg-server2 lên 12 GB và được xoá khi dừng lead
  (`p-exymdhjk7h`). Không rõ 12 GB đó gồm những gì. Mẫu 6 GB ngày 13/12 là một thư mục build cargo trong scratchpad.
- Head đã có thư mục build riêng ngoài `/tmp`, có ngân sách (`cleanup.headTargetBudgetGb`,
  `docs/platform/agent-confinement/spec.md`). Agent vẫn có thể tự đặt chỗ build khác trong `/tmp`.
- Khi đĩa trống dưới sàn, land và khởi động phiên bị từ chối `held-low-disk` (`p-isgymk7mgn` ghi sàn 20 GiB trên
  fg-server). Sàn này không giới hạn riêng `/tmp` của từng head.
- Chưa đo: `/tmp` của các head đang sống trên fg-server2; agent CLI có tự dọn đầu ra tác vụ hay không.

### Kết quả discovery (nguyên văn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The harm in the title is already addressed in the source: each bwrap launch binds its own on-disk directory at /tmp (phase 9 of plan 261213-0816-stop-self-congestion, done), removed at settle or finalize-home. The plan keeps this row open. I found no mechanism that cleans the agent CLI's finished task outputs and no size cap on the sandbox /tmp.

**Open: the missing point**

> One scope decision: now that /tmp is on disk and no longer consumes RAM, should the row still deliver (a) cleanup of the agent CLI's finished task outputs on rotation and (b) a stated size cap for an 8-hour lead, or be closed or narrowed to what landed? The row asks for 'a stated cap' but states no value, and does not say what 'rotation' means. If (a) and (b) stay, shaping must fix the cap, the rotation event, and what happens when the cap is exceeded. Not checked: whether the agent CLI has its own retention or size setting for task outputs (web search was not permitted); it affects the design of (a), not this scope question. Also note that the measured 6 GB in one lead was a cargo target in the scratchpad, not task outputs, so cleaning task outputs alone would not have bounded that case.

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:963-973 - each launch allocates a private tmp directory and uses --bind <dir> /tmp; no --tmpfs /tmp remains
> packages/execution/engine/src/confinement/cleanup/marker.rs:65-74 - the default root is under XDG_CACHE_HOME or ~/.cache
> docs/platform/agent-confinement/spec.md:453-460 - settled fact: /tmp of a launch is on disk and removed at settle or finalize-home
> plans/261213-0816-stop-self-congestion/plan.md:4,10-12 - the plan is done and lists p-7svdtjfsij under keepOpen
> plans/261215-2006-plan-close-brings-source-rows-to-done/reports/rows-under-done-plans.md:43 - /tmp on disk since dee0cfb63d; not shown: task outputs cleaned on rotation, and an 8-hour lead under a stated cap
> plans/261213-0816-stop-self-congestion/phase-09-sandbox-tmp-on-disk.md:9-11 - 13 GB after about 7 hours; 6 GB of a later sample was a cargo target in the scratchpad
> plans/backlog/p-exymdhjk7h-an-ended-head-s-private-tmp-under-cache-fgos-confinement-is-never-cleaned-so-each-lead-that-builds-or-clones-there-leaves-gigabytes-behind.md:13-17 - cleanup of /tmp directories orphaned by an unclean end is a separate proposed row

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái |
|---|---|
| `/tmp` ăn RAM | Rõ: đã sửa, `/tmp` nằm trên đĩa |
| Dọn đầu ra tác vụ của agent CLI | Rõ về số đo: vài chục KB, dọn không đem lại gì đáng kể. Đã bỏ tiêu chí này (`q-fl5265i74s`, A) |
| Trần dung lượng `/tmp` | Đã bỏ (`q-fl5265i74s`, A): không trần, không cảnh báo |
| Sandbox còn sót sau khi head chết không sạch | Ngoài phạm vi: `p-exymdhjk7h` |
| Mục tiêu `p-o63guh5vrp` ghi "/tmp stay under their budgets" | Còn thiếu, đã nêu khi hỏi: chưa có ngân sách riêng cho `/tmp` của head; thuộc về mục tiêu đó |

## 4. Quyết định đã chốt

- 2026-12-24, chủ dự án, trong chat (`q-fl5265i74s`, lựa chọn A): đóng `p-7svdtjfsij`, coi là đã giao bằng phần đưa `/tmp`
  ra đĩa (`dee0cfb63d`, plan `261213-0816-stop-self-congestion` phase 9). Bỏ phần dọn đầu ra tác vụ và phần trần dung
  lượng. Không đổi mã, không đổi quyền sandbox, không quyết gì về `p-exymdhjk7h`. Mở việc mới nếu `/tmp` của một phiên
  làm đĩa xuống dưới sàn.

## Hand-off

discussion: open

**Kết quả:** không có kế hoạch. Để đóng dòng: bỏ `p-7svdtjfsij` khỏi `keepOpen` của plan `261213-0816-stop-self-congestion`
(plan đã `done` và có dòng này trong `source`), rồi để checkpoint đóng dòng.

**Outcome (the item as written)**

> A confined head's private /tmp lives in RAM and the agent CLI's task outputs fill it (13 GB in one lead), exhausting host memory
> 
> 
> # Why
> 
> On 2026-12-13 host memory ran out (about 1 GB of 30 GB available, swap full, Shmem 19.9 GB) while two lead heads ran the speed plans 261213-0816-fast-lane-and-unblocking and 261213-0816-land-and-run-fail-early-visible. Each confined head runs under bwrap with a private --tmpfs /tmp; the agent CLI's own tool-output directory (/tmp/claude-1000) inside it is never cleaned and reached 13 GB in one sandbox and 2.6 GB in the other (du on /proc/<pid>/root/tmp). Workers then timed out in cold cargo compiles, land and resource-check gates hit ETIMEDOUT, and one lead's request socket died. Sleeping both leads freed about 15 GB at once. Friction class confined-tmpfs-fills-ram. Changing what the sandbox mounts is a trust-boundary change and needs the owner's choice.
> 
> # Done when
> 
> A confined head's /tmp (or at least the agent CLI's temp directory) no longer grows host RAM without bound: it is bound to disk under the assignment directory or size-capped, and the agent CLI's finished task outputs are cleaned on rotation; a lead running for 8 hours keeps its sandbox /tmp under a stated cap, measured with du on /proc/<pid>/root/tmp.
> 
> # Notes
> 
> Source: plans/reports/audit-261213-0036-coding-domain-speed-audit.md (follow-up found while running plan 261213-0816-stop-self-congestion). Candidate home: a new phase of 261213-0816-stop-self-congestion once the owner chooses.

**Open point**

> One scope decision: now that /tmp is on disk and no longer consumes RAM, should the row still deliver (a) cleanup of the agent CLI's finished task outputs on rotation and (b) a stated size cap for an 8-hour lead, or be closed or narrowed to what landed? The row asks for 'a stated cap' but states no value, and does not say what 'rotation' means. If (a) and (b) stay, shaping must fix the cap, the rotation event, and what happens when the cap is exceeded. Not checked: whether the agent CLI has its own retention or size setting for task outputs (web search was not permitted); it affects the design of (a), not this scope question. Also note that the measured 6 GB in one lead was a cargo target in the scratchpad, not task outputs, so cleaning task outputs alone would not have bounded that case.

Source: p-7svdtjfsij
