// instruction-projections.mjs — Render composed instruction sets into
// host-visible managed projections (P5).

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

import { spawnSync } from 'node:child_process';

import { canonicalJson, replaceDurably } from './native-door.mjs';
import { installationDir, mainCheckoutOfLinkedWorktree, resolveActiveHostBin, resolveHostBin } from './host-bin.mjs';
import { composeStart } from './start-context.mjs';
import { relabelPending } from './outside-labels.mjs';

export const INSTRUCTION_PROJECTION_SCHEMA_VERSION = 1;
export const PROJECTION_LEDGER_RELATIVE_PATH = '.fgos/installation/projections/ledger.json';
export const PORTABLE_AGENTS_DESTINATION = 'AGENTS.md';
export const PORTABLE_AGENTS_ADAPTER = 'portable-agents-md';
export const MANAGED_BLOCK_START = '<!-- fgos:instruction-projection:start -->';
export const MANAGED_BLOCK_END = '<!-- fgos:instruction-projection:end -->';
export const PORTABLE_HOST = '*';
export const EFFECTIVE_RULES_RELATIVE_PATH = '.fgos/instructions/effective/rules.json';
const PROJECTION_KEY = 'repo';
/** The core rules built into the host binary, for projects that compiled none (agent-start-context spec). */
export const SHIPPED_RULES_RELATIVE_PATH = 'packages/agent-context-engine/shipped/core-rules.json';
const EFFECTIVE_RULES_SCHEMA_VERSION = 1;
const CONTEXT_ENGINE_PREFIX = '\u001eFGOS-CONTEXT-ENGINE ';
const CONTEXT_ENGINE_PROTOCOL = 1;
// The regenerate step (`verify.regenerate.run`) runs this route under machine load with a cold host binary: alone it takes
// seconds, loaded it passed 60 s (seen when the land door still ran that step and refused `land-regenerate-failed`).
const CONTEXT_ENGINE_TIMEOUT_MS = 300_000;
const OUTSIDE_TEXT_PREFIX = '\u001eFGOS-OUTSIDE-TEXT ';
const OUTSIDE_TEXT_PROTOCOL = 1;
// A source the repository does not track is reported and left until a held unit equals it; that is not a refusal.
const OUTSIDE_TEXT_LEFT_REASONS = new Set(['untracked-source-not-held']);
const RULE_KINDS = ['law', 'boundary', 'procedure', 'preference', 'host-adapter'];

export class InstructionProjectionError extends Error {
  constructor(message, { code = 'INSTRUCTION_PROJECTION_ERROR', filePath, cause } = {}) {
    super(filePath ? `${message} (in ${filePath})` : message);
    this.name = 'InstructionProjectionError';
    this.code = code;
    this.filePath = filePath;
    if (cause) this.cause = cause;
  }
}

function toPosixPath(filePath) {
  return filePath.split(path.sep).join('/');
}

function safeRelativePath(filePath, label) {
  if (path.isAbsolute(filePath)) {
    throw new InstructionProjectionError(`${label} must be relative`, {
      code: 'UNSAFE_PROJECTION_PATH',
      filePath,
    });
  }
  const normalized = path.normalize(filePath);
  if (normalized === '.' || normalized === '..' || normalized.startsWith(`..${path.sep}`)) {
    throw new InstructionProjectionError(`${label} must stay inside the project root`, {
      code: 'UNSAFE_PROJECTION_PATH',
      filePath,
    });
  }
  return toPosixPath(normalized);
}

function assertNoSymlinkPath(projectRoot, relativePath, label) {
  const parts = relativePath.split('/').filter(Boolean);
  let cursor = projectRoot;
  for (const part of parts) {
    cursor = path.join(cursor, part);
    let stat;
    try {
      stat = fs.lstatSync(cursor);
    } catch (err) {
      if (err && err.code === 'ENOENT') continue;
      throw err;
    }
    if (stat.isSymbolicLink()) {
      throw new InstructionProjectionError(`${label} must not cross a symlink`, {
        code: 'UNSAFE_PROJECTION_PATH',
        filePath: cursor,
      });
    }
  }
}

