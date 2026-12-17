# The 147 macOS `npm test` failures, by cause

Source: CI run 49996400556, job 154126638459 (`cross-os (macos-latest)`), 2026-12-17, branch `feat/macos-release-target`
at `e537fe6caf`: 1609 tests, 1372 pass, 147 fail, 90 skipped. Read from the job log with
`gh api --allow-escape-sequences repos/{owner}/{repo}/actions/jobs/154126638459/logs`. Line numbers are those of that commit; find a
test by its title. Titles are cut at about 90 or 150 characters.

| cause | count |
|---|---|
| confinement | 15 |
| event-store | 14 |
| fixture (phase 3) | 5 |
| fixture (phase 4) | 1 |
| git-wal | 95 |
| git-wal + event-store | 3 |
| lock-driver | 5 |
| process scan (phase 2) | 9 |
| total | 147 |

## confinement

- `test/cli/execution-outcome-exit-codes.test.mjs:83` fgos run exits with code 0 on pass while emitting valid json envelope
- `test/cli/execution-outcome-exit-codes.test.mjs:137` fgos run exits with code 11 on execution-failure via real CLI
- `test/cli/run-verb.test.mjs:92` fgos run "<prompt>" builds a read-only unit from the prompt, runs it and prints the envelope of its result
- `test/cli/run-verb.test.mjs:110` fgos run --writes commits the declared path through custody on the linked worktree branch, and is refused by the config door on Windows
- `test/git/e2e-consumer-noncoding.test.mjs:71` business-discussion completes on a detached HEAD without origin/HEAD and moves no ref
- `test/git/e2e-consumer-noncoding.test.mjs:86` a labelled noncoding writing fixture commits its one declared file on its unit branch and moves no trunk
- `test/run-supervisor/terminal-crash-matrix.test.mjs:33` 1. a controller killed with SIGKILL after the binding: the supervisor briefs the agent, the result settles, the pane closes
- `test/run-supervisor/terminal-cutover.test.mjs:29` a herdr-spawn seat runs as a terminal attempt: brief typed by the supervisor, pane closed once, settled by the step
- `test/run-supervisor/terminal-cutover.test.mjs:62` the agent runs as the attempt: its writer id is minted from the attempt, the controller's session ids, pane variables and every name outside the worke
- `test/run-supervisor/terminal-cutover.test.mjs:85` codex gets the attempt writer id as an explicit setting of its argv, the other CLIs inherit the environment
- `test/run-supervisor/terminal-cutover.test.mjs:101` an agent that never started settles as a failed attempt with a named reason and keeps its pane
- `test/run-supervisor/terminal-cutover.test.mjs:117` a pane stopped on the provider's own limit screen settles as a provider limit, not as a person to wait for
- `test/run-supervisor/terminal-cutover.test.mjs:130` an agent stopped on a trust prompt ends as blocked, not as a timeout, and the failure names the screen and the repair
- `test/run-supervisor/terminal-cutover.test.mjs:146` an executor declared by invocations[] runs the same way as one declared flat
- `test/run-supervisor/terminal-cutover.test.mjs:156` the brief the pane agent reads names the one result path, the outbox claim

## event-store

- `test/cli/fgos-setup.test.mjs:30` init on a repository that setup never touched creates the machine id and the store locks directory itself
- `test/event-store/facade.test.mjs:88` ownOrigin is explicitly absent until the first local append
- `test/event-store/facade.test.mjs:97` write admission is asked of Git outside the gate and never by a read; a gate write that sk
- `test/event-store/verbs.test.mjs:10` status exposes real open counts, receipt, refs, deferred fields and linked/subdir discover
- `test/event-store/verbs.test.mjs:25` status reports every incident the doctor pointer counts: unsealed age, orphan branch strea
- `test/event-store/verbs.test.mjs:49` status never prints the credentials of a remote URL: Git redacts userinfo and query before
- `test/event-store/verbs.test.mjs:56` sync waits, seals and records actual fetch/push; no-push preserves last push
- `test/event-store/verbs.test.mjs:63` JSONL export writes canonical reader order, cursors and refuses existing output
- `test/event-store/verbs.test.mjs:72` status identifies deferred predecessors explicitly and exports no deferred event
- `test/event-store/verbs.test.mjs:83` ahead and behind count only commits outside the opposite tip ancestry
- `test/git/native-load.test.mjs:141` a real append and read go through the raw store handle
- `test/rust-host/harness.test.mjs:357` R5: host-against-host passes all coverage-floor cases
- `test/rust-host/release-tree.test.mjs:217` R3: Staged release tree runs P02 harness from outside checkout with cleaned PATH/NODE_PATH
- `test/skills/fgos-coding-knowledge.test.mjs:29` fgos-coding-knowledge grows an existing unit with an evidence line and attests it, without

