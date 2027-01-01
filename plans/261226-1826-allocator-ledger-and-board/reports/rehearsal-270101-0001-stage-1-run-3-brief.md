# Brief: rehearsal stage 1 again, on the fixed branch

**Not started before the owner's yes.** The host verify of the commit below passed on 2027-01-01 (ticket `c-89071-1798737663515`; its one red
test is red on main too, row `p-on5xwnvs2q`). For one ordinary agent session on fg-server2, opened by the
owner in `/home/vantt/projects/forgent`, outside a head's cage. You run this stage and write down what you see. You fix no code, commit
nothing, land nothing, activate nothing on this machine.

Read first, whole: `release-rehearsal.md` ("Guard for every scratch run", "Stage 1"), `rehearsal-261230-0059-stage-1-brief.md` with its
section on the virtual machine, and `rehearsal-261230-1150-stage-1-verdict.md`. Do as they say, with these changes.

1. **Commit under test:** `31dc846f5c8dfa9eb6cf0a72dcd6c8ce6c47bda4`, tip of `allocator-ledger-and-board/plan`. Build a new release from a
   detached worktree of it (`fgos worktree create ... --detach`), with a build directory of your own.
2. **Old release:** the active one, `/home/vantt/.local/state/fgos/releases/sha256:e0cfa37602e3f7a80fe4d3266893c28566f2248cbc6baf5062d0da31daeca9b5`, source `381b7a0dd9`. The commit under test contains it. Copy it as `prev`.
3. **New scratch directory on the host, `S=/var/tmp/allocator-rehearsal-3`.** Leave `/var/tmp/allocator-rehearsal` as it is, delete nothing.
   Copy its `vm` scripts, make a **new** disk over the same downloaded base image, and give the machine a port other than 2299. Inside
   the machine the path stays `/var/tmp/allocator-rehearsal`, so the scripts work unchanged. Check the free space first (about 40 GB on 2027-01-01) and
   stop when less than 15 GB is left at any time.
4. **The claims are those of the real origin.** `origin.git` is made with `git clone --mirror` of the URL that
   `git remote get-url origin` names in the main checkout, not of the main checkout: that one keeps ended claims (151 against 47 on
   2027-01-01) and made the step slower than it is. Write down `for-each-ref refs/fgos/claims | wc -l`.
5. **Each copy has an origin of its own**, both made from that one mirror.
6. **Beside every keeper run, before and after:** `/proc/loadavg` and `/proc/pressure/io`, in the machine and on the host, and the time of
   each keeper step. The step waits for the disk when the disk is busy. The limit stays 15 s for every run.
7. **Pins of a plan's own file.** Name one unclaimed `ready` plan whose `plan.md` alone holds `host`. When there is none in the copy, write
   such a line in both copies before the first run, once plain and once with a comment behind it. Both must be listed for that machine only.
8. **The planner that is listed and not started.** Its cause is known: a lead whose start fails ends the keeper pass before later records
   (row `p-c7gfuefuoj`, an older defect), and here every start fails by design. Report such a case with the lead's failed start before it;
   it is then explained and no stop condition.

Hand back one report in the plan's `reports/`, named by `fgos convention path --kind report --type rehearsal --plan
261226-1826-allocator-ledger-and-board --slug stage-1-run-3-result`, as the first brief says, with a first line of pass, stop or incomplete.
Then tell the owner that first line.
