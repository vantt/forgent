# Short record holds

- Checkpoint and reverse-loaded session write: hold `work-item-checkpoint` for the run; take `work-item-record` only
  to freeze the stream, pending files and widens, and once per deferred store write at settle.
- A deferred write whose fields moved since the freeze is not replayed; its target keeps no render record.
- Claim verbs and claim-ending `set`: hold `work-item-effect--<artifact>`; drop the record lock around every ref or
  presence call.
- `backlog add`: hold `work-item-effect--add` over search and record; the record lock only for the record step.
- `supervisor widen --withdraw`: hold `work-item-checkpoint` so it cannot answer success while a checkpoint lands.
