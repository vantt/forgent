---
id: ds-v3czqvjstq
title: "Discovery: Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission"
status: settled
source:
  - p-6l2wynngvu
created: 2026-12-24
case: wf-run-1798136376527-a768b42c
---

# Choose which machine takes an item across all its phases (shape, plan, execute, close), not only at plan admission

discussion: open

## Hand-off

- **Outcome.** One shared board shows every open item in one order, with its phase and its machine. One allocator per project
  reads that board and writes which item goes to which machine, in every phase. Each machine only takes the top item of its own
  list. It still claims the item on origin before any worker or session starts, so a stale list never makes two machines do
  the same phase. The owner names a machine for an item once, in plain words.
- **Constraints.**
  - The allocator is a module of `supervision`: its rule is a pure decision over facts (order, pins, hints, claims, room), kept in one
    place with no copy anywhere else. A machine never decides which item is its own; it reads its list.
  - One machine at a time runs the allocator. The seat is a ref of its own on origin, owned by `supervision` and never written to a work item: it
    uses the same compare-and-swap push that item claims use (epoch, takeover of a stale holder), taken out as one shared primitive, not
    copied. The ledger only shows who holds it. No new election and no new server. `fgosd` only pulses.
  - An assignment is not a claim. The allocator may move an item until its machine has claimed it, never after.
  - Reuse the item door, the claim door, the claim ref, the pin, the hint and the published room. The board is a view computed
    from them and from the running table below, never a second store. No config key places work by machine.
  - `work-item` stays independent of orchestration: it keeps what is true without any orchestrator (the item, its status, order,
    `dependsOn`, pin, and the claim). `supervision` keeps its own running table for what only orchestration knows (what a running
    item waits for, that it gave up its room); a turn at a heavy step is read from that step's queue. The table copies neither status nor claim (§3 F21).
  - The heavy steps reuse the queues they have (the gate seat pool and its waiting markers, the land's merge slot); no second queue.
    The order inside the gate's queue stays with `p-2luzfkxkgd` and `p-mqlopr4wm2`.
  - AC17 changes a rule that has tests today: a waiting plan holds its `maxLeads` slot (§3 F15, F16). The plan moves that rule and
    its proofs in the same change.
  - Work from outside enters through the item door and waits on the board like any other item. Nothing sends work straight to
    a machine.
  - `supervision` keeps one ledger of the items being worked on and the items up next. An entry names its item, its machine and its
    state: `next` (written only by the seat holder, valid under the seat's epoch), `running` or `paused` (gave up its room; written by
    the machine that holds the claim, valid under the claim's epoch). A machine starts only items of this ledger. "Running table" in the
    criteria means the `running` and `paused` entries.
  - The statuses are views of one ledger, never three lists. Each decision of the allocator reads the whole of it (all
    items, edges, every machine's load, the owner's places) and covers assign, move, pause and resume together. The allocator writes
    what should happen; the machine carries it out and writes what did happen.
  - One entry is one run of one declared workflow for one item (when an item has several plans, one per plan), with one machine and one result. The board groups entries by item. A
    phase taken over by another machine closes its entry as `failed` (machine lost) and opens a new one. A phase has at most one entry that is `next`, `running` or `paused`.
    Edges join items, not entries, so they outlive a phase.
  - The ledger holds the edges between its items: A waits for B until a named condition that a machine can check (B's result is on
    main, B is released). `dependsOn` stays in the item's record and is read, not copied. An edge never starts an item that has not
    passed triage or still lacks an approval, and never overrides a pin.
  - That ledger is written and read only through the event store's public interface, never its files or
    refs: the store is being redesigned (`ds-oeexio66vo`) and the owner says its API and signatures are meant to stay.
- **Non-goals.** Several clones of one project on one machine: the design assumes one per machine (U9);
  Remembering which machine did the earlier phase (D4); per-machine or per-goal placement settings; "which
  machine can run which project"; the gateway route that takes work from outside, its
  permission and signature (its own row, after the gateway is back); telling a machine at once through the bridge; the bus and fgosd; the `host-change-refused` guard (`p-fexngskgm4`, settled in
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
  - AC4 `[core]` In every phase the allocator gives a pinned item only to its pinned machine, and a hinted item to the hinted
    machine while that machine is fresh and publishes room for that phase; a hint to a silent or full machine is ignored. An
    item a machine cannot take uses no discovery slot, and the machine tries the next item of its list in the same run.
  - AC5 `[core]` A stale machine's unpinned discovery or shaper claim is taken over by a live machine; a pinned one is raised,
    not taken. A finished or failed discovery leaves no claim behind.
  - AC6 `[core]` A test with two machines and one origin proves AC1 to AC3; the owning tests of the pull order and the claim
    sweep are extended for AC4 and AC5.
  - AC7 `[core]` The Placement section of `docs/platform/supervision/spec.md` states the one rule for all phases.
  - AC8 `[core][live-proof: supervisor]` In the 24 hours after both machines run the release, no row gets two discovery
    discussions (before: 26 of 146 rows, §3 F1).
  - AC9 `[core]` The pin and hint flags take a machine's short name or id. A name no known machine has is refused, listing
      the known machines; nothing is written.
  - AC10 `[core]` A pin set once on the row governs every later phase, its discussion and plan included. A phase already
      running on another machine ends there, and the answer to the pin says so.
  - AC11 `[core]` The answer to setting a pin, and `backlog show`, say in words which machine takes the next phase, whether it
      has room, is full or is silent, how many items are ahead there, and how to undo.
  - AC12 `[core]` An item waiting for a pinned machine that is silent raises one owner notice with the unpin command, also
      when nothing claimed it yet. A full machine raises none, and the item keeps waiting for it.
  - AC13 `[core]` Plan admission and the preparation pull start only items on their own machine's list, top first; the filters and
    orders each had of its own are deleted. The same facts give the same assignment whichever machine runs the allocator.
  - AC14 `[core]` One read verb prints the board: every open item in order with its phase, its machine (running at,
    assigned to, or not assigned yet, and by which rule) and why it waits, plus each machine's room and the age of that number. `--json` follows a
    contract the gateway can serve as it is, with a limit so an answer fits one relayed reply (`backlog query order` does not
    today: 721,587 bytes over a 262,144 limit).
  - AC15 `[core]` An item added through the item door by any caller appears on the board, and is assigned to a machine by
    the allocator, with no step by the caller that names a machine.
  - AC16 `[core]` The board shows the graph of the ledger's items, running, paused and next: which item waits for which, on what
    condition, or for its turn at a heavy step. A wait is written to the ledger when it starts and closed when its condition is met;
    nothing about it is written to the work-item record. A wait for a heavy step is read from that step's queue and is not written.
    When an item waits for one that has not started, the allocator puts that one ahead of every other unstarted item, bringing it into
    the ledger if needed; if it cannot start, the board and one notice say what it lacks.
  - AC17 `[core]` When the machine is out of room, a running item that waits gives its room to the running item it waits for. Two
    running items that reach the closing gate or a land on one machine run it one after the other: the later one waits,
    shows in the graph and gives up its room. A running item that waits for nothing is never stopped, a heavy step already
    started is never cut, and with room left nothing is given up.
  - AC18 `[core]` When the wait ends, the item goes to the top of the list of the machine that holds its branch, before any item that has
    not started. A cycle of waits is raised once, naming the items, and never waits silently.
  - AC19 `[core]` `fgos supervisor plans` stops being a list of its own: it answers the board filtered to the execute phase and
    gives the reason a plan is held (today its rows carry only `admissible`, true or false). The keeper's step records stay as the
    engine's input. The board is built on those records (`collect_records`) and on what `PlansView` reads today; no second
    collector of the same facts is written.
  - AC20 `[core]` `fgos-work-item` has no dependency on `fgos-supervision`, and with the running table empty every work-item verb
    answers the same as before. A row of the running table names the item and the claim epoch it was written under; once the
    claim is released or has a newer epoch, no reader shows or acts on that row.
  - AC21 `[core]` Two machines that both try to run the allocator: one holds the seat, the other writes no assignment. An
    assignment written under an older epoch of the seat is ignored by every reader.
  - AC22 `[core]` When the allocator's machine goes silent, the other machines go on with their lists, and one of them takes the seat
    after `supervisor.claimTakeoverAfterSec` with no step by a person.
  - AC23 `[core]` When a slot is free anywhere, the allocator fills `next` from the backlog in the one value order (`owner_lens`, built from the
    facts triage wrote) and gives each item a machine by the machines' load. It may move a `next` item to another machine as load
    changes, unless it is pinned. A `running` or `paused` item keeps its machine for the whole phase; the one exception is a machine
    that went silent (AC5). No second ranking is written.
  - AC24 `[core]` The person's capacity is counted over all machines, projects and domains together. An item keeps its place while the work
    waits for the person. At the limit no allocator assigns further work of that kind; the item waits on the board with the reason "waits
    for the owner's place". The allocator counts, read-only, the projects listed with `fgosd` on its own machine, and the board names the
    projects it counted. A free place goes to the waiting project that holds the fewest places, then to the one that waited longest.
  - AC25 `[core]` A phase whose result goes to a person is held while the queue in front of that person is full (AC28), so discovery runs only a
    limited number ahead of shaping. The first item of the value order is never held by this. A held item uses none of its rounds and
    raises no question.
  - AC26 `[core]` Each project has its own allocator, seat, order and board. With two projects on the same machines, neither
    allocator writes anything into the other project, and the seat of each may be on a different machine. An assignment reserves
    no machine room: between projects the machine's seat pool decides who runs first, as today.
  - AC27 `[core]` An entry has one flat status: `next`, `running`, `paused`, `done` or `failed`. `done` means the phase finished with its
    result; `failed` means it ended without one and carries a reason (error, machine lost, cancelled). Both keep their machine and end time, take no
    slot and are never assigned again. They leave the view after a configured time (default 24 hours), but never while an edge still
    waits on the item. A wait on a `failed` item stays and is raised once. Why an entry waits is a separate field, never a status: another item, the owner, a heavy
    step, a time, room on the machine. An entry is `running` from the moment its claim is won. The status does not replace the item's own status in the work-item record.
  - AC28 `[core]` Limits belong to the resource a phase uses, never to a phase name. A machine: the seats and floors that exist today, per
    machine. A person: at most 3 phases worked on together with the person at once, and at most 3 finished results waiting for the person,
    both over all projects and domains. A queue in front of a machine phase: at most 5. The three numbers are config defaults; limits that
    exist today (`maxDiscoveries`, `maxLeads`, `fastLaneLeads`) keep their keys. The allocator gives work to a phase only while its resource and
    the queue after it have room; otherwise the item waits, naming the limit. Among open phases the value order decides; at equal value the
    item nearer its end goes first. The board shows each phase's running count and queue, and which limit holds the flow.
  - AC29 `[core]` The allocator, the ledger and the board hold no phase name of any domain. A phase is one workflow the item's domain declares
    (`input`, `output`, `runner`), and the next one comes from the domain's route table. A workflow says in its declaration when it is worked on
    together with a person; one that says nothing uses only the machine. A test domain with a chain of phases unlike coding's runs through
    the allocator with no code change.
  - AC30 `[core]` The owner can hold the system and release it with one verb, or by telling Miu. A hold names what it covers (everything, all work
    that needs the person, a domain, a workflow, a goal, an item or a machine; in this project or in every project of the machine it is given on),
    how hard it is (`no-new`, the default: nothing new starts and running work finishes; `pause`: running work also stops at its next safe point
    and becomes `paused`), and optionally when it ends. It is an entry of the ledger: the allocator assigns nothing under it, and a machine reads it again before it
    starts anything. While held, machines keep reporting, claims are kept and not taken over because of the hold, answers are recorded, and
    work the owner starts by hand still starts. The board shows each hold with who, why and since when; one with no end is recalled to the owner
    once a day. On release the allocator decides again from the present state; nothing held is lost or uses a round.
  - AC31 `[core]` The skills that exist teach the new behaviour; no new skill is made. The secretary's turns the owner's sentence into a hold, a
    release, a pin or a question to the board, says back in one line what will be held and until when, and asks only when the scope is
    unclear. The supervisor's reads the board and stops choosing machines or order itself. The skills of heads that run work say what to do when
    told to pause: reach a safe point, save, stop. The workflow skill says how a domain declares its phases and which ones need a person.
    The rule itself lives in code, so a session that never read a skill still cannot start held work.
  - AC32 `[core]` The allocator's core is a pure function: one snapshot in (items with their value facts, phases, ledger, machine loads, person's
    capacity, holds, the time), decisions out. It reads no file, Git, clock, store or process. Work-item, workflow, presence, the event store and
    config reach it only through ports named in its own words, each with one adapter; its tests run on snapshots alone.
  - AC33 `[core]` Two parts of the core are replaceable policies behind one small interface each: which item comes next, and which machine takes
    it. A config key names the policy in use; the first ones are the present value order and the least-loaded machine. A policy only ranks what the
    core offers and never sees what is not allowed: claims, pins, holds, approvals, limits and conditions are checked by the core before and after it.
  - AC34 `[core]` A new policy can be tried with no effect on real work: on recorded snapshots, and in shadow, where it answers beside the one in
    use, its answer is recorded and nothing acts on it. Each decision records the policy's name and version and the snapshot it was made from, so two
    policies can be compared on the same input and a past decision can be made again. A policy that fails or answers out of bounds leaves the
    default in charge and raises one notice.
- **Open points.** None blocks planning; the approval question names every point that waits for the owner. U6, U7 and U8 are answered by a stated default that the approval question names. Accepted
  limit of AC24: a project that is not on the allocator's machine is not counted, and two allocators that assign at the same
  moment can pass N by one each until their next count.
  The limit on discussions waiting for a plan (5) belongs to `ds-ss7bbd5ati` D1; the planner builds AC25 on the same check. The planner measures whether the pre-land verification (`fgos coding verify`), which has
  no seat today, also belongs to the heavy steps of AC17.
- **Source.** `p-6l2wynngvu`. The plan also delivers `p-cqzv55d2w6` (AC1, AC2) and `p-pfp2bf5vtp` (AC3) and names all three
  rows under `source`. `p-7mquufufe4` (one discussion, two addresses, two claims) touches the same key: the planner reads
  it first and either includes it or names it as a dependency.

## 1. Trạng thái hiện tại

Vòng 12 (2026-12-26). Owner chốt lại hướng của vòng 4: có một bộ chia việc ghi việc nào cho máy nào; máy không tự giành, chỉ lấy việc đứng
đầu danh sách của mình (D14). Bản trước hiểu chưa đúng ý này. Hand-off, §6 và các tiêu chí đã viết lại theo đó.

Vòng 13 (2026-12-26). Owner thêm: sức của con người cũng là một nguồn lực phải tính. Số việc bàn cùng lúc có hạn, và discover chỉ chạy
trước một lượng có hạn cho shaper (AC24, AC25).

Vòng 14 (2026-12-26). Owner chưa trả lời U6, U7. Cả hai đổi lại được sau này, nên shaper chọn mặc định thay vì hỏi riêng: 3 và 3 cho hai con số;
luật chia nằm một chỗ, bản đầu chỉnh được bằng thứ tự việc, ghim, gợi ý và hai con số đó.

Vòng 15 (2026-12-26). Owner hỏi bộ chia chạy theo project hay theo cluster, và ai điều phối. Bản này viết theo project và chưa nói gì về nhiều
project; giới hạn sức của owner (AC24) vì vậy bị nhân theo số project. Câu duyệt `q-qylr2uswyk` đã rút.

Vòng 16 (2026-12-26). Chưa có câu trả lời cho U8, câu này mới chỉ hỏi trong chat. Shaper viết hẳn đề xuất hai tầng vào thiết kế (AC24 sửa,
AC26 mới) và gộp vào một câu duyệt, để owner chỉ phải trả lời một lần.

Vòng 17 (2026-12-26). Owner nhắc: một máy có thể có nhiều clone của cùng một project. Thiết kế đang coi mỗi máy chỉ có một clone, nên còn thiếu
(U9). Câu duyệt `q-3iei2342pm` (Q8) đã rút.

Vòng 18 (2026-12-26). Owner: trường hợp nhiều clone trên một máy chắc không có. Thiết kế giữ giả định mỗi máy một clone cho mỗi project, không thêm
gì. Các tiêu chí không đổi so với Q8.

Vòng 19 (2026-12-26). Owner định hình sổ điều phối: giữ việc đang làm và sắp làm, máy chỉ chạy các việc trong đó, có đồ thị phụ thuộc theo điều kiện,
việc đang làm có thể `paused` khi nhường. AC16 đổi, nên câu duyệt `q-ilymf4pjlv` (Q9) đã rút.

Vòng 20 (2026-12-26). Owner: sổ là bối cảnh toàn cục mà cả hệ đang giải quyết; có chỗ trống thì bộ chia chọn việc theo impact lên outcome (triage quyết)
và tải của máy; việc chưa chạy đổi máy được, việc đã chạy giữ nguyên máy. AC23 viết lại theo đó.

Vòng 21 (2026-12-26). Owner: bộ chia nhìn cả hệ để quyết; next, running, paused chỉ là các góc nhìn của một hệ. Vì vậy tạm dừng và chạy tiếp cũng do bộ
chia quyết, không phải từng máy tự quyết.

Vòng 22 (2026-12-26). Owner: việc xong thì đánh dấu `done`, giữ trong sổ khoảng 1 ngày để dò lại rồi mới dọn. Shaper đồng ý và thêm: còn việc chờ nó thì
chưa dọn; việc hỏng cũng giữ (AC27, U11).

Vòng 23 (2026-12-26). Owner hỏi mỗi bước một dòng hay mỗi việc một dòng. Shaper đề xuất: mỗi bước một dòng, bảng gom theo việc (U12).

Vòng 24 (2026-12-26). Owner đồng ý năm trạng thái phẳng và hỏi còn thiếu trạng thái nào. Shaper: không; lý do chờ là một ô riêng.

Vòng 25 (2026-12-26). Owner hỏi cách đặt ngưỡng và chia tải trên từng chặng, có tính nghẽn ở con người. Thiết kế mới có giới hạn cho bàn và tìm hiểu; bước
lập kế hoạch cũng dồn việc cho owner mà chưa có ngưỡng (F37). Thêm AC28; `q-4ujygcb7xs` (Q10) đã rút.

Vòng 26 (2026-12-26). Owner: ngưỡng từng chặng đúng ý.

Vòng 27 (2026-12-26). Owner: fgOS không gắn với domain nào nên các chặng của một việc rất đa dạng. Thiết kế đang viết cứng bốn chặng của coding. Sửa: chặng là
workflow do domain khai; ngưỡng gắn với tài nguyên (máy, người), không gắn với tên chặng (AC25, AC28, AC29, U14). `q-rvw5hjo2ou` (Q11) đã rút.

Vòng 28 (2026-12-26). Owner: chặng theo domain và ngưỡng theo tài nguyên đúng ý. Thêm yêu cầu: tạm dừng và bật lại cả hệ, hoặc chỉ vài chặng (AC30, U15).

Vòng 29 (2026-12-26). Owner thích cơ chế giữ và hỏi có cần skill hướng dẫn không: cần, sửa các skill đang có, không tạo skill mới (AC31).

Vòng 30 (2026-12-26). Owner: hệ này phải theo hexagon, không gắn chết vào các hệ khác, và thay, thử được thuật toán chọn việc và chia tải (AC32 đến AC34, U16).
Câu duyệt `q-gzqykttip6` (Q12) được thay bằng Q13.

Còn chờ owner: một câu duyệt cả thiết kế (Q13, `q-knecklra7a`), gồm D13, D14, D15, U1, U4, U6, U7, U8, U10 đến U16.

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
| Q1 | Duyệt thiết kế | chưa duyệt: owner chọn "Sửa thêm rồi hỏi lại" 2026-12-25 14:29; lần hỏi sau (Q6) hết hạn không có câu trả lời, để mở, vẫn nhận trả lời | `q-aszzd3fd62` (thay `q-6qi3j7gcgn`); `q-jbda4owfi5`; `q-qylr2uswyk` (Q7, rút); `q-3iei2342pm` (Q8, rút); `q-ilymf4pjlv` (Q9, rút) |
| Q3 | Owner muốn sửa điểm nào của thiết kế | rõ: thêm đồ thị phụ thuộc để tự nhường | owner nói trong chat 2026-12-25; `q-yjzg4rq3jy` được Q4 thay |
| Q4 | Chỉ việc đang chờ nhường, hay cả việc đang làm dở | rút: owner đã nói việc đang chờ thì nhường; việc không chờ ai không bị dừng | `q-idti6u6x6m` (cancelled) |
| U3 | Đồ thị chờ gồm những việc nào | rõ: chỉ việc đang chạy; danh sách việc đã có đồ thị riêng | owner, vòng 7 và 8; D11 |
| F19 | Work-item đã trả lời được "đang vận hành việc nào, ở máy nào" | chạy `fgos backlog show plan:...` 2026-12-25 | trả `status: running`, `claim.holder`, `claim.host` |
| F20 | Work-item đã có loại cạnh cho "đang chờ" | đọc `fgos backlog --help`, `checks.rs` | `--waits-for`: "An item it waits for without owning it"; cửa ghi từ chối vòng lặp; ghi vào kho sự kiện, không tạo commit trên main. Không file việc nào in ra cạnh này, chưa thấy nó được dùng. Thiếu: chờ xong cái gì (`--evidence` có ô một dòng), gỡ cạnh khi chờ xong, và một câu hỏi "việc đang chạy nào chờ việc nào" |
| U5 | Hệ điều phối có bảng riêng, work-item độc lập; claim nằm ở đâu | rõ: claim ở lại work-item; chờ duyệt cùng thiết kế | F21; D13; [phần dưới](#orchestrator-table) |
| F21 | Work-item và cửa land tự dùng claim, không qua điều phối | đọc code 2026-12-25 | work-item bỏ qua trạng thái do máy đã mất quyền ghi muộn, bằng cách so `epoch` của claim (`packages/work-item/rust/src/model/view.rs:176`); `fgos land` từ chối `claim-lost` khi máy khác đã giành quyền (`check_claim_kept`, `apps/fgos/src/wiring/land.rs:510`) |
| F22 | Điều phối đã có sẵn hình của "đang chờ" | đọc contract | `waitingOn` trong `packages/supervision/contracts/scheduling-record.v1.json` có `actor`, `time`, `event`, `person`; chưa có loại "chờ một việc khác" |
| U6 | Owner muốn tự chỉnh luật chia nào, và chỉnh ở đâu | tạm chốt theo mặc định, chờ duyệt: giữ D1; bản đầu chỉnh bằng thứ tự việc, ghim, gợi ý và ba con số của AC28. Xem lại khi owner nêu một luật cụ thể mà bốn thứ đó không làm được | D1 đang cấm cấu hình chọn máy theo máy hay theo goal; "customize luật" có thể thay D1. Luật nằm một chỗ nên thêm sau chỉ sửa một nơi |
| U7 | Bao nhiêu việc bàn cùng lúc, và discover chuẩn bị trước bao nhiêu | hướng rõ (owner, vòng 13; D15); hai con số tạm chốt 3 và 3, chờ duyệt, đổi được trong cấu hình | F25, F26, F28 |
| F25 | Hôm nay không có giới hạn nào theo sức của owner | đọc spec, config 2026-12-26 | `supervisor.maxDiscoveries` (2) chỉ đếm lượt đang chạy trên một máy; "Open or settled discussions and ready plans take no place"; "a full pool never blocks a shaper" (`docs/platform/supervision/spec.md`, Discovery start, Keeper starts) |
| F26 | Việc chờ owner đang dồn | đo 2026-12-26 10:45 | kho câu hỏi có 15 câu mở, 13 câu do shaper của 12 thảo luận hỏi. 86 file thảo luận trên bản `origin/main` cục bộ ghi `status: open` (file có thể cũ hơn hồ sơ việc) |
| U8 | Bộ chia theo project hay theo cluster; ai chia nguồn lực giữa các project | tạm chốt theo đề xuất hai tầng, chờ duyệt: mỗi project một bộ chia; giữa các project thì kho chỗ của từng máy chia; riêng sức của owner đếm chung mọi project. Không có máy trưởng cho cả cluster. Xem lại khi một project chiếm hết các máy | F29 đến F32; `ds-tavwapf4xk` D1 |
| F29 | Giữa các project trên một máy đã có người chia: kho chỗ của máy | đọc spec, chạy `fgos slots` 2026-12-26 | một kho chỗ cho mọi project; project đang giữ ít chỗ nhất được trước, bằng nhau thì project chờ lâu hơn (`docs/platform/run-supervisor/spec.md` 5.4). Shaper và tìm hiểu không phải lead hay planner; phiên shaper không chiếm chỗ ở kho này |
| F30 | Việc, claim, kho sự kiện đều theo từng project; không có chỗ ghi chung cho cả cluster | đọc spec | Event Store "has no user-level stream" (`docs/platform/identity/spec.md`); claim ref nằm trên origin của project; `ds-wp7ibx6xtx` vòng 8: chia đều giữa project là luật trong từng máy, trên cả cluster thì chưa cần, mở lại khi một project chiếm hết các máy |
| F31 | Hôm nay `fgosd` trên fg-server2 chỉ có một project | chạy `fgos daemon status` 2026-12-26 | chỉ `forgent`; chưa xem trên fg-server |
| U9 | Một máy có nhiều clone của cùng project thì clone nào nhận việc | rõ: không làm; giả định mỗi máy một clone cho mỗi project. Xem lại khi có máy thật sự chạy hai clone | owner, vòng 18; F33 đến F35 |
| U10 | Sổ điều phối giữ gì, đồ thị gồm việc nào | hướng rõ (owner, vòng 19), chờ duyệt: sổ giữ việc đang chạy, tạm dừng và sắp làm; đồ thị gồm cả ba. Sửa D11 và câu trả lời của U3 (chỉ việc đang chạy) | AC16. Chưa kiểm: có sẵn dữ liệu nào nói một việc đã được release chưa |
| F36 | Thứ tự theo impact đã có sẵn, dựng từ dữ liệu triage | đọc spec, code 2026-12-26 | `owner_lens` (`packages/work-item/rust/src/query/value.rs`): việc owner xếp P0, việc đang chặn việc khác, thứ tự mục tiêu của owner, rồi mission, tier, effort, risk (`docs/platform/supervision/spec.md`, Pull order). Tiêu chí nào chưa tới 80% việc có dữ liệu thì bị tắt. Nó chưa đọc tải của máy |
| U11 | Việc xong ở lại sổ bao lâu | hướng rõ (owner, vòng 22), chờ duyệt: 1 ngày, chỉnh được; không dọn khi còn việc chờ nó | AC27 |
| U12 | Một dòng của sổ là một bước hay cả việc | đề xuất: một bước, chờ duyệt. Mỗi bước có máy, claim và kết quả riêng; cạnh chờ nối giữa các việc | D4; Khoá giữ chỗ (§6) |
| U13 | Đặt ngưỡng và chia tải trên từng chặng thế nào | đề xuất: mỗi chặng hai ngưỡng, số đang chạy và số chờ trước chặng sau; hàng sau đầy thì chặng trước dừng. Owner xác nhận ở vòng 26; chờ duyệt cùng cả thiết kế (Q11) | AC28; F37, F38 |
| F37 | Owner nghẽn ở hai chỗ, không chỉ ở bàn thiết kế | đo 2026-12-26 10:10 UTC bằng `fgos questions` | 21 câu mở: 12 của thảo luận, 9 của kế hoạch, trong đó 7 câu duyệt kế hoạch |
| F38 | Các ngưỡng đang có | đọc `core/config-standard/supervisor.yaml` | `maxDiscoveries` 2, `maxLeads` 4 (planner tính chung), `fastLaneLeads` 1; sàn bộ nhớ và ổ đĩa của máy; cổng kiểm tra cuối 1 (F18). Chưa có ngưỡng nào đếm hàng chờ owner |
| U14 | Các chặng khác nhau theo domain thì bộ chia biết chặng và ngưỡng từ đâu | đề xuất: chặng đọc từ workflow domain khai; ngưỡng theo tài nguyên. Owner xác nhận ở vòng 28; chờ duyệt cùng cả thiết kế | AC28, AC29; F39, F40 |
| F39 | Chặng đã là dữ liệu của domain, không phải mã | đọc file, spec 2026-12-26 | mỗi workflow coding là một chặng, khai `input`, `output`, `runner`; bảng route `workflowFor` chọn chặng kế (`docs/platform/workflow/spec.md` 10.2). `maxDiscoveries` cũng đã đếm theo `input.stage`, không theo tên workflow |
| F40 | Còn thiếu để dùng cho domain khác | đọc file 2026-12-26 | `marketing` và `council` chưa workflow nào khai `input`, `output`, `runner`, nên chưa tự nối chặng được. Chưa workflow nào khai "làm cùng người"; cổng người (`gate: kind: human`) và `waitingOn: person` thì đã có |
| U15 | Tạm dừng và bật lại cả hệ hay vài chặng thế nào | hướng rõ (owner, vòng 28); hai mức và phạm vi là đề xuất, chờ duyệt | AC30; F41 |
| F41 | Các công tắc hôm nay không dùng thay được | đọc spec, config 2026-12-26 | `watcher.enabled` và `fgos daemon stop` tắt theo từng máy, tắt cả phần canh chừng, không chọn được chặng. Máy tắt `fgosd` thì ngừng báo còn sống, nên máy khác có thể giành việc của nó sau 30 phút (suy từ luật presence, chưa chạy thử) |
| U16 | Thay và thử thuật toán chọn việc, chia tải thế nào | hướng rõ (owner, vòng 30), chờ duyệt: lõi thuần, hai chính sách thay được, thử bằng dữ liệu cũ và chạy bóng. Trả lời luôn U6 (owner muốn tự chỉnh luật chia) | AC32 đến AC34; vòng 12 |
| F42 | Phần giám sát hôm nay dính bao nhiêu hệ | đếm trong code 2026-12-26 | thư viện `packages/supervision` khai 12 crate fgos khác (`Cargo.toml`); phần nối `apps/fgos/src/wiring/supervision.rs` (11.090 dòng) gọi 27 crate. Nhiều trong số đó phục vụ keeper, watcher, dọn dẹp, không phải việc chia |
| F43 | Phần quyết định hôm nay đã gần thuần | đọc code | `keeper.rs` chỉ dùng hàm đổi giờ của identity; `pull_order.rs` chỉ dùng `fgos_work_item`, nhưng nhận thẳng kiểu `View`, `Item` của nó. Thư viện gần như không tự đọc file (chỉ `pending.rs`) |
| F33 | Các clone cùng project dùng chung mã project; các clone trên một máy dùng chung mã máy | đọc spec, code 2026-12-26 | `.fgos/project.json` được git theo dõi nên clone nào cũng đọc cùng mã; mã máy nằm ở mức user (`docs/platform/identity/spec.md`, `docs/platform/event-store/spec.md` 14). Cái phân biệt được hai clone là store id của kho sự kiện (`ds-64l3h22msc` D25) |
| F34 | Claim, ghim và chỗ trống công bố chỉ ghi tới mức máy, không ghi clone nào | đọc code | `Claim` có `holder`, `host`, `epoch` (`packages/work-item/rust/src/model/item.rs:119`); `refs/fgos/presence/<machine-id>`. Claim thứ hai bị từ chối `held-claimed`, nên không chạy trùng; nhưng keeper của clone kia thấy "máy này đang giữ" mà nhánh và worktree nằm ở clone khác. Chưa chạy thử |
| F35 | Máy không có clone của project thì không vào danh sách của bộ chia | đọc code, suy luận | presence nằm trên origin của từng project, nên chỉ máy có clone đang chạy mới công bố chỗ. Trên fg-server2 hôm nay thấy một clone của `forgent` trong `~/projects`; fg-server chưa xem |
| F32 | Mỗi máy đã có danh sách project của nó, đọc được để đếm chung | đọc spec, chạy `fgos daemon status` 2026-12-26 | `fgosd` giữ mỗi project một file `projects/<stem>.json` do cửa cài đặt ghi (`docs/platform/fgosd/spec.md`). Chưa thử đọc số việc đang bàn của nhiều project cùng lúc |
| F28 | Với N = 3, hôm nay sẽ không mở thêm cuộc bàn nào | đo 2026-12-26 07:20 UTC bằng `fgos questions` | 12 thảo luận đang có câu hỏi của shaper chờ owner, và việc chờ owner vẫn chiếm chỗ bàn. Bàn mới chỉ mở lại khi còn dưới 3 |
| F27 | `ds-ss7bbd5ati` D1 đã chốt một giới hạn khác | đọc bản nháp trên máy này | giữ discover khi có từ 5 thảo luận đủ rõ đang chờ lập kế hoạch đứng trước. Không đếm thảo luận đang cần người |
| F23 | Cơ chế giữ chỗ dùng lại được cho ghế của bộ chia | đọc spec 2026-12-26 | claim ref có `epoch`, máy sống giành lại từ máy im (`docs/platform/supervision/spec.md`, Claim ref). Địa chỉ hôm nay chỉ có `plan` và `discussion`, nên cần thêm một loại địa chỉ |
| F24 | Bảng ghi qua kho sự kiện tới máy khác có thể trễ vài phút | đọc spec 2026-12-26 | `eventStore.sync.intervalSec` mặc định 300 giây, repo này đặt 60; sự kiện tới máy khác sau khi được đẩy lên và máy đó kéo về |
| U4 | `fgos supervisor plans` thành góc nhìn của bảng chung | chờ owner, nằm trong câu duyệt; đề xuất: có | bảng dưới; AC19 |
| F18 | Bước nặng nào đã có hàng đợi | đọc spec, config | cổng kiểm tra cuối (`fgos release check`) chạy một cái một lúc trên mỗi máy, có dấu ghi ai đang chờ (`release.gate.ceiling: 1`; `docs/platform/run-supervisor/spec.md` 5.4). Land có merge slot. Kiểm tra trước land (`fgos coding verify`) chưa có chỗ xếp hàng |

| U2 | Ai gán việc cho máy: bảng chung và máy tự lấy lúc có chỗ, hay một bộ chia gán trước | rõ, sửa ở vòng 12: bộ chia ghi trước việc nào máy nào (cách 3); máy lấy việc đầu danh sách của mình | bảng dưới; D8, D9 |
| F10 | Gateway hôm nay không có cửa nhận việc mới | đọc code | `apps/fgos-gateway/src/gateway.rs:801-824`: đọc backlog, trả lời câu hỏi, mở phiên |
| F11 | Số chỗ công bố hôm nay chỉ tính lead | đọc spec | `freeLeads`; gợi ý cho tìm hiểu, shaper, planner cần biết chỗ của đúng loại đó (AC4) |
| F12 | Việc từ ngoài đã có luật: đi qua một cửa, thành sự kiện trước, nội dung không được tin | đọc việc | `p-jctgbaw444`, `ds-yb4uz2p6hz` |
| F13 | Phụ thuộc giữa các việc chưa chạy đã có chỗ riêng, không thuộc đồ thị này | đo 2026-12-25 bằng `fgos backlog query health` | `dependsOn` trong hồ sơ việc; thứ tự kéo đã dùng nó (`owner_lens`). 533 trên 650 việc mở không nối với việc nào |
| F14 | Không nơi nào ghi một việc đang chạy chờ cái gì | đọc spec | `docs/platform/supervision/spec.md` 1.2: "no production source yet projects a live head's wait". Hình của bản ghi (`waitingOn`) đã có trong `scheduling-record.v1.json` |
| F15 | Kế hoạch đang chờ vẫn giữ suất lead | đọc code, test `a_running_plan_waiting_on_an_owner_question_still_holds_its_slot` | `maxLeads` là 4 theo mặc định. Lead ngủ đã trả ghế của máy (spec 1.3), nhưng kế hoạch vẫn tính vào `maxLeads` |
| F16 | Luật "việc chờ không giữ suất" từng có rồi bị bỏ | đọc git | owner chọn 2026-11-24 (`q-eoxlvo7i4r`); bỏ 2026-12-02 (`e003b9f21b`, `2220cd616e`), commit không ghi lý do. Bản "yield" sau đó bị loại vì "a lead's yield frees no lane"; ghế máy đo được (F15) làm lý do đó không còn đúng trọn vẹn |
| F17 | Hết suất là chuyện thường | đo 2026-12-25 bằng `fgos supervisor records` | 177 bản ghi bị giữ `at-cap`. Chưa đo được bao nhiêu suất đang bị việc chờ chiếm, vì F14 |

### Work-item độc lập, điều phối có bảng riêng (vòng 10, U5) {#orchestrator-table}

Sự thật đã kiểm: `fgos-supervision` phụ thuộc `fgos-work-item`, chiều ngược lại không có (hai `Cargo.toml`). Điều phối đã có luồng sự kiện riêng
trong kho sự kiện (`packages/supervision/contracts/event-streams.v1.json`: `supervision.keeper-start`, `keeper-hold`...). Kho sự kiện đồng bộ giữa
các máy. Claim ref thuộc `work-item` theo `ds-czb3fvckeo` V18, D1.

Phép thử để chia: bỏ hệ điều phối đi, sự thật này còn nghĩa không? Còn thì ở work-item; không thì ở bảng điều phối.

| Sự thật | Nơi ghi |
|---|---|
| việc gì, trạng thái, thứ tự, `dependsOn`, ghim máy (ý owner) | work-item |
| đang chờ việc nào và chờ xong cái gì, đã nhường | bảng điều phối |
| đang chờ lượt ở bước nặng; keeper đã thử mấy lượt | nơi điều phối đã ghi sẵn: hàng đợi của bước đó, sự kiện của keeper |
| ai giữ quyền làm (claim) | work-item; bảng điều phối chỉ đọc |

Vì sao claim không chuyển sang điều phối (vòng 11): bỏ điều phối đi thì claim vẫn còn nghĩa. Work-item cần nó để bỏ qua trạng thái ghi muộn của máy
đã mất quyền, và land cần nó để chặn máy đó đưa nhánh lên main (F21). Chuyển đi thì work-item phải đọc từ điều phối, tức là mất đúng sự độc lập
owner muốn. Nói gọn: work-item trả lời "việc này của ai"; bảng điều phối trả lời "nó đang làm gì lúc này".

Rủi ro chính là hai nơi cùng nói về một việc đang chạy rồi lệch nhau. Chặn bằng: bảng điều phối không chép trạng thái hay claim, chỉ dẫn mã việc và
`epoch` của claim; claim mất hoặc đổi `epoch` thì dòng đó hết hiệu lực (AC20).

### Các bảng đang có (vòng 9) {#existing-lists}

| Bảng | Trả lời câu gì | Ai dùng | Với bảng mới |
|---|---|---|---|
| Backlog (kho hồ sơ việc) | có những việc gì, việc nào quan trọng hơn | mọi người | giữ; là nguồn |
| `fgos supervisor plans` (`supervisor.rs`, `PlansView`) | kế hoạch nào được bắt đầu trên máy này (chỉ có/không, không nêu lý do) | supervisor | cùng bản chất, chỉ là lát "thực thi"; nên thành góc nhìn của bảng mới (U4) |
| `fgos supervisor records` (`sources.rs`, `keeper.rs`) | bước này cần ai vào làm, và keeper vừa quyết gì: chạy, đánh thức, giữ, báo | keeper, trong máy | khác bản chất: đầu vào của bộ máy, có cả thứ không phải việc (secretary, lệnh định kỳ); giữ, bảng mới đọc từ đó |
| Hàng đợi sự kiện (`fgos supervisor queue`; watcher ghi `supervision.event-raised`, ghi thêm `event-handled` khi xử lý xong) | có chuyện gì vừa xảy ra cần người hay máy xử lý | watcher và các phiên ghi; keeper, supervisor đọc | sổ sự kiện, không phải danh sách việc; giữ. Bảng mới không ghi vào đó |
| `plans/261017-1313-fgos-platform-program-board` | giữa tháng 10: luồng nào ai làm, file nào dễ va, quyết định nào treo, luật chung | người và lead, ghi tay | không phải danh sách việc; ngoài phạm vi kế hoạch này |

Bảng giao việc dùng lại cả hai bảng của máy, không viết bộ gom dữ liệu mới (đề xuất, owner hỏi ở vòng 9):

- Từ bản ghi bước của keeper (`collect_records`): mỗi dòng một bước của một việc, đủ mọi bước, có sẵn ô `waitingOn` và lý do giữ. Đây là phần
  nền. Thiếu: máy, thứ tự, việc đang chạy chờ việc nào (F14). Phải lọc bỏ dòng không phải việc.
- Từ danh sách kế hoạch (`PlansView`): máy, kế hoạch đang chạy ở máy khác, phase đang treo và ai gỡ, file trùng với kế hoạch đang chạy.
- Phần mới: ghép hai nguồn theo thứ tự chung, chỗ trống từng máy, và ghi việc đang chạy chờ việc nào.

Đo 2026-12-25 15:22 trên fg-server2: `supervisor records --json` trả 250 dòng (177 `plan` bị giữ `at-cap`, 47 `shaper` và 22 `coding/discover`
hết lượt thử `round-cap`, 4 `lead`), 110.606 byte. `supervisor plans` bị từ chối với một head: 64.552 byte trên trần 60.000. Bảng mới phải giới
hạn độ dài như AC14.

Bảng chương trình: `plan.md` sửa lần cuối 2026-12-17; `log.md` vẫn được supervisor ghi, dòng mới nhất 2026-12-25 13:50. Phần lớn nội dung nay đã
có chỗ riêng: danh bạ máy ở Identity, trạng thái ở hồ sơ kế hoạch, quyết định treo ở kho câu hỏi, file dễ va ở cảnh báo chồng footprint của
`supervisor plans`. Đây là suy luận từ việc đọc; chưa đối chiếu từng dòng. `AGENTS.md` còn dẫn tới nó.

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

Vòng 12: owner chọn cách 3, vì có bộ chia thì chỉnh luật tốt hơn. Hai điểm mất của cách 3 được chặn như sau: máy giữ bộ chia chết thì máy khác
giành ghế bằng cơ chế claim có sẵn (F23); việc nằm ở máy đầy thì bộ chia chuyển đi được, miễn là máy đó chưa bắt đầu (AC23).

## 4. Quyết định đã chốt

D1, D2, D3 và D5 áp quyết định owner đã chốt ở nơi khác. D4 owner chọn ở vòng 2, D8 ở vòng 4. D11, D12 ở vòng 6 đến 8. D6, D7, D10 là đề xuất của shaper; cả bảng có hiệu lực khi owner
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

| D8 | Có một bảng giao việc chung và một bộ chia việc. Bộ chia trả lời "máy này nên lấy việc nào", gán lúc máy có chỗ. Bổ sung D2 và D6: vẫn không bầu máy nào đứng ra chia | 2026-12-25 | owner chọn A, vòng 4 |
| D9 | Bộ chia là một phần riêng trong `supervision`, nằm trên keeper và gateway; `fgosd` chỉ gõ nhịp. Việc từ ngoài vào bảng qua cửa work-item, không đẩy thẳng tới máy. Không cần component mới | 2026-12-25 | owner, vòng 4; vị trí là đề xuất của shaper |
| D10 | "Làm ở máy X" là ghim: X đầy thì chờ X. "Ưu tiên máy X" là gợi ý: X không còn chỗ thì máy khác làm. Nói một lần, theo việc tới hết | 2026-12-25 | đề xuất của shaper, chờ duyệt (U1) |
| D11 | Đồ thị chờ trên bảng chỉ gồm việc đang chạy: ai chờ ai, vì sao. Việc chưa chạy đi qua triage; đồ thị phụ thuộc của danh sách việc giữ nguyên, không chép lại | 2026-12-25 | owner, vòng 6, 7, 8 |
| D12 | Máy cạn chỗ thì việc đang chờ nhường chỗ cho việc nó chờ, kể cả khi hai việc cùng tới một bước nặng (land, cổng kiểm tra cuối). Việc không chờ ai không bị dừng | 2026-12-25 | owner, vòng 6, 7, 8 |
| D13 | Work-item độc lập với điều phối và giữ claim. Điều phối (`supervision`) có bảng đang chạy riêng, chỉ ghi điều riêng nó biết: đang chờ kết quả của việc nào, đã nhường chưa. Lượt ở bước nặng đọc từ hàng đợi có sẵn. Thay ý vòng 9 về cạnh `waitsFor` | 2026-12-25 | owner, vòng 10 (hướng); chỗ của claim là kết luận của shaper từ F21, chờ duyệt |
| D14 | Một bộ chia việc cho cả project ghi việc nào cho máy nào. Máy không tự giành, chỉ lấy việc đầu danh sách của mình. Thay phần "không máy nào chia việc" của D2, phần "máy chỉ lọc" của D6 và phần "không bầu máy nào" của D8; thay `ds-wp7ibx6xtx` D5 | 2026-12-26 | owner, vòng 4 và vòng 12. Cách chọn máy chạy bộ chia (ghế qua claim) là đề xuất của shaper, chờ duyệt |
| D15 | Sức của owner là một nguồn lực, tính chung mọi máy: số việc bàn cùng lúc có hạn (N), và discover chỉ chạy trước shaper một lượng có hạn (M) | 2026-12-26 | owner, vòng 13 (hướng). Cách đếm và hai con số mặc định 3 và 3 là đề xuất của shaper, chờ duyệt |
| D16 | Một sổ điều phối thuộc `supervision`; mỗi dòng là một lần chạy một chặng của một việc; năm trạng thái phẳng `next`, `running`, `paused`, `done`, `failed`; lý do chờ là ô riêng; dòng kết thúc giữ 1 ngày (U10, U11, U12). Thay D11 | 2026-12-26 | owner, vòng 19 đến 24 |
| D17 | Bộ chia nhìn cả sổ để quyết giao, đổi máy, tạm dừng, chạy tiếp. Việc chưa chạy đổi máy được; việc đã chạy giữ máy tới hết chặng, trừ khi máy im quá hạn | 2026-12-26 | owner, vòng 20, 21 |
| D18 | Mỗi project một bộ chia, không máy trưởng cho cả cluster; mỗi máy một clone cho mỗi project (U8, U9) | 2026-12-26 | owner, vòng 15 đến 18 |
| D19 | Chặng do domain khai; ngưỡng theo tài nguyên (máy, người), không theo tên chặng (U13, U14). Cụ thể hoá D15 | 2026-12-26 | owner, vòng 25 đến 28 |
| D20 | Owner giữ và bật lại cả hệ hay một phần; mặc định là không thêm việc mới; các skill đang có dạy cách dùng (U15) | 2026-12-26 | owner, vòng 28, 29 |
| D21 | Lõi thuần sau bảy cổng; chính sách chọn việc và chọn máy thay được, thử được mà không ảnh hưởng việc thật (U6, U16) | 2026-12-26 | owner, vòng 30 |
| D22 | Ghế chia việc là ref riêng của `supervision` trên origin, không ghi vào work-item | 2026-12-26 | owner nêu, sau vòng 30 |
| D23 | `fgos supervisor plans` thành góc nhìn của bảng chung (U4) | 2026-12-26 | duyệt cùng cả thiết kế |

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
- 2026-12-25 Vòng 4. Owner: "A. như vậy, có thể sẽ có use case đẩy việc từ ngoài qua gateway vì vậy nên có bộ chia việc nằm ở trên, sau
  này gateway có thể nhận việc và đối tượng chia việc sẽ phân máy có đủ tài nguyên lúc đó." Shaper tìm ra F10, F11, F12, mint D8, D9,
  viết lại §6 và thêm AC13 đến AC15.
- 2026-12-25 14:29 Vòng 5. Owner trả lời `q-aszzd3fd62` (duyệt thiết kế, qua secretary): "Sửa thêm rồi hỏi lại", không kèm điểm cần sửa.
  Shaper tìm trong câu trả lời, hộp thư và main, không thấy lời owner. Không có quyết định mới, không đoán thay owner; hỏi `q-yjzg4rq3jy`.

- 2026-12-25 Vòng 6. Owner, trong chat: "bảng giao việc chung nên có graph phụ thuộc, tức là item nào đang chờ item nào cho xong việc gì.
  mục đích là hễ mà cạn nguồn lực thì tự nhường." Đây là câu trả lời cho `q-yjzg4rq3jy`; cửa trả lời từ chối shaper ghi thay
  (`answer-not-owner`), nên lời owner ghi ở đây. Shaper tìm ra F13 đến F17, viết nháp luật nhường, hỏi Q4. Secretary cho biết owner cũng nói
  muốn thảo luận sâu hơn với shaper.
- 2026-12-25 Vòng 6. Owner hỏi: "hình dạng bảng chia việc này ra sao? nó không phải backlog đâu nhỉ, hay ghi luôn vào backlog?" Trả lời: không
  phải backlog, không ghi vào backlog; là cách nhìn tính ra lúc đọc từ ba nguồn (§6 "Hình dạng của bảng"). Không đổi AC14.

- 2026-12-25 Vòng 7. Owner: "chưa hiểu em nói . thật ra là đồ thị này chỉ danh cho các việc đang chạy thôi nha, chứ không phải là việc chuẩn
  bị chạy, việc chuẩn bị thì phải qua triage." Shaper bỏ việc chưa chạy khỏi đồ thị, viết lại AC16 đến AC18, rút Q4.

- 2026-12-25 Vòng 8. Owner: "đúng rồi ví dụ land nặng mà cả 2 đứa cùng làm có thể chậm hẳn thì có thể nhường. còn bảng danh sách việc
  (work-item) bản chất đã có graph." Shaper tìm ra F18, chốt D11, D12, thêm bước nặng vào AC17.

- 2026-12-25 Vòng 9. Owner: "nói lại, hiện giờ có bao nhiêu bảng ghi việc?" Shaper trả lời bốn, và đề xuất vội là gộp ba bảng vào bảng mới.
  Owner: "cần phải coi lại bản chất của bảng 2,3, khác gì bảng mới. 4 là bảng gì, cái này hơi đặc biệt?" Shaper đọc code: bảng 2 cùng bản chất,
  bảng 3 là đầu vào của keeper nên giữ, bảng 4 không phải danh sách việc. Rút đề xuất gộp bảng 3 và 4, rút `q-crkif4nngi`.

- 2026-12-25 Vòng 9. Owner hỏi tiếp: work-item có nằm trong bốn bảng không (có, là bảng 1, giữ nguyên); "bảng mới" có phải cái đang thảo luận
  không (phải, tên là bảng giao việc); "có đang cân nhắc bảng mới dùng lại 2 hoặc 3 không?" Shaper: có, dùng lại cả hai, bảng 3 làm nền.

- 2026-12-25 Vòng 9. Owner xem hình dạng bảng 2, 3 và hỏi "watcher có tạo sổ không?" Shaper: có, sổ sự kiện trong kho sự kiện; lần đếm bốn bảng
  trước đó đã bỏ sót nó.

- 2026-12-25 Vòng 9. Owner: "anh đang hiểu là chỉ keepr mới nắm lệnh chạy gì cho sự kiện của watcher, wathcer chỉ ghi kind và chi tiết của kind
  đó." Shaper: đúng; chỗ lệch là trường `nextCommand` trên sự kiện. Ngoài phạm vi, mở việc `p-jgqcjwkgi3`.

- 2026-12-25 Vòng 9. Owner: "ở đây có bảng giao việc (có phải work-items?), bộ chia việc (chưa làm), vậy chia xong thì làm sao biết đang vận
  hành việc nào và việc nào đang chặn việc nào (query work-items)?" Shaper kiểm (F19, F20): đúng, hỏi work-item. Sửa thiết kế: chờ kết quả ghi
  bằng cạnh `waitsFor` có sẵn, thay cho ý trước là không ghi vào hồ sơ việc.

- 2026-12-25 Vòng 10. Owner: "anh thấy về thiết kế. work-item nên độc lập, hệ orchestrator nên có bảng việc đang nắm riêng. debate thêm." Shaper
  đồng ý hướng, đưa phép thử để chia và hai cách với claim (§3 U5).

- 2026-12-25 Vòng 11. Owner chưa trả lời thêm. Shaper đọc code để trả lời nốt U5: work-item và land đều tự dùng claim (F21), nên claim ở lại
  work-item. Không hỏi riêng câu này nữa; mint D13, viết lại AC16 và §6, thêm AC20, đưa U1, U4 và D13 vào một câu duyệt.

- 2026-12-26 05:14. `q-jbda4owfi5` (Q6, duyệt thiết kế) hết hạn, owner chưa trả lời. Mặc định đã áp: "The discussion stays open." Đây không
  phải lời duyệt: không có quyết định mới, §4 và §6 giữ nguyên, D13, U1, U4 vẫn chờ owner.

- 2026-12-26 Vòng 12. Owner: "đúng anh đang hướng đến vòng 4, nên có bộ chia việc, không nên để máy tự giành, có bộ chia việc thì customize luật
  tốt hơn. bộ chia ghi việc nào máy nào, khi đó thì máy chỉ cần chọn top item của máy mình." Shaper kiểm F23, F24, mint D14, viết lại
  Hand-off và §6, thêm AC21 đến AC23, hỏi U6.

- 2026-12-26 Vòng 13. Owner: "một số việc liên quan đến con người cũng cần cover: số luồng discover / shaper cần bật 1 lúc vì con người không đủ
  slot để làm shaper nên chỉ chạy trước 1 lưỡng hữu hạn discover chuẩn bị cho shaper." Shaper tìm F25 đến F27, thêm AC24, AC25, hỏi U7.

- 2026-12-26 Vòng 14. Owner chưa trả lời U6, U7 (chỉ hỏi trong chat). Shaper đo F28, chọn mặc định cho cả hai, mint D15, gộp mọi điểm còn chờ vào một
  câu duyệt (Q7).

- 2026-12-26 Vòng 15. Owner: "bộ chia việc này chạy theo từng project hay chạy theo cluster vì cluster quản nhiều project nha. ai điều phối?"
  Shaper tìm F29 đến F31, thấy thiết kế chưa nói về nhiều project và AC24 đếm sai phạm vi. Rút `q-qylr2uswyk` (Q7), hỏi U8.

- 2026-12-26 Vòng 16. Phiên shaper mới. Owner chưa trả lời U8. Shaper tìm F32, viết đề xuất hai tầng vào thiết kế, sửa AC24, thêm AC26, gộp U8 vào
  câu duyệt (Q8). Không mint D-ID cho U8.

- 2026-12-26 Vòng 17. Owner hỏi bộ chia có phải service do `fgosd` duy trì; shaper: không, nó chạy trong lượt keeper theo nhịp của `fgosd`. Owner:
  "một cluster nhiều máy, có thể host nhiều project và mỗi project (clone) có thể nằm trên nhiều máy, thậm chí một máy có thể có nhiều
  clone." Shaper tìm F33 đến F35, thấy thiết kế coi mỗi máy một clone. Rút Q8, hỏi U9.

- 2026-12-26 Vòng 18. Owner, về nhiều clone trên một máy: "à thật ra thì chắc không có đâu, hơi lo xa". Đóng U9 bằng giả định. Owner: "như vậy bộ
  chia việc chạy cục bộ thì làm sao chia trên cluster?" Shaper: một máy giữ ghế tính cho mọi máy, dữ liệu và kết quả đi qua origin; ghi rõ ở §6. Hỏi duyệt lại (Q9).

- 2026-12-26 Owner: "vậy đã chốt thiết kế gì về sổ chưa? lưu ý là event store đang được thiết kế lại, chắc chắn là cố giữa nguyên api/signature. nói
  cho em biết thôi." Ghi thành ràng buộc ở Hand-off; tiêu chí không đổi. Trường và tên sự kiện của sổ chia việc để planner định.

- 2026-12-26 Owner: "(4) là work-item?" Shaper: đúng, claim ở ref trên origin và trong hồ sơ việc. Owner: "như vậy (1) (2) là một sổ, kèm phân loại
  item trong đó." Gộp phần đã chia và bảng đang chạy thành một sổ có loại dòng; tiêu chí không đổi.

- 2026-12-26 Vòng 19. Owner: "sổ sẽ giữ các item: đang làm, và sắp làm. máy chỉ bật lên làm các item đang làm và sắp làm. các item này có thể có graph
  để ghi phụ thuộc và ảnh hưởng nhau theo một điều kiện gì đó (em suggest, vd: cái kia phải release trước nên cần đưa lên làm trước), các cái đang
  làm thì có thể có trạng thái là paused (nhường)." Sửa AC16, §6, thêm U10; rút Q9.

- 2026-12-26 Vòng 20. Owner: "thật ra cả sổ là một bối cảnh toàn cục mà cả hệ đang giải quyết, sổ này khi có slot trống thì bộ chia việc dựa vào tải của máy
  và độ impact trên outcome (do triage quyết) sẽ pick item vào next và assign máy. bộ này cũng nên và có thể đổi máy của những item chưa run. các
  item đã run rồi nên giữ nguyên máy." Shaper tìm F36; sửa AC23, §6.

- 2026-12-26 Vòng 21. Owner: "bộ phân việc nhìn cả hệ để ra quyết định, next/run/pause chỉ là các perspective khác nhau của 1 hệ." Shaper: chuyển quyết định
  tạm dừng và chạy tiếp về bộ chia; máy chỉ thực hiện và báo lại. Hai điểm của vòng 20 (máy chết, giữ máy theo từng bước) owner chưa trả lời riêng.

- 2026-12-26 Vòng 22. Owner: "các item xong được đánh dấu done và sẽ dọn sau 1 ngày (em đề nghị thêm) , có thể không nên move ra khỏi sổ sớm vì có thể cần
  dò lại.em cho thêm ý kiến." Shaper đồng ý, thêm AC27, U11.

- 2026-12-26 Vòng 23. Owner: "ok 1 bước của 1 item là một dòng riêng hay mỗi item là 1 dòng duy nhất xuyên qua các bước?" Shaper: mỗi bước một dòng, bảng gom
  theo việc; thêm U12.

- 2026-12-26 Owner: "khoan: done là bao gồm (xong, hỏng, paused) hay flat status: next, running, done, pause, fail?" Shaper: chọn năm trạng thái phẳng,
  bỏ cách `done` kèm kết quả ở vòng 22; sửa AC27.

- 2026-12-26 Vòng 24. Owner: "đồng ý, ngoài ra còn status nào khác chưa nhìn thấy?" Shaper xét chờ owner, bị chặn, đang khởi động, máy có thể đã mất, bị huỷ:
  không cái nào cần trạng thái riêng. Hỏi duyệt cả thiết kế (Q10).

- 2026-12-26 Vòng 25. Owner: "mỗi việc có thể có nhiều chặn làm, kiểu discover, shaper, implement, ... như vậy làm sao set ngưỡng và chia tải trên các chặn và
  đồng thời anh từng nói chia tải theo nghẽn hunman như anh (shaper)". Shaper tìm F37, F38, thêm AC28, U13; rút Q10.

- 2026-12-26 Vòng 26. Owner, về ngưỡng từng chặng và hai con số 3: "đúng." Hỏi duyệt cả thiết kế (Q11).

- 2026-12-26 Vòng 27. Owner: "nhưng project chúng ta là domain agnostic, vì vậy các chặn của từng work-item có thể rất đa dạng." Shaper tìm F39, F40; viết lại AC25,
  AC28, §6, thêm AC29, U14; rút Q11.

- 2026-12-26 Vòng 28. Owner: "đúng. cần một cơ chế tạm tắt/bật cho cả hệ luôn, ví dụ tạm không thêm việc hoặc không thêm việc gì đó. đại khái là quá nghẽn rồi,
  hoặc anh đang xử lý một việc ngoài luồng và không muốn hệ tự động đẩy thêm việc , anh muốn tạm dừng cả hệ hoặc tạm dùng một vài chặn việc nào đó." Shaper
  tìm F41, thêm AC30, U15.

- 2026-12-26 Vòng 29. Owner: "làm được vậy thì quá xịn, tức là phải có skill để hướng dẫn?" Shaper: có, sửa skill đang có (AC31). Hỏi duyệt cả thiết kế (Q12).

- 2026-12-26 Vòng 30. Owner: "hệ này phải hexagon để có thể không bị gắn chết vào quá nhiều hệ, đặc biệt có thể thay đổi và thử nghiệm các thuật toán cơ chế
  chia tải và cơ chế chọn việc." Shaper thêm AC32 đến AC34, U16. Hỏi duyệt lại (Q13).

- 2026-12-26 Owner: "trước mắt dò xem hệ này phụ thuộc bao nhiêu hệ khác để còn làm port". Shaper dò code (F42, F43), gom thành bảy cổng ở §6. Tiêu chí không đổi.

- 2026-12-26 Owner: "(2) như vậy componet workflow cần một chức năng để show thông tin về một mảnh việc, và các workflow cũng nên ám chỉ nó là một chặn của một
  workType nào. (7) vẫn phải ghi ngược lại vào work-item à, sổ chia việc không đủ để phục vụ?" Shaper: (2) đúng, loại việc để ở bảng route; (7) không ghi vào
  work-item, ghế là ref riêng của `supervision`, sổ không đủ vì trễ. Tiêu chí không đổi.

## 6. Thiết kế đã chốt {#design}

Mọi việc, từ Miu, từ lệnh `fgos` hay sau này từ gateway, vào cùng một bảng. Một bộ chia việc đọc bảng và ghi việc nào cho máy nào. Mỗi máy
chỉ lấy việc đứng đầu danh sách của mình. Một việc đi qua các chặng mà domain của nó khai
(coding: tìm hiểu, bàn thiết kế, lập kế hoạch, thực thi); chặng nào cũng theo cùng đường này.

```mermaid
flowchart TD
  U[Owner, Miu] --> D[Cửa work-item]
  G[Gateway, làm sau] -.-> D
  D --> B[Bảng giao việc chung: thứ tự, bước, máy]
  R[Chỗ trống từng máy] --> A
  T[Bảng đang chạy của điều phối: chờ gì, đã nhường] --> B
  B --> A{{Bộ chia việc, một cho cả project}}
  A --> L1[Danh sách của fg-server]
  A --> L2[Danh sách của fg-server2]
  L1 --> K1[Keeper lấy việc đầu]
  L2 --> K2[Keeper lấy việc đầu]
  K1 --> O[(Origin: xác nhận giữ việc)]
  K2 --> O
  O --> S[Chạy bước, đưa kết quả lên main, nhả chỗ] --> B
```

- **Bộ chia việc.** Một luật, một chỗ để sửa. Đi theo thứ tự chung: việc ghim thì cho đúng máy ghim; việc gợi ý thì cho máy đó nếu còn chỗ; còn lại
  cho máy đủ tài nguyên cho đúng loại bước ấy. Mỗi lần chia ghi kèm luật nào đã quyết.
- **Ai chạy bộ chia.** Mỗi lúc một máy, giữ ghế qua cơ chế claim trên origin. Máy đó im quá hạn thì máy khác giành ghế; trong lúc đó các máy vẫn
  làm tiếp danh sách đang có. Phần chia do máy đã mất ghế ghi muộn thì bị bỏ qua, nhờ `epoch`.
- **Nhiều project trên một cluster.** Mỗi project có bộ chia, ghế, thứ tự và bảng riêng, vì việc, claim và kho sự kiện đều nằm theo project (F30).
  Không có bộ chia cho cả cluster và không có máy trưởng. Hai thứ dùng chung thì chia như sau. Chỗ chạy của máy: kho chỗ có sẵn trên từng máy chia,
  project đang giữ ít chỗ nhất được trước (F29). Sức của owner: mỗi bộ chia đếm chung mọi project có trên máy nó đang chạy (F32), chỗ trống cũng
  theo luật ít nhất được trước.
- **Chạy ở một máy, chia cho mọi máy.** Mọi máy đẩy chỗ trống và claim lên origin; máy giữ ghế kéo về, tính một lần cho tất cả rồi ghi kết quả
  vào kho sự kiện; máy khác kéo về và đọc danh sách của mình. Mỗi máy một clone cho mỗi project.
- **Danh sách ngắn.** Dữ liệu sang máy khác có thể trễ vài phút (F24), nên bộ chia ghi sẵn vài việc kế tiếp cho mỗi máy để máy vừa trống có việc ngay.
  Việc chưa bắt đầu thì chuyển máy được; đã bắt đầu thì không.
- **Sức của owner là một nguồn lực.** Máy có thể còn chỗ mà owner thì không. Hai giới hạn, đếm chung mọi máy, project và domain: số việc đang làm cùng
  owner, và số kết quả đang chờ owner. Con số và cách áp ở "Ngưỡng theo tài nguyên" bên dưới.
- **Vẫn xác nhận trên origin.** Máy không giành việc của máy khác, nhưng trước khi chạy vẫn giữ chỗ. Đây là chốt an toàn khi danh sách bị cũ.
- **Bảng.** Là một cách nhìn, tính ra từ việc, claim, ghim, phần đã chia, chỗ trống và bảng đang chạy; không phải kho thứ hai. Dữ liệu của máy khác có thể cũ vài phút;
  máy lấy việc luôn tự kiểm lại tài nguyên của mình và giữ chỗ trên origin trước khi chạy.
- **`fgosd`.** Gõ nhịp cho keeper chạy. Không quyết định gì.
- **Gateway sau này.** Nhận việc, ghi vào cửa work-item, trả mã việc ngay; đọc bảng để nói việc đang ở đâu. Hết chỗ thì việc xếp hàng, không
  bị từ chối. Muốn máy nhận ngay thay vì chờ nhịp kế tiếp thì cầu nối máy báo cho máy đó; đó là phần tăng tốc, không đổi luật.
- **Khoá giữ chỗ.** Domain khác giữ theo id của việc. Với coding: bước tìm hiểu giữ theo id của việc, vì chưa có thảo luận. Bàn thiết kế và lập kế hoạch giữ theo thảo luận,
  thực thi giữ theo kế hoạch. Đó là các địa chỉ cửa claim đã nhận hôm nay.
- **Kiểm lại sau khi giữ được.** Hai lần land cách nhau tới 16 phút (F1), nên chỉ giữ chỗ là chưa đủ: máy thứ hai có thể
  giữ được sau khi máy thứ nhất đã xong và nhả. Vì vậy phải đọc trunk trên origin sau khi giữ được.
- **Nhả.** Tìm hiểu nhả khi kết quả đã land hoặc lượt chạy hỏng. Shaper nhả khi thảo luận `settled` hoặc `paused`; trong lúc chờ
  owner trả lời thì vẫn giữ.
- **Máy chết.** Lượt quét có sẵn giành lại claim không ghim. Bước tìm hiểu chạy lại từ đầu. Shaper mới bắt đầu từ bản đã
  land; các vòng chưa land trên máy chết không theo sang (F5), còn câu trả lời của owner nằm trong kho câu hỏi nên không mất.
- **Không tới được origin.** Không giữ được chỗ thì không bắt đầu bước mới, và lần thử đó không tính vào số vòng của việc.
- **Chủ của từng phần.** Việc, claim, ghim, gợi ý: `work-item`, và nó không biết gì về điều phối. Bộ chia, bảng giao việc, bảng đang chạy, lượt
  quét: `supervision`. Không cần component mới.

### Lõi, cổng và chính sách thay được {#hexagon}

```mermaid
flowchart LR
  WI[work-item] --> P1[Cổng: việc và giá trị]
  WF[workflow của domain] --> P2[Cổng: chặng]
  PR[presence] --> P3[Cổng: tải máy]
  ES[(event store)] <--> P4[Cổng: sổ]
  P1 & P2 & P3 & P4 --> C{{Lõi: ảnh chụp vào, quyết định ra}}
  C <--> S1[Chính sách chọn việc]
  C <--> S2[Chính sách chọn máy]
```

Các hệ bộ chia cần, gom thành bảy cổng (giờ và cấu hình đưa vào như giá trị, không cần cổng):

| Cổng | Cho biết | Hệ phía sau hôm nay |
|---|---|---|
| Việc | việc mở, thứ tự giá trị, ghim, gợi ý, phụ thuộc, ai đang giữ | `work-item`; tín hiệu từ `questions` và `observe` |
| Chặng | việc đang trước chặng nào, chặng kế, chặng cần máy hay người | `workflow`, khai báo của domain |
| Tải máy | máy nào còn sống, còn bao nhiêu chỗ mỗi loại | `identity` (presence), `run-supervisor` (kho chỗ), `process` (bộ nhớ, ổ đĩa) |
| Sức của người | đang làm cùng mấy việc, mấy kết quả chờ, ở mọi project | `questions`, danh sách project của `fgosd` |
| Điều kiện chờ | đã lên main, đã release, tới lượt bước nặng | `git`/`land`, `holder-lock`; nguồn "đã release" chưa có |
| Sổ | đọc sổ, ghi quyết định, lệnh giữ | `event-store` |
| Ghế | ai được chạy bộ chia lúc này | một ref riêng trên origin, thuộc `supervision`; dùng chung phép ghi so-rồi-đổi với claim của việc |

**Cổng Chặng cần một phép đọc từ `workflow`:** cho một việc, trả về đang trước chặng nào, chặng đó cần máy hay người, ai chạy, chặng kế có thể là gì, và nó thuộc
luồng của loại việc nào. Dữ liệu đã có gần đủ (`fgos workflow records`, `show`, bảng route); thiếu "cần người". Loại việc giữ ở bảng route của domain, nơi
đã ghi "bug đi `investigate`, loại khác đi `discover`", không chép vào từng workflow: một workflow dùng cho nhiều loại việc.

**Cổng Ghế không nằm trong sổ** vì sổ tới máy khác trễ, hai máy có thể cùng ghi "tôi giữ ghế" mà chưa thấy nhau. Ref trên origin thì chỉ một máy ghi được. Kho mới
(`ds-oeexio66vo`) nếu sau này có phép giữ độc quyền thì thay phần sau cổng này.

Phần làm theo quyết định (mở phiên, chạy workflow, dừng, báo) không thuộc bộ chia: keeper đọc sổ và gọi các cửa đang có của nó.

- **Lõi không biết hệ nào.** Nó nhận một ảnh chụp cả hệ và trả quyết định; không tự đọc file, Git, đồng hồ hay kho. Hệ bên ngoài đổi thì chỉ sửa cổng của hệ đó.
- **Hai chính sách thay được:** chọn việc và chọn máy. Bản đầu: thứ tự giá trị đang có, và máy còn nhiều chỗ nhất. Đổi bằng một khoá cấu hình.
- **Phần không thay được:** claim, ghim, lệnh giữ, duyệt, ngưỡng, điều kiện chờ. Lõi lọc trước khi hỏi chính sách và kiểm lại sau, nên thuật toán thử nghiệm sai cũng
  chỉ xếp hạng dở, không phá luật.
- **Thử an toàn.** Chạy lại trên ảnh chụp cũ, rồi chạy bóng cạnh bản đang dùng: ghi câu trả lời, không ai làm theo. Mỗi quyết định ghi tên, phiên bản chính sách và ảnh chụp
  đầu vào, nên so được hai thuật toán trên cùng dữ liệu.
- **Giữ nhỏ.** Chính sách là mã nằm trong bản phát hành, không nạp mã từ ngoài. Ngưỡng nào "tốt hơn" để chọn thuật toán thì chưa định; phải có số liệu chạy thật trước.

### Hình dạng của bảng

Không phải backlog, cũng không phải một kho mới. Backlog trả lời "có những việc gì, việc nào quan trọng hơn"; bảng trả lời "lúc này ai làm gì,
ở đâu, đang chờ gì".

| Cột | Nguồn |
|---|---|
| Thứ tự, việc, ghim hay gợi ý máy | hồ sơ của việc (`work-item`), kho mà `plans/backlog.md` được in ra từ đó |
| Bước, máy đang giữ | hồ sơ của việc: `status`, claim (F19) |
| Việc đang chạy chờ kết quả của việc nào, đã nhường chưa | bảng đang chạy của điều phối |
| Việc đang chờ lượt ở bước nặng | hàng đợi của cổng kiểm tra cuối và của land (F18) |
| Việc được chia cho máy nào, theo luật nào | bộ chia ghi vào kho sự kiện của điều phối |
| Chỗ trống từng máy, kèm tuổi của số đó | presence của từng máy |

**Một sổ điều phối.** Giữ các việc đang làm và sắp làm; máy chỉ chạy việc có trong sổ. Mỗi bước của một việc là một dòng (bước thực thi: mỗi kế hoạch một dòng), có máy và trạng thái: `next` (sắp làm, chỉ máy
giữ ghế ghi), `running` (đang chạy) hoặc `paused` (đã nhường chỗ), do máy đang giữ claim ghi. Claim không nằm ở đây, nó thuộc work-item. Việc
còn lại nằm ở backlog cho tới khi bộ chia đưa vào sổ. Nhìn vào sổ là thấy cả hệ đang giải quyết gì.

**Một hệ, một quyết định.** `next`, `running`, `paused` là các góc nhìn của cùng một sổ. Mỗi lần chạy, bộ chia đọc cả sổ (việc, cạnh chờ, tải mọi máy, sức của
owner) rồi quyết cùng lúc: giao việc nào, đổi máy việc nào, tạm dừng việc nào, cho việc nào chạy tiếp. Bộ chia ghi điều nên xảy ra; máy làm rồi ghi điều
đã xảy ra. Lệch nhau thì lần chạy sau quyết lại từ trạng thái thật.

**Năm trạng thái, phẳng.** `next`, `running`, `paused` là còn việc; `done`, `failed` là đã kết thúc. `paused` sẽ chạy tiếp nên không thuộc `done`. `failed` kèm lý
do: lỗi, mất máy, bị huỷ. Dòng đã kết thúc ở lại 1 ngày để dò, lâu hơn nếu còn việc chờ nó, ví dụ chờ release. Dọn là ra khỏi góc nhìn, không phải xoá
lịch sử sự kiện. Đây là trạng thái của một bước; việc đã xong hẳn hay chưa do work-item nói. Bước `failed` được làm lại bằng một dòng `next` mới, trong
giới hạn số vòng đã có.

**Chặng là dữ liệu của domain.** Bộ chia không biết tên chặng nào. Một chặng là một workflow domain khai: nhận gì (`input`), để lại gì (`output`), ai chạy
(`runner`); chặng kế lấy từ bảng route của domain. Việc nằm chờ trước một chặng là việc có kết quả khớp `input` của chặng đó. Domain có hai chặng hay mười
chặng thì bộ chia vẫn vậy.

**Ngưỡng theo tài nguyên.** Đường đi là một dây chuyền; chỗ hẹp nhất quyết tốc độ, làm nhanh hơn ở phía trước chỉ chất thêm hàng. Chặng nào cũng tốn một trong
hai thứ: máy hoặc người. Hàng phía sau đầy thì chặng trước dừng.

| Tài nguyên | Đang chạy tối đa | Hàng chờ tối đa phía trước nó |
|---|---|---|
| Người | 3 việc làm cùng người một lúc | 3 kết quả chờ người |
| Máy | suất và sàn bộ nhớ, ổ đĩa đang có, theo từng máy | 5 việc |

Phần của người đếm chung mọi project và mọi domain. Áp vào coding: tìm hiểu dừng khi 3 việc chờ bàn; tối đa 3 cuộc bàn; lập kế hoạch dừng khi 3 kế hoạch chờ
duyệt; bàn dừng khi 5 thảo luận chờ lập kế hoạch. Áp vào marketing: viết bài dừng khi 3 bài chờ duyệt. Máy rảnh mà phần của người đầy thì chỗ máy dành cho
chặng không cần người. Việc đứng đầu thứ tự giá trị không bị ngưỡng hàng chờ giữ lại.

**Tạm dừng và bật lại.** Owner nói với Miu hoặc chạy một lệnh. Lệnh giữ là một dòng trong sổ, gồm phạm vi, mức, lý do, giờ hết hạn (không bắt buộc).

| | Lựa chọn |
|---|---|
| Phạm vi | cả hệ; mọi việc cần tới owner; một domain; một chặng; một mục tiêu; một việc; một máy |
| Mức `no-new` (mặc định) | không bắt đầu gì mới, việc đang chạy làm cho xong |
| Mức `pause` | việc đang chạy cũng dừng ở điểm an toàn kế tiếp, thành `paused`; bước nặng đang làm thì làm cho xong |

Trong lúc giữ, máy vẫn báo còn sống nên không ai giành việc của nhau; câu trả lời của owner vẫn được ghi; việc owner tự tay bật vẫn chạy. Bộ chia không giao việc
trong phạm vi bị giữ, và máy đọc lại lệnh giữ trước khi bắt đầu bất cứ gì. Có hạn thì tự bật lại; không hạn thì nhắc owner mỗi ngày một lần. Bật lại thì bộ
chia quyết từ trạng thái lúc đó. Skill của Miu dịch câu nói của owner thành lệnh và đọc lại một câu; luật giữ nằm trong mã, không
dựa vào skill. Giữ mọi project: lệnh ghi vào sổ của từng project có trên máy gõ lệnh, vì chưa có sổ chung cho cả cluster (F30).

**Lý do chờ là một ô riêng, không phải trạng thái.** Chờ việc khác, chờ owner, chờ lượt bước nặng, chờ tới giờ, chờ máy có chỗ. "Máy có thể đã mất" cũng không phải
trạng thái: bảng tính từ tuổi tin cuối của máy. `running` tính từ lúc giữ được claim.

**Khi có chỗ trống.** Bộ chia hỏi hai câu riêng. Việc nào: việc đứng đầu thứ tự giá trị có sẵn, dựng từ dữ liệu triage (F36). Máy nào: máy còn nhiều
chỗ nhất cho loại bước đó, sau ghim và gợi ý. Việc `next` đổi máy được khi tải đổi. Việc `running` và `paused` giữ nguyên máy tới hết bước, trừ khi máy
đó im quá hạn. Hết một bước, bước sau là việc chưa chạy nên được chọn máy lại (D4).

**Bảng đang chạy.** Mỗi dòng là một việc đang có máy giữ, kèm `epoch` của claim lúc ghi. Nó được dựng từ các sự kiện `supervision` trong kho sự kiện
(kho này đồng bộ giữa các máy và không tạo commit trên main), và dùng lại hình `waitingOn` có sẵn, thêm loại "chờ một việc khác" (F22). Claim
nhả hay sang máy khác thì dòng cũ hết hiệu lực, nên không có hai nơi cãi nhau về ai đang làm.

### Tự nhường khi cạn chỗ {#yield}

- **Đồ thị gồm mọi việc trong sổ.** Mỗi cạnh nói A chờ B cho tới khi một điều kiện đạt: kết quả của B đã lên main, B đã release, hoặc tới lượt ở
  một bước nặng. Hai loại đầu do phiên đang chờ ghi vào sổ; loại cuối đọc từ hàng đợi có sẵn (F18). Điều kiện phải máy tự kiểm được. Đạt thì cạnh mất.
- **Đưa lên làm trước.** B chưa chạy mà có việc chờ nó thì bộ chia xếp B trước mọi việc chưa chạy khác; B chưa có trong sổ thì đưa vào. B vẫn phải qua
  triage, đủ duyệt và đúng máy ghim. B không chạy được thì bảng và một thông báo nói nó thiếu gì.
- **Bước nặng.** Hai việc cùng land hay cùng chạy cổng kiểm tra cuối trên một máy thì cả hai cùng chậm. Việc tới sau chờ và nhường; việc đã bắt
  đầu bước nặng thì làm cho xong.
- **Khác `dependsOn`.** `dependsOn` là phụ thuộc lâu dài, ở hồ sơ việc, bộ chia đọc chứ không chép. Cạnh trong sổ là chuyện vận hành, hết điều kiện thì mất.
- **Khi nào nhường.** Chỉ khi máy hết chỗ: A đang chờ B thì A trả chỗ cho B. Việc không chờ ai thì không bị dừng.
- **Quay lại.** B xong thì A lên đầu danh sách, trước mọi việc chưa chạy, của đúng máy đang giữ nhánh của nó.
- **Vòng lặp.** A chờ B, B chờ A: báo một lần, nêu tên các việc.
- **Giá.** Nhường trả lại chỗ chạy và bộ nhớ, không trả lại ổ đĩa. Mỗi lần quay lại có thể phải nạp lại ngữ cảnh.

### Khi owner muốn một việc làm ở máy nào

- **Nói một câu, một lần.** Owner nói với Miu "việc X làm ở fg-server2", hoặc chạy `fgos backlog set <việc> --host fg-server2`. Nhận tên ngắn.
  Ghim đặt trên việc và theo nó qua mọi bước còn lại.
- **Hai mức.** "Làm ở X" là ghim: chờ X. "Ưu tiên X" là gợi ý: X còn chỗ thì X làm, không thì bộ chia giao máy khác.
- **Trả lời ngay cái giá.** Máy đang có chỗ, đầy hay im; còn bao nhiêu việc đứng trước ở đó; lệnh bỏ ghim.
- **Không giữ chỗ trống.** Ghim không chiếm chỗ và không chen hàng. Các máy khác làm danh sách của mình; muốn làm sớm thì
  đổi ưu tiên của việc, là chuyện khác.
- **Việc đang chạy dở.** Bước đang chạy làm xong ở máy cũ; bước sau sang máy được ghim. Chuyển một kế hoạch đang thực thi thuộc
  `p-7lyi4alivn`, không thuộc đây.
- **Máy được ghim im.** Báo owner một lần kèm lệnh bỏ ghim; không tự chuyển.

Tình huống xấu nhất: origin chậm hoặc mất thì việc mới chờ. Hôm nay nó vẫn chạy và có thể trùng.

## 7. Danh mục hạng mục / task {#tasks}

### One rule for which machine takes an item, in every phase {#task-one-machine-rule}

- **Goal.** AC1 to AC34. One plan; the planner decides the phases.
- **Design.** §6; D1 to D15.
- **Likely files (not a footprint).** `packages/supervision/rust/src/pull_order.rs`, `portfolio.rs`, `watcher.rs`;
  `apps/fgos/src/wiring/supervision.rs`, `item_discovery.rs`, `head_session/start.rs`, `backlog_door.rs`;
  `docs/platform/supervision/spec.md`, `docs/platform/work-state/spec.md`.
- **Size and risk (shaper's estimate).** Effort L. Risk high: `fgos gate risk` classes `backlog_door.rs` as high.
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
