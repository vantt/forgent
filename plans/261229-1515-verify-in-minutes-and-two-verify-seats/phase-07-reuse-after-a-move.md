# Phase 7: Reuse a green check after the tree moved

**Not delivered.** Built, then removed from the branch: the owner locked (ds-manamp7ukt, D6 and D11) that remembering green results is an upgrade of the existing test selector, not a separate store, and that skipping is measured before it is done.

Capability: `code:implement`. Criterion 5 (`debt-ok`). Off by default.

## Contract

With `verify.reuse: true`, a check is `reused` only when an earlier evidence of the same moment has: the same
`checksDigest` and `testsDigest`; that check exit 0; its `head` an ancestor of this HEAD; and nothing the check reads
changed between that head and this one. What it reads:

- a configured check: `verify.checks[].reads` globs; absent means everything, so never reused;
- the pack's `tests` check: its selector over the delta selects nothing that the branch's own selection holds, and the
  delta has no full-suite trigger and no unmapped path. Otherwise the check runs as today, with its whole selection.

Evidence names the source evidence file; `render_text` says `reused`. `reads` enters `checks_digest`.

In this repository `fgos` depends on most crates, so a moved main with Rust changes reruns the tests. The saving is for
moves of plans, backlog and docs that the branch also touched, and for projects with separate crates or declared `reads`.

## Tests

`domains/coding/rust/tests/verify.rs`: reuse; one touched read path; unrelated history; an earlier red; key off; a
shell-only fixture with `reads`.

## Verify

`cargo test -p fgos-coding`

## Corrections from the reality check (binding, override the steps above)

- Recompute the selection at the new HEAD, including tests the delta added and dependents of changed crates; an unmapped path means run.
- Reuse also needs the same environment fingerprint and release, and only from a check that really ran, never from a reused entry. The fingerprint must not require `rustc` or `node` in a project without them.
