# Phase 08: fgosd keeps parts alive
Parked: fgosd does not exist yet and this phase changes its code; lifts: 261224-1547-fgosd-machine-daemon

Capability: `code:implement`. Decision D6; D6 of `ds-dewrrfsb7k` and the part rules in its section 6. Criterion 9.

## Inputs

- What the `fgosd` plan landed: `docs/platform/fgosd/spec.md`, `packages/fgosd`. Compare it with that plan first; when it differs,
  follow the code and note it in the phase report.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

0. Compare the project entry `fgosd` really writes with what the program reads (directory, environment); correct the program, and add `message-bus` as a consumer
   of that contract.
1. `packages/fgosd/contracts/parts.v1.json`: name, program file beside `fgosd`, arguments, when it runs, how it says "ready", owner.
   Only parts of fgOS, listed in the program itself; nothing a project writes can add one.
2. The pure rules get parts with the same states, back-off and "cannot stop" as the worker has. A failing part never delays a pulse
   or another part.
3. Start and stop through the process door the pulses use. On stop, ask first, wait 5 s, then end it. Replacing `fgosd` restarts the
   part.
4. The status shows each part: state, restarts, last death and reason. `fgos daemon status` prints it.
5. The one part of this round: `message-bus`, always on; it decides by itself to stay off the network, also when
   `messageBus.enabled` is false. `fgosd` reads no configuration for it.
6. Tests with a stand-in part: killed and back within 10 s; dying at once again and again; refusing to stop; missing file; the pulse is
   on time through all of it. The memory and size limits of `fgosd` still hold.

## Verify

`cargo test --locked -p fgos-fgosd` and `fgos coding test run --base <branch point>`: green, and the fgosd workflow green on three
systems.

## Rollback

Revert the phase commit; `fgosd` goes back to pulses only.
