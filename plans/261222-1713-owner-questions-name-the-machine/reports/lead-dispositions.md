# Dispositions of review and validation findings

Decisions here refine the phase briefs; an implementer follows them.

## Ambiguity pass, 2026-12-22

| Phase | Finding | Disposition |
|---|---|---|
| 1 | What counts as the argument of a program word is not defined | accepted. The argument is the next token in the same field, separated from the program word by spaces only, and it holds a letter or digit. A program word followed by punctuation, a closing backtick or the end of its field has no argument. State it in the contract data and prove it with a vector |
| 2 | The checkpoint question has no fallback when this machine's id cannot be read | accepted. Same text as step 1: "the machine this question was asked on" |
| 2 | `OwnerQuestion` is serialized inside `Deferred::Ask`; a new field may break a stored value | accepted. Check whether it is stored and read back by another build; if so the field gets `#[serde(default)]` |

## Validation pass, 2026-12-22 (units unit-run-1797935470199-bededcd8 and unit-run-1797935470410-1c67f43a)

| Phase | Finding | Disposition |
|---|---|---|
| 2 | The checkpoint's "keep" option copies a free-text store value, so a value such as `run cargo test` would make the door refuse the whole question, and the owner would never be asked | accepted. Both options of `owner_question_input` name the machine in `does`; the test uses such a value for both sides |
| 2 | The fallback text holds no machine name, and the head-questions route already refuses when the machine id cannot be read | accepted. Keep the text only so the string is never empty; say in the code comment that no question is filed in that case, and do not claim the question's line names the machine |
| 2 | Tests with a hand-written `Config` do not prove how the head socket gets the name | accepted. Extend an existing `from_envelope` test with a state root whose machine id is known |
| 2 | Producer advised reading the alias | rejected. Use `machine::handle(id, None)`, the same name the `asked on` line prints |
| 2 | Producer advised a global state root read in the checkpoint | rejected. Derive the name from the caller's `machine` already in `checkpoint_load` |
| 2 | No phase 2 test runs the door's rule | accepted for phase 3, step 2: each program-written question goes through the real door there |
| 2 | Weak citations in the producer's report | rejected as work: no claim the phase rests on is wrong |
| 2 | Overlap with other running plans | already a plan risk; rebase before land |
| 1 | None | - |

## Phase 1 implementation, 2026-12-22 (unit-run-1797935920548-f447f5b0, settled blocked)

- The unit had no copy of this file or of the cited texts: they are untracked in the main checkout, so no worktree holds
  them. Later prompts carry such text inline.
- Its rule for an argument (whitespace, then anything but clause punctuation) replaces the letter-or-digit rule above:
  it also counts `cd ..`.
- The `fgos` tests it could not link pass in the lead's session with `ORT_LIB_LOCATION` set: questions_verb 14,
  questions_head 7, in-file questions 22, human_gate_verb 2. Five of the 14 `questions_verb` tests skip themselves
  under confinement, the new machine test among the candidates: the closing gate must show it really ran.
- Its two `fgos-human-gate` failures assert on risk-class config; to compare with the branch point.

## Phase 1 review, 2026-12-22 (commit a7bc8a862e, independent reviewer; unit-run of c-38724 settled held-low-disk before its own review)

| Finding | Disposition |
|---|---|
| "Ask word first" is unproven | accepted: vector added |
| The field boundary is unproven | accepted: vector added |
| Pinned machines and the unreadable-pin fallback of `HostFacts::machine_names` are unproven | accepted: `questions_verb.rs` test extended |

The two `fgos-human-gate` failures are red on the branch point too (built in a separate target directory).

## Phase 2 review, 2026-12-22 (commit 69440aec7d)

Reviewer and red team found the same five gaps, all from the dispositions above that the worker never received. All
accepted; fix unit c-112675-1797937190289 carries their text. Dashboard: 22 web tests pass in a clean copy.
