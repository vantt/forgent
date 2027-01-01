# Brief: rehearsal stage 3, the allocator on one real machine

For one ordinary agent session on fg-server2, opened by the owner in `/home/vantt/projects/forgent`, outside a head's cage, after the owner's
yes. **This is the real machine, the real store and the real origin.** You activate one release here, watch it, and take it back if it fails. You fix no code
and land nothing but the two config changes named below.

Read first, whole: `../release-rehearsal.md` ("Stage 3" and "Switching it off and going back"), then `rehearsal-270101-1600-stage-2-verdict.md`.

Machine under test, A: `fg-server2-jdp2bv`. B: `fg-server-sqs7es`, which stays on its release; change nothing there.
Commit: `a4152cb4eddc82e9f53d87f77b740e43838a43ed`, in the local repository only. Its full verify passed (ticket c-53273-1798799320689).

## Part 1: prepare, nothing changes yet

1. `S=/var/tmp/allocator-rehearsal-5`; leave the older scratch directories alone. Detached worktree of the commit
   (`fgos worktree create <path> --detach --base a4152cb4ed`), check `git rev-parse HEAD`, build there with
   `CARGO_TARGET_DIR=$S/cargo-out FGOS_RELEASE_STAGE_DIR=$S/rel node scripts/build-rust-distribution.mjs`. Stop below 30 GB free disk.
2. Write down the way back: `releasePath` of `.fgos/installation/activation.json`, now `sha256:d68831b4…` (source `ed778dc9ce`). When another release
   is active, its source commit must be contained in the commit under test, otherwise stop and tell the owner.
3. Save `fgos supervisor plans --json`, `fgos events status`, `fgos session list`, the claims and the seat on origin, and the values of
   `supervisor.maxLeads` and `release.apply`. Back up `.fgos` and the git directory into `$S/backup`, readable by this user only.
4. List the live heads of A. Activation restarts each idle one. Ask the owner when one of them must not be restarted; the lead of this plan may be.
5. Two tiny plans must exist as `draft`: `270101-1732-cachedir-marker-comments-match-the-code` and one for row `p-y4b2b4ghha`. Without the second, wait
   for it; do not begin part 2 with one.
   **Changed 2027-01-01 19:00:** the owner approved the first one early (`q-4urm6br6pb`), so it may be `ready` already. That is no reason to stop.
   `supervisor.maxLeads` holds it until part 3, step 4; check that no lead has it before part 2 and again before that step. Only the second must be `draft`.
   Its time to a live lead then counts from the moment the extra slot is in force, not from `ready`.

## Part 2: activate with no free slot

1. `fgos config set release.apply null --reason "rehearsal stage 3"`, and have it landed: `fgos land --paths .fgos/config.yaml`. No
   `release-requested` event may be open.
2. `fgctl upgrade --from $S/rel`. Exit 2 with "checks need you" still activates (stage 1). Doctor reports drift from the checkout: expected.
   `missing`, `deferred` and `integrityErrors` of `fgos events status` must be empty.
3. Read `fgos supervisor board --json` and the seat. Let three keeper runs of the scheduler pass and write down every step's time.

## Part 3: keep other ready plans out of the extra slot

`supervisor.maxLeads` is one number for both machines, and today it holds back other ready plans. Raised without this part, B would start one of them.

1. Read the ready plans again. On 2027-01-01 they were `261127-1003-h2-step2-core-write-door` (pinned to B), `261226-1819-land-gate-causes-live-remeasure`
   (pinned to B) and `261229-1246-waiting-head-hears-a-continued-run` (no pin). A `lane: fast` plan uses its own slot and is left alone.
2. For each: place a hold on A, `fgos supervisor hold --item <its row> --level no-new --reason "rehearsal stage 3"`, then pin it to A,
   `fgos backlog set plan:<dir> --host fg-server2-jdp2bv`. Write down the old pin. The board must show each as held.
3. Pin both tiny plans to A. Ask the owner to approve the first one only.
4. Set `supervisor.maxLeads` to the number of plans admission counts as running, plus one, and have it landed. The owner allowed this one extra slot in `q-yfevwdafb2`.

## Part 4: watch

1. The first tiny plan: on the board, listed for A before it starts, one lead, one entry, `running`, then `done`. Write down the time from
   `ready` to a live lead. Do not start it by hand.
2. Then `fgos supervisor hold --all --level no-new --until <in 1 hour> --reason "rehearsal stage 3"`, and the owner approves the second plan. For
   15 minutes nothing may start. Release that one hold by its id. The start must follow, and the plan must end like the first.
3. All the time: every step of each keeper run, above all `allocator` against the real origin; the seat and its epoch; `fgos supervisor queue` for
   `allocator` and `pause` failures; claims on origin.

- **Pass:** one lead per tiny plan, on A; one entry each, closed at its end; no start under the hold; no second head for any role; no work lost; each idle
  head of A restarted at most once per activation; nothing restarted on B.
- **Stop:** two heads for one plan; a start that was not on the list; a start under a hold; startable work and an empty list for 30 minutes; any
  keeper step over 60 s; an `allocator` failure that stays for two runs; one of the three held plans starts anywhere.

## Part 5: end

- **Always, in this order:** `supervisor.maxLeads` back and landed; the old pins back (a plan that had none gets none); then the three holds released.
- **Passed:** the release stays active and `release.apply` stays `null`, so that no older release replaces it before the land. The lead puts
  `release.apply` back after the land.
- **Stopped:** the way back of the recipe, steps 1 to 3, with the release written down in part 1; then `release.apply` back and landed. Keep everything you wrote.

One report here, named by `fgos convention path --kind report --type rehearsal --plan 261226-1826-allocator-ledger-and-board --slug stage-3-result`, first
line pass, stop or incomplete, with the numbers and what was not shown. Raw outputs in `$S/out`, with no secret in them. Tell the owner the first line. The lead
reads the report by itself.
