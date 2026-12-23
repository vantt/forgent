// The verb manifest and the route table (packages/host-runtime/contracts/command-manifest.json and
// command-routes.json) as data: each command's keys, store mode and store declarations. The host proves the two
// files agree (apps/fgos/src/routing.rs, apps/fgos/src/help.rs); these guards cover what a reader of
// `fgos --help --json` relies on.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { commandManifest, manifestEntry } from '../helpers/command-manifest.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROUTES = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../packages/host-runtime/contracts/command-routes.json'), 'utf8'));

// Each manifest command with its route's store declarations: what the host reads for one verb.
const COMMANDS = commandManifest().commands.map((command) => {
  const route = ROUTES[command.name];
  assert.ok(route, `command-routes.json has no route for verb "${command.name}"`);
  return { command, route };
});

test('every manifest command has touchesState, externalEffect, paginated booleans, a store mode and the required keys', () => {
  const baseKeys = ['deprecated', 'description', 'examples', 'externalEffect', 'invoke', 'name', 'paginated', 'parameters', 'touchesState'];
  for (const { command: entry, route } of COMMANDS) {
    const expectedKeys = [...baseKeys, ...(entry.subcommands !== undefined ? ['subcommands'] : ['effect']), ...(entry.guide !== undefined ? ['guide'] : [])].sort();
    assert.deepEqual(
      Object.keys(entry).sort(),
      expectedKeys,
      `entry "${entry.name}" has an unexpected key set`,
    );
    assert.equal(typeof entry.touchesState, 'boolean', `entry "${entry.name}" has invalid touchesState "${entry.touchesState}"`);
    assert.equal(typeof entry.externalEffect, 'boolean', `entry "${entry.name}" has invalid externalEffect "${entry.externalEffect}"`);
    assert.equal(typeof entry.paginated, 'boolean', `entry "${entry.name}" has invalid paginated "${entry.paginated}"`);
    assert.ok(['none', 'open', 'read', 'require'].includes(route.store), `entry "${entry.name}" has invalid store "${route.store}"`);
    // tsk-4fu-2: a verb that requires the store can only do so when touchesState is
    // also true — a verb that never writes .fgos/ has no business requiring
    // it to pre-exist either. init is the sole, deliberate exception: it
    // legitimately writes .fgos/ (touchesState: true) but is exempt from
    // this guard because its whole job is creating that directory.
    if (route.store === 'require') {
      assert.ok(entry.touchesState, `entry "${entry.name}" requires the store without touchesState`);
    }
    assert.equal(typeof entry.name, 'string');
    assert.ok(entry.name.length > 0);
    assert.equal(typeof entry.invoke, 'string');
    assert.equal(typeof entry.description, 'string');
    assert.ok(entry.description.length > 0);
    assert.equal(entry.parameters?.type, 'object');
    assert.ok(Array.isArray(entry.examples));
    assert.ok(entry.examples.length > 0);
  }
});

test('every leaf of the manifest, a sub-command or a command without them, says whether it reads or writes', () => {
  // Why no existing test proves it: the key-set test above does not look inside sub-commands.
  for (const { command: entry } of COMMANDS) {
    const leaves = entry.subcommands
      ? Object.entries(entry.subcommands).map(([sub, node]) => [`${entry.name} ${sub}`, node])
      : [[entry.name, entry]];
    for (const [name, leaf] of leaves) {
      assert.ok(['read', 'write'].includes(leaf.effect), `"${name}" has invalid effect "${leaf.effect}"`);
    }
  }
});

const STORE_FIELDS = ['mutates_store', 'event_store_child'];
const SHAPE = /^[a-z][a-z0-9-]*( --[a-z][a-z0-9-]*(=true)?)?$/;
const VECTORS = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../rust-host/fixtures/store-declaration-vectors.json'), 'utf8')).rows;

test('mutates_store and event_store_child are true or a list of invocation shapes, and sit only on a verb that touches state', () => {
  // Why no existing test proves it: the key-set test above only checks which keys exist, not their shape.
  for (const { command: entry, route } of COMMANDS) {
    for (const key of STORE_FIELDS) {
      const value = route[key];
      if (value === undefined) continue;
      const shapes = Array.isArray(value) && value.length > 0 && value.every((shape) => typeof shape === 'string' && SHAPE.test(shape));
      assert.ok(value === true || shapes, `entry "${entry.name}" has invalid ${key}`);
      assert.ok(entry.touchesState, `entry "${entry.name}" declares ${key} without touchesState`);
    }
  }
});

test('a route\'s native sub-commands are a non-empty list of first positionals', () => {
  for (const { command: entry, route } of COMMANDS) {
    if (route.native_subcommands === undefined) continue;
    assert.ok(Array.isArray(route.native_subcommands) && route.native_subcommands.length > 0 && route.native_subcommands.every((sub) => typeof sub === 'string' && sub), `entry "${entry.name}" has invalid native_subcommands`);
  }
});

// The first positional of a vector row as the shared parser reads it (packages/host-runtime/rust/src/cli_args.rs):
// `--name value` takes the next token unless it starts with `--`, a bare `--name` takes none.
function firstPositional(argv) {
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith('--')) return argv[i];
    if (i + 1 < argv.length && !argv[i + 1].startsWith('--')) i++;
  }
  return undefined;
}

