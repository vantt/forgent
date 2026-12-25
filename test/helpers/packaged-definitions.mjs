// packaged-definitions.mjs - the release's own definition tiers (domain task-specs, workflow stage
// operations) judged against this checkout. A shipped release cannot change after build, so these
// are release tests, not readiness: `npm test` runs them, `fgos doctor` never does. The tiers a
// project supplies stay on their doctor rows.
import fs from 'node:fs';
import path from 'node:path';

import { ensureScriptAddon } from '../../scripts/lib/git-ports.mjs';
import { ownedSkillNames } from '../../scripts/lib/skill-wrappers.mjs';
import { domainCatalog } from '../../scripts/lib/domain-dirs.mjs';
import { invokeHost } from '../../scripts/lib/host-bin.mjs';
import { parseYaml } from '../../scripts/lib/yaml.mjs';

/** This checkout: the install whose definitions these release tests judge. */
export const INSTALL_ROOT = path.resolve(import.meta.dirname, '..', '..');

const readContract = (rel) => JSON.parse(fs.readFileSync(path.join(INSTALL_ROOT, rel), 'utf8'));
// Live owner of the rigor scale: the Unit contract the Rust validator answers.
const RIGOR_VALUES = readContract('packages/execution/contracts/core-unit/unit.v1.json').rigorValues;

/** Where a domain's (or core's) task-spec of `specId` lives under `root`. */
function resolveTaskSpecPath(domain, specId, root) {
  const dir = domain === 'core' ? path.join('core', 'task-specs') : path.join('domains', domain, 'task-specs');
  return path.join(root, dir, specId.endsWith('.md') ? specId : `${specId}.md`);
}

// The domains this install ships, as the work-item door reads them: each domains/<d>/compiled.json, its registry with
// its workflows (the YAML as written; the Rust definition loader's normalisation adds nothing these checks read).
const DOMAINS = Object.fromEntries(domainCatalog({ payloadRoot: INSTALL_ROOT }).domains
  .filter(({ compiledPath }) => fs.existsSync(compiledPath))
  .map(({ name, compiledPath }) => {
    const { registry = {}, workflows = {} } = JSON.parse(fs.readFileSync(compiledPath, 'utf8'));
    return [name, { ...registry, workflows }];
  }));

ensureScriptAddon();

// Live owner: packages/execution/contracts/execution-contract/contract.json (Rust POLICY_PATCH_FIELDS mirrors it).
const POLICY_PATCH_FIELDS = new Set(readContract('packages/execution/contracts/execution-contract/contract.json').constants.policyPatchFields);


function allTaskSpecs(cwd) {
  const specs = [];
  for (const { name: domain, taskSpecsDir } of domainCatalog({ payloadRoot: cwd }).domains) {
    if (!fs.existsSync(taskSpecsDir)) continue;
    for (const file of fs.readdirSync(taskSpecsDir)) {
      if (file.endsWith('.md')) {
        specs.push({
          domain,
          specId: file.slice(0, -'.md'.length),
          filePath: path.join(taskSpecsDir, file),
        });
      }
    }
  }
  const coreRoot = path.join(cwd, 'core', 'task-specs');
  if (fs.existsSync(coreRoot)) {
    for (const file of fs.readdirSync(coreRoot)) {
      if (file.endsWith('.md')) {
        specs.push({
          domain: 'core',
          specId: file.slice(0, -'.md'.length),
          filePath: path.join(coreRoot, file),
        });
      }
    }
  }
  return specs;
}

function parseTaskSpecHeaderFields(headerLine) {
  if (!headerLine) return {};
  const parts = headerLine.split('|').map((p) => p.trim());
  const res = {};
  for (const part of parts) {
    const colonIdx = part.indexOf(':');
    if (colonIdx === -1) continue;
    const key = part.slice(0, colonIdx).trim();
    const valStr = part.slice(colonIdx + 1).trim();
    if (key === 'requires-skill' || key === 'agent') {
      if (valStr.startsWith('[') && valStr.endsWith(']')) {
        res[key] = valStr.slice(1, -1).split(',').map((s) => s.trim()).filter(Boolean);
      } else if (valStr.includes(',')) {
        res[key] = valStr.split(',').map((s) => s.trim()).filter(Boolean);
      } else if (valStr) {
        res[key] = [valStr];
      } else {
        res[key] = [];
      }
    } else {
      res[key] = valStr;
    }
  }
  return res;
}

