# Evidence read on fg-server by the lead, 2026-12-26

Input for the report of phase 1. Every item was read from the main checkout on `fg-server` (`fg-server-sqs7es`);
nothing there was changed. The script's own output is `measure-fg-server.txt` beside this file.

## The land of 326eaa4931

- Two attempts are recorded for `fix/p-7t2jdbzscj-trust-main-checkout` (`.fgos/observe/records/`, UTC):
  11:29:48 to 11:36:00 `merge-consent-missing`; 11:39:46 to 11:45:54 `landed`. Neither is `iron-law-unacknowledged`.
- No ticket and no transcript of those two calls was found, so the release that ran them is not known.
- Install records (`~/.local/state/fgos/installs/act_*.json`, UTC): the last activation before the land is
  `sha256:a664b01babab`, 2026-12-18T12:52:54Z, status `ready-degraded`, and its binary HOLDS the refusal code. The
  script lists only `complete` activations, so it does not print this one. The first release without the code is
  `sha256:e27d4d642cb7`, 2026-12-20T04:14:16Z, after the window closed.
- A dev-host build (`.fgos/runtime/dev-host/run-MgRFVR/fgos`, now gone) ran two lands later the same day, 15:18Z and
  15:19Z, so an installed release is not the only host that could have run it.
- In the old code (`git show f3be42cb96:apps/fgos/src/wiring/human_gate.rs`, `land_consent`) the Iron Law is checked
  before merge consent. The first attempt reached merge consent, so the Iron Law had already let it pass.
- The old code applied the law only to a class with `ironLaw: true`. The project config had that key at `f3be42cb96`
  and no longer at `bf94bbff0a` or `326eaa4931`; the shipped defaults (`core/config-standard/riskPaths.yaml` at
  `f3be42cb96`) set it false everywhere. So an old binary reading the project config of that day would have had no class
  to apply it to. This is a likely explanation, not a recorded one: a typed `--acknowledge-iron-law` or a dev-host build
  without the code would leave the same records.

What follows: the only class commit of the window was not refused, but it does NOT show a release without the refusal
code letting such a change through.

## Lands after the window that do show it

Class-touching branch lands on this machine whose attempt start matches a head ticket, exit 0, by a release whose binary
does not hold the code:

| commit | branch | attempt (UTC) | ticket under `.fgos/runtime/head-tickets/` | release |
|---|---|---|---|---|
| `d846bde21f` | `261222-1138-value-facts-intake-discover/plan` | 2026-12-23T00:58:19Z | `c-600627-1797987493653.json` | `sha256:eb6435b106e8` |
| `f550e5d586` | `261222-1138-value-facts-intake-discover/plan` | 2026-12-23T06:53:22Z | `c-667496-1798008799211.json` | `sha256:fd30f3e1731a` |
| `b43b69343e` | `free-agent-slots-per-machine/p09c` | 2026-12-24T15:32:59Z | `c-60490-1798126374690.json` | `sha256:af1243eee745` |

They lie outside the 80 commits and do not change its counts. No attempt recorded here at any time has the outcome
`iron-law-unacknowledged`.

## The two `unplaced` files

Both only quote the code; neither is an answer to a `fgos land` call.

- `head-shaper-ds-k5lg2ryalf-1/.../ab797734-....jsonl`: 2026-12-24, an owner question's text, the human-gate spec and
  D-ADR0096.
- `head-supervisor-forgent-301/.../c9904010-....jsonl`: 2026-12-26, the text of this plan.
