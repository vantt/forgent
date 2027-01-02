# Backlog sweep: rows related to the Store

Date: 2026-12-27 (Asia/Saigon). Read-only on the backlog and on every store; no cargo build, no test run.

Screened: the titles of the open rows of `plans/backlog.md` (`proposed` and `delivered`; `done`, `wontfix` and
`dropped` rows were not re-judged), a keyword search of the row files, and the plan's `source` list. Rows that looked
related were read and checked against code.

Code judged: `main` (phases 1-18, 24), `store-fast-front/p19` (19-21), `store-fast-front/fix`, docs on
`store-fast-front/p22`. These are separate branches: "resolved" means resolved once they are all on main. Paths are on
`p19` unless a line says otherwise. Evidence grades: **code** = the code or test was read; **inferred** = follows from
the design, not shown by a test or a measurement. No test was run.

Open items already listed in `open-items.md` are referenced as "OI n" and not repeated.

Counts: 13 resolved, 12 related and open, 45 related but outside.

## 1. Resolved

"Add" = not yet in the plan's `source` list.

| Row | Problem | Evidence |
|---|---|---|
| p-visehu5hoy | Shared state is slow because git is the main path | Row's Done-when (settled discussion, handed to a planner) is met by `ds-oeexio66vo`; the build puts SQLite in front and git behind (`packages/store/rust/sqlite`, `open/tests/kept_state.rs`, `sync.rs`, `git_pace.rs`). Speed is not yet shown on an idle host or live: OI 27, 28. Land-slot time, which the row also measured, is not store time and does not change |
| p-dii7rycmes | No way to declare a lost writer; its events defer everything after | code: `open/tests/lost_writer.rs:28`; `open/src/door.rs:342`; verb `events declare-lost` (`apps/fgos/src/wiring/events.rs:570`); permission in `head-permissions.v1.json:137` |
| p-wm4hdcucmu | Doctor stays green with deferred and missing events | code: `apps/fgos/src/wiring/doctor/store.rs:324-330`, test `incidents_counts_what_is_open_and_only_ever_warns` (:469). The message names `events status`, not `declare-lost` |
| p-v7kgptar2o | `events export` is unbounded, help omits the flags | code: `events.rs:592-594` refuses, test `an_export_without_a_bound_is_refused_with_the_bounded_forms` (:780); the command manifest lists `--stream` and `--since`. A bounded export still builds its whole output in memory (see p-gpvhdblttq) |
| p-rh3lqhotp2 | Release fails: score append gave up, "the event store kept moving" | code: one conditional write with no retry limit (`domains/coding/rust/src/authority/score.rs`, `core/src/store.rs:1477`); `open/tests/conditional_write.rs:59` ("never refused because the store moved") |
| p-rzfmd4ggov | Gate red and no verdict printed when the score cannot be appended | code: same write; `authority/verb.rs` prints the scan verdict first ("answered whether or not its score could be kept"). Any other write failure still exits 1. No score-level concurrent-append test; the proof is at the store |
| p-cp5ucx45gk | `questions` (domain) depends on the event-store crate (infra) | code: `packages/questions/rust/Cargo.toml:21` depends on `fgos-store-core`; `fgos coding authority check --all` on main shows 1 violation, `supervision/watcher.rs -> steps.rs`, none in questions. The row's "0 violations" is missed only by that unrelated one |
| p-r3th6yhciw | Watcher claim sweep blocks 10 s on the event-seal lock | code: the sweep waits 500 ms for the presence lock and leaves it to the next tick (`apps/fgos/src/wiring/supervision.rs:6179-6212`); tick duration is recorded (`supervision/rust/src/watcher.rs:874`). No test found for the skip; the live error share is not measured (inferred) |
| p-nga3o36bfv | Old event-store process tests red under load | code: `packages/event-store` is deleted with those tests; `rg` finds none of their names |
| p-htafr6t4nz | A p02_review test hangs the binary | code: test deleted; new child waits have a 60 s deadline (`sqlite/tests/common/mod.rs:179`, `open/tests/conditional_write.rs:21`) |
| p-hjuv72ytaa | Fixture cleanup fails ENOTEMPTY | code: `test/store/host-fixture.mjs:28-32` waits for detached children, added by `1a10198bb4` (2026-12-21, before this plan). That this writer caused the 12-18 failure is inferred; 20 runs under load not done |
| p-nej3s66fjl (add) | Event Store git-child-count tests do not run on Windows | code: the three files are deleted with the old crate. No new test counts git children, so there is nothing to port |
| p-bjxsvxtrhk (add) | Spec §23.2 items 6 and 7 name removed mechanisms | code (docs): `p22` `docs/platform/store/spec.md` has no §23.2 gate list; D-ADR0055 is superseded and its old open items are left in history at `4b617278b9` |

