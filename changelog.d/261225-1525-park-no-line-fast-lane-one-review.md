### Changed

- A parked plan phase no longer needs a `Parked:` line in its phase file, and nothing is landed for a park: the reason
  and lifter given to `fgos backlog set ... --status parked --reason --lifts` are the only ones read. A park written
  only in a file is shown without reason or lifter.
- A `lane: fast` plan is reviewed once, by the review seat of its `reviewed` unit; a separate `code-reviewer` review
  runs only for a part of the diff that seat did not judge.
