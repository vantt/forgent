---
id: p-ghg7mjl3cb
title: "Gateway multi-project phía server: hiện thực hoá D2 (một gateway mỗi máy quản mọi project) mà v1"
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Gateway multi-project phía server: hiện thực hoá D2 (một gateway mỗi máy quản mọi project) mà v1 build cố ý chưa làm. herdr-plugin/src/gateway.rs:868-874 tự thừa nhận: 'D2: one gateway process manages every project on a machine, but this v1 build wires exactly one root per process... multi-project routing within one process is future work, not designed here'. Đây không còn là việc tương lai: máy này ĐÃ có nhiều project dùng fgOS thật (đo 2026-08-15: /home/vantt/projects/forgentX, mdview, herdr-gateway, fgos-test-drive, forgent/repo), chỉ là chưa có gateway lẫn dashboard.

Bằng chứng đã đo, không phỏng đoán:

(1) Chokepoint ĐÃ sẵn sàng đa-root: build_fgos_command(root, args) và spawn_fgos_verb(root, args) đều nhận root làm tham số (gateway.rs:328, 351). Scalar chỉ nằm ở tầng lắp ráp: AppState.root (gateway.rs:471), FgosCliGateway.root (gateway.rs:396-398), run(root) (gateway.rs:931-935), main.rs:32 lấy root từ cwd của chính tiến trình gateway. Gateway cũng không giữ state per-project nào (AppState chỉ có gateway/config/root, không cache) nên việc mở rộng chủ yếu là cơ học.

(2) Registry project mà CONTEXT.md D5 hứa thì CHƯA TỒN TẠI: gateway chỉ parse gateway.token/gateway.port từ ~/.fgos/config.json (gateway.rs:46-56). Registry phải khoá theo ĐƯỜNG DẪN chứ không theo tên repo -- máy này đang có projects/forgentX và projects/forgent/repo, nhiều khả năng là hai checkout của cùng một repo, id sẽ trùng gần 100%. Theo luật install/setup/doctor của repo, registry phải đăng ký vào fgos setup config-merge và src/setup/checks.mjs.

(3) ID VA NHAU GIỮA PROJECT -- đã xảy ra thật, không phải rủi ro lý thuyết. src/intake/classify.mjs:124-137 sinh tsk-<hash của title> và chỉ dedupe với existingIds của chính project đó. Đo thật giữa forgentX (752 item) và mdview (18 item): trùng 2 id, tsk-1hb và tsk-5eq. Title hai bên khác hoàn toàn nên đây là va do trùng băm, không phải cùng title -- nghĩa là nó xảy ra tự nhiên. Không gian suffix mặc định 3 ký tự là 36^3 = 46656; thêm project thì va tăng theo bậc hai. Hệ quả: mọi bề mặt địa chỉ hoá item bằng tsk-xxx trần ở phạm vi máy đều mơ hồ về cấu trúc. Hôm nay CLI đúng chỉ vì project được ngầm định bởi cwd -- bỏ ngầm định đó đi là mất luôn phân định.

(4) Cả 17 route đều ngầm-định-project (gateway.rs:891-907), kể cả /sessions và /runner/tick (fgos-runner.mjs tự resolve repo root từ cwd). Hôm nay KHÔNG có gì là machine-global trừ token. Route /sessions/{id}/slots gắn nhãn sai: comment gateway.rs:783-789 ghi 'machine-wide occupancy' nhưng thực tế tính theo một repo (src/state/worker-slots.mjs thuần, caller fold view per-repo) -- sửa một dòng comment này khi nào đụng file.

(5) Chưa có mô hình sức chứa cấp máy: workerSlots.ceiling là config per-project (merge project-over-global, src/config/global-config.mjs:51-54), occupancy tính per-repo. N project chạy song song = N trần độc lập cộng lại thành tải máy không chặn. Đây là lý lẽ MẠNH NHẤT ủng hộ một-gateway-mỗi-máy: trần agent cấp máy không có nhà nào khác để ở. Lưu ý sắc thái: thứ thật sự cần cho trần này là REGISTRY chứ không phải tiến trình gateway -- fgos slots hoàn toàn có thể fold qua registry mà không cần gateway.

(6) /v1/contract đọc từ <root>/docs/contracts/fgos-gateway-api-v1.yaml theo từng request (gateway.rs:851-866). Dưới N root, một binary sẽ phục vụ N file YAML khác nhau cùng tự nhận là mô tả hành vi của chính nó. Contract mô tả GATEWAY chứ không mô tả project, nên nó phải đi kèm binary khi multi-project landed. Dịch vụ /mcp cũng dùng chung scalar root (gateway.rs:888) và cần scoping y hệt, lại nằm ngoài OpenAPI contract.

Hình dạng đề xuất (fable second opinion 2026-08-15, đã phản biện): giữ MỘT tiến trình mỗi máy, route /v1/projects/{slug}/... cho 17 route hiện có, slug là khoá vào một section projects trong ~/.fgos/config.json ánh xạ sang đường dẫn repo; những thứ cấp máy giữ nguyên không tiền tố (/v1/contract nhúng theo binary, /v1/machine/slots tương lai, /v1/projects liệt kê). Bác header vì header vô hình trong URL, phá link/bookmark/history/curl -- thứ dashboard sống nhờ. Bác mỗi-project-một-gateway vì nó đảo ngược D2, nhân số tiến trình/port/token phải trông, và vứt bỏ chỗ duy nhất đặt được trần cấp máy; ngoài ra trang static sẽ phải đặt ở 1 trong N gateway rồi gọi chéo N cái còn lại, làm vấn đề CORS quay lại đúng lúc vừa tránh được.

Version skew đã soi và KHÔNG phải điểm gãy: spawn bin/fgos.mjs của chính project nghĩa là mỗi project chạy engine version của nó, gateway chỉ là transport mỏng, envelope mang contract version passthrough (gateway.rs:384-391) để client phát hiện skew theo response. Hai chỗ compile-in không tự thích nghi: bảng exit-code->category (gateway.rs:154-166, suy biến an toàn về Unexpected) và hình dạng argv các handler dựng -- cái sau mới là contract thật giữa version gateway và version project.

Thứ tự thi công, tránh conflict với cụm herdr web dashboard: item này đụng gateway.rs vùng lắp ráp (AppState/build_router/main.rs) và fgos-gateway-api-v1.yaml, TRÙNG với item gateway của cụm dashboard (CORS + bind cấu hình được + static-serving). Làm item dashboard TRƯỚC vì nó nhỏ và không đụng routing; item này SAU, nó sẽ nuốt luôn phần composition khi build_router đã ổn định. Khai footprint cho cả hai để fgos conflicts canh.

KHÔNG chốt hình dạng path bây giờ: client v1 là client đơn-project theo D11 nên gọi /v1/work là đúng ngữ nghĩa, không phải nợ kỹ thuật. Path mang slug chỉ cần khi client học cách CHỌN project -- mà đó chính là tsk-3b0. Path scoping và client-chọn-project là cùng một thay đổi, không tách rời.

Không chặn web dashboard v1: D11 chốt v1 chỉ nói chuyện với đúng một gateway, trong phạm vi đó id vẫn duy nhất và mọi thứ chạy.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ok
old status: todo
kind: bug
deps: none
refs: none