## 2. Related and open, with a solution

Sizes: S = under 50 lines with its test; M = 50-200; L = more, or needs other hosts.

### 2.1 p-kwhf2xc2mi, p-r2x5lpgkpv, p-wy7jm3xhsa — a gate run removed a peer mirror ref
- Harm is gone (code): events already taken live in SQLite, a missing or rewound mirror is named and stops no read
  (`open/tests/door.rs:230`), the queue warns instead of refusing (`supervision/rust/src/queue.rs:521`), and a lost
  writer can be declared. No forge probe is left in the tree.
- Left: the cause of the deletion was never found, and no test proves that release checks leave `refs/fgos` intact.
- Solution: in the release recipe, list `refs/fgos/events/` and `refs/fgos/remotes/*/events/` of the main checkout
  before the checks and after; fail naming any ref that disappeared (additions and advances are normal). This is a
  recipe or `scripts/**` step, not doctor. It catches the culprit the next time. Size S-M.

### 2.2 p-7a5iu2ferg — record lock held over a second (`keepOpen`)
- Done (code): under the store's lock only newer events are looked at (`apps/fgos/src/wiring/backlog_host.rs:148-175`),
  and the view comes from kept rows.
- Left: (a) item 4: `Door::release` still returns `claim-not-held` when the ref is already gone, so the release fact is
  never written (`backlog_door.rs`, `release`: `self.claims.delete(..)?`); `status` closing already handles it (:859).
  (b) Kept rows are still loaded under `work-item-record`. (c) The holds over 10 s have no named cause. (d) Live
  measure (p-a3wduoh4bf).
- Solution: (a) in `release`, treat `claim-not-held` as deleted when `check_claim_release` passed for this holder, then
  write the fact; one test in `apps/fgos/tests/backlog_door.rs`. S. (b) read the view once before taking the lock so
  the locked part only reads newer events (`StoreItemLog` already caches by `covers`); M. (c) read
  `work-item-record.lock.holds.jsonl` after activation. The plan's non-goals name item 4: the lead has to lift that.

### 2.3 p-lkankv25yz (`keepOpen`), p-qicpyi3xui — store lock timeouts under load, Linux and Windows
- The named event-store tests are gone or moved. A writer still refuses `store-lock-timeout` after 5 s
  (`open/src/lock.rs`, `WAIT`), so a loaded disk can still turn a test or a real command red. Inferred; the Windows
  cause was never reproduced.
- Solution: raise `WAIT` to 30 s (the queue is first come, first served, so a waiter progresses; a wedged holder is
  still reported), and have the refusal name the holder. Then run `questions_head` and `test/store/verbs.test.mjs:13`
  ten times under load. S.
- The other members of p-lkankv25yz (`run-tests`, canary, `git_wal_activation_gate`, the 2 s `STREAM_DEADLINE` of the
  receipt hook, which now reads kept state) need those runs; only they can close the row.

### 2.4 p-hmx2bqbepf (in `source`) — E3 census test times out
- Not solved: `test/store/door-fixtures.test.mjs:13-23` still gives the child 45 s. It is a Git census, not a store
  path, so the new Store does not change it.
- Solution: raise the child timeout to 120 s and the test to 150 s; same assertions. S. Otherwise take it out of
  `source`.

### 2.5 p-akhcma4lxw — approvals that cannot be ordered give a raw Git cause
- Still so (code): `packages/store/rust/git/src/refspec.rs`, `pinned_url` passes `fetch-provenance-order-unknown`
  through `git_error`; `open/src/report.rs:39` turns it into no provenance, so `events status` shows no approved URL.
