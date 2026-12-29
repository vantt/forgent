# The split node failure line is covered

Before this change could land, a reproduced case had to be answered: node writes a failure line and its block as separate chunks, so another process on the same stream can split them, and the echo rule then drops a real failure. The owner decided on 2026-12-29 to close it before landing. The plan text is unchanged; this note supersedes its "rare case built by hand" wording.

What covers it now, as written for the plan risk row:

**and** the next line, trimmed (node indents it), is not `---`. The names are read line by line, and `has_unnamed_failure` shares that reading to count them against node's summaries (see the risks).
| A real failure inside cargo output loses its name because another writer put a line between it and its `---` (node writes the two separately), the line was cut, or its runner prints no block. Reproduced with real node and cargo output writing one log: 3 of 11 failures lost. The name is still lost, but under node it can no longer read as trunk red: `has_unnamed_failure` answers true when node's `# fail` and `# cancelled` summaries count more failures than were named (all runs in the log together, suites not counted), so the red is incomplete and counts against the branch. Still open: a runner that prints no such summary; a surplus of named lines (a child run's blocks echoed without its summary) that offsets the lost one | low | the owning test `a_not_ok_line_lost_from_its_block_...`; a replay of 205 kept logs with a red node summary on fg-server2 flags only the recorded interleaved log by this rule |
