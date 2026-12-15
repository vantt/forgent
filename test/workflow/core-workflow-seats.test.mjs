// Every shipped panel and debate unit dry-binds its declared seats through the one seat resolver (the seat-binding
// client over the Rust resolver). What the shipped definitions declare is proved over the live catalog in
// packages/workflow/rust/tests/definition.rs.

import '../helpers/process-tmp-root.mjs';
import { ensureScriptAddon } from '../../scripts/lib/git-ports.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

import { parseYaml } from '../../src/config/yaml.mjs';
import { validateWorkflow } from '../../src/workflow/definition.mjs';
import { simulateUnitBindings } from '../../src/seat-binding/client.mjs';
import { loopOf, shippedCatalog } from '../../src/native/execution-door.mjs';

ensureScriptAddon();

const dir = new URL('../../domains/council/workflows/', import.meta.url);
const workflows = fs.readdirSync(dir).filter((name) => name.endsWith('.yaml')).map((name) => {
  const raw = parseYaml(fs.readFileSync(new URL(name, dir), 'utf8'), { filename: name });
  return validateWorkflow(raw);
});

// Native-agent executors need no process or confinement registry, so the dry bind depends only on this fixture.
const FAMILIES = { alpha: 'claude', beta: 'xai', gamma: 'z-ai', delta: 'deepseek' };
function runnerConfigFor(capabilities) {
  return {
    executors: Object.fromEntries(Object.entries(FAMILIES).map(([id, family]) => [id, { agentType: id, providerModel: family }])),
    modelPolicies: Object.fromEntries(Object.values(FAMILIES).map((family) => [family, { nano: 'm', mini: 'm', standard: 'm', advanced: 'm', flagship: 'm', frontier: 'm' }])),
    capabilities: Object.fromEntries(capabilities.map((cap) => [cap, { prefer: Object.keys(FAMILIES).map((executor) => ({ executor })) }])),
  };
}

const unitsOf = (workflow) => workflow.steps.flatMap((step) => step.units.map((u) => ({ step, u })));
const isMultiSeat = (u) => {
  const loop = loopOf(u.template.pattern, shippedCatalog()) ?? u.template.pattern;
  return ['panel', 'debate'].includes(loop);
};

test('every core workflow loads and dry-binds each of its units through the resolver', async () => {
  for (const workflow of workflows) {
    const capabilities = unitsOf(workflow).map(({ u }) => u.template.capability).filter(Boolean);
    const runnerConfig = runnerConfigFor(capabilities);
    for (const { u } of unitsOf(workflow)) {
      if (!isMultiSeat(u)) continue;
      const template = u.template;
      const unit = {
        id: u.id, objective: template.objective ?? 'x', capability: template.capability, rigor: template.rigor, writes: template.writes ?? [],
        pattern: template.params ? { pattern: template.pattern, params: template.params } : template.pattern, seats: template.seats, blind: template.blind,
      };
      // Declared multi-seat units list the seats the live dry-bind must fill (Rust owns resolveSeats).
      const planned = unit.seats.map((s) => s.seat);
      const { seats } = await simulateUnitBindings(unit, runnerConfig);
      assert.deepEqual([...new Set(seats.map((s) => s.seat))], planned, `${workflow.id}/${u.id} binds exactly the seats the unit declares`);
      for (const seat of seats) assert.equal(seat.refused, undefined, `${workflow.id}/${u.id}/${seat.seat} binds`);
    }
  }
});
