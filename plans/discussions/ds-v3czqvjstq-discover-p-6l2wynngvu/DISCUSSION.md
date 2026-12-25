---
id: ds-v3czqvjstq
title: "Discovery: Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission"
status: open
source:
  - p-6l2wynngvu
created: 2026-12-24
case: wf-run-1798136376527-a768b42c
---

# Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission

discussion: open

## Hand-off

- **Outcome.** In every phase a machine takes work by the same rule: it walks the one pull order, skips what is pinned to or
  held by another machine and what a hint leaves to a machine that has room, and claims the first remaining item on origin
  before any worker or session starts. Two machines never discover, shape, plan or execute the same item at once.
- **Constraints.**
  - Reuse the claim door, the claim ref, the pin, the hint and the published lead number. No second lock, no new component,
    no config key that places work by machine, no machine that hands out work.
  - Origin decides who holds an item. A hint never refuses at a door; a pin does.
  - One pull order for all machines; the machine only filters it.
- **Non-goals.** Remembering which machine did the earlier phase (D4); per-machine or per-goal placement settings; "which
  machine can run which project"; the bus and fgosd; the `host-change-refused` guard (`p-fexngskgm4`, settled in
  `ds-cgsty5ewtl`); what a released running plan does next (`p-7lyi4alivn`, open in `ds-gskfuevzsq`); joining the rows
  that already have two discussions.
- **Acceptance criteria.**
  - AC1 `[core]` While one machine discovers a row, a discovery start of that row on another machine, by the keeper or by
    hand, is refused naming the holding machine before any worker runs, and uses none of the row's discovery rounds.
  - AC2 `[core]` A discovery start that wins the claim still starts nothing when origin's trunk already has an open, paused or
    settled discussion for the row, even when the local trunk is behind.
  - AC3 `[core]` While one machine shapes a discussion, a shaper start on another machine is refused naming the holder before
    a session or worktree is made. The claim is given up when the discussion is settled or paused, so any machine's
    planner can then take it.
  - AC4 `[core]` The preparation pull (discovery, shaper, planner) skips an item pinned to another machine, and an item whose
    hint names another machine that is fresh and publishes room; a hint to a silent or full machine is ignored. The
    skipped item takes no discovery slot, and the next item in the order is tried in the same run.
  - AC5 `[core]` A stale machine's unpinned discovery or shaper claim is taken over by a live machine; a pinned one is raised,
    not taken. A finished or failed discovery leaves no claim behind.
  - AC6 `[core]` A test with two machines and one origin proves AC1 to AC3; the owning tests of the pull order and the claim
    sweep are extended for AC4 and AC5.
  - AC7 `[core]` The Placement section of `docs/platform/supervision/spec.md` states the one rule for all phases.
  - AC8 `[core][live-proof: supervisor]` In the 24 hours after both machines run the release, no row gets two discovery
    discussions (before: 26 of 146 rows, §3 F1).
  - Proposed in round 2, not approved yet (§6, "Khi owner muốn một việc làm ở máy nào"):
    - AC9 `[core]` The pin and hint flags take a machine's short name or id. A name no known machine has is refused, listing
      the known machines; nothing is written.
    - AC10 `[core]` A pin set once on the row governs every later phase, its discussion and plan included. A phase already
      running on another machine ends there, and the answer to the pin says so.
    - AC11 `[core]` The answer to setting a pin, and `backlog show`, say in words which machine takes the next phase, whether it
      has room, is full or is silent, how many items are ahead there, and how to undo.
    - AC12 `[core]` An item waiting for a pinned machine that is silent raises one owner notice with the unpin command, also
      when nothing claimed it yet. A full machine raises none.
- **Open points.** U1 (§3): what "do it on machine X" means when X is full. The approval must cover AC9 to AC12.
- **Source.** `p-6l2wynngvu`. The plan also delivers `p-cqzv55d2w6` (AC1, AC2) and `p-pfp2bf5vtp` (AC3) and names all three
  rows under `source`. `p-7mquufufe4` (one discussion, two addresses, two claims) touches the same key: the planner reads
  it first and either includes it or names it as a dependency.

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-25), **tạm dừng việc duyệt**. Owner mở lại D2: khi đã có fgosd, watcher, keeper và số liệu tài nguyên, bộ chia việc có
nên tập trung gần fgosd, mỗi máy chỉ kéo việc của mình từ một bảng giao việc chung. Shaper so ba cách ở §3 "Bảng giao việc chung" và
đề xuất cách 2: có bảng chung, nhưng chỉ gán máy lúc máy có chỗ. Phần Hand-off và §6 còn theo vòng 2, sẽ viết lại khi U2 rõ.

