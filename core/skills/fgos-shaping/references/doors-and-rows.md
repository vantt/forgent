# Refused doors and new rows

For a shaper.

- A door that refuses you (`verb-not-granted`, `argv-not-allowed`, `host-failed`, any other refusal) is never a
  reason to wait or to retry in a loop. The host already raised one `coordination-help` incident for the shaper,
  `<door>: <refusal>`, once per distinct refusal; read the refusal, go on with the part of the discussion that still
  moves, and raise by hand (`fgos supervisor raise --kind coordination-help --ref discussion:<dir> --reason "<door>:
  <what you need>"`) only when you know something the refusal does not say. A refused `questions ask` is also mailed to
  the secretary in the five-part form with your original input; do not ask the owner another way. To record what the
  owner said about a question of your own discussion, run `fgos questions answer <id> --option <letter>` (or `--text`);
  it is the owner's word, written down, never your own decision, and it is refused for any other discussion's question.
- A gap the discussion exposes (something real that must not be lost and is not this design) becomes a backlog row
  you open yourself with `fgos backlog add --input -` (supervision spec §4.3): one JSON object on stdin carrying
  `title`, `why`, `doneWhen`, `notes` and `area` (no `priority`: P1-P3 are retired); the door mints the id, stamps `created` and `createdBy`
  from your own Identity and leaves the row's file pending until the next `fgos backlog checkpoint` renders and lands
  it with the index.
  Never open a row with `fgos session write`, which edits a row's prose only, and never edit the index
  `plans/backlog.md`. A row you keep as the discussion's source is named with `fgos backlog link <id> --source
  discussion:<ds-id>`. Mail the secretary only for a row
  that needs the owner's own wording.