/**
 * True when `projectRoot` is a linked worktree whose `.fgos/installation` is the link a head start makes: a link to
 * the installation directory of its own main checkout. The ledger behind it is the main checkout's machine state, so
 * it says nothing about the projections of this worktree. A link to any other place is not this one.
 */
function installationIsMainCheckoutLink(projectRoot) {
  const link = installationDir(projectRoot);
  if (!fs.lstatSync(link, { throwIfNoEntry: false })?.isSymbolicLink()) return false;
  // The resolver below searches upward and follows a linked `.git`. A head start puts the link only at the worktree's
  // own root, which holds its own `.git` file.
  if (!fs.lstatSync(path.join(projectRoot, '.git'), { throwIfNoEntry: false })?.isFile()) return false;
  const main = mainCheckoutOfLinkedWorktree(projectRoot);
  if (!main) return false;
  try {
    // `main` is a real path, so a main checkout whose own directory is a link never compares equal.
    return fs.realpathSync(link) === installationDir(main);
  } catch (err) {
    if (err.code === 'ENOENT') return false; // a dangling link
    throw err;
  }
}

function sha256(text) {
  return `sha256:${crypto.createHash('sha256').update(text).digest('hex')}`;
}

function projectionId(targetKey, host, destinationPath) {
  return `instruction:${targetKey}:${host}:${destinationPath}`;
}

function invalidRuleSet(message) {
  return new InstructionProjectionError(`Compiled rule set is invalid: ${message}`, {
    code: 'INVALID_RULE_SET',
    filePath: EFFECTIVE_RULES_RELATIVE_PATH,
  });
}

/** Reads the compiled set through its schema (effective-rules.v1): shape, versions, then the digest. */
export function readEffectiveRules(text) {
  let set;
  try {
    set = JSON.parse(text);
  } catch (err) {
    throw Object.assign(invalidRuleSet('not valid JSON'), { cause: err });
  }
  if (!set || typeof set !== 'object' || Array.isArray(set)) throw invalidRuleSet('not an object');
  if (set.schemaVersion !== EFFECTIVE_RULES_SCHEMA_VERSION) throw invalidRuleSet(`schemaVersion ${JSON.stringify(set.schemaVersion)} is not ${EFFECTIVE_RULES_SCHEMA_VERSION}`);
  if (!Number.isInteger(set.whenKeysVersion)) throw invalidRuleSet('whenKeysVersion is not an integer');
  if (typeof set.digest !== 'string' || !/^[0-9a-f]{64}$/.test(set.digest)) throw invalidRuleSet('digest is not 64 hex characters');
  if (!Array.isArray(set.rules)) throw invalidRuleSet('rules is not an array');
  for (const rule of set.rules) {
    const id = typeof rule?.id === 'string' ? rule.id : '(no id)';
    if (!rule || typeof rule !== 'object') throw invalidRuleSet('a rule is not an object');
    for (const field of ['id', 'owner', 'kind', 'scope', 'body']) {
      if (typeof rule[field] !== 'string') throw invalidRuleSet(`rule ${id}: ${field} is not a string`);
    }
    if (!RULE_KINDS.includes(rule.kind)) throw invalidRuleSet(`rule ${id}: kind ${JSON.stringify(rule.kind)} is unknown`);
    if (!Number.isInteger(rule.specificity)) throw invalidRuleSet(`rule ${id}: specificity is not an integer`);
    if (rule.title !== undefined && typeof rule.title !== 'string') throw invalidRuleSet(`rule ${id}: title is not a string`);
    if (!Array.isArray(rule.sources) || rule.sources.length === 0 || rule.sources.some((source) => typeof source !== 'string')) {
      throw invalidRuleSet(`rule ${id}: sources is not a non-empty list of strings`);
    }
    if (!rule.when || typeof rule.when !== 'object' || Array.isArray(rule.when)
      || Object.values(rule.when).some((values) => !Array.isArray(values) || values.some((value) => typeof value !== 'string'))) {
      throw invalidRuleSet(`rule ${id}: when is not a mapping of keys to lists of strings`);
    }
  }
  const digest = crypto.createHash('sha256').update(canonicalJson(set.rules)).digest('hex');
  if (digest !== set.digest) throw invalidRuleSet('its digest does not match its rules');
  return set;
}

