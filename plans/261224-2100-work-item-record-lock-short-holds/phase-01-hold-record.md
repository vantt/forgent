# Hold record in the lock port

A registry row with `recordHolds` makes `LockScope` write `<lock>.holder.json` (pid, verb, since) on acquire and
append `{verb, pid, at, heldMs}` to `<lock>.holds.jsonl` (rotated once at 1 MiB) before it releases. A busy refusal
reads the holder record. Two new rows: `work-item-checkpoint` (rank 25) and `work-item-effect--<key>` (rank 56).
