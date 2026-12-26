# Phase 1: Correct the section "Lock refusals"

Capability: code:implement

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.
- `core/skills/_shared/head-doors.md`, section "Lock refusals".
- `fgos workflow show coding/fix-fast` and `domains/coding/skills/fgos-coding-delivering/references/fast-lane.md`.

## Files

- `core/skills/_shared/head-doors.md`
- `.agents/skills/_shared/head-doors.md` and `plugins/fgOS/skills/_shared/head-doors.md`: generated, never edited by hand
- `changelog.d/261226-1303-lock-refusal-wait-text.md` (new)
- `plans/261226-1303-lock-refusal-wait-text/**`

The footprint already names every path, so no widen is needed.

## Steps

1. In the section, replace the text about `lock-busy` with the text below. Keep the `lock-unavailable` sentence and the
   closing "Neither is ever an owner question."

   ```markdown
   A `lock-busy` refusal means the request is waiting on its ticket, not broken: read it with
   `fgos request result <id> --wait 110` (one read waits at most 110 seconds), or retry the same argv. The wait for the
   lock ends at the 15-minute ceiling `BUSY_CEILING_MS`. A `land` ticket mails you when it settles, so you may end your
   turn. A busy `session write` or `questions answer` ticket sends no mail: read it again until it settles.
   ```

2. Run `npm run build:skills`.
3. Add the changelog fragment, one `- Fixed:` bullet: the shared text on lock refusals gives heads the 110-second wait and
   says which tickets mail them.
4. Commit with `fgos session save`, then get the one review of the fast lane. Its brief asks the reviewer to check each
   sentence of the section against the code named in Facts.
5. Run the pre-land verification without its closing gate, land, and set the phase and the plan `done`, as the fast-lane
   reference says.

## Verify

```bash
! git grep -n -e "--wait 50" -- core domains
npm run build:skills && git diff --exit-code
fgos coding verify --base origin/main
```

Pass: the first prints nothing, the second leaves the committed tree unchanged, the third is green. The third includes the
affected tests (`fgos coding test run`).

## Rollback

Revert the land commit and rerun `npm run build:skills`.