Đã rõ từ vòng 2: D4, owner chọn A (không gắn việc với máy của bước trước). U1 chờ sau U2. Câu hỏi `q-6qi3j7gcgn` (Q1) đã quá hạn và
sẽ được thay bằng câu mới.

## 2. Mục tiêu & đề bài

Owner, 2026-12-20 (`ds-paus4buons` điểm 11): việc chọn việc tiếp theo gắn với máy nào làm và ưu tiên cho máy nào, qua mọi
bước từ lập kế hoạch tới thực thi và sau đó; cần một quy trình tự động tốt hơn. Đề bài: nói rõ một việc nhận máy của nó ra sao
(ưu tiên, sức chứa, gắn với bước trước), khi nào được chuyển máy, và thứ tự kéo việc dùng điều đó thế nào.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Bằng chứng |
|---|---|---|---|
| F1 | Hai máy tìm hiểu trùng một việc | đã đo 2026-12-25 03:00 trên `origin/main` | 146 việc có thảo luận do bước tìm hiểu mở; 26 việc (18%) có hai thảo luận. Ở cả 26 cặp, đúng một lượt chạy có hồ sơ trên fg-server, lượt kia không, nên là hai máy khác nhau. 20 cặp đều `settled`. Hai lần land cách nhau 0-16 phút |
| F2 | Bước tìm hiểu và phiên shaper không giữ chỗ trên origin | đọc code | `apps/fgos/src/wiring/head_session/start.rs:513` planner giữ chỗ, `:522` lead kiểm origin, `:528` shaper chỉ tạo worktree; `item_discovery.rs` chỉ có khoá cục bộ |
| F3 | Thứ tự kéo của bước chuẩn bị không đọc ghim hay gợi ý | đọc code | `packages/supervision/rust/src/pull_order.rs:206` (`preparation`); chỉ `admission_hold` (`portfolio.rs:525`) và lượt giành lại claim (`watcher.rs:210`) đọc |
| F4 | Cửa claim đã nhận địa chỉ là id của việc | đọc origin | các ref `refs/fgos/claims/discussion/p-...` do planner của việc không qua thảo luận tạo |
| F5 | Kết quả giữa các bước đi qua main, không nằm ở máy | đọc spec, git | thảo luận và kế hoạch đều land trước khi bước sau bắt đầu. Ngoại lệ: các vòng shaper chưa land nằm trên nhánh cục bộ (origin có 0 nhánh `discussion/*`) |
| F6 | Gợi ý máy (mềm) không có tác dụng khi các máy đều đầy | đọc ref presence 2026-12-25 13:36-13:43 | cả hai máy công bố `freeLeads: 0`; gợi ý chỉ được tôn trọng khi số đó lớn hơn 0 (`docs/platform/supervision/spec.md`, Published number and hints) |
| F7 | Giá của một lần giữ chỗ | một phần đã đo | một lượt đọc origin khoảng 0,9 giây (`ds-dewrrfsb7k` vòng 18); trọn một lần claim chưa đo, ước 2-3 lượt |
| F8 | Ghim bằng tên ngắn làm việc kẹt mà không báo | đọc code, chưa chạy thử | `valid_machine_id` (`packages/identity/rust/src/machine.rs:21`) chỉ xét ký tự nên nhận `fg-server2`; `admission_hold` so nguyên chuỗi với id `fg-server2-jdp2bv`, nên không máy nào khớp |
| F9 | Ghim trên việc đã theo sang kế hoạch, chưa theo sang tìm hiểu và thảo luận | đọc code | `plan_on_record` (`portfolio.rs:641`) lấy ghim của việc trong `source`; `preparation` không đọc (F3) |
| U1 | "Làm ở máy X" mà X đang đầy: chờ X, hay máy nào trống trước thì làm | chờ owner; đề xuất: chờ X | F6: gợi ý mềm gần như luôn bị bỏ qua |
| Q1 | Duyệt thiết kế | D4: owner chọn A; duyệt cả thiết kế chờ U1 | `q-6qi3j7gcgn`, sẽ được thay |

