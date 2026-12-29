# Coach run — 2026-12-25 11:58 (+07), fg-server2

Start ritual: 26 owner questions are open (`fgos questions list --json`, `needsYou: 26`); none was asked by the coach, so no earlier coach question was resumed. `plans/backlog.md` was read for the rows named below.

Two problems filed as new backlog rows (`p-dc7q5ervzp`, `p-wfpcburno7`), one problem left with its already-filed row (`p-tnzd2tweod`) and settled to it, 36 friction records settled across 15 signatures, one environment breakage escalated to the supervisor, and zero owner questions asked this run — because nothing this run found is a direction the owner has to choose.

## What this run read

- Goal compass and views — `core/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md`, alongside `.agents/skills/fgos-coach/SKILL.md`.
- Goal sources — `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24` (DoD), `core/instructions/definition-of-done.md`, `core/instructions/writes-to-main.md`, `docs/platform/platform-foundations.md` (L5, L9, L10), `fgos backlog query goals --json`.
- Views (this run, unlike 2026-12-23, all ten answered): `coach-outcomes` 103, `fix-effect` 514, `friction-by-ref` 301, `friction-cases` 528, `friction-hot` 527, `friction-returned` 14, `producer-silence` 17, `rule-evidence` 164 (memory 113 zero-cited of 116, rule 16 zero-cited of 48), `startup-tokens` 24, `token-waste` 243 — run through `fgos metrics query` into `.fgos/observe/private/coach/head-coach-forgent-261225-1140/all-views.json`.
- Friction — `fgos friction rank --limit 400 --json`, `fgos friction list --json` (1,410 records), and the records quoted below.
- Owner questions — `fgos questions list --json` (26 open), and the two land questions `q-ovvdv5vpbi` and `q-7w56xzejmi` named in Problem 2.
- Backlog — `fgos backlog query ready --json` (empty), `fgos backlog show` on `p-km47m5aygs`, `p-kz4ijtwdda`, `p-zud52bjkug`, `p-tnzd2tweod`, `p-gfclyktgb4`, `p-gh6ihriifc`, `p-llu2q6o2jl`.
- Code — `domains/coding/workflows/discover.yaml`, `domains/coding/skills/fgos-coding-discovering/SKILL.md`, `core/skills/fgos-researching/SKILL.md`, `packages/git/rust/src/land.rs`, `packages/land/rust/src/land.rs`, `packages/git/rust/src/driver.rs`, `packages/process/rust/src/containment/linux.rs`, `domains/coding/rust/src/host.rs`.

## How the problems were picked

Rank = goal hurt in `core/instructions/product-priority-order.md:21-24`, then unsettled count, excluding problems an open row already owns (`coach.maxSignatures` = 3).