- Solution: map that cause to `store-refspec-missing` with a text naming `fgos doctor --fix`; in `status`, list the
  approved URLs (`approved_urls`, used by `apps/fgos/src/wiring/doctor/git.rs:255`). One test each. M.

### 2.6 p-idrdttjvvn — no verb accepts a changed remote URL
- Still so (code): `REMOTE_URL_CHANGED` in the same file says a person decides and offers only restoring the URL.
- Solution: `fgos events approve-remote --url <url>`: refuse unless `<url>` equals the remote's present URL, record one
  ordered mapping approval through the Git door (the write `doctor --fix` already uses), deny it to heads as
  `declare-lost` is, and name it in the message. M. A new verb is a public surface change: the plan must list it.

### 2.7 p-gpvhdblttq — one `fgos` process grows to about 40 GB
- Cause unknown. The plan records that the previous release's `events export` exhausts memory, a likely candidate, not
  shown. The new export requires a bound but still collects every event and the output in memory
  (`open/src/report.rs:89`, `open/src/export.rs`); `--stream project` is the large case.
- Solution: write the export ledger by ledger, line by line, and measure peak RSS of `export --stream project`,
  `status`, `sync` and a refold on the 47 MB copy (beside OI 13 and OI 27), with a bound test on the worst one. M. The
  row closes only with 7 live days without a kernel kill.

### 2.8 p-ychq22hffn — non-Linux power-loss proof
- The add-on half is obsolete (the store functions left the add-on). The writer sets `synchronous=FULL` and
  `fullfsync=ON` (`sqlite/src/open.rs:45`), but the spec says SIGKILL tests do not prove power-loss safety (`p22`
  spec §18); APFS, NTFS and WSL2 are unmeasured.
- Solution: run `store-macos.yml` and the Windows leg over the sqlite and open tests, then either run a power-cut
  script against SQLite on real hosts or state the narrowed support in spec §18 with a decision entry. L, needs hosts
  and the owner's scope (he has said macOS and Windows are in).

### 2.9 p-rbey23p7n3 — `.durable-file-*.tmp` leftovers (store half)
- New events leave no such files. The row reports 77 in the old `.git/fgos/events` (not verified here), and
  `open/src/old_files_retention.rs` removes only the files it knows, so its `remove_dir` leaves the folder.
- Solution: when the 30-day deletion runs, also remove `.durable-file-*.tmp` in the old folders (no writer of them is
  left after conversion); one case in the retention test. S. The state-root files belong to `durable-file`.

## 3. Related, outside this plan

