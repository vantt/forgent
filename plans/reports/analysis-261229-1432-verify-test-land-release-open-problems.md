# Vấn đề đang mở về verify, test, land, release

Lọc tự động từ `plans/backlog` ngày 2026-12-29 theo tiêu đề: 204 dòng chưa đóng. Phân nhóm bằng từ khoá nên có dòng lạc nhóm; dòng nào chưa được đối chiếu với code thì chỉ là lời ghi lúc mở dòng.


## Thứ tự làm, theo khả năng giải nghẽn sớm nhất (29/12, 14:45)

| # | Việc | Giải nghẽn gì | Thảo luận? | Trạng thái, bước kế | Cần release mới có tác dụng |
|---|---|---|---|---|---|
| 1 | Dời hai bản ONNX không phải Linux trên fg-server2 | seat link được ngay | không | một lệnh, chờ owner nói | không |
| 2 | Socket quá dài (`p-dsitfzygc6`, `p-hhhbys4pzz`) | bớt đỏ giả | không | plan fast 261229-1325 đang land | không, chỉ cần kéo main |
| 3 | Đọc nhầm `alpha`/`beta` (`p-ytwruswjbk`) | hết kết tội oan, land được | không | plan 261229-1405 ready, thiếu lead | có |
| 4 | Rác test đầy `/tmp` (`p-oly34yhexh`) | plan không bị đứng vì đĩa | không | plan fast 261229-1230 ready, thiếu lead | không |
| 5 | Mỗi worktree một thư mục build (`p-7uqio5zlge`, `p-7eksvudkbk`) | hết đỏ do nhặt nhầm thư viện, chạy phase song song | không | plan 261229-1159 ready, 4 phase | có |
| 6 | Chạy lại lượt bị chặn (`p-ucomzh3ugx`) | plan không chết giữa chừng | không | plan 261229-1157 ready, 3 phase | có |
| 7 | Verify dừng cargo ở crate hỏng đầu (`p-aid6tyusln`) | đỡ phải chạy verify nhiều vòng | không | làm ngay được, đường fast, chưa kiểm còn đúng | có |
| 8 | Test skill-attach treo 600 giây ở điểm rẽ nhánh (`p-bxj7inppik`) | bớt 10 phút và đỏ giả | không | cần điều tra ngắn, đường fast, chưa kiểm còn đúng | không |
| 9 | Nhớ kết quả điểm rẽ nhánh (`p-ly3lpnt4xk`) | lượt đỏ bớt 21 đến 54 phút | không | cần planner, đo code trước | có |
| 10 | Cho chạy hai suất verify (`p-bipmnlr7uh`) | hết xếp hàng một hàng | không, nhưng sau số 5 | cần planner | có |
| 11 | Land queue (`p-cafuievjnm`) | nhiều nhánh một lượt verify | có | discussion `ds-manamp7ukt`, sau 2, 3, 5 | có |
| 12 | Release chậm ở đâu | chưa biết | chưa biết | chưa đo, cần điều tra | |

Thứ tự là phán đoán của phiên quan sát theo công bỏ ra và chỗ đang đứng, chưa đo lợi của từng việc.

## Những vấn đề đã thấy tận mắt khi quan sát (28 và 29/12)

**Làm verify đỏ giả**
- `p-ytwruswjbk`: dòng in mẫu `not ok 1 - alpha` bị đọc thành test hỏng. Plan `261229-1405` ready.
- `p-dsitfzygc6`, `p-hhhbys4pzz`: đường dẫn socket quá dài. Đang land qua plan fast `261229-1325`.
- `p-7uqio5zlge`, `p-7eksvudkbk`: dùng chung thư mục build nên nhặt nhầm thư viện của nhánh khác. Plan `261229-1159` ready.

**Làm verify chậm**
- Cả máy một suất verify; một lượt 40 đến 110 phút; nhánh nào cũng xếp hàng. `p-cafuievjnm` (land queue, để sau), `p-bipmnlr7uh` (chạy hai gate cùng lúc chưa an toàn).
- Lượt đỏ tốn thêm 21 đến 54 phút, nhiều khả năng do chạy lại ở điểm rẽ nhánh (chưa đọc code xác nhận). `p-ly3lpnt4xk`.
- Đo trên một lượt: biên dịch khoảng 25 phút, test Rust 28, test Node 23.

