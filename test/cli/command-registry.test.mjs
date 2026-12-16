// Drift guards for the human/agent-readable prose in the verb manifest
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
import { commandManifest } from '../helpers/command-manifest.mjs';
import { DEFAULT_DOMAIN, domainCatalog } from '../../scripts/lib/domain-dirs.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

/** Every prose string a reader of `fgos --help`/`--help --json` can see:
 * the verb's own description plus each parameter's, and the same for each sub-verb. */
function describedStrings() {
  const out = [];
  for (const entry of commandManifest().commands) {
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

// The Node judge* functions lived under src/, which is gone (harden-next-round acceptance 8): every judge
// now lives in a Rust crate under a snake_case name, so a camelCase judgeX in registry prose names a retired
// function.
test('no registry description names a retired camelCase judge* function', () => {
  const offenders = [];
  for (const { where, text } of describedStrings()) {
    for (const match of text.matchAll(/\bjudge[A-Z][A-Za-z0-9_]*/g)) offenders.push(`${where} names "${match[0]}"`);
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
  const { registry, workflows } = JSON.parse(fs.readFileSync(compiledPath, 'utf8'));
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
