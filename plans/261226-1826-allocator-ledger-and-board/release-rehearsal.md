# Rehearsal of real coordination, before and at the first release with the allocator

Written 2026-12-27, refreshed 2026-12-28 (Asia/Saigon). The owner chose the order on 2026-12-27: Store first, then stages 0 to 3 on
the branch, then one land. Phases 1 to 15 are built. No command below has been run as a rehearsal; the scratch recipes of
stages 1 and 2 are new and may need fixing on first use. Stage 0 is the lead's; stages 1 to 3 run in a session the owner
opens outside a head's cage (`plan.md`, Host steps).

## What the tests prove, and what they cannot

| Proven by scratch tests on the branch | Not proven by any of them |
|---|---|
| Claim exclusion, adoption and release between two clones over one bare origin on one host (`allocator_two_machines.rs`, 15 tests at phase 8) | Two hosts: clock difference, network origin, real presence and pinned machine keys |
| Seat: race, takeover, a failing holder loses it; an older seat epoch is ignored | A seat moving while heads run |
| One entry per claim on each start path; unreadable history gives no decision | Real heads and agent CLIs: no head session is started, the discovery worker is a shell script |
| Core rules on snapshots (pins, holds, limits, waits, hostile policy); board shape and size | The list on this repository's facts compared with what the old path starts |
| Pause and wake with one slot (`supervision_verbs.rs`, stand-in sessions) | A real head reaching a safe point, sleeping and going on with its transcript |
| Two projects stay apart (`allocator_projects.rs`) | The scheduler driving the keeper, an activated release, the agent quota used |
| Older-machine rule in the core | A real older release beside a new one |

## Before any live stage

1. The Store release is active on both machines and its checklist (`../261226-1756-store-fast-front/release-rehearsal.md`)
   has passed. On fg-server2 the active release is 6001416818 (2026-12-28), which holds the Store and phases 1 to 7. fg-server was
   not read. Stage 1 can run before this holds; stages 2 and 3 cannot.
2. Stage 0 has passed on the plan branch merged with main, with both rounds of phase 16 in it. The commit under test must contain the
   source commit of the release now active (`sourceRevision` in its `manifest.json`): stage 1 upgrades from that release, and an
   older build would be a step back.