function contextEngineError(code, message, extra = {}) {
  return Object.assign(new InstructionProjectionError(message, { code }), extra);
}

/**
 * Compiles the project's rule units through the host (`fgos internal context-engine compile`), which checks them
 * and writes `.fgos/instructions/effective/rules.json`. The host is `FGOS_HOST_BIN` or the activated release; with
 * neither there is no composer to run and the refusal names that.
 */
/** Runs one host route and answers its framed line; the host is `FGOS_HOST_BIN` or the activated release. */
function runHostRoute(projectRoot, args, input, prefix, what) {
  const hostBin = resolveHostBin(projectRoot);
  if (!hostBin) {
    throw contextEngineError(
      'CONTEXT_ENGINE_HOST_UNAVAILABLE',
      `No fgos host binary found to ${what} (set FGOS_HOST_BIN or activate a release)`,
    );
  }
  const run = spawnSync(hostBin, args, {
    input,
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
    timeout: CONTEXT_ENGINE_TIMEOUT_MS,
    killSignal: 'SIGKILL',
    windowsHide: true,
  });
  if (run.error) {
    throw contextEngineError('CONTEXT_ENGINE_HOST_FAILED', `The fgos host at ${hostBin} could not ${what}: ${run.error.message}`);
  }
  const answerLine = (run.stdout ?? '').split('\n').find((line) => line.startsWith(prefix));
  try {
    return JSON.parse(answerLine.slice(prefix.length));
  } catch {
    throw contextEngineError(
      'CONTEXT_ENGINE_HOST_FAILED',
      `The fgos host at ${hostBin} gave no answer to ${args.slice(0, 3).join(' ')} (exit ${run.status}): ${String(run.stderr ?? '').trim().slice(0, 300) || 'no output'}; it may predate that door`,
    );
  }
}

/**
 * Compiles the project's rule units through the host (`fgos internal context-engine compile`), which checks them
 * and writes `.fgos/instructions/effective/rules.json`. The host is `FGOS_HOST_BIN` or the activated release; with
 * neither there is no composer to run and the refusal names that.
 */
function compileRuleSet(projectRoot) {
  const line = runHostRoute(
    projectRoot,
    ['internal', 'context-engine', 'compile', '--protocol', String(CONTEXT_ENGINE_PROTOCOL)],
    `${JSON.stringify({ root: path.resolve(projectRoot) })}\n`,
    CONTEXT_ENGINE_PREFIX,
    'compile the rule units',
  );
  if (line.error) {
    throw contextEngineError('CONTEXT_ENGINE_HOST_FAILED', `The context engine failed (${line.error.code}): ${line.error.message}`);
  }
  const result = line.result ?? {};
  if (result.ok !== true) {
    const refusals = Array.isArray(result.refusals) ? result.refusals : [];
    const detail = refusals.map((refusal) => `${refusal.code}${refusal.source ? ` in ${refusal.source}` : ''}: ${refusal.message}`).join('; ');
    throw contextEngineError('CONTEXT_ENGINE_REFUSED', `The rule units are refused: ${detail || 'no detail given'}`, { refusals });
  }
  readBackRuleSet(projectRoot);
}

