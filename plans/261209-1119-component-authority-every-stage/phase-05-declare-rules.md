# Phase 5: Declare door: split rule and field procedure

Backlog rows: `p-gyn72duyeg`, `p-5t2dc4k7va`.

## Inputs

- `plan.md` decisions P2 and P3, criteria 5 and 6.
- `packages/component-authority/rust/src/declare.rs` (`check_component` at about line 583; the inline tests module,
  for example the `owns-nothing` case at about line 2029), `model.rs` (`deny_unknown_fields` structs; test
  `an_unknown_field_is_refused` at about line 981; the unknown-field message at about line 623).
- Spec §2.1 "Departures by path", §2.2, §3.2.
- Backlog row `p-5t2dc4k7va` Notes (reproduce command).

## Files it may write

`packages/component-authority/rust/src/declare.rs`, `packages/component-authority/rust/src/model.rs`,
`packages/component-authority/model/components.yaml`, `docs/platform/component-authority/spec.md`,
`changelog.d/component-authority-declare-rules.md`.

## Steps

1. Spec §2.2: write the rule of decision P2 as one paragraph after "A component owns something".
2. `check_component` (new row and `--update` alike): refuse `exception-on-subcomponent-path` when an `exceptions` path
   lies under the `paths` of a subcomponent of the same component; warn `split-candidate` (in the declare answer, not
   a refusal) when an `exceptions` path contains the `path` of a contract the component provides. One test each in the
   inline tests module beside `owns-nothing`.
3. Run the rule over the model (a throwaway test or `fgos authority model --json` read), fix rows that break the
   refusal, and list `split-candidate` components in
   `plans/261209-1119-component-authority-every-stage/reports/phase-05-split-candidates.md`; each candidate worth
   splitting gets a backlog row (`fgos backlog add --input -`), none is split here.
4. Spec: add the two-step order for a new model field: land the parser change first, release and activate, then land
   the model rows and any rule unit that uses the field. Reproduce the failure first with the command in the row's
   Notes to confirm the order is the real cause.
5. `model.rs`: the unknown-field refusal message names the spec section; extend `an_unknown_field_is_refused` to assert
   the pointer.
6. Changelog fragment.

## Verify

```bash
cargo test -p fgos-component-authority
npm run fgos:dev -- authority check --all --json
```

Pass: tests green including the three new or extended cases; the model loads with no refusal.

## Rollback

Drop the branch; after land, `git revert` the land commit.