**Làm seat hỏng hoặc tốn giờ**
- `p-3p4v2masrz`: cache ONNX có bản cho ba hệ điều hành nên seat không được cấp thư viện. Gỡ tạm được bằng cách dời hai bản kia.
- `p-vgwtkzgdbn`: `build:skills` hỏng trong worktree do phiên head tạo.
- `p-54ilseqmjr`, `p-oly34yhexh`: rác test làm đầy `/tmp`, plan đứng gần 6 giờ.

**Chưa đo:** thời gian release.

## A. Verify/test đỏ giả, trunk red, test chập chờn (53)

- `p-bmpwpehwtl` (12-28): trunk red: test/git/e2e-consumer-noncoding.test.mjs fails because the config fixture cannot find an fgos host for the release
- `p-khm7gjgbce` (12-28): Trunk red, flaky: the terminal-fallback harness parses a half-written line of sent.jsonl and fails with Unterminated string in JSON
- `p-dsitfzygc6` (12-28, plan 261229-1325:running): Trunk red: the confined click test of questions_hook fails under fgos coding verify because its Unix socket path passes the system limit
- `p-g5w3ex6sv2` (12-28): The daily full run tests nothing and reports trunk red: its worktree has no .fgos, so fgos coding test run finds no project
- `p-4yfhylmh6h` (12-28): Trunk red on macOS: a conversion beside a writer that never pauses gives up with StoreLockTimeout after 30 s
- `p-6bg7p2vrzf` (12-28): Trunk red on Windows: the disk floor test cannot set the modified time of a directory and fails with Access is denied
- `p-7orifldcth` (12-27): Trunk red: the two-second bound of message-bus bodyRef mail fails CI on Linux because it is judged on a debug build
- `p-h64ganuoej` (12-27): Trunk red on Linux CI: the mailbox_body upgrade test opens the store with no machine id of its own and fails on a machine that has none
- `p-mkne6kdoh2` (12-27): Windows CI is red again since the last green trunk run: store tests cannot borrow git, seal/sync tests fail, asset job exceeds 45 minutes
- `p-bvzs5q2oen` (12-26): Two supervision_verbs tests fail inside a head sandbox because they lack the confined skip their neighbours have
- `p-vuki5lfk5o` (12-26): Time a two-file paths land on fg-server before and after the ignored-file read stops walking the store
- `p-bxj7inppik` (12-26): test/plugins/terminal-skill-attach.test.mjs times out at 600 s in the branch-point checkout of fgos coding verify
- `p-ytwruswjbk` (12-26, plan 261229-1325:running,261229-1405:ready): The pre-land verify reads fixture output such as `not ok 1 - alpha` as failing tests, so a trunk red is reported as introduced by the branch
- `p-wfpcburno7` (12-25): A land is refused by another plan's dirty rendered files sitting in the main checkout
- `p-hhhbys4pzz` (12-25, plan 261229-1325:running): Trunk red: eight mailbox_routes tests fail under fgos coding verify because their Unix socket path passes the system limit
- `p-zplw3k6ip3` (12-25): Two pack_release tests fail when a unit started by a head runs them, because the scene keeps FGOS_HEAD_ROLE
- `p-acboxslffv` (12-24): Trunk red: the decision citation check finds 8 bare citations in backlog row text
- `p-34cny24m3f` (12-24): Flaky test: the reparented-child test of backlog checkpoint does not finish within 60 seconds under load
- `p-b3xswz6tjf` (12-24): Flaky test: test_supervisor_cancellation_path fails under load
- `p-2fuijd26rc` (12-24): Test test_supervisor_crash_before_dispatch fails when the provider exits between the liveness check and the write, and it stopped a release
- `p-5ao6esh7ri` (12-24): Test that trimming the shared land build target leaves it alone while a land holds the merge slot
- `p-6anwe7dr5x` (12-24): Flaky test: the machine-id admission test of supervision_verbs finds a dirty project once under load
- `p-72ekvim57g` (12-24): Tests that fail only under load: two adds of one idea, and the fake herdr terminal tests
- `p-qicpyi3xui` (12-24): Windows CI: the status open-counts test fails with event-store-lock-timeout
- `p-4aufio7fom` (12-23): 2 of 4 lead-turn-ended wakes were false in 24 hours: the lead was waiting on its own tests or on an owner answer
- `p-bmani6wx6l` (12-23): Sandbox probe test each_basic_probe_passes_on_a_sound_sandbox_and_fails_on_its_red_falsifier fails when the file descriptor is already 9
- `p-k6ohf42xkj` (12-23): The memory cap breach test fails with ConnectionRefused in a loaded verify run
- `p-7uqio5zlge` (12-23, plan 261229-1159:ready): Unit verification and the census script build in a shared Cargo target that holds another tree's crates
- `p-lexwvbfons` (12-23): A landed plan's worktree is removed while its closing gate ticket still queues, so the gate fails without running a test
- `p-eylbr3t7hn` (12-22): test/rust-host/fgctl-stage.test.mjs hits the 600 s file limit under disk load
- `p-oqnuz7ivaj` (12-22): A release check that times out leaves its cargo test scope running, which slows the next gate
- `p-nv73qllhlz` (12-21): Main passes every check each time, and no test fails only when the machine is busy
- `p-o6jwhzcwkp` (12-20): Doctor unit tests fail inside a non-init PID namespace or under nested dispatch
- `p-vbl3zapcjv` (12-20): Point stale test citations at golden_standard.rs once the config-reader Node tests are retired
- `p-tjeyyvpipj` (12-20): Mailbox: the one-shell-hop head position is not measured or tested on Windows
- `p-uwktdgeseo` (12-20): Trunk red at release: two landed backlog rows break the decision citation check, and the codex writer-id pane test times out
- `p-tcoqmfrcsw` (12-19): git-addon-stage test helper builds into the shared default Cargo target when no per-worktree target is set
- `p-jt6lp4ce7f` (12-19): Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render
- `p-grjglnhv4p` (12-18): Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class
- `p-jsmjpfypeq` (12-18): Trunk red: supervision_verbs question-deadline test fails under load
- `p-qp6ivithge` (12-18): head_request and unit_run run_loop tests fail under load on fixed deadlines and event order
- `p-ln6kvsltgm` (12-16, plan 261224-2126:withdrawn): The test of two simultaneous backlog adds fails on main with lock-busy when one add takes close to the ten-second lock wait
- `p-ch3ylgdvwj` (12-15): Trunk red is detected and owned: a trunk verifier runs after code lands, and a red GitHub CI run on main is raised instead of staying silent
- `p-v5hxptprim` (12-15): The main checkout keeps about 460,000 ignored files: its own Cargo target is in no sweep, and old unit run directories outlive their retention
- `p-o75wztejlh` (12-14): architecture.test.mjs aborts with 'Rust host timed out after 5000ms' under load
- `p-cjwu5qtesl` (12-13): Land gates do not run clippy, so main goes red on clippy -D warnings unnoticed until GitHub CI
- `p-l6am4jfm4j` (12-13): Lock-acquire timing tests flake under full cargo workspace load
- `p-e2cj4h32jl` (12-13): native-addon and mailbox-live-confined tests fail with EDQUOT on the 16 GB /tmp tmpfs of fg-server
- `p-hpxdx4w2rf` (12-11): A test run by an agent has a load cap and a disk floor, so it cannot fill the disk or starve the machine
- `p-quvc4z22xy` (12-10): supervise_terminal_fake_herdr test can hang under load
- `p-nnb5zlde5n` (12-10): Test two_concurrent_lands_into_one_target_serialize is flaky under load
- `p-gh6ihriifc` (12-09): Under full-gate load a git read fails git-driver-io: No such file or directory (os error 2) in a random test
- `p-rnruofhvvi` (11-21): The host lists retired flags in its unknown-flag text; Node leaves them out (host routing, priority low, must land before any Work verb ports; needs OPC review)