/**
 * Reads the compiled set back through the host a head start runs (`fgos internal start-context table`, which reads
 * `rules.json` with the same reader a start does): the activated release of the project, else the compile host
 * itself (a project with no activation, a test fixture). A set that host refuses never lands: a build whose compiler
 * is newer than the release in use (a field the release does not know) would otherwise start every head into
 * `start-rule-set-invalid` once it merged.
 */
function readBackRuleSet(projectRoot) {
  const hostBin = resolveActiveHostBin({ cwd: projectRoot, ignoreEnv: true }).bin ?? resolveHostBin(projectRoot);
  const args = ['internal', 'start-context', 'table', '--json', '--root', path.resolve(projectRoot)];
  const run = spawnSync(hostBin, args, {
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
    timeout: CONTEXT_ENGINE_TIMEOUT_MS,
    killSignal: 'SIGKILL',
    windowsHide: true,
  });
  if (!run.error && run.status === 0) return;
  const version = spawnSync(hostBin, ['--version'], { encoding: 'utf8', timeout: 10_000, windowsHide: true });
  const versionText = String(version.stdout ?? '').trim() || 'version unknown';
  const why = run.error ? run.error.message : String(run.stderr ?? '').trim().slice(0, 300) || `exit ${run.status}, no output`;
  throw contextEngineError(
    'CONTEXT_ENGINE_RULES_UNREADABLE',
    `The fgos host at ${hostBin} (${versionText}) cannot read the compiled ${EFFECTIVE_RULES_RELATIVE_PATH}: ${why}`,
  );
}

/**
 * Holds the project's outside instruction text and cuts it from its files (`fgos internal outside-text capture`),
 * before anything is compiled or written. A host that does not know the route is a refusal named
 * `outside-text-route-unavailable`, never a skip: a build that passed with outside text still in the files would
 * leave it loaded twice. A unit the capture refused (a file that moved, a hold the store refused) is a refusal too;
 * a source the repository does not track is reported in the answer and left.
 */
function captureOutsideText(projectRoot) {
  let line;
  try {
    line = runHostRoute(
      projectRoot,
      ['internal', 'outside-text', 'capture', '--protocol', String(OUTSIDE_TEXT_PROTOCOL), '--root', path.resolve(projectRoot)],
      '',
      OUTSIDE_TEXT_PREFIX,
      'capture the outside instruction text',
    );
  } catch (err) {
    if (err?.code === 'CONTEXT_ENGINE_HOST_FAILED' && /gave no answer/.test(err.message)) {
      throw contextEngineError('outside-text-route-unavailable', `The fgos host has no outside-text route: ${err.message}`);
    }
    throw err;
  }
  if (line.error) {
    throw contextEngineError('CONTEXT_ENGINE_HOST_FAILED', `The outside-text capture failed (${line.error.code}): ${line.error.message}`);
  }
  const result = line.result ?? {};
  const refused = (Array.isArray(result.refused) ? result.refused : []).filter((entry) => !OUTSIDE_TEXT_LEFT_REASONS.has(entry.reason));
  if (refused.length > 0) {
    const detail = refused.map((entry) => `${entry.path ?? `${entry.tool}/${entry.unit}`}: ${entry.reason}`).join('; ');
    throw contextEngineError('OUTSIDE_TEXT_CAPTURE_REFUSED', `Outside instruction text was not captured: ${detail}`, { refused });
  }
  return result;
}

/**
 * In the fgOS source tree (the one holding the shipped file's directory), writes the core rules of the set just
 * compiled as the shipped set: the same rules in the same order, with their own digest.
 */
function writeShippedRules(projectRoot) {
  const file = path.join(projectRoot, SHIPPED_RULES_RELATIVE_PATH);
  if (!fs.existsSync(path.dirname(file))) return;
  const set = JSON.parse(fs.readFileSync(path.join(projectRoot, EFFECTIVE_RULES_RELATIVE_PATH), 'utf8'));
  const rules = set.rules.filter((rule) => rule.owner === 'core' && !rule.origin);
  const digest = crypto.createHash('sha256').update(canonicalJson(rules)).digest('hex');
  const bytes = `${canonicalJson({ ...set, rules, digest })}\n`;
  if (!fs.existsSync(file) || fs.readFileSync(file, 'utf8') !== bytes) replaceDurably(path.dirname(file), path.basename(file), bytes, 0o644);
}

