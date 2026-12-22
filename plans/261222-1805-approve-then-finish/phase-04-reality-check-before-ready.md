# Reality check before ready

## Inputs

- `plans/backlog/p-unpyojnzjr-*.md`: the four faults that got through.
- `domains/coding/rust/src/plan/rules.rs`: `check_unattended_run` and the `*_REQUIRED_FROM` dates.
- `domains/coding/skills/fgos-coding-validating/SKILL.md`: it covers claimed items only and forbids a second reader.

## Files it may write

`domains/coding/rust/src/plan/read.rs`, `domains/coding/rust/src/plan/rules.rs`,
`domains/coding/rust/tests/plan_check.rs`, `core/skills/_shared/plan-contract.md`,
`domains/coding/skills/fgos-coding-validating/SKILL.md`.

## The section

`plan.md` gains this section, after Owner questions:

```markdown
## Reality check

Reader: <who read it, and that they did not write the plan>
Worst case: <the worst result of the plan's rules on real data, or why there is no formula or threshold>
Not checked: <what the reader could not check, or None.>

| finding | disposition |
|---|---|
| <finding> | accepted: <change made> / rejected: <evidence> / deferred: <where it is recorded> |
```

`None.` replaces the table when nothing was found.

## Steps

1. Parse the section in `read.rs` and add the rule in `rules.rs`, with the code `reality-check`. It applies to a plan
   judged as `ready`, created on or after 2026-12-23, without `lane: fast`. All three lines must have text, and each
   disposition must start with `accepted:`, `rejected:` or `deferred:`.
2. Tests: a complete section passes; each missing part fails by name; a fast plan and an older plan are not asked.
3. Describe the section in `plan-contract.md` section 3 and the step in section 5: landed draft, reality check, owner
   approval, `ready`.
4. In the validating skill, add "No claimed item: the plan path". The reader is a fresh agent that did not write the
   plan. It writes no file; it returns findings, and the planner records and disposes of them. The human gate and child
   items do not apply. The existing ban on a second reader stays for claimed items only.
5. Give that path the four checks: replay each formula or threshold on existing measurements and state the worst case;
   compare each core criterion with its source text word by word, and send any exception or narrowing to Beyond the
   rule; for each new write, name where it runs (host, head, worker sandbox) and prove it can write there; judge whether
   each phase fits one lead, not only whether phases overlap.
6. Size it: a plan with one phase gets the four checks only; a larger one also gets the skill's reality gate and
   feasibility matrix.

## Verify

`cargo test -p fgos-coding --test all plan_check`, then `fgos coding test run --base <branch point>`. Pass: all green
except drift of generated files, and `fgos coding plan check --all` reports no new failure.

## Rollback

Revert the phase commit; existing plans are unaffected, because the rule starts at its date.