## B. Seat và sandbox không build hay chạy test được (21)

- `p-d755jkcoyt` (12-26, plan 261228-2356:running): A shaper branch is cut one commit before its opening stub lands on main, so its first land is refused as an add/add conflict no confined head can resolve
- `p-uz6qr4c36r` (12-26): fgos coding verify refuses a head's plan worktree because its .fgos/installation link counts as dirt, and has no project in a worktree without it
- `p-yw7atqb7yl` (12-25): A grok reviewer seat ends its turn while its own background test still runs, so the test is cancelled and the review settles with no report
- `p-p3k655czmx` (12-23): Read-only checker seats fail cargo test on read-only .cargo-build-lock, preventing fresh build verification
- `p-wrwp6sz3kf` (12-23): A running release check whose branch tip has moved keeps the machine's only gate seat, and its own lead has no verb to cancel it
- `p-mqlopr4wm2` (12-23): The release gate seat is not given in queue order, so an older ticket can wait behind a newer one
- `p-2luzfkxkgd` (12-23): Release checks waiting for the one gate seat are not served in arrival order, so a P0 plan's check is overtaken by one queued later
- `p-3p4v2masrz` (12-22): A second ONNX Runtime build in the ort cache leaves worker seats unable to link apps/fgos
- `p-b2gs5epuy2` (12-22): A confined supervisor's backlog checkpoint is cut at the 60 s verb limit while a checkpoint takes about 3 minutes, so its wake lands nothing
- `p-oklrfq6t22` (12-22): fgos coding test run cannot select tests for a branch in a linked worktree: it refuses there, and with --dir it reads the main checkout dirty tree
- `p-b5rkwpkq6i` (12-21): Live rerun: npm test inside a confined supervisor/secretary head on a release carrying the addon-stage fix (p-na6mvie6vs) reuses a pre-staged addon or names git-addon-una
- `p-xmmthyoyff` (12-21): Write sandboxes can link the fgos host (read-only ORT static cache), so Rust test runs reach child-verified
- `p-5pyfijglea` (12-20): Windows has no confinement backend, so the terminal-mode run-supervisor tests skip there
- `p-uzydb6mpe5` (12-19): Lock registry names the full-suite build seats, and the release stage cargo build takes a bounded job count
- `p-jt3zm5q5r6` (12-18): fgos-workflow admission test fails 'the free worktree is admitted' on main, possibly only in a confined sandbox
- `p-f5uizcjv7d` (12-17): Live-prove fgos coding verify and a confined seat's regenerate step on the active release
- `p-hytojcrndt` (12-17): Live proof: a coach session runs confined on the activated release and lands its report
- `p-dra7cdpg2c` (12-16): Live proof: a confined unit runs land.regenerate.run in its seat with no refusal and a clean tree
- `p-3h3wwbka2r` (12-12, plan 261226-1743:draft,261226-1743:draft): The developer CARGO_TARGET_DIR (~/.cache/forgent-cargo-target) has no budget trim and grew to 143 GB, while the trim door covers only land, release, seat and head targets
- `p-uwbky7tyr4` (12-09): The release gate at main 21d66ef2bb fails two tests: the v1 main-checkout.lock init test and the confined-run setsid cleanup test that p-vqwpkam4be marked fixed
- `p-s2x6ejt575` (11-21): Land the two unlanded mailbox commits of `mail/live-confined-zombie` (mailbox, priority medium; source: owner via Miu, 2026-11-21, branch verdict table group C)

