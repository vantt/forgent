# Captures for phase 6 (supervisor, 2026-12-03 10:45 +07)

Taken with `fgos session read head:<name> --json` (field `text`), saved verbatim.

| File | Shows | Claude version |
|------|-------|----------------|
| claude-idle-head-planner-ds-mqxkeqf44j.txt | idle head, empty composer (opus) | 2.1.334, inferred |
| claude-idle-head-secretary-miu.txt | idle head, empty composer (sonnet) | 2.1.334, inferred |

Version: no live head runs 2.1.333. Both heads started on 2026-12-02 at about 18:11 +07, after
`~/.local/share/claude/versions/2.1.334` was installed at 17:07 +07 that day. The supervisor's
confinement refuses reading `/proc/<pid>/exe` (pids 1028930 and 723286), so the version is
inferred from those times, not read from the process.

Not captured:
- (b) a multi-line composer draft cut off with an ellipsis: no live head shows one, and the
  supervisor may type only into a session that an open stuck event names, so it cannot stage one.
- (c) herdr send-text over a draft: no throwaway head is live.