// The definition files `fgos agents list` resolves for `cwd`, in its tier order (the project's `fgos/agents`, the
// installed domains' `agents/`, `core/agents`). A name is listed once: the first tier that holds it wins. A name
// defined twice inside one tier is the agent-type-names-unique row's finding.
export function allAgentYamlFiles(cwd) {
  const root = path.resolve(cwd);
  const { agents } = invokeHost(['agents', 'list', '--json', '--worktree', root], { dir: root, timeoutMs: 60_000 });
  return agents.map(({ name, source }) => ({
    name,
    rel: source,
    file: path.join(source.startsWith('domains/') ? INSTALL_ROOT : root, ...source.split('/')),
  }));
}

// Reads every agent file once and maps agent name to the skills it declares. A file that cannot be
// read or is not valid YAML is left out of the map and named in `problems`, never skipped silently.
export function readAgentSkills(agentFiles) {
  const agentSkillsMap = new Map();
  const problems = [];
  for (const file of agentFiles) {
    const rel = file.rel;
    let text;
    try {
      text = fs.readFileSync(file.file, 'utf8');
    } catch (error) {
      problems.push(`${rel}: cannot be read (${error.message})`);
      continue;
    }
    let definition;
    try {
      definition = parseYaml(text, { filename: rel });
    } catch (error) {
      problems.push(`${rel}: ${error.message}`);
      continue;
    }
    const declared = typeof definition?.name === 'string' ? definition.name : null;
    const skills = Array.isArray(definition?.skills) ? definition.skills.filter((skill) => typeof skill === 'string') : [];
    agentSkillsMap.set(declared ?? file.name, new Set(skills));
  }
  return { agentSkillsMap, problems };
}

// Task-spec declares agent/requires-skill, agent-type declares skills. A requires-skill claim
// resolves only when both sides hold: at least one agent-type provides it and the name is a skill
// fgOS owns (a skill source under core/skills or domains/<domain>/skills). Every pinned agent exists.
export function checkAgentClaimsResolve(cwd) {
  const agentFiles = allAgentYamlFiles(cwd);
  const { agentSkillsMap, problems: agentFileProblems } = readAgentSkills(agentFiles);

  const allProvidedSkills = new Set();
  for (const skillsSet of agentSkillsMap.values()) {
    for (const s of skillsSet) allProvidedSkills.add(s);
  }

  const taskSpecs = allTaskSpecs(cwd);
  const ownedSkills = ownedSkillNames(cwd);
  const problems = [...agentFileProblems];

  for (const spec of taskSpecs) {
    let text;
    try {
      text = fs.readFileSync(spec.filePath, 'utf8');
    } catch {
      continue;
    }
    const lines = text.split('\n');
    const headerLine = lines.find((l) => l.startsWith('domain:'));
    const parsed = parseTaskSpecHeaderFields(headerLine);

    if (Array.isArray(parsed.agent)) {
      for (const agentName of parsed.agent) {
        if (agentSkillsMap.size > 0 && !agentSkillsMap.has(agentName)) {
          problems.push(`task-spec "${spec.specId}" names unknown agent "${agentName}"`);
        }
      }
    }

    if (Array.isArray(parsed['requires-skill'])) {
      for (const reqSkill of parsed['requires-skill']) {
        const unprovided = agentSkillsMap.size > 0 && !allProvidedSkills.has(reqSkill);
        const unowned = !ownedSkills.has(reqSkill);
        if (unprovided || unowned) {
          const failed = [unprovided && 'no agent-type provides it', unowned && 'it is not an owned skill'].filter(Boolean).join(' and ');
          problems.push(`task-spec "${spec.specId}" requires skill "${reqSkill}" but ${failed}`);
        }
      }
    }
  }

  if (problems.length > 0) {
    return { passed: false, message: problems.join('; ') };
  }
  return { passed: true, message: 'every task-spec\'s requires-skill/agent eligibility declaration resolves to real agent skills' };
}

