# Phase 2: A head reads the whole refusal

## Inputs

- `plan.md` of this plan: criterion 7.
- `packages/session-host/rust/src/forwarder.rs`: `read_answer` (the part that reads stderr).
- `packages/run-supervisor/rust/src/head_ticket.rs`: `refusal_of`, `bounded`, `FAILURE_MESSAGE_MAX_CHARS`.
- `packages/run-supervisor/rust/src/head_request.rs`: `loggable_detail` and the place where a forwarded verb's error
  becomes `Outcome::RouteRefused`.
- `.githooks/pre-commit`, `planContractRefusal`: the text to carry. The host prints it as
  `fgos: commit-rejected: commit refused: ...:`, then `ERROR ...` lines, and ends with ` [commit-rejected]`.

## Files this phase may write

The phase's footprint in `plan.md`, and nothing else.

## Steps

1. **One reader.** In `forwarder.rs` add one public function that reads a refusal from stderr: from the last line that
   starts with `fgos: ` (not the "invocation fault recorded" note) to the end, or to that note. The code comes from the
   ` [<code>]` at the end of the block, else from the `<code>: ` at its start; the message does not repeat the code.
   Single-line refusals answer exactly as before.
2. **Use it twice.** `read_answer` and `refusal_of` both call it, and the parsing inside `refusal_of` goes. The JSON
   document still wins over stderr in both.
3. **Reply length.** Bound the `message` of a forwarded verb's reply at 1024 characters, as a ticket is, and keep its line
   breaks; other control characters still become spaces. The log line keeps `loggable_detail` and its 300 characters.
4. **Proofs.** `packages/session-host/rust/tests/forwarder.rs` owns the parsing: the block above, with warning lines
   before it and the note after it. In `head_ticket.rs` extend
   `a_host_refusal_is_read_from_its_json_line_or_from_its_stderr_forms` with one multi-line case. In
   `packages/run-supervisor/rust/tests/head_request.rs` one wiring proof: a forwarded verb that fails with several lines
   answers a `message` holding its ERROR line.

## Verify

```bash
cargo test -p fgos-session-host
cargo test -p fgos-run-supervisor
node scripts/test-affected.mjs run --base withdraw-a-pending-footprint-widen/plan
```

Pass: all green, or red only where the branch point is red too.

## Rollback

Revert the phase's commits. Nothing stored changes.
