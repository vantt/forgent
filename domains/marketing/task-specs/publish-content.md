# task-spec: publish-content

domain: marketing | role: producer | reason: publish

## Input
- The copy the person approved, and the brand check.

## Output
- One Markdown file per piece under `content/published/`, its text exactly the approved copy, with frontmatter
  `source_piece: none` or `source_piece: <repo path of the original>`.
- Nothing is sent to any external channel; the report says the piece is recorded, not live.

## Gates
- The unit's verify command refuses a new or changed file without `source_piece`, or whose `source_piece` is missing or
  is itself derived.

## Verify-template
- The `verify` of the `publish-content` unit in `marketing/content-publish`.