| U2 | Ai gán việc cho máy: bảng chung và máy tự lấy lúc có chỗ, hay một bộ chia gán trước | chờ owner; đề xuất cách 2 | bảng dưới |

### Bảng giao việc chung (vòng 3) {#shared-board}

Sự thật đã kiểm (đọc tài liệu và code, 2026-12-25):

- `fgosd` đã có code trên main. Quyết định đã chốt: nó chỉ gõ nhịp, "does no business work: it detects, decides and measures nothing"
  (`docs/platform/fgosd/spec.md` §2). Việc quyết ai làm gì tiếp là của keeper trong từng project (`docs/platform/supervision/spec.md`).
- Owner đã chọn "máy rảnh tự kéo, không máy nào đứng ra chia" (`ds-wp7ibx6xtx` D5, 2026-12-22) và "no online coordinator" (2026-10-17,
  `docs/platform/event-store/spec.md` §12). Một bộ chia trung tâm là thay hai quyết định này.
- Sổ giành việc nhanh có một máy giữ sổ đã được bàn, chưa chốt, thuộc `p-visehu5hoy`. Số đo ở `ds-dewrrfsb7k`: chỗ nghẽn là đưa thay đổi
  lên main, không phải giành quyền.
- Chưa có một chỗ nào cho thấy cả thứ tự việc, máy của từng việc và chỗ trống của từng máy.

| Cách | Ai quyết | Được | Mất |
|---|---|---|---|
| 1. Như vòng 2, không có bảng | từng máy, lúc có chỗ | ít việc nhất | owner không nhìn thấy việc nào sẽ ở đâu |
| 2. Bảng chung, gán lúc có chỗ | mọi máy tính cùng một luật trên cùng dữ liệu; claim trên origin phân xử | một chỗ để nhìn và đổi máy; máy chết không ảnh hưởng máy khác | cột dự kiến có thể cũ vài phút |
| 3. Một bộ chia gán trước cho từng máy | một máy được bầu | nhìn cả cụm khi quyết | phải bầu máy chia, thay khi nó chết; việc nằm trong phần của máy đầy trong khi máy khác vừa trống |

Lý do nghiêng về 2: khi các máy luôn đầy, không biết trước máy nào trống trước, nên gán sớm dễ gán sai. Đây là suy luận, chưa đo ở đây.
Xem lại nếu hai máy tranh nhau thường xuyên, hoặc cụm lên nhiều máy.

## 4. Quyết định đã chốt

D1, D2, D3 và D5 áp quyết định owner đã chốt ở nơi khác. D4, D6, D7 là đề xuất của shaper ở vòng 1; cả bảng có hiệu lực khi owner
chọn `Approve`.

| D-ID | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| D1 | Ưu tiên máy chỉ đến từ ghim (cứng) và gợi ý (mềm) đặt trên từng việc. Không cấu hình chọn máy theo máy hay theo goal | 2026-12-25 | `ds-izibwo45vm` D9; `ds-czb3fvckeo` V20, V21 (owner chọn A) |
| D2 | Phần tự động là sức chứa: máy còn chỗ tự kéo việc đứng đầu và giữ chỗ trên origin; không máy nào chia việc | 2026-12-25 | `ds-wp7ibx6xtx` D5 (owner đồng ý) |
| D3 | Mọi bước dùng cùng một luật và cùng một cửa claim: tìm hiểu, bàn thiết kế, lập kế hoạch, thực thi. Giữ chỗ trước khi chạy bất cứ gì | 2026-12-25 | `ds-czb3fvckeo` (một cơ chế sở hữu); F1, F2 |
| D4 | Không gắn việc với máy của bước trước. Hết một bước thì nhả; bước sau máy nào rảnh trước thì làm. Muốn giữ một máy thì ghim | 2026-12-25 | F5: không có gì đáng kể để mang theo |
| D5 | Giữa một bước, việc chỉ đổi máy khi máy giữ chủ động bàn giao, hoặc im quá `supervisor.claimTakeoverAfterSec` và việc không ghim. Máy đang bận hay đầy không phải lý do để chuyển | 2026-12-25 | `ds-czb3fvckeo` V17, V20; cửa `claim --handoff`, `--take-over` |
| D6 | Một thứ tự kéo cho mọi máy; máy chỉ lọc (ghim, gợi ý, đang có máy khác giữ), rồi thử việc kế tiếp ngay trong lượt đó | 2026-12-25 | F3; cách admission đang làm |
| D7 | Kế hoạch này gộp `p-cqzv55d2w6` và `p-pfp2bf5vtp` vì cùng một nguyên nhân. `p-fexngskgm4` và `p-7lyi4alivn` đứng riêng: chúng nói về kế hoạch đang chạy và đã có thảo luận của mình | 2026-12-25 | F2 |