## C. Thư mục build, cache, đĩa, /tmp (22)

- `p-bipmnlr7uh` (12-29): Two release gates at once share one Cargo directory, so a release can check or stage another run's code
- `p-oly34yhexh` (12-29, plan 261229-1230:ready): Message bus test worlds left by killed or failed runs pile up in /tmp, 15 GiB on one machine
- `p-32m5thketb` (12-29): Test daemons fgosd run --home /tmp/fgosd-install-wishes-* stay alive for days after their test
- `p-hfsheqt3j7` (12-25): A Rust test that reads a contract file through CARGO_MANIFEST_DIR can be green on another checkout's file when checkouts share one build directory
- `p-27whxsqinh` (12-24): Test runs leave their temporary directories in /tmp until it runs out of inodes
- `p-isgymk7mgn` (12-24): The keeper's disk trim waits behind the discoveries of the same pass, so lands and session starts stay refused for minutes while idle caches could be freed
- `p-j6efolzwqg` (12-24): Every head start builds its own cargo directory of about 5 GB, so opening a few shapers takes a machine under the disk floor
- `p-khgtqedkk5` (12-23): worktree targets --reap counts the cargo target of a live head as a closed lane
- `p-7eksvudkbk` (12-23, plan 261229-1159:ready): Parallel worker runs share one Cargo target, so a run can fail to build on another worktree's code
- `p-ligpzmuzqz` (12-21): The release recipe runs tests with TMPDIR=/var/tmp/r and fails before any test when that directory is missing
- `p-emr6bbfm2i` (12-20): Windows cannot resolve a PATH-shim script as git, node or cargo, so three harness cases skip there
- `p-stne6udwdg` (12-20, plan 261220-1408:withdrawn): The stage and upgrade commands of the local release steps point at a fixed release path even when the cache build directory is used
- `p-2otxfl4rm2` (12-19): Agents' own cargo calls outside the fgOS commands are not capped on the machine
- `p-ffyk4lcxxl` (12-19): A shell hook warns or blocks cargo build|test --workspace and cargo build --release in agent shells
- `p-jnjmw766j2` (12-19): Live check: gate cargo run builds with line tables only on the installed release
- `p-pz2tngogn3` (12-19): Live proof on the activated release: opt-in compile cache and --no-fail-fast
- `p-z5klzyo3lp` (12-18): Plan check validates cargo test targets named in proof commands
- `p-aid6tyusln` (12-18): fgos coding verify stops cargo at the first failing crate
- `p-koquzbgoiq` (12-18): Path-only lands are not held by the worktree disk floor
- `p-67eeysqi6h` (12-11): The project scout-block hook stops agents from running a host build (cargo build, target/debug/fgos) and only the owner can change its ignore list
- `p-zxccxoyqpj` (12-08): The build-target trim deletes a release check's test binaries mid-run: cargo releases .cargo-lock while tests execute, so the target reads idle
- `p-2iiybjxz35` (12-08): A release run fails checks when its cargo cache is pruned under it mid-run

