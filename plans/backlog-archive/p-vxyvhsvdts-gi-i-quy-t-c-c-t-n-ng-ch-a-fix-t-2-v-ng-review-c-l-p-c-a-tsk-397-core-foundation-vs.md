---
id: p-vxyvhsvdts
title: Giải quyết các tồn đọng chưa fix từ 2 vòng review độc lập của tsk-397 (core-foundation vs…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Giải quyết các tồn đọng chưa fix từ 2 vòng review độc lập của tsk-397 (core-foundation vs domain-boundary reorg), theo thứ tự ưu tiên:

1. executorIdForWork (src/runner/dispatch/cli.mjs) nhận tham số role nhưng chưa dùng -- D15 dự định mở rộng resolution key thành (domain, stage, role) nhưng role vẫn bị bỏ qua hoàn toàn; JSDoc mô tả hành vi role không tồn tại (finding H4/round2).
2. workflow-stage-graphs.mjs: khi build domainObj, registryData (từ registry.yaml) được spread SAU workflow fields (stages/transitions/skillMap/taskSpecMap), khiến registry.yaml có thể âm thầm override workflow -- trong khi các consumer khác nhau (stage-fsm.mjs, plan.mjs) lại ưu tiên workflow trước. Cần thống nhất thứ tự ưu tiên, có test khẳng định rõ (finding round2, MEDIUM).
3. Domain-siloing architecture check (test/architecture.test.mjs) hiện chỉ quét import specifier trong .mjs -- không phát hiện được coupling qua string path-joining (path.join(cwd, domains, ...)), và hiện có 0 file .mjs dưới domains/ nên rule chưa từng được thực thi thật. Cần thay bằng cách quét chuỗi domain name hardcode trong src/ + bin/ (finding round2, MEDIUM-HIGH).
4. scripts/project-agents.mjs và src/setup/registrations.mjs bị xoá khoảng 60 dòng comment giải thích các invariant quan trọng (vì sao canonical agent root không được ở .fgos/, vì sao tool-scope là authoritative, vì sao readRunnerModels dùng resolveMainCheckoutRoot, vì sao extractSkillsFromYamlText tự hand-parse YAML thay vì import) trong lúc rename/refactor -- hành vi code không đổi nhưng lý do bị mất. Khôi phục lại các comment này tại vị trí tương ứng trong code mới (finding round2, MEDIUM).
5. docs/specs/reading-map.md chưa được cập nhật cho cấu trúc mới (core/, domains/, agents di dời) -- vẫn còn trỏ tới AGENTS.md phần fgOS Workflow (section không còn tồn tại). Đây là doc AGENTS.md tự khai đọc đầu tiên (finding round2, MEDIUM).
6. --stage flag mới trên dispatch.mjs decide chưa được document ở: usage string lỗi (cli.mjs), AGENTS.md's Four ways to call decide section, và core/skills/_shared/executor-dispatch-fallback.md (finding round2, MEDIUM).
7. resolveAgentTypeForTaskSpec (src/runner/dispatch/cli.mjs) fail-open ở 2 chỗ: pinned agent không có trong roster vẫn trả về pinnedAgents[0] (tên không tồn tại); không agent nào khớp requires-skill vẫn trả về currentAgentType hoặc agentDefs[0] thay vì null/refuse -- làm mất tác dụng thật của gate eligibility (finding round1, M1).
8. D20's soul field (CONTEXT.md: agent-type declares soul+skills) chưa từng implement -- chỉ skills đã lên, soul không xuất hiện ở đâu cả (finding round1, M9).
9. findAgentYamlFiles vẫn quét thư mục agents/ (legacy) như một fallback, nhưng D33's uniqueness check giờ lại THROW nếu tên trùng giữa agents/ và core/agents/ -- biến 1 migration dở dang thành lỗi cứng thay vì fallback êm. Cần quyết định: bỏ scan legacy, hay hạ ưu tiên xuống thấp nhất thay vì additive (finding round2, MEDIUM).
10. assembleSkills (src/setup/skill-wrappers.mjs) không có cơ chế prune (skill bị xoá khỏi core/domains vẫn tồn đọng mãi trong .agents/skills đã commit) và không phát hiện xung đột tên skill trùng giữa 2 domain/core (finding round1 H6 + round2, MEDIUM) -- D33 đã có unique-check tương tự cho agent-type name, cần bản tương đương cho skill name.

Bối cảnh đầy đủ, bằng chứng cụ thể (file:line, lệnh đã chạy để verify) nằm trong 2 báo cáo review độc lập đã review branch fgw/tsk-397 (đã merge vào main tại commit ae476f22) -- không phải giả thuyết, đã verify bằng cách đọc code thật + chạy test/probe thật.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3ti
old status: blocked
kind: bug
deps: none
refs: none
