# Phase 1: The door shows and requires the machine

Capability: code:implement

## Inputs

- `plan.md`: Facts, Design choices (the rule and the JSON shape), criteria 1 to 4 and 7.
- `packages/questions/rust/src/{shape,facts,usecase,record}.rs`, `packages/questions/contracts/questions-input.v1.json`.
- `apps/fgos/src/wiring/questions.rs`: `question_row`, `question_line`, `show_text`, `read_work_section`,
  `work_lines`, `HostFacts`.
- `docs/platform/questions/spec.md` sections 2, 4, 6 and 11.

## Files this phase may write

The phase 1 row of the phase table in `plan.md`. Not `mutation-census.v1.json`.

## Steps

1. In `questions-input.v1.json`, add the rule as data on the option items: the ask words, the program words and the rule
   text, under one `x-` key so JSON Schema readers ignore it. Program words: `fgos fgctl git cargo npm npx node sudo
   systemctl cd mkdir mv cp rm gh echo bash sh ssh curl export python python3 kill`. Say in the file's `description` that a
   requested command names its machine, and extend `question-unclear` in `refusals.v1.json`.
2. Add `machine_names(&self) -> Vec<String>` to the `Facts` port: ids and short names of the machines Identity knows
   here. `HostFacts` fills it from `presence::known_machines` and `machine::handle`, plus this machine's alias; when the
   pins cannot be read it returns this machine's own names. Update the three test implementations.
3. In `shape.rs`, load the lists into `Limits` and check each option after `option_of`. The migrated exception skips the
   rule; a discovery question that does carry options is checked. Match whole words, case-insensitively, on Unicode text
   (`chạy`), where letters, digits, `-` and `_` belong to a word. A program word counts only with an argument after it.
   Add no regex dependency.
4. Tests in `store_usecases.rs`. Refused: the `does` texts of `q-ldsbvej2cn`, `q-r2q6omyomd` and `q-udi7prtqbc` (read
   them with `fgos questions show <id>`; shorten paths, keep the wording). Accepted: `q-d27ivr34tp`; the same text with
   an id; "Sets the store to the file's value with `fgos backlog set`" (no ask word). Also refused: only `fg-server2x` or
   only an unknown machine is named; `fg-server` known and only `fg-server2` written. Assert the field and that the rule
   text lists the names.
5. In the wiring, add `machine` and `machineHandle` to the row's `asker`, `asked on: <short name>` to the line right after
   the headline, and `on <short name>` after the asker in `show`. Derive the short name with `machine::handle(id, None)`.
   Add the two fields to each gate in `read_work_section`, and print them in `work_lines`. Extend the in-file tests and
   `questions_verb.rs`, using a recorded machine that differs from the reading one, so a value taken from the reader fails.
6. Standard: in `owner-communication.md`, Part B point 9 (the owner's action) says a command names the machine and the
   directory, and the decision-question section states the door's rule. A relayed question keeps the `asked on` value
   that `fgos questions` prints, never retyped from memory. Add the same clause to "Owner questions" of the secretary
   skill. Run `npm run build:skills`; never edit the rendered copies.
7. Spec: section 2 (the rule and where its data lives), section 4 (list, show, gate lines), section 11 (one dated line:
   refuse rather than fill, and why). Add the changelog fragment (`- Added:`).

## Verify

`cargo test -p fgos-questions`, `cargo test -p fgos-human-gate`, `cargo test -p fgos --test questions_verb`,
`cargo test -p fgos --test questions_head`, `cargo test -p fgos --test all human_gate_verb`, the in-file tests of
`wiring/questions.rs`, then `fgos coding test run --base owner-questions-name-the-machine/plan`. Pass: all green, and
`question-event-payloads.v1.json` has no diff.

## Rollback

Revert the phase commit; stored questions are untouched.
