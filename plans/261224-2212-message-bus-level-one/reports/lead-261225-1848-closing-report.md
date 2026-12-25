# Closing report: message-bus level 1

All 12 phases are on main and in the release activated on fg-server2 on 2026-12-25.

## Evidence

- Criteria 1-10: the tests each criterion names, in the full affected run before land; the message-bus workflow is
  green on Linux, macOS and Windows. Criterion 6 review: `reports/key-check-review.md`, no open finding.
- Criterion 1 as the owner decided on 2026-12-25: judged on a release build and from the hand-off to the bus
  (median 582 ms, p99 1213 ms). From `send` with `bodyRef` on it takes about 5 s: `p-5cjrus36wg`.

## Found after land

- `fgos` did not build for Windows (a Unix-only spawn call); fixed. The message-bus workflow does not build `fgos`
  on Windows, so only the release build shows such an error.
- First live try, fg-server2 to fg-server: the link is up and status arrives, but 10 mails to a shell session got
  no answer over the link. Cause not known; the receiver logs it on its own machine. Criterion 11 is not met.

## Follow-ups

- Criterion 11 (live proof): `p-67622caw26`, owner supervisor.
- Criterion 12 (debt), idle memory with one peer and the suite baseline: `p-pkq24kmhxj`.
