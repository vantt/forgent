// The assignment layout as a session-host caller reads it: one call each of the native addon's `execution`
// namespace, through the Execution door. The layout rules (nested ids, run directories, the depth barrier, symlinks
// never followed) are `fgos-run-supervisor`'s (`packages/run-supervisor/rust/src/assignment_layout.rs`).
export { assignmentDir, listAssignmentRuns } from '../../native/execution-door.mjs';
