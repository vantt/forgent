// Drift guards for the human/agent-readable prose in COMMAND_REGISTRY
// (tsk-2so). The manifest's `description` strings are a real user surface --
// `fgos --help` prints them, and an agent reading `fgos --help --json` picks
// a verb from them -- so a description that names a stage or a function the
// codebase has since retired misroutes a reader exactly like a stale doc.
// test/cli/fgos-manifest.test.mjs already guards the manifest's SHAPE (key
// sets, flag/positional rendering, dispatcher parity); these guards cover the
// prose instead, derived from live sources so they keep working after the
// next rename rather than encoding today's retired names by hand.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { COMMAND_REGISTRY } from '../../src/cli/command-registry.mjs';
import { DEFAULT_DOMAIN, domainCatalog, readCompiledDomain } from '../../src/convention/domain-dirs.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const SRC_DIR = path.resolve(__dirname, '../../src');

/** Every prose string a reader of `fgos --help`/`--help --json` can see:
 * the verb's own description plus each parameter's, and the same for each sub-verb. */
function describedStrings() {
  const out = [];
  for (const entry of COMMAND_REGISTRY) {
    out.push({ where: `${entry.name}.description`, text: entry.description });
    for (const [param, schema] of Object.entries(entry.parameters?.properties ?? {})) {
      if (typeof schema?.description === 'string') {
        out.push({ where: `${entry.name}.${param}.description`, text: schema.description });
      }
    }
    for (const [sub, spec] of Object.entries(entry.subcommands ?? {})) {
      out.push({ where: `${entry.name}.${sub}.description`, text: spec.description });
      for (const [param, schema] of Object.entries(spec.parameters?.properties ?? {})) {
        if (typeof schema?.description === 'string') {
          out.push({ where: `${entry.name}.${sub}.${param}.description`, text: schema.description });
        }
      }
    }
  }
  return out;
}

function sourceFiles(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((ent) => {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) return sourceFiles(full);
    return ent.isFile() && full.endsWith('.mjs') ? [full] : [];
  });
}

// A judge* identifier is defined somewhere under src/ if any file declares it
// (function/const/let/class) -- deliberately NOT counting a mere mention, so a
// name that survives only inside a "judgeX is retired" comment reads as gone.
function definedJudgeNames() {
  const defined = new Set();
  const declaration = /(?:export\s+)?(?:async\s+)?(?:function|const|let|class)\s+(judge[A-Za-z0-9_]*)\b/g;
  for (const file of sourceFiles(SRC_DIR)) {
    const source = fs.readFileSync(file, 'utf8');
    for (const match of source.matchAll(declaration)) defined.add(match[1]);
  }
  return defined;
}

test('no registry description names a judge* function that no longer exists in src/', () => {
  const defined = definedJudgeNames();
  assert.ok(defined.size > 0, 'no judge* declarations found under src/ -- this guard needs updating');
  const offenders = [];
  for (const { where, text } of describedStrings()) {
    for (const match of text.matchAll(/\bjudge[A-Z][A-Za-z0-9_]*/g)) {
      if (!defined.has(match[0])) offenders.push(`${where} names "${match[0]}"`);
    }
  }
  assert.deepEqual(offenders, [], `registry prose names retired judge function(s):\n${offenders.join('\n')}`);
});

// A step the domain dropped outright (`clarify`) is retired: no new item can land on it, so
// telling a reader an item sits "at step <retired>" describes a state they cannot be in. (An
// alias such as `decompose` is not listed: it is also the name of a plan verdict, which
// descriptions legitimately use.) The test fails if `clarify` ever comes back as a live step.
test('no registry description names a step the default domain has retired', () => {
  // The steps of the default domain's default workflow that an item can be at (the ones that play a phase), read from
  // the compiled file the work-item door reads.
  const { compiledPath } = domainCatalog().domains.find((d) => d.name === DEFAULT_DOMAIN);
  const { registry, workflows } = readCompiledDomain(compiledPath);
  const steps = workflows[registry.defaultWorkflow].steps.filter((step) => step.phase).map((step) => step.id);
  assert.ok(steps.length > 0, `domain "${DEFAULT_DOMAIN}" has no walkable step -- this guard needs updating`);
  assert.equal(steps.includes('clarify'), false, 'clarify must stay retired for this guard to mean anything');
  const retired = new Set(['clarify']);
  assert.ok(retired.size > 0, `domain "${DEFAULT_DOMAIN}" has no retired step names -- this guard needs updating`);
  const offenders = [];
  for (const { where, text } of describedStrings()) {
    for (const step of retired) {
      // a standalone word only: a hyphenated value such as the friction reason `clarify-pass` is not the step
      if (new RegExp(`(?<![\\w-])${step}(?![\\w-])`).test(text)) offenders.push(`${where} names retired step "${step}"`);
    }
  }
  assert.deepEqual(offenders, [], `registry prose names retired step(s):\n${offenders.join('\n')}`);
});

// The registry is loaded from the two host-runtime files; no other test reads the join itself.
test('each registry entry is its manifest command with its route\'s store declarations under the registry names', () => {
  const contract = (name) => JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../packages/host-runtime/contracts', name), 'utf8'));
  const manifest = contract('command-manifest.json');
  const routes = contract('command-routes.json');
  assert.deepEqual(COMMAND_REGISTRY.map((e) => e.name), manifest.commands.map((c) => c.name));
  for (const [i, entry] of COMMAND_REGISTRY.entries()) {
    const route = routes[entry.name];
    const { store, native, mutatesStore, eventStoreChild, retiredFlags, ...command } = entry;
    assert.deepEqual(command, manifest.commands[i], entry.name);
    assert.equal(store, route.store, entry.name);
    assert.deepEqual(native, route.route_kind === 'native' ? true : route.native_subcommands, entry.name);
    assert.deepEqual(
      [mutatesStore, eventStoreChild, retiredFlags],
      [route.mutates_store, route.event_store_child, route.retired_flags],
      entry.name,
    );
  }
});