## fixture (phase 3)

- `test/git/inspect.test.mjs:15` Inspect marshals real byte paths, explicit absence, reads, pages and snapshots
- `test/install/install-ps1.test.mjs:237` an archive with a ../ member, or without fgctl.exe at its root, is refused
- `test/install/install-sh.test.mjs:695` an archive that tries to leave its directory, or has no fgctl at its root, is refused
- `test/scripts/fgos-shell-integration.test.mjs:250` fgos prints a clear error when no activation answers and no PATH install exists
- `test/scripts/test-deps.test.mjs:232` the recorder writes the repository files a test process loads, reads, lists and starts, and nothing outside the root

## fixture (phase 4)

- `test/rust-host/release-tree.test.mjs:45` R1 & R2: Release tree builder stages release tree and produces canonical manifest with reproducible artifactDigest

## git-wal

- `test/cli/fgos-workflow-propose.test.mjs:51` the proposal writes nothing, and the lines it generates are accepted by the real parser, t
- `test/event-store/door-fixtures.test.mjs:11` E3 census creates its own repositories and ignores caller repository paths
- `test/event-store/triggers.test.mjs:47` a detached seal or sync child that fails leaves a record and exits non-zero
- `test/event-store/triggers.test.mjs:61` the same detached child failing again within the interval leaves no second record
- `test/git/land-recovery.test.mjs:9` recovery abandons an unattempted Land and a fresh identity can land
- `test/git/land-recovery.test.mjs:20` durable receipt recovery retains candidate and pins until explicit consumer acknowledgemen
- `test/git/land-recovery.test.mjs:36` dirty candidate cleanup is deferred with a warning and preserves successful Land
- `test/git/land-recovery.test.mjs:46` live session and higher held rank exclude recovery
- `test/git/land-recovery.test.mjs:56` a SIGKILL during consumer verification releases authority; Node recovery and a fresh Land 
- `test/git/land-recovery.test.mjs:81` a missing receipt at next is observed-only through Node and keeps that attribution after c
- `test/git/land-recovery.test.mjs:98` even a dangling native index lock names inspected repair before publication
- `test/git/land.test.mjs:12` Land binds actual consumer verification and returns an established receipt after an extern
- `test/git/land.test.mjs:25` missing or mismatched verification and dirty candidate never move the target
- `test/git/land.test.mjs:35` the same destination stays excluded across consumer verification
- `test/git/land.test.mjs:44` ignored incoming collisions preserve bytes and block before CAS
- `test/git/land.test.mjs:53` unattached target lands without touching the main checkout; foreign attached targets refus
- `test/git/land.test.mjs:61` candidate transforms are frozen before verification and staged tampering is refused
- `test/git/land.test.mjs:68` unresolved target attempts never replay a CAS, even at the old tip
- `test/git/land.test.mjs:77` Land materializes tracked non-event store bytes stripped by worker allocation before verif
- `test/git/land.test.mjs:84` a conflict aborts only the operation candidate and preserves both refs and main bytes
- `test/git/land.test.mjs:92` a missing footprint refuses only a dirty path the land writes and leaves unrelated dirt al
- `test/git/land.test.mjs:101` an ignored store collision publishes once with a pending checkout and preserves its local 
- `test/git/land.test.mjs:110` a dirty file obstructing an incoming directory belongs to the clean gate
- `test/git/land.test.mjs:116` abandoned prepare never blocks a fresh identity and remains recoverable
- `test/git/land.test.mjs:126` terminal replay bypasses a busy destination slot
- `test/git/land.test.mjs:166` an uncovered conflict is aborted even when another path has declared resolution bytes
- `test/git/land.test.mjs:181` prepare waits only for its own full destination slot and pins the target after admission
- `test/git/land.test.mjs:229` untracked verification output never blocks publication of the frozen candidate
- `test/git/land.test.mjs:238` a Land waiting for admission keeps its process running, so a session closed in the same pr
- `test/git/land.test.mjs:256` a second call or a close while a Land waits is answered by name and leaves no slot held
- `test/git/native-load.test.mjs:25` ports.v1.json names only operations the loaded addon answers, and each port refuses an unl
- `test/git/native-load.test.mjs:163` Publication marshals object writes, reads, ordered walks and receipted CAS through the rea
- `test/git/native-load.test.mjs:221` fetch mapping setup uses the shared Rust config writer and the addon door reaches it uncha
- `test/git/recovery.test.mjs:7` Recovery lists and inspects an interrupted Land and delegates to its existing recovery
- `test/git/recovery.test.mjs:29` Recovery terminal Restore replay delegates without changing its outcome
- `test/git/refs.test.mjs:14` Refs exact-old CAS and registered checkout exclusion (files)
- `test/git/refs.test.mjs:14` Refs exact-old CAS and registered checkout exclusion (reftable)
- `test/git/remote.test.mjs:13` Remote explicit transfers use a real bare remote and preserve push configuration
- `test/git/repository-config.test.mjs:9` RepositoryConfig fills empty hooks, reports missing enforcement and keeps a custom value
- `test/git/safe-restore.test.mjs:45` SafeRestore refuses stale HEAD, backward ancestry, native residue and unsafe config withou
- `test/git/safe-restore.test.mjs:65` SafeRestore snapshots an ignored incoming collision and refuses to guess a reapply over it
- `test/git/scoped-commit.test.mjs:26` ScopedCommit requires exact custody, preserves pre-existing dirt and literal path names
- `test/git/scoped-commit.test.mjs:43` ScopedCommit preserves rejection evidence and unstages only its own paths
- `test/git/scoped-commit.test.mjs:52` ScopedCommit receipt replay retains the actual hook-expanded file set
- `test/git/scoped-commit.test.mjs:62` ScopedCommit refuses a changed baseline and a foreign merge without staging
- `test/git/scoped-commit.test.mjs:133` rejecting hook restores a producer move, binary bytes, modes, symlinks and the index
- `test/git/scoped-commit.test.mjs:167` ScopedCommit refuses invalid requests, post-preflight staging and replay of a rejected att
- `test/git/scoped-commit.test.mjs:188` baseline-dirty paths changed by the producer are excluded with an explicit receipt report
- `test/git/scoped-commit.test.mjs:197` literal path "control\\nname" commits and replays losslessly
- `test/git/scoped-commit.test.mjs:197` literal path "control\\tname" commits and replays losslessly
- `test/git/scoped-commit.test.mjs:197` literal path "literal*star" commits and replays losslessly
- `test/git/scoped-commit.test.mjs:210` post-commit compaction failure returns the landed receipt with a warning
- `test/git/scoped-commit.test.mjs:228` rejected hooks restore clean permission bits and leave skip-worktree paths alone
- `test/git/scoped-commit.test.mjs:242` a clean-path restore failure still restores producer bytes on independent paths
- `test/git/scoped-commit.test.mjs:274` ScopedCommit refreshes config between calls on the same port
- `test/git/scoped-commit.test.mjs:285` ScopedCommit fences post-hook config changes on rejection
- `test/git/scoped-commit.test.mjs:285` ScopedCommit fences post-hook config changes on success
- `test/git/scoped-commit.test.mjs:308` ScopedCommit refuses post-hook promisor changes on rejection
- `test/git/scoped-commit.test.mjs:308` ScopedCommit refuses post-hook promisor changes on success
- `test/git/sync.test.mjs:25` Sync creates a clean exact two-parent merge and no resolver grant
- `test/git/sync.test.mjs:37` Sync abort preserves resolver bytes and only closes its own merge
- `test/git/sync.test.mjs:48` Sync refuses foreign staged resolver paths and retains their bytes
- `test/git/sync.test.mjs:58` Sync preserves a rejecting hook cause and never reports its open merge as not started
- `test/git/sync.test.mjs:74` a recreated worktree does not inherit a rejected Sync from the dead checkout
- `test/git/sync.test.mjs:95` Sync abort restores pre-merge permission bits on clean merged paths
- `test/git/sync.test.mjs:106` Sync preparation leaves the source tip unchanged until consumer verification finishes
- `test/git/worktree-recovery.test.mjs:11` read-only worktree diagnostics preserve foreign missing and partial registrations
- `test/git/worktree-recovery.test.mjs:29` git status reports foreign admin files and preserves ignored provisioned directories as ad
- `test/git/worktree.test.mjs:9` Worktree create, move, guarded remove (files)
- `test/git/worktree.test.mjs:9` Worktree create, move, guarded remove (reftable)
- `test/git/worktree.test.mjs:38` Worktree create strips tracked worker state without touching main state
- `test/git/worktree.test.mjs:42` Worktree remove preserves a live cwd
- `test/git/worktree.test.mjs:47` detached sessions allocate unique mkdtemp paths and validate the session id
- `test/git/worktree.test.mjs:57` established worktree operation ids return without repeating effects and bind all inputs
- `test/git/worktree.test.mjs:70` Worktree custody requires the actual holder
- `test/git/worktree.test.mjs:83` stripped tracked state is clean for removal and reappearing worker state is preserved
- `test/git/worktree.test.mjs:99` main checkout allocation supports .claude/worktrees and rejects admin or linked nesting
- `test/git/worktree.test.mjs:111` locked worktrees and submodules refuse before attempting removal or relocation
- `test/git/worktree.test.mjs:128` detached undelivered tip requires a surviving non-fgos ref
- `test/git/worktree.test.mjs:183` plain worktree with tracked .fgos preserves modifications
- `test/git/worktree.test.mjs:183` plain worktree with tracked .fgos removes cleanly
- `test/git/worktree.test.mjs:198` a skip-worktree path Git wrote back byte for byte is not worker state and removes with the
- `test/git/worktree.test.mjs:208` a skip-worktree path whose bytes differ from the index is worker state and is preserved
- `test/git/worktree.test.mjs:222` a skip-worktree path with identical bytes but a symlink to an identical file is preserved
- `test/git/worktree.test.mjs:222` a skip-worktree path with identical bytes but an executable bit the index does not record 
- `test/runner/worktree-ports.test.mjs:11` Worktree uses borrowed admin authority and Inspect returns checkout and branch facts
- `test/runner/worktree-ports.test.mjs:31` SafeRestore binds a stale checkout baseline and reapplies only its actual staged delta
- `test/runner/worktree-ports.test.mjs:62` SafeRestore retry keeps its snapshot before discarding local bytes and returning to an anc
- `test/runner/worktree-ports.test.mjs:88` SafeRestore retains a detached session HEAD through cleanup and dirty baselines refuse bef
- `test/runner/worktree-ports.test.mjs:120` Worktree creation preserves branch reservations hidden by detached rebase and bisect HEADs
- `test/scripts/install-git-hooks.test.mjs:37` installGitHooks sets core.hooksPath to this repo root's absolute .githooks path inside a r
- `test/scripts/install-git-hooks.test.mjs:68` installGitHooks is idempotent -- running it twice does not throw and leaves the same confi
- `test/scripts/install-git-hooks.test.mjs:82` installGitHooks returns { wired: true, skippedExisting: null } on a fresh repo, { wired: f
- `test/scripts/install-git-hooks.test.mjs:108` installGitHooks treats a pre-existing absolute core.hooksPath resolving to repoRoot/.githo
- `test/scripts/install-git-hooks.test.mjs:139` CLI: running install-git-hooks.mjs inside a fresh temp git clone sets core.hooksPath to th

## git-wal + event-store

- `test/rust-host/closing-block.test.mjs:85` init ends on Ready and one runnable next step, exits 0 and completes the transaction when doctor is ok; a clean doctor ends the tail after init and on
- `test/rust-host/closing-block.test.mjs:117` a doctor that still names a fix runs doctor --fix and a second doctor before the closing block
- `test/rust-host/closing-block.test.mjs:136` init lists each failing check with its fix, exits 2 (precondition) and marks the transacti

## lock-driver

- `test/cli/fgos-lock-fence.test.mjs:32` main-checkout-reset while another process holds main: refuses with the lock and the holder pid, touches no file
- `test/git/safe-restore.test.mjs:10` SafeRestore preserves binary, staged/unstaged, untracked, symlink and mode state under mai
- `test/git/safe-restore.test.mjs:10` SafeRestore preserves binary, staged/unstaged, untracked, symlink and mode state under pro
- `test/rust-host/fgctl-upgrade.test.mjs:720` holder-lock gate: a git that leaves a background gc while it borrows a lock passes upgrade and repair, and the escaped gc is ended with nothing left h
- `test/scripts/full-suite-queue.test.mjs:125` a second run waits on a live holder, announcing its pid once; the holder SIGKILLed lets it in within one poll, and the holder's own child never kept t

## process scan (phase 2)

- `test/helpers/process-tmp-root.test.mjs:11` waitForSealChildrenOf returns only after a detached sync child running from the directory has ended
- `test/helpers/process-tmp-root.test.mjs:26` waitForSealChildrenOf also waits for a detached sync child whose state root is inside the directory but whose argv is outside it
- `test/rust-host/dev-host.test.mjs:177` concurrent dev consumers with distinct Cargo targets keep independent verified artifacts
- `test/scripts/run-tests.test.mjs:892` a run fails when a process it started still runs in its temp dir, names it and stops it
- `test/scripts/run-tests.test.mjs:919` a run fails when a stray cannot be stopped, and names the process with a next step
- `test/scripts/run-tests.test.mjs:1045` a test process waits at exit for a detached seal child that names its private root or a watched fixture dir
- `test/scripts/run-tests.test.mjs:1704` a gate killed by SIGHUP still removes its own run dirs and stops the processes running in them, and leaves another live run's dirs alone
- `test/scripts/run-tests.test.mjs:1704` a gate killed by SIGINT still removes its own run dirs and stops the processes running in them, and leaves another live run's dirs alone
- `test/scripts/run-tests.test.mjs:1704` a gate killed by SIGTERM still removes its own run dirs and stops the processes running in them, and leaves another live run's dirs alone