## 5. Q&A log

- 2026-12-25 Vòng 1. Shaper đọc code, spec, các thảo luận trước và đo F1. Chưa có câu trả lời nào của owner trong thảo luận này.
- 2026-12-25 11:07. `q-6qi3j7gcgn` (Q1) quá hạn, owner chưa trả lời; kho câu hỏi áp mặc định "The discussion stays open.".
  Không có quyết định mới: D1 đến D7 giữ nguyên trạng thái chờ duyệt, thiết kế không đổi.
- 2026-12-25 Vòng 2. Owner: "A. nhưng mà cơ chế thì như thế nào. và ux (cách làm việc) nên diễn ra theo cách nào nếu người dùng có ý
  định muốn việc nào đó sẽ làm ở máy nào đó. hãy làm cho ux thật thân thiện, vì tài nguyên máy luôn kẹt." Shaper đo F6, tìm ra F8,
  F9 và đề xuất phần UX ở §6; hỏi lại U1.
- 2026-12-25 Vòng 3. Owner: "khoan nha, thật ra giờ đã có fgosd, watcher, keeper và nhiều thông tin về tài nguyên và chia việc trên các
  máy, liệu bộ chia việc có nên tập trung ở khu vực gần của fgosd, khi này mỗi máy chỉ pull việc của mình từ bảng giao việc chung."
  Mở lại D2. Shaper kiểm `fgosd`, keeper và các quyết định cũ, so ba cách, đề xuất cách 2 (U2).

## 6. Thiết kế đã chốt {#design}

Một việc đi qua bốn bước: tìm hiểu, bàn thiết kế, lập kế hoạch, thực thi (gồm cả đóng). Ở mỗi bước, mỗi máy tự làm như sau.

```mermaid
flowchart TD
  A[Máy còn chỗ] --> B[Lấy việc kế tiếp trong thứ tự chung]
  B --> C{Ghim cho máy khác?}
  C -- có --> B
  C -- không --> D{Gợi ý máy khác, máy đó còn sống và còn chỗ?}
  D -- có --> B
  D -- không --> E{Giữ chỗ trên origin}
  E -- máy khác đang giữ --> B
  E -- được --> F{Origin đã có kết quả của bước này?}
  F -- có --> G[Nhả chỗ] --> B
  F -- không --> H[Chạy bước] --> I[Land kết quả, nhả chỗ]
```

- **Khoá giữ chỗ.** Bước tìm hiểu giữ theo id của việc, vì chưa có thảo luận. Bàn thiết kế và lập kế hoạch giữ theo thảo luận,
  thực thi giữ theo kế hoạch. Đó là các địa chỉ cửa claim đã nhận hôm nay.
- **Kiểm lại sau khi giữ được.** Hai lần land cách nhau tới 16 phút (F1), nên chỉ giữ chỗ là chưa đủ: máy thứ hai có thể
  giữ được sau khi máy thứ nhất đã xong và nhả. Vì vậy phải đọc trunk trên origin sau khi giữ được.
- **Nhả.** Tìm hiểu nhả khi kết quả đã land hoặc lượt chạy hỏng. Shaper nhả khi thảo luận `settled` hoặc `paused`; trong lúc chờ
  owner trả lời thì vẫn giữ.
- **Máy chết.** Lượt quét có sẵn giành lại claim không ghim. Bước tìm hiểu chạy lại từ đầu. Shaper mới bắt đầu từ bản đã
  land; các vòng chưa land trên máy chết không theo sang (F5), còn câu trả lời của owner nằm trong kho câu hỏi nên không mất.
- **Không tới được origin.** Không giữ được chỗ thì không bắt đầu bước mới, và lần thử đó không tính vào số vòng của việc.
- **Chủ của từng phần.** Claim, ghim, gợi ý: `work-item`. Thứ tự, lọc, lượt quét: `supervision`. Không cần component mới.

### Khi owner muốn một việc làm ở máy nào (đề xuất vòng 2)