/**
 * The rules a setup start receives, chosen by the one selector (`fgos internal start-context compose`) with the
 * standing facts and the file delivery: the ids of the matched rules, and the held outside units the composer places
 * for a setup start (`outsideBlocks`, rendered by the composer and spliced here as returned). The answer must name
 * the same rule set digest as the set being rendered, so the block never mixes two sets.
 */
function selectRulesForSetup(projectRoot, effectiveSet) {
  const request = { facts: { project: path.basename(path.resolve(projectRoot)) }, payloads: [], delivery: 'agent-file' };
  let context;
  try {
    context = composeStart(projectRoot, request);
  } catch (err) {
    throw contextEngineError(err.code ?? 'START_CONTEXT_FAILED', err.message, err.refusal ? { refusal: err.refusal } : {});
  }
  if (context.ruleSetDigest !== effectiveSet.digest) {
    throw contextEngineError('START_CONTEXT_REFUSED', `The composer read rule set ${context.ruleSetDigest}, not the compiled ${effectiveSet.digest}`);
  }
  return {
    selected: new Set(Array.isArray(context.matched) ? context.matched : []),
    outsideBlocks: Array.isArray(context.outsideBlocks) ? context.outsideBlocks : [],
  };
}

function assertNoManagedMarkerLiterals(projectionContent, filePath) {
  const start = projectionContent.indexOf(MANAGED_BLOCK_START);
  const end = projectionContent.lastIndexOf(MANAGED_BLOCK_END);
  const body = projectionContent.slice(start + MANAGED_BLOCK_START.length, end);
  if (body.includes(MANAGED_BLOCK_START) || body.includes(MANAGED_BLOCK_END)) {
    throw new InstructionProjectionError('Rendered instruction projection must not contain managed marker literals', {
      code: 'UNSAFE_RENDERED_CONTENT',
      filePath,
    });
  }
}

function groupRulesByKind(rules) {
  const grouped = new Map();
  for (const rule of rules) {
    if (!grouped.has(rule.kind)) grouped.set(rule.kind, []);
    grouped.get(rule.kind).push(rule);
  }
  return grouped;
}

function renderRule(rule) {
  const lines = [
    `#### ${rule.title || rule.id}`,
    '',
    `- id: \`${rule.id}\``,
    `- source: \`${rule.sources.join('`, `')}\``,
  ];
  const body = String(rule.body ?? '').trim();
  if (body) lines.push('', body, '');
  else lines.push('');
  return lines.join('\n');
}

/**
 * The `### Outside tools` part: the held outside units a setup start placed, as the composer rendered them (inline
 * text or one skill line each). Adds a heading and the blank lines between texts, nothing else.
 */
function renderOutsideBlocks(outsideBlocks) {
  const lines = ['### Outside tools', ''];
  outsideBlocks.forEach((block, index) => {
    if (typeof block?.text !== 'string' || (block.load !== 'inline' && block.load !== 'skill')) {
      throw new InstructionProjectionError('An outside block of the setup start is malformed', { code: 'INVALID_OUTSIDE_BLOCK' });
    }
    lines.push(block.text.replace(/\n+$/, ''));
    // Consecutive skill lines are one list.
    if (!(block.load === 'skill' && outsideBlocks[index + 1]?.load === 'skill')) lines.push('');
  });
  return lines;
}

/**
 * Renders the managed AGENTS.md block from the rules `selected` names (ids), in the set's order, grouped by kind,
 * then the `outsideBlocks` the composer returned for the setup start. A rule that carries `origin` is a held outside
 * unit: only the composer places it, so the kind loop never renders it.
 */
