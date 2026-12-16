// verb-exit.mjs -- the exit code a verb's own result asks for (`workflow` is the host's: apps/fgos/src/wiring/workflow.rs). Verbs with an execution outcome read Execution's
// outcome table (outcome.mjs); the rest decide from their result shape. Every verb not named here exits 0.
// The error exit codes (a refused or failed call) are not here: they come from `EXIT_CODES` in src/cli/exit-codes.mjs.
import { exitCodeForOutcome } from '../native/execution-door.mjs';

// `data` is the verb's result; `ctx` is `{ positional, flags }` of the call.
const EXIT_OF = {
  run: (data) => (data?.outcome ? exitCodeForOutcome(data.outcome) : 0),
};

export function exitCodeOf(verb, data, ctx) {
  return EXIT_OF[verb]?.(data, ctx) ?? 0;
}