3. The allocator step of a keeper run is at most 15 s (phase 8's target). The last measure was 14 to 37 s
   (`reports/phase-08-261227-0830-verify-and-snapshot-time.md`, on the plan branch); `87d89bf18a` then changed the slow read and no
   new measure is recorded. Stage 1 takes it.
4. For stage 3: `q-yfevwdafb2` is answered yes, or a lead slot is free without it.

## Guard for every scratch run

A test helper once rewrote a scratch machine's global config, the default executors applied, and real `agy` heads started. A
config stub alone is therefore not the guard. Every scratch command of stages 1 and 2 must have all of:

- a masked real home (no agent credentials): `--tmpfs /home/vantt`;
- deny shims first on `PATH` for `agy claude codex omp pi herdr tmux`, each only appending its arguments to
  `$S/started.log` and exiting 1;
- no herdr or head variables (`HERDR_*`, `FGOS_HEAD_*`, `CLAUDE_*`), and `--tmpfs /run/user`;
- in the scratch configs, change single keys with `fgos config set`; never rewrite a whole file. Then read back
  `fgos config show` and stop if `runner` names a real executor.

```bash
S=/var/tmp/allocator-rehearsal            # outside /home, which is masked
box() { bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /tmp --tmpfs /home/vantt --tmpfs /run/user --bind "$S" "$S" \
  --unshare-net --unshare-pid --die-with-parent --clearenv --setenv PATH "$S/shims:$S/$1-home/.local/bin:$S/bin:/usr/bin:/bin" --setenv HOME "$S/$1-home" \
  --setenv FGOS_STATE_ROOT "$S/$1-state" --setenv XDG_STATE_HOME "$S/$1-state" --chdir "$S/$1" "${@:2}"; }
```

## Stage 0: branch proofs

```bash
fgos coding verify --base main --worktree <plan-branch worktree>
cargo test -p fgos --test allocator_two_machines --test allocator_projects --test allocator_board --test allocator_holds --test allocator_shadow --test backlog_door --test supervision_verbs
cargo test -p fgos-supervision
```

- Measured: `passed`, red checks with their origin.
- Pass: `passed` true. Stop: any red of the branch's own.
- Cost: host time only, no agent quota. Way back: nothing changed.

## Stage 1: the old path beside the allocator, on a copy of real data

Two copies of the same facts: `old` stays on the active release, `new` is upgraded to the branch release. No network, no real
executor. This is the shadow run; the built code has no other.

```bash
mkdir -p "$S"/{shims,bin,old-home,old-state,new-home,new-state}     # write the shims; cp "$(command -v fgctl)" "$S/bin/"
git clone --mirror /home/vantt/projects/forgent "$S/origin.git"
for c in old new; do git clone -q "$S/origin.git" "$S/$c"; git -C "$S/$c" fetch -q origin '+refs/fgos/*:refs/fgos/*'; done
# release under test, from a detached worktree of the branch merged with main:
cargo build --release --workspace
FGOS_RELEASE_STAGE_DIR="$S/rel" node scripts/build-rust-distribution.mjs
cp -a "$(python3 -c 'import json;print(json.load(open("/home/vantt/projects/forgent/.fgos/installation/activation.json"))["releasePath"])')" "$S/prev"
for c in old new; do box $c git config user.name rehearsal; box $c git config user.email r@local
  box $c fgctl init --from "$S/prev"; box $c fgos doctor --fix; done
box new fgctl upgrade --from "$S/rel"; box new fgctl upgrade --from "$S/rel"     # twice when the copy converts the Store
box new fgos events status --json
```

A copy may answer no item until its store holds the activation fence and `fgos events sync` has run (seen on 2026-12-27; the test
fixture `hold_repository` shows what is needed). Check first whether `fgctl init` gives it. If a hook refuses a command that writes
in the copy's Git directory, stop the stage and report it.

Then try the way back in `new`: `box new fgctl upgrade --from "$S/prev"`, `box new fgos events status --json`, and forward again. It
must leave the store as it was. If it is refused, stage 3 does not start.

`events status` must show `missing: 0` and `deferred: 0` in `new`. A copy without every ref under `refs/fgos/` once had 2,312
missing positions, and the allocator then refuses with `store-incomplete-history`. A scratch copy that answers `unknown-item`
for a backlog row is incomplete in the same way; fix the copy, do not import rows into it.

Then, in both copies (their own global config):

```bash
box $c fgos config set watcher.enabled true --reason rehearsal
box $c fgos supervisor plans --json
box $c fgos keeper run --json          # three times; `new` also prints the allocator step's time
box $c fgos supervisor records --json
box new fgos supervisor board --own-project --json
```

The owner's limits now are `maxLeads: 1`, `maxDiscoveries: 0`, `fastLaneLeads: 0` with three plans running, so both paths start
nothing new. Run once as is, then in both copies set the same higher limits (`fgos config set supervisor.maxLeads 6 --reason
rehearsal`, `supervisor.maxDiscoveries 2`, `supervisor.fastLaneLeads 1`) and run again.

- The ledger is a window ledger: `box new fgos events status --json` names its refs, and `git -C "$S/new" for-each-ref refs/fgos/events`
  gains no allocation event.
- Measured: what `old` tries to start (`records`, `plans`, `started.log`) against what `new` lists (board rows with a machine)
  and tries to start; every difference with the board's `heldBy`; the allocator step's time; rows the board lacks.
- Claims in a copy belong to the real machines, so running work shows as claimed elsewhere in both. Compare unclaimed work only.
- Pass: every difference is explained by a rule of `plan.md` (value order, limits, pins, older machine); no item is listed
  twice; a second run appends nothing new; step at most 15 s; `started.log` holds only attempts from listed items, except
  restarts of running leads.
- Stop: an unexplained difference, an empty list with startable work, any `keeper` failure event of `allocator`.
- Cost: one release build and a few keeper runs; no agent quota. Way back: `rm -rf "$S"`.

## Stage 2: two hosts, stub executors, a scratch origin

The same `new` copy on fg-server2 and on fg-server, both with `origin` set to one scratch bare repository on fg-server2 that
fg-server reaches over ssh. The box drops `--unshare-net` and binds only a key made for this stage, limited on the server to that one repository; the masked
home and the shims stay. The origin URL must be checked before every run: `git -C "$S/new" remote -v`.

```bash
fgos identity machine --json ; fgos presence heartbeat ; fgos identity presence
fgos config set watcher.enabled true --reason rehearsal ; fgos keeper run --json ; fgos supervisor board --json
git ls-remote origin refs/fgos/allocator/seat
```

Script: both run; then stop keeper runs on the seat holder for longer than `claimTakeoverAfterSec` (1800 s) while the other
runs every minute or so; then run the old holder again; then move the bare repository away for one run and back.

- Measured: who holds the seat and its epoch; the two boards of the same minute; time from the holder's last run to the
  takeover; time from an assignment on one host until the other's board shows it; the step's time over the network.
- Pass: one holder at a time; both lists equal once synced; takeover after 1800 s and before about 2,400 s; the old holder
  writes nothing afterwards; with origin away, no new claim and the board says why.
- Stop: two holders, two entries for one phase, epoch rising without a takeover.
- Cost: about an hour of waiting for the takeover; no agent quota. Way back: delete both copies and the scratch origin.

## Stage 3: one real machine, one tiny plan

Which machine: the less busy one (below: A). The other (B) stays on the Store release. Build from the plan branch merged with
main and activate by hand, so main is untouched.

Conditions:

- No release runs during the stage: `release.apply` is `null` (a project that declares no release), landed, and no
  `release-requested` is open. Otherwise the keeper would put main on A and leave a paused lead with nothing to wake it.
- The path of the release now active on A is written down before anything else: it is the way back.
- The live heads of A are listed. Activation restarts each idle one, and the way back does it again; do not start while one of
  them must not be restarted.
- Two tiny approved plans pinned to A, the only ready, unclaimed ones. The second starts after the first has ended.
- One lead slot is free: `supervisor.maxLeads` = leads running now + 1 (project config, lands on main, B sees it too).
- While B runs an older release, A assigns no discovery and no shaping (`older-machine`). This stage tests plans and planners.

```bash
fgos supervisor plans --json > before.json ; fgos events status ; fgos session list
tar -C <main checkout> -czf <backup> .fgos        # and a copy of the clone's git directory
fgctl upgrade --from <staged dir>
fgos doctor --json                                 # active-release-matches-checkout reports drift: expected here
fgos supervisor board --json                       # read the list BEFORE the next keeper run starts it
git ls-remote origin refs/fgos/allocator/seat
```

- Measured: seat holder; the list against `before.json`; time from `ready` to a live lead; the entry's `running` and `done`;
  the step's time in `fgos keeper run --json`; `fgos supervisor queue` for `allocator` and `pause` failures.
- Then one hold: `fgos supervisor hold --all --level no-new --until <time> --reason rehearsal`, a second tiny ready plan, no
  start for 15 minutes, `fgos supervisor release-hold <id>`, start follows.
- Pass: exactly one lead for the tiny plan, on A, one entry, closed at its end; no work lost, no second
  head for any role, at most one restart of each idle head of A per activation; nothing restarted on B.
- Stop: two heads for one plan; a start not on the list; a start under a hold; startable work and an empty list for 30
  minutes; step above 60 s; any `allocator` failure that stays for two runs.
- Cost: one lead session and its workers on the leads' configured tier (flagship Claude today); about half a day watched.
- Way back: see "Switching it off and going back".

## Stage 4: both machines

Not before `p-7exrmgg4yg` is done: until then a release whose probe fails cannot go back by itself. Land, release once, upgrade B, and
watch 24 hours. Set `supervisor.maxDiscoveries: 1` and keep the lead limit low.

In order, each with a tiny item:

1. A discovery: one row, one discussion, on one machine (criterion 8 starts here).
2. A shaping and a planning, with a pin to the other machine on one of them.
3. Pause and resume with real heads: with the lead slots full, `fgos supervisor wait <A> --for <B> --until main`; A's lead
   saves, sleeps, B runs to main, A's lead wakes with its transcript. `fgos supervisor wait <A> --end` cancels.
4. Seat moves: on the holder `fgos config set watcher.enabled false --reason rehearsal` (this key is per machine), wait over
   1800 s, read the board on the other, set it `true` again. Do not run `fgos keeper run` on the switched-off machine.

- Measured: `fgos supervisor board --json` on both; discussions per row on origin (before: 26 of 146 rows had two); claims at
  origin against entries; owner notices raised; sessions started against what was listed; quota used per account.
- Pass: no row with two discoveries, no phase with two entries or heads, the paused lead goes on without repeating work, one
  seat holder at any time.
- Stop: as stage 3, or the seat epoch rising more than once an hour with both machines up.
- Cost: at most `maxLeads` leads plus one planner cap of 2 per machine and 1 discovery worker at a time; one day.

## Switching it off and going back

There is no switch that turns the allocator off and lets the old path start: the plan rejects two start paths. What exists:

| Need | Command | Stops | Does not stop |
|---|---|---|---|
| No new starts, all else runs | `fgos supervisor hold --all --level no-new --reason "<why>"` | new entries on new-release machines | restarts of dead leads, rotations, wakes, a person's starts, an older machine |
| Pause running work too | the same with `--level pause` | running entries, at a safe point | a discovery in flight |
| One machine does nothing by itself | `fgos config set watcher.enabled false --reason "<why>"` | its keeper, watcher and release jobs; its rooms become 0; its seat goes stale after 1800 s | running heads; also loses ticket tending, idle nudges and rotations |
| Allocator gone | previous release, below | everything new | |

Starting by hand (`fgos session
start`, `fgos supervisor fast-lane <row>`) does not read the list, so urgent work can always be started.

Back to the previous release, in order:

1. `fgos supervisor release-hold --all`; end waits (`fgos supervisor wait <item> --end`); wake paused heads (`fgos session start`).
2. Release any discovery claim left: `fgos backlog claim discussion:<id> --release --reason "<why>"`.
3. On each upgraded machine `fgctl upgrade --from <the release path written down before>`. Not `fgctl repair`: it refuses a
   converted store. Never follow its hint to run `fgos events revert-conversion` on a real machine.
   Then put `supervisor.maxLeads` and `release.apply` back and land the config.
4. If landed: revert the merge commit on main before anyone requests a release.

The seat ref and the `supervision.ledger-*` events stay and nothing older reads them.

## What the code gives and does not

The board shows `would go to <machine>` for an item that is not listed yet, so a machine without the seat can be read without a
write. Replay and shadow compare policies, not the old start path with the new one: that is why stage 1 needs two copies.

## Read on the real store, 2026-12-27, read-only

`fgos backlog query order --json` answers 681 open items. Of the row files under `plans/backlog/`, 24 are not in it; `fgos
backlog show` answers for 20 of them (closed, or in the `backlog` status, which the order leaves out) and `unknown-item` for 4:
`p-zuta5c4oza`, `p-cquhwovrin`, `p-c22da2vmg6`, `p-mg2fidgrcj`. The allocator does not see those 4. `fgos backlog import
<path>` would record them; that is the secretary's write. `fgos identity presence` answered `lock-busy` three times in a few
minutes while a keeper run was going; check it answers before stage 2. Nothing on fg-server was checked.

## Decisions of the owner

- **Release order** (2026-12-27): the Store first, the allocator later.
- **Land** (2026-12-27): once, after stages 0 to 3 pass, from the branch build.
- **Limits during stages 3 and 4:** the owner answered `q-yfevwdafb2` yes on 2026-12-28: one more lead slot in stage 3, one discovery in stage 4.
- **Model tier of the rehearsal's heads:** as configured.