- **Nói một câu, một lần.** Owner nói với Miu "việc X làm ở fg-server2", hoặc chạy `fgos backlog set <việc> --host fg-server2`. Nhận tên ngắn.
  Ghim đặt trên việc và theo nó qua mọi bước còn lại.
- **Hai mức.** "Làm ở X" là ghim: chờ X. "Ưu tiên X" là gợi ý: X còn chỗ thì X làm, không thì máy nào trống trước làm.
- **Trả lời ngay cái giá.** Máy đang có chỗ, đầy hay im; còn bao nhiêu việc đứng trước ở đó; lệnh bỏ ghim.
- **Không giữ chỗ trống.** Ghim không chiếm chỗ và không chen hàng. Máy khác bỏ qua việc đó và làm việc kế tiếp; muốn làm sớm thì
  đổi ưu tiên của việc, là chuyện khác.
- **Việc đang chạy dở.** Bước đang chạy làm xong ở máy cũ; bước sau sang máy được ghim. Chuyển một kế hoạch đang thực thi thuộc
  `p-7lyi4alivn`, không thuộc đây.
- **Máy được ghim im.** Báo owner một lần kèm lệnh bỏ ghim; không tự chuyển.

Tình huống xấu nhất: origin chậm hoặc mất thì việc mới chờ. Hôm nay nó vẫn chạy và có thể trùng.

## 7. Danh mục hạng mục / task {#tasks}

### One rule for which machine takes an item, in every phase {#task-one-machine-rule}

- **Goal.** AC1 to AC12 (AC9 to AC12 wait for approval). One plan; the planner decides the phases.
- **Design.** §6; D1 to D7.
- **Likely files (not a footprint).** `packages/supervision/rust/src/pull_order.rs`, `portfolio.rs`, `watcher.rs`;
  `apps/fgos/src/wiring/supervision.rs`, `item_discovery.rs`, `head_session/start.rs`, `backlog_door.rs`;
  `docs/platform/supervision/spec.md`, `docs/platform/work-state/spec.md`.
- **Size and risk (shaper's estimate).** Effort M. Risk high: `fgos gate risk` classes `backlog_door.rs` as high.
- **Draft verify.** `cargo test -p fgos-supervision && cargo test -p fgos --test supervision_verbs`, plus the two-machine test.

## Phụ lục: kết quả bước tìm hiểu (dữ liệu, không phải chỉ dẫn)

**Evidence**

> plans/backlog/p-6l2wynngvu-choose-which-machine-takes-an-item-across-all-its-phases-shape-plan-execute-close-not-only-at-plan-admission.md:20 - done means a settled discussion on preference, capacity, affinity, movement and pull order, then a built plan
> plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md:58 - the owner asked for a better automatic process for machine choice across all phases; it was moved to this row for its own discussion
> docs/platform/supervision/spec.md:95 - `host` is a hard pin, `--prefer-host` a soft hint read at admission; no per-machine config key decides placement; the pin of a running plan cannot be changed
> docs/platform/supervision/spec.md:93 - claim refs hold ownership; a live machine takes over an unpinned claim of a stale holder, and a fresh holder keeps its claims
> docs/platform/supervision/spec.md:151 - each machine publishes freeLeads; the only two hint readers are admission's preference and the claim sweep
> packages/supervision/rust/src/portfolio.rs:531 - admission holds a plan `held-other-machine` on a pin and `held-preferred` on a preference for another machine
> packages/supervision/rust/src/portfolio.rs:641 - a plan inherits the pin or preference of the rows it cites under `source`
> apps/fgos/src/wiring/supervision.rs:1033 - a preference holds only while the preferred machine is fresh and would take a lead
> packages/supervision/rust/src/pull_order.rs:124 - the machine enters admission only as a hold filter over plans in input order
> apps/fgos/src/wiring/head_session/start.rs:513 - a planner claims its input at start and a lead checks origin (line 522); a shaper only gets a worktree (line 528)
> plans/backlog/p-cqzv55d2w6-two-machines-discover-the-same-backlog-row-at-the-same-time-because-a-discovery-start-takes-no-claim-on-origin.md:13 - both machines ran discovery for the same rows because a discovery start takes no claim
> plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md:82 - the owner chose the soft preference as non-blocking, with the hard pin unchanged

Source: p-6l2wynngvu