| Row | Why outside |
|---|---|
| p-mg74o2g2lf (`keepOpen`) | Its store test is deleted; the other two are a keeper test reading real resource lanes (`supervision.rs:1250`) and a documentation scan time bound |
| p-yq5c3ffg3c | Dropped concurrent edit is work-item's fold rule; plan non-goal. Link sync shortens the window but keeps the rule |
| p-ofj47ikhk4 | Identity directory leaving the store; plan non-goal |
| p-qbrx6up64v, p-cqzv55d2w6, p-pfp2bf5vtp | Cross-machine exclusive hold; D2 and plan non-goal. Phase 4 only took claims off the store's lock |
| p-razedv4um5 | `backlog query` latency; plan non-goal. Re-measure after activation, kept state may already meet 100 ms (not measured) |
| p-a3wduoh4bf | Live measure of record-lock holds; plan follow-up |
| p-7ixrgeamjh | Its first half (a write does not wait on git) is built; the inventory and cleanup verdicts are a plan non-goal. See OI 5, 11 |
| p-psb6nbdcin | Presence now uses `presence-ref`, not `event-seal`, which removes the likely lock-busy source (inferred). The 41 min gap and the "cannot publish" event are identity and supervision work |
| p-sg2wd5pxbd | Claims now use `claim-ref` (inferred less contention) and a lock refusal names its holder; the planner start still reports only the code (`head_session/start.rs:990`): session-host |
| p-s452niazmd, p-ln6kvsltgm, p-b2gs5epuy2 | Verb time limit, `backlog add` replay key and lock hold, checkpoint duration: run-supervisor and work-item |
| p-n6navlplnv, p-ev2edbqje2 | Watcher and keeper pass time; the store part (kept state) is built, the rest is observe files and pass design; needs live measure |
| p-5hwg6mwj5z, p-5efmajkoov | Scheduler pulse and CLI start cost; cause not profiled. Re-profile the pulse after activation |
| p-e5vp5rab62 | Event owner is chosen by the raising machine (`queue.rs:363-406`): a supervision rule, unchanged by faster sync |
| p-krvypnakvz | Supervision's fixed event ids |
| p-sjjghrvsnu, p-kcgp2x4cc4 | Reply size limit of the relay and host; questions now answers from kept state, the reply is as large |
| p-tnzd2tweod, p-kit5nmwfch | Plan check reads the wrong JSON shape of `questions show`: coding pack |
| p-5cjrus36wg | Mail waits for a git push of the body; mailbox design. Its lock is now `mail-body-ref` |
| p-tkjj3x7y7f | Cross-machine mail receipt; events now arrive over the link, whether a receipt follows was not checked |
| p-bmrmckasdn | Supervision queue rename. Its text "keep the name Event Store" contradicts criterion 20: the row needs rescoping |
| p-i33nf2avje, p-kicrtxwb56 | Gateway and cross-project read tier; SQLite here is per project |
| p-f2bllhvhxm, p-ioqxauopot | macOS holder-lock intermittency and test platform gates. The old tests are gone; `apps/fgos/tests/store_link.rs` adds one more Linux-only gate |
| p-aleujmzbic | Live proof after a reboot |
| p-nt7f6gfred | macOS directory sync in `durable-file`'s anchored replace, used by mail; the store's `store.json` uses the other door |
| p-wz7qqt3e33, p-zwj5ea3d3a, p-4swypuwxoz, p-55l62dksis, p-h6mttqjkkd, p-3nz2amvxhn, p-42y2bz3c6r, p-jols3icxai, p-5tprbf4be4, p-cquhwovrin, p-zuta5c4oza, p-ipwtb5tbz7 | The Git component's operation journal (receipts, compaction, `git status` time, recovery), not the Store |

## Note for the lead

`p22`'s spec §18 lists as "Not built" the pace, pruning, lost writer, export bound and link delay that `p19` builds
(it was written against main), and both branches edit `docs/platform/store/spec.md`. The paragraph has to be
reconciled when they meet.

## What was done (2026-12-27)

The owner kept only the rows with a real better outcome. No backlog state was written.

| Row | Done | Left |
|---|---|---|
| p-7a5iu2ferg, part (a) | `fgos backlog claim --release` records the release when the claim ref is already gone (`1c1272678d`; `apps/fgos/tests/backlog_door.rs`). This lifts the plan's non-goal on item 4 for this one behaviour | Parts (b) to (d): dropped by the filter; the row stays open |
| p-lkankv25yz, p-qicpyi3xui | A `store-lock-timeout` refusal names the holder, by pid and name (`ce55dc9521`; `open/tests/door.rs`). The wait stays 5 s. Under load here the two named tests stayed green (`questions_head` 29 of 30, the failure an `EEXIST` race of its own fixture between concurrent runs; `test/store/verbs.test.mjs` 10 of 10) | The other members of p-lkankv25yz and Windows were not run, so neither row is shown closable |
| p-akhcma4lxw | Approvals that cannot be ordered now answer a refusal that names `fgos doctor --fix` (`9a895d167e`; `apps/fgos/src/wiring/doctor/git.rs`) | The status listing of approved URLs: dropped by the filter |

Dropped, with the reason:

| Row | Reason |
|---|---|
| p-kwhf2xc2mi, p-r2x5lpgkpv, p-wy7jm3xhsa (mirror ref check in the release recipe) | The harm is gone; the check would only catch a culprit next time |
| p-hmx2bqbepf (census test timeout) | A Git census, not a store path. It is in the plan's `source` and is not closable by this plan |
| p-idrdttjvvn (`events approve-remote`) | A new verb, so a wider public surface, for a rare manual case |
| p-gpvhdblttq (streaming export) | The cause of the growth is not shown; the export now needs a bound |
| p-rbey23p7n3 (old temporary files) | Disk litter with no effect on behaviour |
| p-ychq22hffn (power-loss proof) | Needs real macOS, NTFS and WSL2 hosts; not closable here |
