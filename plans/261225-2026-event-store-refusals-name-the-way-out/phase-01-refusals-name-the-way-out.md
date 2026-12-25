# Phase 1: Refusals name the way out

Capability: `code:implement`. Implements D1, D2 and D3 of
`plans/discussions/ds-vtd7ibasfm-discover-p-32aibvgmma/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory (criteria and non-goals), and the discussion's sections 4 and 6.
- `packages/event-store/rust/src/refspec.rs`: `pinned_url` and its three refusals.
- `packages/event-store/rust/src/errors.rs`: `Error::new`; its `Display` is `{code}: {detail}`.
- `apps/fgos/src/wiring/doctor/git.rs`: `REMOTE_CHANGED`, `event_store_mapping_problems`, `repository_config`,
  `install_fetch_mapping`, and the tests at the end of the file.
- `packages/event-store/rust/tests/offline_sync.rs`: the first test already meets the missing record and the changed URL.

## Files it may write

- `packages/event-store/rust/src/refspec.rs`
- `packages/event-store/rust/tests/offline_sync.rs`
- `apps/fgos/src/wiring/doctor/git.rs`
- `docs/platform/event-store/spec.md`
- `changelog.d/261225-2026-event-store-refusals-name-the-way-out.md`

## Steps

1. In `refspec.rs` add three documented `pub const` texts and use them in `pinned_url`. Order of checks and codes stay.
   Wording (it may be polished; the facts in it may not change):
   - record missing or incomplete: "the mirror fetch mappings are not recorded for this remote: the recorded mappings
     are missing or differ from the wanted set; run `fgos doctor --fix`, which repairs the configured Event Store remote
     (`eventStore.remote`) once that remote exists"
   - mapping missing from the config: "the required fetch mapping is missing; run `fgos doctor --fix`
     (git-publication-refspecs), which repairs the configured Event Store remote (`eventStore.remote`) once that remote
     exists"
   - URL changed: "the fetch mapping provenance records another remote URL than the remote has now; `fgos doctor --fix`
     does not approve a new URL, a person decides: `fgos events status` shows the recorded URL
     (`facts.provenance.url`) and the current one (`remoteUrl`), with `--remote <name>` for a remote other than the
     configured one; if the change was not intended, set the remote back to
     the recorded URL"

   No text prints a URL: it can carry credentials. The two qualifiers stay whatever the polish: without a remote, or
   for a remote other than the configured one, the fix changes nothing, and doctor's warning about `origin` can appear
   while plain `fgos events status` shows another remote.
2. In `doctor/git.rs` delete `REMOTE_CHANGED` and the two literal texts (the unrecorded mapping and "the required fetch
   mapping is missing"). Build the two coded lines from the store's `Error` with its code and constant; the
   missing-mapping line uses the constant as it is, without a code, as today. `install_fetch_mapping`'s "left the fetch
   mappings ... as they are" warning uses the same changed-URL line. `mapping_record` and every repair decision stay.
3. In `offline_sync.rs` extend the first test: the refusal before setup names `fgos doctor --fix`; after a good sync,
   `git config --unset-all remote.origin.fetch` (the key has several values, so plain `--unset` fails) gives `event-store-refspec-missing` whose text names `fgos doctor --fix`, and setup
   clears it; the changed-URL refusal holds the three facts of criterion 2 and neither URL, and setting the remote back
   to the recorded URL makes sync pass again before the test goes on to its re-pin. Assert literal phrases here, since
   this is the owning proof of the wording.
4. Before the switch of step 2, in the doctor tests add comparisons with the constants to the row tests that already meet each condition (missing
   mapping, unrecorded mappings, moved remote). Remove or loosen no existing assertion.
5. In `docs/platform/event-store/spec.md`, in the paragraph that says the `git-publication-refspecs` fix owns the fetch
   mappings, add the settled fact: the fix records a missing or incomplete approval again and never approves a remote
   URL that differs from the recorded one; a person decides, because the fix runs unattended and an approval there
   would send event history to whatever address the config names. Follow the documentation write door first.
6. Add the changelog fragment (`- Changed:`), per `changelog.d/README.md`.

## Verify

```bash
cargo test -p fgos-event-store offline_sync
cargo test -p fgos --bin fgos doctor::git
fgos coding test run --base <branch point>
```

Pass: all green. See each new assertion red first: the literal phrases of `offline_sync.rs` against the old texts, the
doctor comparisons once the constants exist and before `git.rs` uses them. The doctor tests of the mappings run
on Linux only, so run them there.

## Rollback

Revert the commit. Nothing stored changes.
