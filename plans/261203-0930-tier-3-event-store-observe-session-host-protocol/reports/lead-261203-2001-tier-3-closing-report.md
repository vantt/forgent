# Tier 3 closing report (plan 261203-0930)

**Outcome.** Every phase (1-11) is done. The full gate is green on the merged tree: `fgos release check` ticket
`c-21916-1796300065412` at main `c5e16e68e8` (tier 2's last land included) ran `npm test` and `cargo test --workspace`,
both exit 0. Twelve of the seventeen source rows are closed with their commits; five stay open with a named reason.

## Criteria walk

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | met | `rg -n 'message\.contains' apps/fgos/src/wiring/events.rs` finds nothing; typed cause, sweep and throttle tests landed in `1c10f77b43` and `f579f10b8c`; gate green |
| 2 | core | met | masking at append and friction redaction landed in `a782fd1fb0`; `.gitignore:12` lists `.fgos/observe/records/`; gate green |
| 3 | core | met | `rg` finds `"cases"`/`"snapshots"` only as the migrate readers' legacy store names and as output keys in `metrics_cli/case.rs`, no shard writer; no case or snapshot contract left in `packages/observe/contracts/`; landed `21e8da56f9` |
| 4 | core | met for `metrics runs`; `metrics discussions` not a preset | owner answer q-bn2kcga2px (A): runs-only preset, landed `30b22849ff`; the query engine cannot yet express discussions, so row p-aq4i5usrzn stays open for it |
| 5 | core | met | `packages/questions/rust/Cargo.toml` `[dependencies]` lists none of the five crates (`fgos-git` and `fgos-event-store` are dev-dependencies for the real-store test only); landed `f4f6ac58e6`; gate green |
| 6 | core | met with a version deviation | no head runs Claude 2.1.333; phase 6 pinned the version in use, 2.1.334, with live-captured fixtures and kept 2.1.332 accepted (`adapters.v1.json` lists both); 2.1.333 is refused as unknown. Not-ready reason and ellipsis vector are in `terminal_vectors.rs`; landed `2692fc0206`, `3bb09c1328` |
| 7 | debt-ok | named debt | no live proof ran: a lead cannot start heads, and no throwaway Claude head or codex seat was offered on fg-server2. Open: `session type` and `mailbox --wake` into an idle 2.1.334 head; codex-hook-trust `fgos run --provider openai` through `codex-herdr-bwrap` and `codex-cli-bwrap`; herdr `send-text` over a draft |
| 8 | core | met | `test/session-host/head-plan.test.mjs` unique-prefix proofs landed in `917c8c02d1`; gate green |
| 9 | core | met | the three event-store Node files import no `node:fs` or `node:child_process` (`rg` empty); landed `a0118819be`; gate green |
| 10 | core | met | lock-busy ticket for `questions answer` and the table port of `head-grants.mjs` landed in `c7afe4d209`; the lock-timeout test fix in `26e2dee9ed`; gate green |
| 11 | core | met | held exceptions removed, four components `live`, five spec lines rewritten, `T3-event` names seven, views re-rendered; landed `fbd494f371`; architecture test green in the gate |
| 12 | core | met | gate green as above; row dispositions below |

## Source rows

Closed (`status: done`; the supervisor sets the status with `fgos session write`, since a unit cannot write `plans/backlog/` rows; the lead asked in a coordination-help event):

- p-uys2d2jgrm, p-pn4q63tcf5, p-duxnm52lzh: `1c10f77b43`, `f579f10b8c` (phase 1)
- p-nykfevjxqf, p-slkn4zybwm: `a782fd1fb0` (phase 2)
- p-o4uzgelsb5, p-6aljlkph2p: `21e8da56f9` (phase 3)
- p-lbmjxsrhaq, p-zvc3iilh5w: `2692fc0206`, `3bb09c1328` (phase 6)
- p-ugfaio2ovf: `917c8c02d1` (phase 7)
- p-mt5ckaxxjk: `a0118819be`, `fbd494f371` (phases 8, 10)
- p-nhbmjkc4nu: `c7afe4d209`, `26e2dee9ed` (phases 9, 11)

Open, with reason:

- p-aq4i5usrzn: `metrics discussions` is not yet a query preset (owner answer q-bn2kcga2px A, runs-only).
- p-ljatpf2sfr: its Done-when needs a live pane proof; the version in use is now 2.1.334 and no live proof ran (criterion 7 debt).
- p-s3wbwcczts: closes only with its live codex pass, which did not run (criterion 7 debt).
- p-fgnwt6jtns: the herdr `send-text` capture over a draft was not possible; the session-host spec records it as unmeasured.
- p-lbjm77jek7: `head-grants.mjs` needs no held value now; the launcher-ring exception of the four `head-*.mjs` files stays for p-kkkgpg6dzc.

## Handed on

- p-3sy6timboa's design gap: to the secretary.
- For the owner to pick, each with its reason and benefit in its row: p-7voq66pfrn, p-ufv3u65p3s, p-6ock5utzfd,
  p-a6uqmeqbvs, p-opi2umm5iy, p-wyxefmikmt, p-mqxnwwhnf4.
- p-hmgeirtvfb waits on a banner capture.
- Event-store §23.2 items still open, rows opened in phase 10: p-ban7xykmtf, p-bjxsvxtrhk, p-4cwsrjwf5f, p-ychq22hffn.

## Named debt and notes

- Criterion 7 live proofs (above).
- Writer-side sweep race found in phase 1: a sweep can delete a live sync or seal temp.
- The secretary skill does not mention the lock-busy ticket that `questions answer` can now return.
- Masking short declared secret values (for example `dev`) would rewrite every matching substring of stored events; a
  minimum length is a design choice for the secretary or owner.
- Snapshots migrated without a case get the subject id `legacy`.
- Query engine: the window-bound fix has no engine-layer test; `SourceReads::read` clones cached records per call; a
  harness window given as a bare date drops a run stamped exactly at that midnight.
- The event-store spec body (§§20-22) still describes the removed `fgos events migrate`; row p-bjxsvxtrhk owns it.
- `head-grants.mjs` falls to session-host's default `infra` though it is pure; the observe friction owns line
  (`.fgos/observe/friction/`) looks stale.
- A backlog row opened in phase 10 cited D-ADR0055 without a gloss and reddened main's citation-drift test until the
  supervisor glossed it (`7b9822442d`, `0d5c161bed`).

## Tier 3 against the "stable and done" list (ds-mqxkeqf44j §6)

- Every scanned item has a disposition: yes (closed, open with reason, or handed on above).
- No plan of the tier runs without a live lead: this plan's lead is live until it sets the plan `done`.
- No unowned unmerged branch: the phase branches p01-p11c are this plan's; their content is on main. The supervisor
  removes the superseded worktrees (-p03, -p04, -p04b, -p05, -p06, -p07, -p08, -p10, -p11c).
- Owning tests pass on main: yes, full gate green at `c5e16e68e8`.
- Doctor rows clean: not certified. `fgos doctor` from the lead's sandbox reports fails (`bwrap-available`,
  `lock-kernel-semantics`, `mailbox-sync-timer`, `watcher-timer`, `work-step-vocabulary`, `config-global-permissions`,
  `gateway-token-configured`) that the sandbox may cause; the supervisor checks doctor from the host.
- Component-authority gate: the architecture test passed in the gate; `fgos authority render --check` was clean on the
  phase 10 tip.
- Real-work items done or accepted debt: done except the five open rows above; criterion 7 is `debt-ok`.