export function renderPortableAgentsProjection(effectiveSet, selected, outsideBlocks = []) {
  const grouped = groupRulesByKind(effectiveSet.rules.filter((rule) => selected.has(rule.id) && rule.origin === undefined));
  const lines = [
    MANAGED_BLOCK_START,
    '<!-- generated by fgos instruction projection; edit canonical instruction sources, not this block -->',
    `<!-- effective-set: ${EFFECTIVE_RULES_RELATIVE_PATH}; key=${PROJECTION_KEY}; host=${PORTABLE_HOST} -->`,
    '',
    '## fgOS Effective Instructions',
    '',
  ];
  for (const kind of RULE_KINDS) {
    const rules = grouped.get(kind) ?? [];
    if (rules.length === 0) continue;
    lines.push(`### ${kind}`, '');
    for (const rule of rules) lines.push(renderRule(rule));
  }
  if (outsideBlocks.length > 0) lines.push(...renderOutsideBlocks(outsideBlocks));
  lines.push(MANAGED_BLOCK_END, '');
  return lines.join('\n');
}

export function spliceManagedProjection(existingContent, blockContent, filePath = PORTABLE_AGENTS_DESTINATION) {
  const existing = existingContent ?? '';
  const starts = markerPositions(existing, MANAGED_BLOCK_START);
  const ends = markerPositions(existing, MANAGED_BLOCK_END);
  if (
    starts.length !== ends.length ||
    starts.length > 1 ||
    (starts.length === 1 && ends[0] < starts[0])
  ) {
    throw new InstructionProjectionError('Instruction projection managed block markers are malformed', {
      code: 'MALFORMED_MANAGED_BLOCK',
      filePath,
    });
  }
  if (starts.length === 0) {
    const prefix = existing.length === 0
      ? ''
      : `${existing}${existing.endsWith('\n') ? '\n' : '\n\n'}`;
    return `${prefix}${blockContent}`;
  }
  const start = starts[0];
  const end = ends[0];
  const afterEnd = end + MANAGED_BLOCK_END.length;
  return `${existing.slice(0, start)}${blockContent.replace(/\n$/, '')}${existing.slice(afterEnd)}`;
}

function markerPositions(content, marker) {
  const positions = [];
  let index = content.indexOf(marker);
  while (index !== -1) {
    positions.push(index);
    index = content.indexOf(marker, index + marker.length);
  }
  return positions;
}

function readLedger(ledgerPath) {
  if (!fs.existsSync(ledgerPath)) {
    return { schemaVersion: INSTRUCTION_PROJECTION_SCHEMA_VERSION, projections: [] };
  }
  let parsed;
  try {
    parsed = JSON.parse(fs.readFileSync(ledgerPath, 'utf8'));
  } catch (err) {
    throw new InstructionProjectionError('Projection ledger is not valid JSON', {
      code: 'INVALID_LEDGER',
      filePath: ledgerPath,
      cause: err,
    });
  }
  if (
    !parsed ||
    parsed.schemaVersion !== INSTRUCTION_PROJECTION_SCHEMA_VERSION ||
    !Array.isArray(parsed.projections)
  ) {
    throw new InstructionProjectionError('Projection ledger has an invalid shape', {
      code: 'INVALID_LEDGER',
      filePath: ledgerPath,
    });
  }
  return parsed;
}

function serializeLedger(ledger) {
  const normalized = {
    schemaVersion: INSTRUCTION_PROJECTION_SCHEMA_VERSION,
    projections: [...ledger.projections].sort((a, b) => a.id.localeCompare(b.id)),
  };
  return `${JSON.stringify(normalized, null, 2)}\n`;
}

function upsertLedgerEntry(ledger, entry) {
  const next = {
    schemaVersion: INSTRUCTION_PROJECTION_SCHEMA_VERSION,
    projections: ledger.projections.filter((item) => item.id !== entry.id),
  };
  next.projections.push(entry);
  return next;
}