// tsk-2t9c (multi-role team harness, D6/D9 task-spec A-lite convention;
// AGENTS.md's install/setup/doctor gate): every operation a domain's Workflow
// declares names a task-spec id a step-skill will read as read-first material at
// runtime -- a missing file degrades that skill silently, so this makes the gap
// visible. Read-only (RUL9): never writes, never scaffolds a stub (a stub
// contract is worse than an absent one -- it looks authoritative while saying
// nothing).
//
// The domain registry these checks walk is code loaded from this install, and the
// task-spec/agent files it names ship in the same payload. They therefore resolve
// against the install's own root, never the target project's tree -- a plain target
// project carries no domains/ or core/ of its own.

export function checkTaskSpecsResolve(root = INSTALL_ROOT) {
  const missing = [];
  for (const [domainName, domain] of Object.entries(DOMAINS)) {
    for (const wf of Object.values(domain.workflows ?? {})) {
      for (const step of wf.steps ?? []) {
        for (const op of step.operations ?? []) {
          if (!op.taskSpec) continue;
          const specPath = resolveTaskSpecPath(domainName, op.taskSpec, root);
          if (!fs.existsSync(specPath)) {
            missing.push(`${domainName}.operations.${step.id}[${op.id || op.taskSpec}] -> "${op.taskSpec}" (${path.relative(root, specPath)} not found)`);
          }
        }
      }
    }
  }
  // A playbook names its task-specs on unit templates instead of step operations.
  for (const [domainName, domain] of Object.entries(DOMAINS)) {
    for (const wf of Object.values(domain.workflows ?? {})) {
      for (const unit of (wf.steps ?? []).flatMap((step) => step.units ?? [])) {
        const specId = unit.template?.taskSpec;
        if (specId && !fs.existsSync(resolveTaskSpecPath(domainName, specId, root))) {
          missing.push(`${wf.id}.units.${unit.id} -> "${specId}"`);
        }
      }
    }
  }
  const CORE_TASK_SPECS = [
    'fgos-routing',
    'fgos-clarifying',
    'fgos-researching',
    'fgos-lock-fence',
    'fgos-indexing',
    'distill',
  ];
  for (const specId of CORE_TASK_SPECS) {
    const specPath = resolveTaskSpecPath('core', specId, root);
    if (!fs.existsSync(specPath)) {
      missing.push(`core.taskSpec -> "${specId}" (${path.relative(root, specPath)} not found)`);
    }
  }
  if (missing.length > 0) {
    return { passed: false, message: `missing task-spec file(s): ${missing.join('; ')} -- run fgos-coding-implement's own task-spec item, or docs/knowledge/how-to-write-a-task-spec/write-a-task-spec.md` };
  }
  return { passed: true, message: 'every domain\'s taskSpecMap entry and operation resolves to a real domains/<domain>/task-specs/ file and core/task-specs/ contains all domain-agnostic task-specs' };
}

/**
 * Validates the operations each Workflow step declares, across domain workflows (Step 02 / D19).
 *
 * @param {object} [domains] Domain registry map (defaults to DOMAINS)
 * @param {string} [root] Root holding the task-specs and agents the registry names (defaults to this install)
 * @returns {string[]} List of problem descriptions, empty if all valid.
 */
