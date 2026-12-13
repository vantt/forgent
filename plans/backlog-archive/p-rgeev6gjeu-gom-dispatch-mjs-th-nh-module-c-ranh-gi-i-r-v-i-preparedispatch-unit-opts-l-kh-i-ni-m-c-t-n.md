---
id: p-rgeev6gjeu
title: Gom dispatch.mjs thành module có ranh giới rõ, với prepareDispatch(unit, opts) là khái niệm có tên…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Gom src/runner/dispatch.mjs (2204 dòng, 6 concern lẫn trong một file) thành các module có ranh giới rõ, với prepareDispatch(unit, opts) là khái niệm có tên ở giữa; dispatch.mjs giữ lại làm barrel re-export.

== VÌ SAO ĐỔI HÌNH (D7) ==

Bản đầu của item này là "thêm cờ --work vào executeExecutorCli". Đó là thêm một cửa thứ mười một vào một đống mười cửa rời rạc rồi tự trấn an bằng chữ "additive" -- làm phân mảnh nặng thêm một bậc chứ không sửa gì.

Đo thật trên file: 2204 dòng, chứa 6 concern tách bạch được nhưng không có ranh giới nào giữa chúng:
 - assembly prompt: buildPrompt (111-172)
 - config: load + defaults + 7 hàm validate*Shape + các vựng đóng băng (173-966) -- 794 dòng, 36% cả file
 - resolve: modelForTier, resolveExecutorIdForPurpose, resolveExecutorAndOverrides, resolveExecutorConfig, buildAgentTypeExecutor (967-1274)
 - mechanism: decideDispatchMechanism, decideExecutorDispatchMechanism (1275-1374)
 - transport: captureDispatchAttestation, resolveExecutorCommand, teeChunk, cliSpawnAdapter, httpAdapter, EXECUTOR_ADAPTERS (1375-1660)
 - hành vi dispatch + CLI doors: executorIdForWork, spawnWorker, logExecutorDispatch, executeExecutorCli, decideExecutorCli (1661-2204)

Đó là chỗ "tùm lum" thật: không phải dispatch phức tạp, mà sáu mối quan tâm dùng chung một file nên cái nào cũng rò vào lý luận của cái kia.

== HÌNH DẠNG ĐÍCH ==

src/runner/dispatch/config.mjs     -- load, defaults, mọi validate*Shape, vựng đóng băng
src/runner/dispatch/resolve.mjs    -- unit -> executor -> model/tier/command
src/runner/dispatch/mechanism.mjs  -- in-process / out-of-process / unavailable
src/runner/dispatch/transport.mjs  -- adapters, spawn, attestation, tee
src/runner/dispatch/prepare.mjs    -- KHÁI NIỆM MỚI, xem dưới; buildPrompt về đây (nó là assembly payload)
src/runner/dispatch/cli.mjs        -- cửa CLI mỏng: execute / decide / log
src/runner/dispatch.mjs            -- BARREL re-export, giữ nguyên mọi named export

Barrel là điều kiện an toàn, không phải trang trí: 13 file đang import từ runner/dispatch.mjs (bin/fgos.mjs, bin/fgos-runner.mjs, src/setup/registrations.mjs, scripts/dispatch-decide-hook.mjs, scripts/project-agents.mjs, test/runner/dispatch.test.mjs, ...). Với barrel thì KHÔNG file nào phải sửa một dòng, nên việc gom chứng minh được là behavior-neutral.

== prepareDispatch -- khái niệm có tên ==

  prepareDispatch(unit, opts) -> { payload, transport, economics, refusal? }

 - `unit` mang `kind`: lifecycle-bearing (work + child-work) | ephemeral (ad-hoc task <scope>#p<n>, research fan-out branch) -- D5. Builder BIẾT KIND, không phải đặc lệ cho work item.
 - refusal là GIÁ TRỊ TRẢ VỀ CÓ KIỂU, không phải exception, và không ai được lách. Nguyên văn beehive: "prepare KHÔNG BAO GIỜ lách một refusal".
 - Kiểm tính hợp lệ của lời gọi tại đây: lifecycle-bearing mà chưa status doing -> refusal (claim-ownership của beehive: "payload dispatch LÀ thẩm quyền hành động trên cell -- prepare không được phát nó cho người chưa cầm claim"); footprint rỗng -> refusal, vì footprintDiffHits (frozen-judge.mjs:69-100) miễn trừ footprint rỗng nên không đòi ở đây thì kiểm tra ranh giới file im lặng vô hiệu.
 - Tự ghi executor.dispatch: builder biết sẵn id/provider/command/model nên gọi logExecutorDispatch luôn. HỆ QUẢ: Step B.5 của .agents/skills/_shared/executor-dispatch-fallback.md (ship bởi tsk-3kl, 2026-08-18) BỊ SUPERSEDE -- xoá lời dặn gõ tay lại bốn giá trị mà chính kết quả execute vừa trả về. Lời dặn nhường chỗ cho cơ chế.
 - `economics` để sẵn chỗ cho tsk-492 (mức tin về việc model nào THẬT SỰ chạy). Item này KHÔNG tính giá trị đó -- chỉ để slot, vì tính nó cần discovery của tsk-1xm trước.

== MỌI CỬA ĐI QUA NÓ ==

 - execute --work <id>  -> cửa CLI mỏng phủ lên prepareDispatch (lifecycle-bearing)
 - execute --task ...   -> cửa anh em cho ephemeral, KHÔNG làm ở item này nhưng hình dạng phải để ghép vào được
 - spawnWorker          -> đường tự động cũng gọi prepareDispatch => hai đường hội tụ, đúng mục đích D6
 - hook PreToolUse      -> gọi CÙNG lõi kiểm => lưới và khuôn đọc chung một luật

Nguồn hình dạng: beehive prepareDispatch() -- "NƠI DUY NHẤT sinh payload cho mọi dispatch bee sở hữu (Agent / spawn_agent / Bash)". Xác nhận còn sống ở v2.7.0: dispatch wave dùng ĐÚNG cùng đường claim+reserve+payload như per-cell prepare (docs/knowledge/areas/workflow-state/dispatch.md).

== RANH GIỚI, ĐỪNG VƯỢT ==

 - KHÔNG quyết định lại cơ chế dispatch: tsk-5tm-3 D5 cấm, Step A (decide) đã quyết. prepareDispatch kiểm tính hợp lệ của lời gọi, là việc khác.
 - KHÔNG đổi D-ADR0033 (config thắng hasLiveTaskAccess cho executor cli-spawn-shaped).
 - KHÔNG đổi hành vi: đây là gom + đặt tên, mọi named export giữ nguyên qua barrel. Bất kỳ thay đổi hành vi nào lọt vào đây là ngoài phạm vi.
 - KHÔNG tính economics (tsk-492), KHÔNG làm allowlist năng lực (tsk-1xm).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2uf-1
old status: blocked
kind: feature
deps: tsk-2uf
refs: docs/history/dispatch-activation-and-handoff-redesign/CONTEXT.md, docs/history/dispatch-activation-and-handoff-redesign/plan.md
