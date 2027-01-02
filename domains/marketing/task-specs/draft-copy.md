# task-spec: draft-copy

domain: marketing | role: producer | reason: write

## Input
- The brief and its claim table; the brand record.
- For a derived piece, the original named by `source_piece`.

## Output
- The complete copy in the report, ready to publish as it stands, with `source_piece` (`none` or the path).
- For each claim in the copy, its row in the claim table. No claim outside the table.
- A derived piece keeps every condition of each claim it carries over, and adds no claim its original does not make.

## Gates
- The reviewer checks: the brief is met (audience, message, call to action, format), claims match the table and keep
  their conditions, nothing invented. Each finding quotes the words and says what would fix it; a blocking fault is
  kept apart from advice.

## Verify-template
- N/A.
