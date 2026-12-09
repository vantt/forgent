# Two-peer spike (phase 4, steps 1 and 2)

Run 2026-12-08 ~23:35 +07 inside the confined supervisor head `supervisor-live-after-rc` on fg-server. Claude Code
2.1.339, bubblewrap 0.11.1. Not landed; `integration.md` and backlog rows untouched, as the owner ordered.

**Result: the end-to-end run could not be done from this head. Both variants are BLOCKED; no LIVE result exists.** The
verdict stays CODE + REPRO from `plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md`.

## Variants

| Variant | Expected (spike report) | Observed | Verdict |
|---|---|---|---|
| Step 1 stand-in: `bwrap --ro-bind / / --proc /proc --unshare-pid sh -c '…kill -0 <host pid>…'` | inner pid small, `kill -0` of a host pid gives ESRCH | **bwrap exit 1**: `No permissions to create a new namespace, likely because the kernel does not allow non-privileged user namespaces`. Nothing ran inside. | Not measured (blocked). |
| Step 2, B under `bwrap … --unshare-pid` | B's ListAgents shows A absent or dead; SendMessage to A refused (`wrong-endpoint` / `endpoint-unverifiable` / `unreachable-namespace`); B's record has an in-namespace `pid` and a different `pidDomain` | **Not run.** Two blockers: (1) the same bwrap refusal, as nested bwrap cannot create a user namespace from inside this cage; (2) `CLAUDE_CONFIG_DIR=$T/a claude auth status` answers `loggedIn: false`, `authMethod: none` (no `ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_AUTH_TOKEN` in the env). Credentials were not copied, per the owner's order. | Stays CODE + REPRO. |
| Step 2, B under `bwrap` without `--unshare-pid` | ListAgents and SendMessage work both ways | **Not run**, same two blockers: bwrap needs a user namespace even without `--unshare-pid`, and the temp config dir has no login. | Stays CODE. |
| Step 3: `strings $(readlink -f $(command -v claude)) \| grep -c unreachable-namespace` | count > 0 on 2.1.337 | **4** on 2.1.339. The version moved past 2.1.337 and the `unreachable-namespace` refusal is still in the bundle. The `ie` liveness function was not re-read. | CODE: no sign the check was relaxed. |

## Why bwrap is refused here (LIVE)

- This head already runs in its own user namespace (`/proc/self/ns/user` = `[4026534354]`) but in the host pid
  namespace (`/proc/self/ns/pid` = `[4026531836]`, the same inode the spike report gives for the host). That is the
  current host-pid-space exception for peers-granted heads, measured live.
- `kernel.apparmor_restrict_unprivileged_userns = 1` and `kernel.unprivileged_userns_clone = 1`. From inside the cage
  the nested bwrap is not allowed a new user namespace, so a peers spike cannot be driven from a confined head.

To get a LIVE result the spike has to run from an unconfined host shell (for example `lead:SUPERVISOR` or the owner's
terminal) with a Claude login usable inside `CLAUDE_CONFIG_DIR=$T/a` and `$T/b`. A login in a throwaway config dir needs
either an interactive `/login` there or a token env var. That is an owner choice, because it spends a live account.

## Safety checks

- `ls ~/.claude/sessions` before and after: 12 entries, identical listing (`diff` empty).
- Temp dir `/tmp/tmp.qAsm0R0HC7` (made by `mktemp -d`, held only `a/.claude.json`, `a/backups`, empty `b` and `run`)
  removed by that exact path; `ls` confirms it is gone.
- The host placeholder process started for step 1 (`tail -f /dev/null`, pid 1283854) was killed.

## p-oqs75qwyco

**Stays open.** Its Done-when (a peers-granted head under `--unshare-pid` lists peers alive and SendMessage arrives both
ways) is not met: the CODE evidence (pid checks by `kill(2)`/SO_PEERCRED, `unreachable-namespace` still present in
2.1.339) says it still fails, and this run produced no LIVE result against it.

## Attempt on the host with the two real logins (2026-12-09 08:55, not a valid result)

A ran on the host with `CLAUDE_CONFIG_DIR=~/.fgos/private/claude-vantt`, B under `bwrap … --unshare-pid` with
`CLAUDE_CONFIG_DIR=~/.fgos/private/claude-tetcu`, shared temp `XDG_RUNTIME_DIR`. B's ListAgents returned four sessions of
the claude-tetcu registry (the owner's own live sessions), never A, because the two config dirs have separate `sessions`
directories. So the run did not isolate the pair, and A's absence says nothing about `--unshare-pid`. Worse, B's
SendMessage ("spike ping from B") was delivered to a real session of the owner (forgent-71). The run was stopped after
this variant; the without-`--unshare-pid` variant was not run. Both tmux sessions were killed and the temp dir removed.
A valid run needs one throwaway `CLAUDE_CONFIG_DIR` pair that is logged in (interactive `/login` in each); `p-oqs75qwyco`
stays open.
