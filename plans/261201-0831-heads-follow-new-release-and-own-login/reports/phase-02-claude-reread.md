# Phase 2 report: does the Claude CLI re-read `.credentials.json` during a session?

## Verdict: yes, it re-reads. The keeper's `login` rotation is not wired (criterion 5).

The Claude CLI opens and stat-checks `.credentials.json` many times inside one process, including after its first
API request, and it rewrites the file itself (temp file, then rename) after a refresh attempt. A login the host
pushes into a home is therefore picked up by the running session on its next read; no rotation is needed to apply it.

## Measurement

Taken by the lead on 2026-12-01 08:46 (Asia/Saigon), Claude Code 2.1.333. The phase's unit could not take it (its
sandbox refused the scratch directory and the strace run).

- Home: a private, empty `CLAUDE_CONFIG_DIR` (mode 0700) in the lead's scratch directory, holding a synthetic login
  with dummy tokens and `expiresAt` eight hours ahead. No real login was copied or used: the shared store login
  (`~/.claude/.credentials.json`) had an expired access token, and a session on a copy of it would have spent the
  shared refresh token.
- Command: `env -u ANTHROPIC_API_KEY -u CLAUDE_CODE_OAUTH_TOKEN CLAUDE_CONFIG_DIR=$H strace -f -tt -e
  trace=openat,stat,statx,newfstatat,rename,renameat2 -o $H/trace.txt claude -p "say hi" --max-turns 1`.
- Outcome of the run: exit 1, `Failed to authenticate: OAuth session expired and could not be refreshed` (the dummy
  access token was rejected, the CLI tried a refresh with the dummy refresh token and failed; nothing real was spent).

Counts from the trace, for the path `$H/.credentials.json` only:

| Syscall | Count | Window |
|---|---|---|
| `openat` read-only | 37 | 08:46:29.861 to 08:46:31.539 (one process lifetime, 1.7 s) |
| `openat` write (`O_CREAT|O_EXCL`, the temp file beside it) | 1 | after the failed refresh |
| `rename` onto `.credentials.json` | 1 | 08:46:31.204 |
| `statx` | 31 after the first request | 08:46:30.33 onward |

After the first request (from 08:46:30.33 on) the CLI still made 18 read opens and 31 `statx` calls on the file. The
CLI reads the login on demand and checks the file's metadata rather than holding the start-up copy for the session.

## Limits of this proof

- The run had one request that failed authentication. A longer session with a valid token, where the file is
  replaced between two successful requests, would prove the same point end to end; it needs a real login, and using
  one here would spend the shared refresh token. If the live check (criterion 8) shows a head that keeps a stale
  token after a push, the `login` rotation the plan names is the fallback.
- The CLI attempted a refresh on a 401 although `expiresAt` was eight hours away. So a head's CLI refreshes on any
  rejected access token, not only near expiry. Renewing ahead of expiry keeps the CLI from refreshing on its own in
  the normal case; it cannot stop a refresh after a server-side rejection.
- The CLI writes the home copy itself when it refreshes. Nothing moves from a home back to the store (agent-confinement
  spec §13.2), unchanged by this plan.

## Findings from the phase unit, for the keeper phase

- Provider and account are already in the write-back target the host stores in each home's finalization descriptor,
  and `AttemptHomeRecords` (`confinement/cleanup/live_seats.rs`) already returns the live homes of one store from it.
  The push reuses that port (`LiveSeatHomes`).
- `refresh_ahead` already pushes a freshly renewed store login into live homes that share the old refresh token. The
  new `refresh_and_push` also covers a store that was renewed earlier, or by another path, and is newer than a home.
- The 2026-11-24 22:02 renewal log (criterion 7) was not searched in phase 2.