## D. Verify chậm, xếp hàng, chạy lại, cách chạy test (62)

- `p-cafuievjnm` (12-29): A land queue: branches that ask to land are verified together once and land when green, so each branch does not pay a whole pre-land verify of its own
- `p-nzpbzksazq` (12-28): The daily full run certifies nothing: fgos coding test run refuses with no project here in its detached worktree
- `p-ly3lpnt4xk` (12-27): The pre-land verify of a plan finishes in minutes and does not rerun whole when main moves
- `p-3dzb5r4jag` (12-26): A Windows CI test about a stale record with a reused holder pid fails
- `p-fckq7laghm` (12-25): The pack_release test scene passes FGOS_HEAD_TICKET and FGOS_HEAD_TICKET_PROGRESS on, so a test land can write into a real head ticket
- `p-fpnoqe7x3q` (12-25, plan 261225-0948:draft): coding/deliver puts each kind of knowledge where the design says: unit verify and persona from the workflow, lead craft in skills
- `p-2g7crqloum` (12-24): Windows CI: the test where processes race one move fails
- `p-jols3icxai` (12-24): The keeper's journal sweep has no test joining its stamp to the Git pass, and one wal.rs comment is stale
- `p-qbmzfq26y3` (12-23): Test a_reader_without_the_hold_waits_out_an_append_in_flight_and_a_holder_does_not depends on a helper thread writing within about 50 ms
- `p-eodxgovb4e` (12-23): The concurrent dev host test can prune the second run before its stub host has started
- `p-yemtdmqq2n` (12-23): Live proof of p-clt7rgpmur: a real release run on fg-server passes the dev-door help and three-candidate fallback tests
- `p-3k2y4ommph` (12-23): Measure live, 24 hours after the release that carries it, that the keeper raises nothing for driven or failed case steps
- `p-levxkz7tmy` (12-23): The dev host runs no Node tests in coding test run (process-door-not-shipped)
- `p-uk36cxipt4` (12-23): The staged host fingerprint ignores contract JSON the host embeds, so tests can run a stale host
- `p-gbzj352wiu` (12-23): 16 run-supervisor tests ran out of their wait in one release check on a busy machine, so the release was refused
- `p-azkm4l6neu` (12-22): Run test/config/committed-config-render.test.mjs through npm test after the wake-measure window, for the config doc-line change of plan 261222-1215
- `p-wo7hudzqyj` (12-22): A test run inside a head's pane can replace that head's live session in the identity registry
- `p-zdcymrx4hm` (12-21): fgOS installs and its own tests pass on Windows and macOS
- `p-zo3fzdvn5e` (12-21): Each shipped orchestration capability is proven on the running release, not only in tests
- `p-a3xszdeil5` (12-21): Remaining test temp-directory leaks after the Scratch door: workflow_verbs wf_*, fgos-test-* (process), fgos-migrate-*, fgos_test_identity_state_, windows_doctor_lock_row
- `p-3y4wu5fmbw` (12-20, plan 261220-1352:withdrawn): startContext.languages description says to set it for a project with Node tests and no package.json
- `p-j2xqktybbx` (12-20): Windows: strays a test run started are found and stopped by directory
- `p-wjowxyjj5f` (12-20): The herdr driver runs only on Unix: its fake-herdr tests have no Windows leg
- `p-ydahg7epbc` (12-20): Windows: a script cannot stand in for a program, so the fake hosts and shims of the hook, root-guard and instruction tests wait on a real executable form
- `p-pcen5sar2j` (12-20): workflow propose puts exercised test files into a slice's writes instead of its verify scope
- `p-oeoakl474h` (12-20): Windows: a test process that is terminated cleans its private temp dir
- `p-imjrhho52c` (12-20): A supervisor-wake-failed watcher row cannot name the failing error, because Observe has no latest-value aggregate for an attribute
- `p-ioqxauopot` (12-20): apps/fgos tests still gated to Linux for a reason that no longer holds: the Event Store and the Git journal run on macOS
- `p-qsirjkysny` (12-20): The main checkout reset runs a borrowed git child whose helper binary the fgos unit-test harness cannot serve on Windows
- `p-nej3s66fjl` (12-20): Event Store git-child-count tests run on Windows
- `p-nke5kdz2df` (12-19): Six Rust test binaries stay apart only because they call set_var; move their env reads behind a parameter
- `p-f2bllhvhxm` (12-19): macOS: Event Store tests that seal or sync intermittently refuse with publication-borrow-unavailable
- `p-l7tqnmzss3` (12-19): workflow propose refuses any writing slice in a crate with more than 30 tests (test-scan-too-wide), however small the slice
- `p-odfmpw6tme` (12-19): Release node check fails: a test leaves agy --bg-updater processes running in its temp dir
- `p-xvqtjidt3w` (12-19): macOS CI leg: read the first main run of npm test and list each remaining failure with its owning row
- `p-vie6so2ytc` (12-19): Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone
- `p-d7t4mcs37i` (12-18): fgctl end-to-end flows: write Rust flow tests for init, stage, upgrade, repair and uninstall, then retire nine Node files
- `p-pdzflgdm4e` (12-18): Production code that writes a script a test then runs still has the text-file-busy window
- `p-dfcsbdznw5` (12-18): Host CLI wiring: write binary-level Rust tests for the unowned exit codes, refusals and envelopes, then retire about 35 Node files
- `p-nwza2hj7gj` (12-18): Run-supervisor and runner execution: write Rust tests for the resume refusals, supersede paths and SIGKILL cases, then retire nine Node files
- `p-cgsag7jzju` (12-17): Give the test tooling scripts a component owner
- `p-tjt3be7edz` (12-17): Move the black-box CLI tests from the Node harness to Rust
- `p-t5f7xzlpvc` (12-16): Test planner reads its own call through the host argument parser
- `p-kw5cgkevvt` (12-16, plan 261226-1159:draft,261226-1159:draft): LTTO AC1-live: measure the land slot hold time of a Rust-touching branch land on the activated release
- `p-tvljgdrmqy` (12-15): The live test dependency map in the main checkout is from 2026-12-10, so affected-test runs keep extra picks
- `p-3errlyr62p` (12-14): context_engine test paths_belongs_to_check_only panics on BrokenPipe
- `p-zxcx57q2fz` (12-13): Two test leftovers of the F0 close: a help-routes spawn lacks its boundary reason, and the fault-record Rust test needs a session identity
- `p-e3f7q4j5vh` (12-13): test/util/session-identity.test.mjs's "3-hop walk reaches the real ancestor across a spawned…
- `p-mg2fidgrcj` (12-13): Land refuses a --test path its gate cannot run at argv time, not after the build
- `p-uijruans63` (12-12): Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server
- `p-fy3jyjjfvr` (12-11): Outside-tool plan: land-warning test and live run with the real tools are missing
- `p-sdob6gbxdj` (12-11): A backlog row written by `fgos backlog add` never reaches main: the pending-files queue has no path into a land
- `p-mffh57yxtd` (12-10): Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditin
- `p-tynv2dszal` (12-09): `fgos doctor --fix` edits files at key level with golden tests, has a per-fix time limit, and covers the Node-judged rows in dry run and backup
- `p-432hghaagj` (12-09): fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders
- `p-z5cxep5x6h` (11-29): The session type confirm proof runs on a static fake screen (testing, priority P3; source: plan 261128-0942 closing report, 2026-11-28)
- `p-irt4weqipe` (11-23): Mailbox is re-tested without the Node agent hook table once component-authority-doors deletes it, and fixed if it is unstable (mailbox, priority P2; owner decision 2026-1
- `p-ivmvh7y2hf` (11-22): Plans split the switch to a new path from deleting the old one, and a deletion estimate counts the tests it retires (planning, priority medium; source: owner, 2026-11-22 
- `p-7pld4d5ka5` (11-21): Ping the TEST lane when the per-CLI release check (H13) is confirmed (tests, priority low; source: HARDEN ledger hand-off `plans/handoffs/harden-ledger-open-handoffs-2026
- `p-4qbpdv2cfw` (11-21): Three cross-platform test gaps left by the S4 gate (tests, priority low; needs OPC review)
- `p-shtdt7wpfh` (10-24): The closed guard catalog has no primitive for a reviewer's verdict, and a solo activity whose workflow requires a verify receipt can still pass with no verify command
- `p-3c9e7a15` (10-23): Every third-party dependency gets an upgrade record and acceptance tests in its owning package

## E. Cửa land (38)

- `p-wkb6kvre67` (12-29): A shaper can land another discussion's uncommitted files with land --paths
- `p-btoie4ybcx` (12-28): The land merge-consent refusal does not say the answer must copy the option label exactly, so a translated label records nothing and the owner answers twice
- `p-snvdmyc6uu` (12-26): A backlog checkpoint lands another head's unfinished plan.md text and leaves its phase files behind
- `p-xhjljneehs` (12-26, plan 261228-2356:running): Opening a discussion puts its scaffold on main after the discussion branch was cut, so the shaper's land ends in an add/add conflict
- `p-d77a7ua22o` (12-25): A land that adds a file under .fgos/ fails after main has moved when an untracked file already sits there
- `p-llu2q6o2jl` (12-25): An fgOS install, upgrade or hook repair leaves tracked files of the main checkout changed and uncommitted, and later lands are refused
- `p-oilzfynt3u` (12-25): The land spec says a failed local publish refreshes the tracking ref, but the code no longer does
- `p-fll4en3jwm` (12-24): A branch land refuses instead of starting over when main moves during its first step (sync)
- `p-r4hph2ip6z` (12-24): Discovery lands one commit on main per discussion it writes, a third of all main commits in a day
- `p-mg6mwbg2z4` (12-24): Land gate: check whether an approved or verified change keeps its approval when only the landing branch moved, and whether the gate reads its recipe from the landing bran
- `p-aleujmzbic` (12-23): Live proof on fg-server2: after a reboot, owner questions and one land work with no hand repair
- `p-tdd36wjq53` (12-23): A paths land that dies after its commit or its fast-forward started still makes the same session's next paths land refuse
- `p-xilzvlzqam` (12-22): A land kept with operation-id-conflict stays retained forever because only its own writer may free it
- `p-7f3m6n62dy` (12-22): The Git port reports a timed-out publish call under another code, so a land hides that it ran out of time
- `p-fatpnnyg6h` (12-21): A job whose interval equals the pulse period runs only every second pulse when a pulse lands early
- `p-youvpexrrb` (12-21): A land is quick and never strands, blocks or drops work
- `p-b3a3msvbcc` (12-21): Landing a full plan for a row does not withdraw or refuse that row's open fast-lane plan
- `p-olmwetstu6` (12-21): fgos questions ask accepts a ref anchor (#Q<n>) that does not exist in the named discussion, so the answer has no landing place
- `p-msuve5yyy6` (12-21): fgos questions ask accepts a discussion ref whose #Q anchor does not exist, so the answer has no landing place
- `p-s2isys3hlh` (12-18): Backlog checkpoint cannot land plan.md renders: land guard refuses them claim-not-held
- `p-itlgrtnm4n` (12-18, plan 261226-1516:draft,261226-1516:draft): A land's ~230 fsyncs and the branch land's reset --hard candidate build cost time on every land
- `p-fwcs5dcqre` (12-18, plan 261226-1335:draft,261226-1335:draft): Live proof on the activated release: land refusal names its step and Git command (plan 1529 criterion 8)
- `p-ro7m75gfcx` (12-18, plan 261226-1819:ready,261226-1819:ready): Live re-measure of land-gate failure causes seven days after plan 1525 landed
- `p-tf4smfnrei` (12-16, plan 261226-1243:draft,261226-1243:draft): LTTO AC9: the land checks that the verified tree equals the landed tree
- `p-h7i4atanx7` (12-16): A fast plan can widen to a missing dotted path that later becomes a directory, and its branch land does not run the plan check
- `p-7ez4jd5hxo` (12-16): Live proof: on the first release that carries the land conflict fix, no land on main dropped a branch edit
- `p-gvus42yym6` (12-16): A phase landed outside the phase land door leaves the work-item record saying the phase is not done
- `p-fexngskgm4` (12-16): A running plan that moves to another machine makes every paths land on the project refuse host-change-refused
- `p-v5kfqaiq43` (12-16): Some shipped text still says a land carries pending portfolio files, but only fgos backlog checkpoint does
- `p-aptnes4xxw` (12-16): A plan claim taken without --claim-base is accepted, then every land that renders that plan is refused
- `p-ecofaploih` (12-15, plan 261226-0915:withdrawn,261226-0915:withdrawn): Land runs its seconds-long checks before the heavy gates and reports every refusal in one answer
- `p-7llwqff3an` (12-11): Fold the `fgos.land.refusal` event into `fgos.land.attempt`, so one event carries the outcome of every land
- `p-kz4ijtwdda` (12-11): Land checks for dirty-overlap early and names the files, instead of failing late
- `p-e6dy2cyfnt` (12-11): Prove the outside-text warning that fgos land prints
- `p-dfrx7565uy` (12-10): Host steps handed to the landing machine by p2-small-faults-group3 have no done record
- `p-kyen4k2k7z` (11-23): Three kept-worktree lists over one door: land door, workflow and runner each keep their own (git/supervision, priority P2; source: shaper of ds-6psli4i4xl, 2026-11-23)
- `p-j6xjp7vyzm` (11-22): Entry persona: a user who opens a session in an fgOS project always lands on one predefined agent, by default the secretary Miu (core; source: owner via the agent-start-d
- `p-rk25cfw4ct` (11-21): `landRunnerItem` (`src/runner/merge.mjs:870`) still lands through its own path instead of the landing use case (runner, supervision; priority medium; L10 debt left by pla

## F. Release và kích hoạt (8)

- `p-sv2e2hfgrh` (12-28): Take Store ledgers off git one at a time: project:allocation first, then supervision, mail, keeper log, release checks
- `p-7exrmgg4yg` (12-28): The release recipe cannot roll back on a machine whose store is converted: fgctl repair refuses
- `p-7ucuarysia` (12-22, plan 261226-1700:draft): A supervisor rotation ends the old session while its own release run is still running, so the release dies runner-gone
- `p-6xmkj55ktp` (12-21): Live proof of host-aware claims on an activated release: cut one machine off, the other takes over, the returning one is refused claim-lost
- `p-isniqw4imo` (12-21): Rebuild skill renders after cc9dc9ca3e so the release check is green
- `p-wh7nw2jfbr` (12-16, plan 261216-1300:withdrawn): A release candidate publishes its Linux assets even when the Windows or macOS legs fail
- `p-z5qjzipe52` (12-15): No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30
- `p-drz2pckiuy` (12-09): Release install refuses on doctor checks about machine state that the release did not change