| Choice | Signature(s) | Goal rank | Unsettled count | Status after this run |
|---|---|---|---|---|
| Problem 1 | 15 signatures of the read-only-worker × `fgos-researching` collision | 1 and 3 | 36 records, 24 of them on 2026-12-24 alone | filed — `p-dc7q5ervzp`, all 15 signatures settled to it |
| Problem 2 | `main-checkout-dirty-overlap` | 1 | 31 records in 13 days, 14 in the last 4 | filed — `p-wfpcburno7`, row stays unsettled on purpose (see the row's note) |
| Problem 3 | `plan-check-question-state-null` | 3 | 5 records, 2026-12-22 → 2026-12-25 | already owned by `p-tnzd2tweod`; signature settled to it |
| Escalated | `git-spawn-failed` | 1 | host-wide since 11:28 (+07) today | friction recorded, `coordination-help` raised, no row (mechanism unproven) |

---

## Problem 1 — A discovery unit is dispatched read-only while the skill it runs requires a writing helper

**Signatures:** 15 synonymous classes, 36 records, all between 2026-12-24T00:00Z and 2026-12-25T03:28Z (24 on 2026-12-24): `read-only-worker-research-helper-writes` (7), `read-only-worker-helper-writes` (4), `research-helper-writes-in-read-only-run` (4), `readonly-worker-told-to-write-research` (3), `helper-writes-in-read-only-run` (3), `readonly-worker-helper-writes` (3), and 9 classes of 1–2 records each.
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (every discovery pass spends its rounds on the workaround) and DoD — `core/instructions/product-priority-order.md:24` (the evidence a clear verdict is supposed to cite is never written).

**Diagnosis.** Every record carries the same sentence with only its wording changed: *"fgos-coding-discovering requires the fgos-researching helper, which writes RESEARCH.md, while the dispatched discovery worker is read-only, so research was done directly with reads and searches."* The four sources agree with that sentence:

1. `domains/coding/workflows/discover.yaml:45` — the discovery workflow's `frameDefaults` grant **`mutatingDispatches: 0`**, so no unit of it is dispatched with a write.
2. `domains/coding/skills/fgos-coding-discovering/SKILL.md:73-79` — the step the workflow names as primary **requires** calling `fgos-researching`, whose finding "nằm trong `docs/history/<feature>/RESEARCH.md` nó tự ghi" (line 57-58), and line 40 forbids doing the research directly instead of calling the helper.
3. `core/skills/fgos-researching/SKILL.md:99` and `:135` — the helper's own contract ends by **writing** the round to `RESEARCH.md` and returning the verdict.
4. `domains/coding/workflows/discover.yaml` `judge-ambiguity` — the step that does write the verdict runs as `implementer` and writes nothing to `docs/history/`.

So the seat cannot satisfy both halves: it breaks the helper rule or it breaks the write rule. All 36 workers chose the second — 36 out of 36, uniformly, in two days — which is the shape of an unenforceable instruction, not of 36 careless agents. `fgos friction rank` shows the family has displaced every other read-only collision in the last 48 hours.

**Disposition: filed — `p-dc7q5ervzp`** ("A discovery unit is dispatched read-only while fgos-coding-discovering requires a writing helper"), linked `--related p-km47m5aygs` (that row owns the canonical-skill-copy question, which any fix here has to respect: `.agents/skills`, `.claude/skills` and `plugins/fgOS/skills` are generated). Near-row warning `p-km47m5aygs` scored 0.913 on wording, not on work; reported as related, not as a duplicate.

---

## Problem 2 — A land is refused by other plans' dirty rendered files sitting in the main checkout

**Signature:** `main-checkout-dirty-overlap`, 31 records, 2026-12-13 → 2026-12-25T04:21Z, 14 of them in the last four days (9 on 2026-12-22, 4 on 2026-12-24, 1 today).
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (a head stops and reasons about another plan's field before it can land anything).

**Diagnosis.** The gate compares the main checkout's dirty paths against the paths that differ between the target tip and the branch plus the land's declared footprint (`packages/git/rust/src/land.rs:490-570` `scan_main_checkout_overlap` behind `land_gate`, refusal `dirty_overlap` at `:113`; the land crate's early check at `packages/land/rust/src/land.rs:1348-1360`). Two shapes recur:

1. **Other work's rendered status fields.** Facts are written through the work-item door and rendered into `plan.md` frontmatter and phase tables, landed by `fgos backlog checkpoint` once at a checkpoint (`core/instructions/writes-to-main.md`). Between checkpoints those files sit dirty on main and belong to another plan. The record at 2026-12-24T06:47:30Z states it exactly: *"both were dirty rendered status fields waiting for a backlog checkpoint, and both had changed on main since the branch point"* — the branch touched neither file.
2. **The sync step.** Today's record (2026-12-25T04:21:39.101Z) is a paths land refused at step **sync (fast-forward main)** after 14.6 s, i.e. the refusal now also blocks the step whose whole job is to catch main up.

The main checkout is dirty of exactly kind 1 right now: `.fgos/distribution.json` modified, three untracked `.fgos/config.yaml.fgos-backup-*`.

**Disposition: filed — `p-wfpcburno7`**, linked `--related p-gfclyktgb4` (that row owns the equal-bytes variant) and `--related p-zud52bjkug` (that row owns the "diff against the raw branch tip" half). **No new owner question:** two heads already carried this refusal to the owner within the last 35 minutes — `q-ovvdv5vpbi` (2026-12-25T04:21, "duyệt tối đa 16 lượt chạy agent để lệnh đưa file lên main hết báo lỗi giả") and `q-7w56xzejmi` (2026-12-25T04:56, "lệnh đưa code lên main thôi từ chối vì file sửa dở mà nó không hề làm mất gì"). Asking a third time would cost the owner attention and add nothing; `p-wfpcburno7` exists only for the two shapes those two questions do not name — the footprint glob over a dirty rendered file, and the sync step. The signature is deliberately **not** settled: filing has not stopped it (`friction-returned` counts 26 returns), and a settled signature would hide the top returning refusal from the next run.

---

## Problem 3 — `fgos coding plan check` cannot read a question state inside a confined head (already owned)

**Signature:** `plan-check-question-state-null`, 5 records, 2026-12-22T11:13Z → 2026-12-25T04:21Z.
**Goal:** DoD — `core/instructions/product-priority-order.md:24` (the check that proves a plan ready cannot answer where it is needed).

**Diagnosis.** `domains/coding/rust/src/host.rs:42-71` reads the question store through the host's own `questions show <q> --json` and parses `envelope["data"]["question"]`. Over the confined head's request socket the answer is the bare question record, so `shown["state"]` is null, `state_of` (`host.rs:236-245`) returns `None`, and the check ends with `questions show q-…: unknown state null` (`host.rs:66`) instead of a verdict. The same call on the host reads it fine.

**Disposition: already filed — `p-tnzd2tweod`** (P1, `proposed` since 2026-12-19, folded into phase 01 of plan `261220-0011-head-grants-and-confinement-gaps`). Not re-opened (`fgos backlog add` refused it as `near-duplicate` and named that row). The new fact this run adds is that it still returns five days later on 2026-12-25 — a row that names a plan phase it never reached. All 5 records settled to it.

---

## Escalated — every git-spawning verb refused host-wide from 11:28 (+07) today

Not a code defect proven, so no row: recorded as friction and raised as `coordination-help` (`a196c3c100e5d6a1`), with a second producer's record at 2026-12-25T04:32Z saying the host watcher tick fails the same way.

`fgos backlog query ready`, `fgos backlog show`, `fgos questions list` and `fgos questions show` answered `event-store-unavailable: git-floor-probe-failed: git-spawn-failed` in this head; then they answered normally again a few minutes later (this run's rows were opened in that window). Facts a later session needs:

- `packages/git/rust/src/driver.rs:1679` is the failure site (`spawn_in`), and the floor verdict is cached at `:524`; `fgos doctor` still answers `git-component-compatible ok` because that verdict comes from the cached record.
- `git --version` and `git status` work in the same shell, so git is present; the containment selects `LinuxPgroup` when `bwrap` cannot start (`packages/process/rust/src/containment/linux.rs:40-48`), so a spawn that fails should not be reaching `bwrap` at all — which is why the mechanism is not claimed here.
- `fgos doctor` rows `bwrap-available` = **fail** and `confinement-bwrap-platform` = **fail**, while `unshare --user --map-root-user true` answers `write failed /proc/self/uid_map: Operation not permitted` on this host.
- The same door refused the coach's own `fgos land --paths` step for part of this run, which is why this report names the state it was written in.

---

## Signatures settled this run

- 7 prior coach signatures from `plans/reports/coach-261223-1206-merge-consent-cargo-target-plan-branch-push.md` → `filed:p-cyozl74xji`, `filed:p-p3k655czmx`, `filed:p-rpukmgbse6`; verified gone from `fgos friction rank --limit 500`.
- 15 signatures of Problem 1 → `filed:p-dc7q5ervzp` (36 records).
- `plan-check-question-state-null` → `filed:p-tnzd2tweod` (5 records).

Left unsettled on purpose: `main-checkout-dirty-overlap` (Problem 2), `land-paths-empty` (9 returns, no owning row yet), `unexplained-id` and `wrong-language` (owner-communication advisories whose false-positive source is `p-5yh2vvo5r6`), `verb-timeout` and `reply-too-large` (each needs a session transcript read this run had no budget for).

## Proposals: none this run

No instruction or memory text is proposed, and no owner question is asked. Both filed problems need a design decision (which door owns the write; whether the overlap gate reads the main checkout at all), not a sentence change — a text proposal here would paper over the mechanism, which is what `RUL104` forbids. The two memory files with the most zero citations (`dev-machine-disks` 89 cited, 113 memory needs total) are not candidates for deletion either: the 2026-12-19 run cut transcript scanning at `coach.transcriptScanMaxBytes`, so a zero citation is a miss, not evidence of a dead rule.

## What goes to the supervisor

- The git-spawn breakage: raised as `coordination-help` `a196c3c100e5d6a1` (already accepted).
- `p-tnzd2tweod` is a P1 row five days old whose named plan phase never reached it; a lane, not a new row, is what it needs.
- `p-dc7q5ervzp` and `p-wfpcburno7` are `proposed` and ready to be routed.
