# Event store real-forge probe (spec section 23.2 item 5)

Row: p-ban7xykmtf. Run by lead:SUPERVISOR on fg-server2, 2026-12-04 12:25 (Asia/Saigon), on owner order (confirmed in chat, option A: run, then delete the probe ref).

## Verdict

PASS. An event appended in clone A was pushed by the host's `fgos events sync` to the real forge, and a fresh clone B with no shared state fetched it and read it back.

## Run

- Command: `scripts/event-store/forge-probe.sh https://github.com/vantt/forgent`, from the main checkout at 4919f192d7, with the activated host installation and the git credentials of the host user.
- Forge ref pushed: `refs/fgos/events/forge-probe-mx8jitib`, tip `1cddb01f70a4e12e1b81d369dbc0edfca36012ad` as served to clone B.
- Result line:

```json
{"forgeRef":"refs/fgos/events/forge-probe-mx8jitib","remoteTip":"1cddb01f70a4e12e1b81d369dbc0edfca36012ad","pushWarnings":["event-store-legacy-mismatch: legacy ref does not match tracked fence"],"fetchWarnings":["event-store-legacy-mismatch: legacy ref does not match tracked fence"],"freshCloneReadsEvent":true,"verdict":"PASS"}
```

- Exit code 0.

## Cleanup

The probe ref was deleted right after the run (`git push <forge> :refs/fgos/events/forge-probe-mx8jitib`); `git ls-remote` shows no `refs/fgos/events/forge-probe-*` ref left. No branch or other ref was written.

## Note

Both syncs warned `event-store-legacy-mismatch: legacy ref does not match tracked fence`. The probe clones are fresh repositories with no legacy event files, so the warning comes from the fence check on an empty legacy side, not from the probe event. It did not affect the verdict; whether the warning should fire on a fresh repository belongs to the event-store owner.
