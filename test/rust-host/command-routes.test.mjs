import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import { COMMAND_REGISTRY, MANIFEST_SCHEMA_VERSION } from '../../src/cli/command-registry.mjs';
import {
  DEFAULT_ANNOTATIONS_PATH,
  DEFAULT_ROUTES_PATH,
  DEFAULT_MANIFEST_PATH,
  checkCommandManifest,
  formatCommandManifestJson,
  generateCommandRoutes,
  checkCommandRoutes,
  loadAnnotations,
  assertAllSelectorsListed,
} from '../../scripts/export-command-selectors.mjs';
import { explainCommandRoute } from '../../scripts/explain-command-route.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
const EXPORT_SCRIPT = path.join(REPO_ROOT, 'scripts/export-command-selectors.mjs');
const EXPLAIN_SCRIPT = path.join(REPO_ROOT, 'scripts/explain-command-route.mjs');

test('all COMMAND_REGISTRY selectors appear exactly once in generated output', () => {
  const content = fs.readFileSync(DEFAULT_ROUTES_PATH, 'utf8');
  const routes = JSON.parse(content);
  const routeKeys = Object.keys(routes);

  // Derived from COMMAND_REGISTRY.length itself, never a fresh hardcoded
  // literal -- a verb addition or removal moves both sides together instead
  // of needing this assertion edited every time the registry changes size.
  // The help words are answered by the host before any route lookup, so no option token has a route.
  const expectedCount = COMMAND_REGISTRY.length;
  assert.equal(routeKeys.length, expectedCount, `command-routes.json must contain exactly ${expectedCount} selectors (COMMAND_REGISTRY)`);
  assert.deepEqual(routeKeys.filter((k) => k.startsWith('-')), [], 'no selector may start with a dash: option tokens have no route');

  // Lexicographical sort check
  const sortedKeys = [...routeKeys].sort();
  assert.deepEqual(routeKeys, sortedKeys, 'Keys must be sorted lexicographically');

  // Verify sub-positional selectors stay one entry
  const subPositional = ['dispatch', 'doc', 'workflow'];
  for (const sub of subPositional) {
    assert.ok(routes[sub], `Sub-positional selector "${sub}" must exist as exactly one entry`);
    assert.equal(routes[sub].selector, sub);
  }

  // Verify every registry selector exists and is valid
  for (const cmd of COMMAND_REGISTRY) {
    const entry = routes[cmd.name];
    assert.ok(entry, `Selector "${cmd.name}" missing from command-routes.json`);
    assert.equal(entry.selector, cmd.name);
    assert.ok(entry.route_kind === 'native' || entry.route_kind === 'legacy-cli');
    assert.ok(typeof entry.owner_path === 'string' && entry.owner_path.length > 0);
    assert.ok(Array.isArray(entry.compatibility_tests) && entry.compatibility_tests.length > 0);

    if (entry.route_kind === 'native') {
      assert.ok(typeof entry.operation_id === 'string' && entry.operation_id.length > 0);
      assert.equal(entry.legacy_payload, undefined);
    } else {
      assert.equal(entry.legacy_payload, 'legacy-node');
      assert.equal(entry.operation_id, undefined);
      assert.equal(entry.owner_path, 'src/cli/command-registry.mjs');
    }
  }

  // Specific check for native version
  assert.equal(routes.version.route_kind, 'native');
  assert.equal(routes.version.operation_id, 'distribution.build.show');
  assert.equal(routes.version.owner_path, 'packages/distribution/rust');
  assert.equal(routes.version.legacy_payload, undefined);
  assert.deepEqual(routes.version.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  // Specific check for native gate-bypass
  assert.equal(routes['gate-bypass'].route_kind, 'native');
  assert.equal(routes['gate-bypass'].operation_id, 'gate.level.show');
  assert.equal(routes['gate-bypass'].owner_path, 'packages/human-gate/rust');
  assert.equal(routes['gate-bypass'].legacy_payload, undefined);
  assert.deepEqual(routes['gate-bypass'].compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  assert.equal(routes.convention.route_kind, 'native');
  assert.equal(routes.convention.operation_id, 'convention.query');
  assert.equal(routes.convention.owner_path, 'packages/convention/rust');
  assert.equal(routes.convention.legacy_payload, undefined);
  assert.equal(routes.convention.subcommands, true);

  // Every dispatch sub-command is the host's: one route, one operation per sub-command told apart by the projector.
  assert.equal(routes.dispatch.route_kind, 'native');
  assert.equal(routes.dispatch.operation_id, 'dispatch.decide');
  assert.equal(routes.dispatch.owner_path, 'apps/fgos');
  assert.equal(routes.dispatch.legacy_payload, undefined);
  assert.equal(routes.dispatch.native_subcommands, undefined);
});

test('a verb whose registry native list names first positionals routes to the legacy payload and names them as native_subcommands', () => {
  const routes = JSON.parse(fs.readFileSync(DEFAULT_ROUTES_PATH, 'utf8'));
  const listed = COMMAND_REGISTRY.filter((e) => Array.isArray(e.native));
  assert.deepEqual(listed.map((e) => e.name).sort(), ['doc', 'hook', 'search-space', 'session']);
  assert.deepEqual(routes.session.native_subcommands, ['read', 'type']);
  assert.deepEqual(routes.doc.native_subcommands, ['locate']);
  assert.deepEqual(routes['search-space'].native_subcommands, ['reset', 'run', 'status', 'stop'], 'the host serves every sub-verb of the index lifecycle door');
  assert.deepEqual(routes['search-space'].event_store_child, ['run'], 'the index worker is a detached child');
  assert.equal(routes.doc.event_store_child, undefined, 'doc no longer starts a worker of its own');
  assert.equal(routes.doc.route_kind, 'legacy-cli', 'the doc lifecycle sub-verbs still reach the legacy payload');
  assert.equal(routes.session.route_kind, 'legacy-cli', 'session start, rotate, stop and write still reach the legacy payload');
  assert.deepEqual(routes.hook.native_subcommands, ['dispatch-decide', 'mailbox', 'mailbox-sync', 'questions', 'session-rotation']);
  assert.equal(routes.hook.route_kind, 'legacy-cli', 'every other hook kind still reaches the legacy payload');
  const withNativeSubs = Object.values(routes).filter((r) => r.native_subcommands !== undefined).map((r) => r.selector);
  assert.deepEqual([...withNativeSubs].sort(), ['doc', 'hook', 'search-space', 'session']);
  const nativeRoutes = COMMAND_REGISTRY.filter((e) => e.native === true).map((e) => e.name).sort();
  assert.deepEqual(Object.values(routes).filter((r) => r.route_kind === 'native').map((r) => r.selector).sort(), nativeRoutes, 'route_kind native is exactly the registry native: true set');
  const sample = (patch) => [{ ...COMMAND_REGISTRY.find((e) => e.name === 'list'), ...patch }];
  assert.throws(() => generateCommandRoutes({ registry: sample({ native: [] }), annotations: {} }), /native on selector "list" must be true or a non-empty list/);
  assert.throws(() => generateCommandRoutes({ registry: sample({ native: 'x' }), annotations: {} }), /native on selector "list" must be true or a non-empty list/);
});

test('an annotation field the registry owns is refused', () => {
  for (const field of ['route_kind', 'route_kinds', 'native_subcommands']) {
    assert.throws(
      () => generateCommandRoutes({ annotations: { hook: { [field]: 'x' } } }),
      new RegExp(`Unknown annotation field "${field}" on selector "hook": the registry decides the route and what is native`),
    );
  }
});

test('a native declaration on an invocation that lands work is refused', () => {
  const merge = COMMAND_REGISTRY.find((e) => e.name === 'merge');
  const generate = (patch) => generateCommandRoutes({ registry: [{ ...merge, ...patch }], annotations: { merge: { operation_id: 'x.y', owner_path: 'packages/x' } } });
  assert.throws(() => generate({ native: true }), /Selector "merge" declares native but lands work/);
  assert.throws(() => generate({ native: ['next'] }), /Selector "merge" declares native but lands work/);
  assert.doesNotThrow(() => generate({ native: ['list'] }));
});

test('every registry selector carries its store mode and the store declarations verbatim', () => {
  const routes = JSON.parse(fs.readFileSync(DEFAULT_ROUTES_PATH, 'utf8'));
  for (const cmd of COMMAND_REGISTRY) {
    const route = routes[cmd.name];
    assert.equal(route.store, cmd.store, `${cmd.name}: store`);
    for (const [field, key] of [['mutatesStore', 'mutates_store'], ['landsWork', 'lands_work'], ['eventStoreChild', 'event_store_child']]) {
      assert.deepEqual(route[key], cmd[field], `${cmd.name}: ${key}`);
    }
  }
  assert.deepEqual(routes.events.mutates_store, ['sync', 'seal']);
  assert.deepEqual(routes.events.event_store_child, ['seal', 'sync --opportunistic=true']);
  assert.deepEqual(routes.dispatch.mutates_store, ['recover --action']);
  assert.equal(routes.decision.mutates_store, true);
  assert.equal(routes['--help'], undefined, 'the help words are no routes');
});

test('the mailbox selector is native with send, inbox, list and status and their flags', () => {
  const routes = JSON.parse(fs.readFileSync(DEFAULT_ROUTES_PATH, 'utf8'));
  assert.equal(routes.mailbox.route_kind, 'native');
  assert.equal(routes.mailbox.operation_id, 'mailbox.inbox');
  assert.equal(routes.mailbox.owner_path, 'packages/mailbox/rust');
  assert.equal(routes.mailbox.subcommands, true);
  // Each list is the registry's: the global flags, then the verb's own in the order the Node CLI prints them.
  assert.deepEqual(routes.mailbox.subcommand_flags, {
    inbox: ['dir', 'json', 'help', 'claim'],
    list: ['dir', 'json', 'help', 'long'],
    send: ['dir', 'json', 'help', 'to', 'wake', 'reply-to', 'need-ack', 'reply-by', 'body'],
    status: ['dir', 'json', 'help'],
  });
});

test('the backlog selector is native whole with seven sub-commands, each with its own flags, opening the store', () => {
  const routes = JSON.parse(fs.readFileSync(DEFAULT_ROUTES_PATH, 'utf8'));
  assert.equal(routes.backlog.route_kind, 'native');
  assert.equal(routes.backlog.operation_id, 'backlog.read');
  assert.equal(routes.backlog.owner_path, 'apps/fgos');
  const common = ['dir', 'json', 'help'];
  const write = ['base', 'key'];
  assert.deepEqual(routes.backlog.subcommand_flags, {
    add: [...common, 'input'],
    claim: [...common, 'holder', 'claim-base', 'advance', 'release', 'reason', ...write],
    import: [...common, ...write],
    link: [...common, ...write, 'source', 'depends-on', 'discovered-from', 'parent', 'merged-into', 'remove'],
    query: common,
    set: [
      ...common, ...write, 'status', 'reason', 'lifts', 'layer-c', 'work-type', 'ceiling', 'goal-rank',
      'reviewed', 'active', 'inactive', 'not-before', 'waiting-on',
    ],
    show: common,
  });
  assert.equal(routes.backlog.store, 'open');
  assert.deepEqual(routes.backlog.mutates_store, ['add', 'set', 'link', 'claim', 'import']);
});

test('drift detection: clean committed file passes --check silently', () => {
  const check = checkCommandRoutes({
    routesPath: DEFAULT_ROUTES_PATH,
    annotationsPath: DEFAULT_ANNOTATIONS_PATH,
  });
  assert.equal(check.clean, true);
  assert.equal(check.summary, '');

  const stdout = execFileSync('node', [EXPORT_SCRIPT, '--check'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.equal(stdout, '');
});

test('drift detection: mutated copy of committed file fails --check', () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'routes-drift-test-'));
  const tmpRoutes = path.join(tmpDir, 'command-routes.json');

  try {
    const routes = JSON.parse(fs.readFileSync(DEFAULT_ROUTES_PATH, 'utf8'));
    // Mutate one entry
    routes.version.route_kind = 'legacy-cli';
    delete routes.version.operation_id;
    routes.version.legacy_payload = 'legacy-node';
    fs.writeFileSync(tmpRoutes, JSON.stringify(routes, null, 2) + '\n', 'utf8');

    const result = checkCommandRoutes({
      routesPath: tmpRoutes,
      annotationsPath: DEFAULT_ANNOTATIONS_PATH,
    });
    assert.equal(result.clean, false);
    assert.match(result.summary, /Modified selectors: version/);

    assert.throws(
      () => {
        execFileSync('node', [EXPORT_SCRIPT, '--check', '--routes', tmpRoutes], {
          cwd: REPO_ROOT,
          encoding: 'utf8',
          stdio: ['pipe', 'pipe', 'pipe'],
        });
      },
      (err) => {
        assert.notEqual(err.status, 0);
        assert.match(err.stderr, /Command routes drift detected/);
        assert.match(err.stderr, /Modified selectors: version/);
        return true;
      }
    );
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('the committed command manifest is the registry projection, unwrapped, naming every verb, and a stale copy fails --check naming that file', () => {
  const help = formatCommandManifestJson();
  assert.equal(fs.readFileSync(DEFAULT_MANIFEST_PATH, 'utf8'), help);
  assert.equal(checkCommandManifest({ manifestPath: DEFAULT_MANIFEST_PATH }).clean, true);
  // Not wrapped in the fgos.v1 envelope: it is metadata about the verb surface, not a verb's data.
  const committed = JSON.parse(help);
  assert.deepEqual(Object.keys(committed).sort(), ['commands', 'schema_version']);
  assert.equal(committed.schema_version, MANIFEST_SCHEMA_VERSION);
  assert.deepEqual(committed.commands.map((c) => c.name), COMMAND_REGISTRY.map((c) => c.name));

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'manifest-drift-test-'));
  try {
    const stale = path.join(tmpDir, 'command-manifest.json');
    const manifest = JSON.parse(help);
    manifest.commands[0].description = 'stale';
    fs.writeFileSync(stale, JSON.stringify(manifest, null, 2) + '\n', 'utf8');
    assert.equal(checkCommandManifest({ manifestPath: stale }).clean, false);
    assert.throws(
      () => execFileSync('node', [EXPORT_SCRIPT, '--check', '--manifest', stale], { cwd: REPO_ROOT, encoding: 'utf8', stdio: ['pipe', 'pipe', 'pipe'] }),
      (err) => {
        assert.notEqual(err.status, 0);
        assert.match(err.stderr, /Command manifest drift detected/);
        assert.ok(err.stderr.includes(stale), 'the drifted file is named');
        assert.doesNotMatch(err.stderr, /Command routes drift detected/);
        return true;
      },
    );
    const missing = path.join(tmpDir, 'absent.json');
    assert.match(checkCommandManifest({ manifestPath: missing }).summary, /does not exist/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('unlisted selector fails the build', () => {
  const routes = generateCommandRoutes({ registry: COMMAND_REGISTRY });
  delete routes['add'];

  assert.throws(
    () => {
      assertAllSelectorsListed(routes, COMMAND_REGISTRY);
    },
    /Unlisted selector: selector "add" has no route in generated output/
  );
});

test('unlisted selector fails the build through generateCommandRoutes itself (not just the standalone guard)', () => {
  // The above test proves assertAllSelectorsListed itself rejects a gap; this
  // test proves generateCommandRoutes actually WIRES that guard in on every
  // call, so a regression that silently drops the guard call from
  // generateCommandRoutes (a real edit generateCommandRoutes could survive
  // without failing this file at all otherwise) is caught. A registry with a
  // duplicate `name` entry makes the routes map collapse to fewer keys than
  // registry.length purely as a side effect of generateCommandRoutes's own
  // loop (`routes[selector] = descriptor` overwrites on the duplicate) --
  // this drives the real gap into the real function, never a hand-edited map.
  const registryWithDuplicateName = [
    ...COMMAND_REGISTRY,
    { ...COMMAND_REGISTRY.find((c) => c.name === 'version') },
  ];

  assert.throws(
    () => {
      generateCommandRoutes({ registry: registryWithDuplicateName });
    },
    /Route count mismatch/
  );
});

test('double-annotated selector fails the build (array duplicate entries)', () => {
  const badAnnotations = [
    { selector: 'version', route_kind: 'native', operation_id: 'distribution.build.show' },
    { selector: 'version', route_kind: 'legacy-cli' },
  ];

  assert.throws(
    () => {
      loadAnnotations(badAnnotations);
    },
    /Double-bound selector.*declared more than once/
  );
});

test('a second annotated selector does not false-fail the duplicate-top-level-key scan', () => {
  // Regression for the HIGH finding: the old regex-on-flat-text scan mistook
  // a nested field name shared by two DIFFERENT selectors (operation_id) for
  // a duplicate top-level key and threw on this exact shape.
  const twoSelectors = JSON.stringify({
    version: { route_kind: 'native', operation_id: 'distribution.build.show', owner_path: 'packages/distribution/rust' },
    init: { route_kind: 'native', operation_id: 'some.other.op', owner_path: 'packages/distribution/rust' },
  });

  const map = loadAnnotations(twoSelectors);
  assert.equal(map.size, 2);
});

test('a genuine top-level duplicate selector key is still caught as raw text', () => {
  const dup = '{ "version": {"route_kind":"native","operation_id":"a"}, "version": {"route_kind":"legacy-cli"} }';

  assert.throws(
    () => {
      loadAnnotations(dup);
    },
    /Double-bound selector: selector "version" declared more than once in annotations/
  );
});

test('unicode-escaped duplicate selector key is caught (decode, not skip, \\uXXXX)', () => {
  // Regression for red-team's HIGH finding: JSON.parse collapses
  // "version" and "version" to the identical key "version" (last one
  // wins, silently); the raw-text scan must decode the escape to see the
  // same collision, not just skip past it.
  const dup = '{ "version": {"route_kind":"native","operation_id":"a"}, "\\u0076ersion": {"route_kind":"legacy-cli"} }';

  assert.throws(
    () => {
      loadAnnotations(dup);
    },
    /Double-bound selector: selector "version" declared more than once in annotations/
  );
});

test('an escaped quote inside one key is not confused with a different key', () => {
  // Regression for red-team's MEDIUM finding: two distinct keys `ab` and
  // `a\"b` must decode to two DIFFERENT strings, not both collapse to "ab".
  const distinctKeys = '{ "ab": {"route_kind":"legacy-cli"}, "a\\"b": {"route_kind":"legacy-cli"} }';

  const map = loadAnnotations(distinctKeys);
  assert.equal(map.size, 2);
  assert.ok(map.has('ab'));
  assert.ok(map.has('a"b'));
});

test('native route without an explicit owner_path fails the build', () => {
  const badAnnotations = {
    version: { operation_id: 'distribution.build.show' },
  };

  assert.throws(
    () => {
      generateCommandRoutes({ registry: COMMAND_REGISTRY.filter((e) => e.name === 'version'), annotations: badAnnotations });
    },
    /Native route for selector "version" requires an explicit owner_path/
  );
});

test('stale annotation fails the build', () => {
  const staleAnnotations = {
    'nonexistent-command-selector': {
      operation_id: 'fake.operation',
    },
  };

  assert.throws(
    () => {
      generateCommandRoutes({
        registry: COMMAND_REGISTRY,
        annotations: staleAnnotations,
      });
    },
    /Stale annotation: selector "nonexistent-command-selector" is absent from COMMAND_REGISTRY/
  );
});

test('explain-command-route explains native and legacy selectors and rejects unknown', () => {
  const versionInfo = explainCommandRoute('version');
  assert.equal(versionInfo.selector, 'version');
  assert.equal(versionInfo.route_kind, 'native');
  assert.equal(versionInfo.operation_id, 'distribution.build.show');
  assert.equal(versionInfo.owner_path, 'packages/distribution/rust');
  assert.deepEqual(versionInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const gateBypassInfo = explainCommandRoute('gate-bypass');
  assert.equal(gateBypassInfo.selector, 'gate-bypass');
  assert.equal(gateBypassInfo.route_kind, 'native');
  assert.equal(gateBypassInfo.operation_id, 'gate.level.show');
  assert.equal(gateBypassInfo.owner_path, 'packages/human-gate/rust');
  assert.deepEqual(gateBypassInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const addInfo = explainCommandRoute('add');
  assert.equal(addInfo.selector, 'add');
  assert.equal(addInfo.route_kind, 'legacy-cli');
  assert.equal(addInfo.legacy_payload, 'legacy-node');
  assert.equal(addInfo.owner_path, 'src/cli/command-registry.mjs');
  assert.deepEqual(addInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  assert.throws(
    () => {
      explainCommandRoute('bogus-selector');
    },
    /Unknown command selector: "bogus-selector"/
  );

  // CLI execution checks
  const versionOutput = execFileSync('node', [EXPLAIN_SCRIPT, 'version'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.match(versionOutput, /route_kind: native/);
  assert.match(versionOutput, /operation_id: distribution\.build\.show/);
  assert.match(versionOutput, /owner_path: packages\/distribution\/rust/);

  const gateBypassOutput = execFileSync('node', [EXPLAIN_SCRIPT, 'gate-bypass'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.match(gateBypassOutput, /route_kind: native/);
  assert.match(gateBypassOutput, /operation_id: gate\.level\.show/);
  assert.match(gateBypassOutput, /owner_path: packages\/human-gate\/rust/);

  assert.throws(
    () => {
      execFileSync('node', [EXPLAIN_SCRIPT, 'bogus-selector'], {
        cwd: REPO_ROOT,
        encoding: 'utf8',
        stdio: ['pipe', 'pipe', 'pipe'],
      });
    },
    (err) => {
      assert.notEqual(err.status, 0);
      assert.match(err.stderr, /Unknown command selector: "bogus-selector"/);
      return true;
    }
  );
});