/**
 * Remembers the bytes of each file that exists; the returned call puts back whatever changed. A file that was absent
 * is left as the compile wrote it: it is derived state, and removing it would take it from another reader.
 */
function keepBytes(projectRoot, relativePaths) {
  const kept = relativePaths
    .map((relative) => path.join(projectRoot, relative))
    .filter((file) => fs.existsSync(file))
    .map((file) => ({ file, bytes: fs.readFileSync(file) }));
  return () => {
    for (const { file, bytes } of kept) {
      if (!fs.existsSync(file) || !fs.readFileSync(file).equals(bytes)) {
        replaceDurably(path.dirname(file), path.basename(file), bytes, 0o644);
      }
    }
  };
}

export function computeInstructionProjection(projectRoot, options = {}) {
  const host = options.host ?? PORTABLE_HOST;
  if (host !== PORTABLE_HOST) {
    throw new InstructionProjectionError(`Unsupported instruction projection host "${host}"`, {
      code: 'UNSUPPORTED_PROJECTION_HOST',
    });
  }
  const destinationPath = options.destinationPath ?? PORTABLE_AGENTS_DESTINATION;
  const destinationRelativePath = safeRelativePath(destinationPath, 'Instruction projection destination path');
  assertNoSymlinkPath(projectRoot, EFFECTIVE_RULES_RELATIVE_PATH, 'Effective instruction set path');
  // Outside text is held before anything composes or writes instruction files. A read-only inspection passes
  // `capture: false` and never moves a project file.
  const outside = options.capture === false ? undefined : captureOutsideText(projectRoot);
  if (outside) relabelPending(projectRoot, outside);
  // The compiler writes into the project. A read-only inspection (`capture: false`) judges that fresh compile and
  // then puts the tracked sets back: a test or a check must not leave its checkout changed.
  const restore = options.capture === false
    ? keepBytes(projectRoot, [EFFECTIVE_RULES_RELATIVE_PATH, SHIPPED_RULES_RELATIVE_PATH])
    : () => {};
  let effectiveSetContent;
  let effectiveSet;
  let selection;
  try {
    compileRuleSet(projectRoot);
    writeShippedRules(projectRoot);
    effectiveSetContent = fs.readFileSync(path.join(projectRoot, EFFECTIVE_RULES_RELATIVE_PATH), 'utf8');
    effectiveSet = readEffectiveRules(effectiveSetContent);
    // The host selects from the file on disk, so the sets are put back only after it.
    selection = selectRulesForSetup(projectRoot, effectiveSet);
  } finally {
    restore();
  }
  const { selected, outsideBlocks } = selection;
  const projectionContent = renderPortableAgentsProjection(effectiveSet, selected, outsideBlocks);
  assertNoManagedMarkerLiterals(projectionContent, destinationRelativePath);
  const ledgerEntry = Object.freeze({
    id: projectionId(PROJECTION_KEY, host, destinationRelativePath),
    kind: 'instruction-projection',
    runtime: 'local-fgos',
    source: EFFECTIVE_RULES_RELATIVE_PATH,
    effectiveSetDigest: `sha256:${effectiveSet.digest}`,
    renderAdapter: PORTABLE_AGENTS_ADAPTER,
    destinationPath: destinationRelativePath,
    ownership: 'managed-block',
    markers: { start: MANAGED_BLOCK_START, end: MANAGED_BLOCK_END },
    contentDigest: sha256(projectionContent),
  });
  return Object.freeze({
    effectiveSet,
    effectiveSetRelativePath: EFFECTIVE_RULES_RELATIVE_PATH,
    effectiveSetContent,
    projectionContent,
    destinationRelativePath,
    ledgerRelativePath: PROJECTION_LEDGER_RELATIVE_PATH,
    ledgerEntry,
    outside,
  });
}

