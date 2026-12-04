# Phase 5 — rewritten Notes for backlog row p-hrvbtwxhpi

Phase 13 replaces the row's `# Notes` section (and its "Done when", where it names the retired writer) with the text below.

## Replacement Notes text

The writer half is retired: `fgos setup` no longer exists, so nothing writes a shell-profile `source` line and `integrationScriptPath()` is gone. What remains of the problem is the reader half, and the doctor and the script now cover it:

- `fgos doctor` has a shell-rc row. It reads the user's rc files (`rc_lines::detect_rc_files`, `dead_source_lines`) and warns, with the file and the line, for each fgOS integration `source` line whose script is missing. It passes with a `warning:` message and repairs nothing: deleting a line from a person's profile stays a human act. An rc file it cannot read also makes the row warn, not fail.
- `scripts/fgos-shell-integration.sh` no longer trusts a committed shim. It runs the release the machine store holds for the project's ready activation record (the launcher's rule: an absolute state root, the release directory named by the record's artifact digest), or falls through to the older tiers; it never runs a shim inside the repository.
- On an unactivated project (no ready activation record) doctor says activation comes first and points at `fgctl init`, not `fgos doctor --fix`; the Git fence message names `fgctl init` there and `fgctl upgrade` where a release is already active. The activation path is read through the host-runtime door (`activation_record_path`, `ready_activation`), in the Rust doctor and the git row alike.

Not delivered, and not needed: refusing an ephemeral checkout when writing the line (no writer remains). Existing lines keep working; `fgos uninstall` names them.

Proposed status for phase 13: `done`, with the "Done when" reduced to the doctor warning row (delivered) and the retired writer noted.
