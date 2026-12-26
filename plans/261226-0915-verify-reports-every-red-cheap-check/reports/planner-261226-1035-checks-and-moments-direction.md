# Direction for p-6ql7xbzfcl: checks and moments are two configurations

Agreed with the owner in chat on 2026-12-26. Input for the discussion of `p-6ql7xbzfcl`; not an approved end state.
Current state: `planner-261226-0950-where-checks-are-fixed.md` beside this file.

## What the owner said

- One central check command is right and stays. How to check belongs to the coding pack, not to code, and is customizable per project.
- fgOS ships the best default checks with the coding pack; a project customizes them if it wants.
- Changing a check and changing a moment are separate things. The order of a run belongs to the moment.

## Shape agreed

    verify:
      checks:                    # what is checked; the list form of today
        - { name: fmt, run: [cargo, fmt, --all, --check] }
        - { name: tests, run: [fgos, coding, test, run, --base, "{base}"] }
      moments:                   # when, in which order
        land:    [[fmt], [tests]]
        release: [[fmt], [tests]]

The owner asked whether both keys sit under `verify`. The planner answered yes: that section is protected and read from the
trusted main checkout. The planner also proposed to keep the entries of `verify.checks` as they are (see Rollout below).

1. In a group every check runs, and all red ones are reported together. The next group starts only when the one before is green.
2. The defaults ship as pack data. A project overrides one check by name, or writes the whole list of one moment; what it
   does not write follows the defaults.
3. A moment that names an unknown check is refused. A check no moment runs is a warning. A default check that a project's own
   moment list lacks is a warning.
4. Which moments exist and when they happen belongs to the process (workflow, release, CI), not to this configuration.

The groups give what `p-ecofaploih` asked (all cheap faults in one answer before the tests), so `verify.cheapChecks` is not built.

## Proposed by the planner, for the discussion

- `release.checks` and CI take their steps from this catalogue; steps only CI can do stay in CI.
- One command before a land: `fgos coding verify` takes over the clean checkout and the comparison with the branch point from
  `fgos release check`. This changes the closing gate of D-ADR0086 and needs the owner's own answer.
- A project with no check is refused, never green (`release check` with an empty list is green today).
- The direction is written as a rule in the coding pack's owning spec, with a test for override and for defaults.

## Open

- Does clippy run before a land? Does CI call fgOS, or keep its own commands with a test that compares them?
- How the scope (changed part or whole) reaches a check. The best defaults per language; Node has none today.
- A declared `verify.checks` replaces all defaults today; here it overrides by name. How a project that already declared a
  list moves over.
- D-ADR0099 places the default ladder in the Rust adapter and must be superseded or amended.
- Rollout: a release that does not know a key inside an entry of `verify.checks` refuses the whole config file (measured
  2026-12-26). An unknown key directly under `verify` is only a warning.