export function inspectInstructionProjection(projectRoot, options = {}) {
  const computed = computeInstructionProjection(projectRoot, { ...options, capture: false });
  const destinationPath = path.join(projectRoot, computed.destinationRelativePath);
  const ledgerPath = path.join(projectRoot, computed.ledgerRelativePath);
  const problems = [];
  let hasManagedBlock = false;
  let hasLedgerEntry = false;

  assertNoSymlinkPath(projectRoot, computed.destinationRelativePath, 'Instruction projection destination path');
  const ledgerIsOwn = !installationIsMainCheckoutLink(projectRoot);
  if (ledgerIsOwn) assertNoSymlinkPath(projectRoot, computed.ledgerRelativePath, 'Projection ledger path');

  if (!fs.existsSync(destinationPath)) {
    hasManagedBlock = false;
  } else {
    const content = fs.readFileSync(destinationPath, 'utf8');
    const hasAnyMarker = content.includes(MANAGED_BLOCK_START) || content.includes(MANAGED_BLOCK_END);
    if (hasAnyMarker && spliceManagedProjection(content, computed.projectionContent, destinationPath) !== content) {
      problems.push(`${computed.destinationRelativePath} managed instruction block stale`);
    }
    hasManagedBlock = hasAnyMarker;
  }

  if (ledgerIsOwn && fs.existsSync(ledgerPath)) {
    const ledger = readLedger(ledgerPath);
    const existing = ledger.projections.find((entry) => entry.id === computed.ledgerEntry.id);
    hasLedgerEntry = Boolean(existing);
    if (existing && JSON.stringify(existing) !== JSON.stringify(computed.ledgerEntry)) {
      problems.push(`${computed.ledgerRelativePath} missing or stale entry ${computed.ledgerEntry.id}`);
    }
  }

  // The compiled set is rebuilt from the rule units by every compute, so it never counts as materialized state.
  const materialized = hasManagedBlock || hasLedgerEntry;
  if (hasLedgerEntry) {
    if (!hasManagedBlock) problems.push(`${computed.destinationRelativePath} missing managed instruction block`);
  }

  return Object.freeze({ passed: problems.length === 0, problems, materialized, computed });
}

export function materializeInstructionProjection(projectRoot, options = {}) {
  const computed = computeInstructionProjection(projectRoot, options);
  const destinationPath = path.join(projectRoot, computed.destinationRelativePath);
  const ledgerPath = path.join(projectRoot, computed.ledgerRelativePath);
  assertNoSymlinkPath(projectRoot, computed.destinationRelativePath, 'Instruction projection destination path');
  assertNoSymlinkPath(projectRoot, computed.ledgerRelativePath, 'Projection ledger path');

  let changed = false;
  const writeIfChanged = (filePath, content, { durable = false } = {}) => {
    const existing = fs.existsSync(filePath) ? fs.readFileSync(filePath, 'utf8') : undefined;
    if (existing === content) return;
    fs.mkdirSync(path.dirname(filePath), { recursive: true });
    if (durable) {
      // A user-owned file: keep its mode, and never leave it half written.
      const mode = existing === undefined ? 0o644 : fs.statSync(filePath).mode & 0o7777;
      replaceDurably(path.dirname(filePath), path.basename(filePath), content, mode);
    } else {
      fs.writeFileSync(filePath, content, 'utf8');
    }
    changed = true;
  };

  const existingDestination = fs.existsSync(destinationPath) ? fs.readFileSync(destinationPath, 'utf8') : '';
  const nextDestination = spliceManagedProjection(existingDestination, computed.projectionContent, destinationPath);
  writeIfChanged(destinationPath, nextDestination, { durable: true });

  const ledger = readLedger(ledgerPath);
  const nextLedger = upsertLedgerEntry(ledger, computed.ledgerEntry);
  writeIfChanged(ledgerPath, serializeLedger(nextLedger));

  return Object.freeze({ changed, computed });
}
