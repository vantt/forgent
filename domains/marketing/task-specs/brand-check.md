# task-spec: brand-check

domain: marketing | role: reviewer | reason: review | agent: brand-guardian

## Input
- The drafted copy and the brief; the brand record.

## Output
- `verdict`: `pass` | `revise`, stated first in the report, for the person who approves.
- Findings: quoted words, the line of the brand record they break, a replacement, `blocking` | `advisory`.
- What was checked (voice, forbidden words, message, claims), and what the record does not cover.

## Gates
- `NEEDS_CONTEXT` when there is no brand record. A silent record is reported as a gap, never ruled on.

## Verify-template
- N/A.
