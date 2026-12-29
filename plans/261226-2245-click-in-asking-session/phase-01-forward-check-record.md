# Forward, check, record

The questions hook of a confined head sends `questions click { id, selected }` over its request socket. The host route
takes the asker from the envelope, checks the head's transcript for the prompt, and records through
`answer_from_tool_result`. Proof: the acceptance criteria 1 to 3 of [plan.md](plan.md).

Found while building: while the `PostToolUse` hook runs, the transcript holds the prompt and not its result (tried with
`claude -p` and a Bash tool), so the check is on the prompt.