export function findWorkflowStageOperationProblems(domains = DOMAINS, root = INSTALL_ROOT) {
  const problems = [];

  const agentFiles = allAgentYamlFiles(root);
  const { agentSkillsMap, problems: agentFileProblems } = readAgentSkills(agentFiles);
  problems.push(...agentFileProblems);
  const allProvidedSkills = new Set();
  for (const skillsSet of agentSkillsMap.values()) {
    for (const s of skillsSet) allProvidedSkills.add(s);
  }

  // The release's own definitions are judged, so the executors are the ones the release ships, never a project's.
  const knownExecutors = new Set([
    // executor-provider-naming (2026-09-17): executors are now named by
    // provider, not bin -- 'agy'/'codex'/'pi'/'pi-grok'/'codex-pi' no
    // longer exist as separate ids ('agy' merged into 'gemini'; 'codex'
    // and 'pi' merged into one 'openai' executor, since providerModel is
    // executor-scoped, not per-bin; 'pi-grok' renamed to 'xai'; 'codex-pi'
    // retired as a duplicate of 'pi').
    'claude',
    'gemini',
    'openai',
    'xai',
    'glm',
    'gitnexus',
    'herdr',
  ]);

  for (const [domainName, domain] of Object.entries(domains)) {
    if (!domain) continue;

    const workflows = Object.entries(domain.workflows ?? {});

    for (const [wfName, wf] of workflows) {
      if (!wf) continue;

      // The Workflow definition's own steps carry the operations (validated for
      // shape at load by src/workflow/definition.mjs); this check adds what the
      // loader cannot know: task-spec files, roleGraph roles/edges, skills.
      const operationMap = Object.fromEntries(
        (wf.steps ?? []).filter((step) => step.operations !== undefined).map((step) => [step.id, step.operations]),
      );

      for (const [stage, ops] of Object.entries(operationMap)) {
        if (!Array.isArray(ops)) {
          const msg = `${domainName}.${wfName}.${stage}.operations: must be an array of operation objects`;
          if (!problems.includes(msg)) {
            problems.push(msg);
          }
          continue;
        }

        let primaryCount = 0;
        let primaryOp = null;
        const seenOpIds = new Set();

        for (const op of ops) {
          if (!op || typeof op !== 'object' || Array.isArray(op)) {
            problems.push(`${domainName}.${wfName}.${stage}: operation item must be a non-null object`);
            continue;
          }

          const opLabel = op.id || '?';

          if (!op.id || typeof op.id !== 'string' || op.id.trim() === '') {
            problems.push(`${domainName}.${wfName}.${stage}: operation id must be a non-empty string`);
          } else if (seenOpIds.has(op.id)) {
            problems.push(`${domainName}.${wfName}.${stage}: duplicate operation id "${op.id}"`);
          } else {
            seenOpIds.add(op.id);
          }

          if (!op.taskSpec || typeof op.taskSpec !== 'string' || op.taskSpec.trim() === '') {
            problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> taskSpec must be a non-empty string`);
          } else {
            const specPath = resolveTaskSpecPath(domainName, op.taskSpec, root);
            if (!fs.existsSync(specPath)) {
              problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> taskSpec "${op.taskSpec}" (${path.relative(root, specPath)} not found)`);
            }
          }

          if (domain.roleGraph && Array.isArray(domain.roleGraph.roles)) {
            if (!op.role || typeof op.role !== 'string' || op.role.trim() === '') {
              problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> role must be a non-empty string in roleGraph.roles [${domain.roleGraph.roles.join(', ')}]`);
            } else if (!domain.roleGraph.roles.includes(op.role)) {
              problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> role "${op.role}" not in roleGraph.roles [${domain.roleGraph.roles.join(', ')}]`);
            }
          } else if (op.role !== undefined && (typeof op.role !== 'string' || op.role.trim() === '')) {
            problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> role must be a non-empty string`);
          }

          if (!Array.isArray(op.skills) || op.skills.some((s) => typeof s !== 'string')) {
            problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> skills must be an array of strings`);
          } else if (op.skills.length === 0) {
            problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> skills must be a non-empty array of skill names`);
          } else {
            for (const skill of op.skills) {
              if (typeof skill !== 'string' || skill.trim() === '') {
                problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> skill name must be a non-empty string`);
              } else if (agentSkillsMap.size > 0 && !allProvidedSkills.has(skill)) {
                problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> skill "${skill}" not provided by any registered agent-type`);
              }
            }
          }

          if (op.reason && domain.roleGraph?.edges) {
            const stageEdges = domain.roleGraph.edges[stage];
            if (!Array.isArray(stageEdges) || stageEdges.length === 0) {
              problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> reason "${op.reason}" has no declared edges for stage "${stage}" in roleGraph`);
            } else {
              const matchingEdge = stageEdges.find((e) => e.reason === op.reason && (!op.role || e.to === op.role));
              if (!matchingEdge) {
                problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> reason "${op.reason}" (target role "${op.role}") does not match any legal roleGraph edge at stage "${stage}"`);
              }
            }
          }

          if (op.dispatch !== undefined) {
            if (!['assignment', 'human-only'].includes(op.dispatch)) {
              problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> invalid dispatch mode "${op.dispatch}" (allowed: assignment, human-only)`);
            }
            if (op.dispatch === 'human-only') {
              if (op.policy?.preferExecutor) {
                problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> dispatch: human-only operation must not declare executor policy (preferExecutor)`);
              }
            }
          }

          if (op.primary) {
            primaryCount++;
            primaryOp = op;
          }

          if (op.policy !== undefined) {
            if (typeof op.policy !== 'object' || op.policy === null || Array.isArray(op.policy)) {
              problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> policy must be an object`);
            } else {
              // M12: reads the ONE allow-list PolicyPatch validation itself
              // enforces (schema.mjs's POLICY_PATCH_FIELDS) instead of a
              // second, hand-copied Set that had already drifted (missing
              // preferInvocation/repeatMode).
              const disallowedKeys = Object.keys(op.policy).filter((k) => !POLICY_PATCH_FIELDS.has(k));
              if (disallowedKeys.length > 0) {
                problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> policy contains disallowed key(s) [${disallowedKeys.join(', ')}] (allowed: ${[...POLICY_PATCH_FIELDS].join(', ')})`);
              }
              if (op.policy.rigor && !RIGOR_VALUES.includes(op.policy.rigor)) {
                problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> policy.rigor "${op.policy.rigor}" not in recognized rigors [${RIGOR_VALUES.join(', ')}]`);
              }
              if (op.policy.preferPersona) {
                if (typeof op.policy.preferPersona !== 'string' || (agentSkillsMap.size > 0 && !agentSkillsMap.has(op.policy.preferPersona))) {
                  problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> policy.preferPersona "${op.policy.preferPersona}" not a recognized agent-type`);
                }
              }
              if (op.policy.preferExecutor) {
                if (typeof op.policy.preferExecutor !== 'string' || (knownExecutors.size > 0 && !knownExecutors.has(op.policy.preferExecutor))) {
                  problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> policy.preferExecutor "${op.policy.preferExecutor}" is not a recognized executor`);
                }
              }
              if (op.policy.visibility !== undefined) {
                if (!['headless', 'visible'].includes(op.policy.visibility)) {
                  problems.push(`${domainName}.${wfName}.${stage}.operations[${opLabel}] -> policy.visibility "${op.policy.visibility}" must be "headless" or "visible"`);
                }
              }
            }
          }
        }

        if (primaryCount > 1) {
          problems.push(`${domainName}.${wfName}.${stage}: has ${primaryCount} operations marked primary: true (at most one allowed)`);
        }

        const stageSkill = (wf.steps ?? []).find((step) => step.id === stage)?.skill;
        if (primaryOp) {
          if (stageSkill && Array.isArray(primaryOp.skills) && primaryOp.skills.length > 0 && !primaryOp.skills.includes(stageSkill)) {
            problems.push(`${domainName}.${wfName}.${stage}: primary operation skills [${primaryOp.skills.join(', ')}] does not include step skill "${stageSkill}"`);
          }
        }
      }
    }
  }

  return problems;
}

export function checkDomainWorkflowOperationsCoverage(root = INSTALL_ROOT) {
  const problems = findWorkflowStageOperationProblems(DOMAINS, root);
  if (problems.length === 0) {
    return {
      passed: true,
      message: "every step operation across domain workflows resolves to valid task-specs, roles, skills, and legal roleGraph edges",
    };
  }
  return {
    passed: false,
    message: `${problems.length} workflow step operation problem(s): ${problems.join('; ')}`,
  };
}
