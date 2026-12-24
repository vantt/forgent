# Orient — full mechanics

The full detail behind SKILL.md's Step 1.

Read the item's facts with `fgos backlog show <id>` (title, relations,
status, and the version to pass as `--base` at hand-back), then the plan that carries the work (`plans/<dir>/`, the one
whose `source:` names the row), its phase file, and the discussion it names as source (its decisions table is the only
record of what is locked). The phase file holds the verify command, the directive and the files to read first. When the
plan leaves no doubt about a detail, do not manufacture ceremony it does not need.

## Entry without a caller

There is no item claim: the claim is on the plan that carries the work.
If this session was not handed the item by its caller (the plan's lead or
the Workflow run) — for example, a session driving stage by stage by hand
straight after `fgos-coding-validating` — read the plan's holder with
`fgos backlog show plan:<dir>`. When another holder has it, stop and say
so; when nobody does, take it with
`fgos backlog claim plan:<dir> --holder <role>` before Implementing, and
give it up with `--release --reason "<why>"` when you stop.