test('every shape list has vector rows on its true and its false side', () => {
  // The rows themselves are resolved by the host (apps/fgos/src/routing.rs); this guards that they cover both sides.
  const rowsOf = (verb) => VECTORS.filter((row) => row.verb === verb);
  const column = { mutates_store: 'mutates', event_store_child: 'eventStoreChild' };
  for (const { command: entry, route } of COMMANDS) {
    for (const key of STORE_FIELDS) {
      if (!Array.isArray(route[key])) continue;
      const sides = new Set(rowsOf(entry.name).map((row) => row[column[key]]));
      assert.deepEqual([...sides].sort(), [false, true], `${entry.name} ${key} needs vector rows for both sides`);
      for (const shape of route[key]) {
        const [sub] = shape.split(' ');
        assert.ok(rowsOf(entry.name).some((row) => row[column[key]] && firstPositional(row.argv) === sub), `${entry.name} ${key} shape "${shape}" has no true row`);
      }
    }
  }
});

test('docs-index manifest flags reflect what the verb actually does (tsk-1wn D2/D4)', () => {
  const entry = manifestEntry('docs-index');
  // externalEffect: true -- it writes docs/enduser-docs-index.json, a real
  // file outside .fgos/.
  assert.equal(entry.externalEffect, true);
  // touchesState: false -- it never appends an event or overwrites
  // .fgos/state.json.
  assert.equal(entry.touchesState, false);
  // store stays 'open', never 'require' (D4): 'require' would need
  // touchesState: true too (the invariant above), which would be false.
  assert.equal(ROUTES['docs-index'].store, 'open');
});

test('no duplicate verb names in the manifest', () => {
  const names = COMMANDS.map(({ command }) => command.name);
  assert.deepEqual(names, [...new Set(names)]);
});

test('a retired verb has no manifest entry, so the host answers it as an unknown verb', () => {
  assert.equal(COMMANDS.find(({ command }) => command.name === 'setup'), undefined);
  assert.equal(COMMANDS.find(({ command }) => command.name === 'goal'), undefined);
});

test('manifest entries of multi-sub-verb verbs carry subcommands whose keys match the sub enum', () => {
  const manifest = commandManifest();
  const withSubs = manifest.commands.filter((c) => c.subcommands);
  const names = withSubs.map((c) => c.name).sort();
  for (const required of ['agents', 'dispatch', 'gateway', 'workflow']) {
    assert.ok(names.includes(required), `${required} has no subcommands in the manifest`);
  }
  for (const command of withSubs) {
    assert.deepEqual(command.parameters.properties.sub.enum, Object.keys(command.subcommands), `${command.name}: sub enum != subcommands keys`);
    assert.deepEqual(command.parameters.required, ['sub'], `${command.name}: sub must be required`);
    for (const [sub, spec] of Object.entries(command.subcommands)) {
      assert.equal(typeof spec.description, 'string', `${command.name} ${sub}: description`);
      assert.ok(spec.description.length > 0, `${command.name} ${sub}: empty description`);
      assert.equal(spec.parameters?.type, 'object', `${command.name} ${sub}: parameters.type`);
      assert.ok(Array.isArray(spec.parameters.required), `${command.name} ${sub}: parameters.required`);
      assert.equal(typeof spec.parameters.properties, 'object', `${command.name} ${sub}: parameters.properties`);
      for (const name of spec.parameters.required) {
        assert.ok(Object.hasOwn(spec.parameters.properties, name), `${command.name} ${sub}: required "${name}" has no property`);
      }
      assert.ok(Array.isArray(spec.examples) && spec.examples.length > 0, `${command.name} ${sub}: examples`);
      for (const example of spec.examples) {
        assert.ok(example.startsWith(`fgos ${command.name} ${sub}`), `${command.name} ${sub}: example "${example}" does not run that sub-verb`);
      }
    }
  }
});

test('run and workflow entries say which door one task and planned work take, with runnable examples', () => {
  const runEntry = manifestEntry('run');
  const workflowEntry = manifestEntry('workflow');
  assert.match(runEntry.description, /fgos workflow start/);
  assert.match(workflowEntry.description, /fgos run "<prompt>"/);
  assert.ok(runEntry.examples.some((e) => /^fgos run "[^"]+"$/.test(e)), 'run needs a bare one-liner example');
  assert.ok(workflowEntry.subcommands.start.examples.some((e) => e.includes('--units')), 'workflow start needs a --units example');
  assert.ok(workflowEntry.subcommands.start.examples.some((e) => /^fgos workflow start [a-z]/.test(e)), 'workflow start needs a preset example');
});

test('run lists the exit code of every execution outcome and names the flags it reads', () => {
  // The exit code table as Execution records it (packages/execution/rust/tests/core_loops.rs replays it).
  const OUTCOME_EXIT_CODES = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../packages/execution/contracts/core-loops/outcome.v1.json'), 'utf8')).tables.exitCodes;
  const runEntry = manifestEntry('run');
  const codes = runEntry.guide.exitCodes.map((line) => Number(line.split(' ')[0]));
  for (const [outcome, code] of Object.entries(OUTCOME_EXIT_CODES)) {
    assert.ok(codes.includes(code), `run help lacks exit code ${code} (${outcome})`);
  }
  for (const flag of ['unit', 'input', 'verify']) {
    assert.ok(Object.hasOwn(runEntry.parameters.properties, flag), `run lacks --${flag}`);
  }
});
