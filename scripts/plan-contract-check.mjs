#!/usr/bin/env node
// plan-contract-check.mjs -- the mechanical check of the plan contract
// (core/skills/_shared/plan-contract.md). It reads plan frontmatter only through the
// YAML door (src/config/yaml.mjs) and never edits a plan. Footprint overlap, order and cycles are judged by one
// door, the host's `fgos resource-check` (a plan's phases with `--plan`, every plan with `--portfolio`): a
// blocking finding is an error, an overlap between active plans stays a warning. No host, no judgement: the
// check fails by name and never falls back to a rule of its own.
//
//   node scripts/plan-contract-check.mjs --plan plans/<dir>... one or more plans; legacy plans warn on the
//                                                             missing marker and fail only on a legacy or
//                                                             missing status, marked plans fail hard
//   node scripts/plan-contract-check.mjs --all [--root plans] every plan; same rule, plus summary and
//                                                             cross-plan overlaps
//
// Exit codes: 0 clean, 1 contract error, 2 usage or unreadable input.
import fs from 'node:fs';
import path from 'node:path';
import { cutFrontmatter, readFrontmatter } from '../src/config/yaml.mjs';
import { readConfig } from '../src/config/facade.mjs';
import { isMainModule } from './lib/is-main-module.mjs';
import { ensureAddonForScript } from './lib/git-addon-stage.mjs';
import { execFileSync, spawnSync } from 'node:child_process';
import { nativeDoor } from '../src/native/door.mjs';
import { invokeHost, resolveHostBin } from '../src/native/host-bin.mjs';

// The YAML door and the write-scope package both answer through the native addon; a checkout stages its own.
ensureAddonForScript();

// The reader of a plan's named sections (core/skills/_shared/plan-contract.md §3).

/** The sections a contract plan carries, as `[name, heading pattern]`. */
const PLAN_SECTIONS = Object.freeze([
  ['outcome', /outcome|goal/i], ['acceptance criteria', /acceptance/i], ['non-goals', /non-?goals/i],
  ['phases', /phases/i], ['owner questions', /owner questions/i], ['risks and rollback', /risk/i],
]);

/**
 * The Unattended run section (core/instructions/ready-plan-runs-unattended.md): kept out of PLAN_SECTIONS because
 * only a plan created on or after the contract check's date gate must carry it.
 */
const UNATTENDED_RUN_SECTION = Object.freeze(['unattended run', /^#{1,6}\s+Unattended run\s*$/i]);

/** The named subsections of the Unattended run section, as `[key, heading pattern]`. */
const UNATTENDED_SUBSECTIONS = Object.freeze([
  ['hostSteps', /^#{1,6}\s+Host steps\s*$/i], ['cleanup', /^#{1,6}\s+Cleanup\s*$/i],
  ['beyondTheRule', /^#{1,6}\s+Beyond the rule\s*$/i],
]);

const headingLevel = (line) => /^(#{1,6})\s/.exec(line)?.[1].length ?? 0;

/** The lines of `text`, each line inside a fenced code block (``` or ~~~) blanked: a fence holds no heading and no criterion. */
function withoutFences(text) {
  let fence = null;
  return text.split(/\r?\n/).map((line) => {
    const mark = /^\s{0,3}(`{3,}|~{3,})/.exec(line)?.[1];
    if (fence) {
      if (mark && mark[0] === fence[0] && mark.length >= fence.length) fence = null;
      return '';
    }
    if (mark) { fence = mark; return ''; }
    return line;
  });
}

/** The lines under the heading at `start` up to the next heading of the same or a higher level. */
function bodyUnder(lines, start) {
  const level = headingLevel(lines[start]);
  let end = start + 1;
  while (end < lines.length && !(headingLevel(lines[end]) > 0 && headingLevel(lines[end]) <= level)) end++;
  return lines.slice(start + 1, end);
}

/**
 * Reads the Unattended run section of `body`: `null` when there is no such heading, else `{ body, hostSteps,
 * cleanup, beyondTheRule }` where `body` is every line under the section heading and each subsection is the lines
 * under its own heading inside it, or `null` when that subsection is absent.
 */
function readUnattendedRun(body) {
  const lines = withoutFences(body);
  const start = lines.findIndex((l) => headingLevel(l) > 0 && UNATTENDED_RUN_SECTION[1].test(l));
  if (start === -1) return null;
  const inside = bodyUnder(lines, start);
  const section = { body: inside };
  for (const [key, re] of UNATTENDED_SUBSECTIONS) {
    const at = inside.findIndex((l) => headingLevel(l) > 0 && re.test(l));
    section[key] = at === -1 ? null : bodyUnder(inside, at);
  }
  return section;
}

/** The lines under the Acceptance criteria heading of `body`; `null` when there is none. */
function acceptanceCriteriaLines(body) {
  const lines = withoutFences(body);
  const re = PLAN_SECTIONS.find(([n]) => n === 'acceptance criteria')[1];
  const start = lines.findIndex((l) => headingLevel(l) > 0 && re.test(l));
  return start === -1 ? null : bodyUnder(lines, start);
}

/** Every markdown heading line of `body`. */
function headingLines(body) {
  return body.split(/\r?\n/).filter((l) => /^#{1,6}\s/.test(l));
}

/** Whether `body` has a heading matching the named plan section. */
function hasSection(body, name) {
  const re = PLAN_SECTIONS.find(([n]) => n === name)?.[1];
  return re ? headingLines(body).some((h) => re.test(h)) : false;
}

export const CONTRACT_MARKER = 'plan-v1';
// Plans already under the contract before this rule cite no backlog id; only plans created from this date on must.
export const BACKLOG_SOURCE_REQUIRED_FROM = '2026-11-22';
// Plans written before the Authority-map rule carry no map; only plans created from this date on must.
export const AUTHORITY_MAP_REQUIRED_FROM = '2026-11-24';
/** A plan created on or after this date must carry the Unattended run section to be `ready`. */
export const UNATTENDED_RUN_REQUIRED_FROM = '2026-11-28';
/** A plan created on or after this date carries a footprint at every status, not only when `ready` or `running`. */
export const FOOTPRINT_REQUIRED_FROM = '2026-12-01';
/** A done plan created on or after this day lists every source row its closing report names as debt in `keepOpen`. */
export const KEEP_OPEN_REQUIRED_FROM = '2026-12-09';
// The plan vocabulary has one source, shared with the Rust portfolio reader and the head-name resolver.
const VOCABULARY = JSON.parse(fs.readFileSync(new URL('../packages/supervision/contracts/plan-vocabulary.v1.json', import.meta.url), 'utf8'));
export const STATUSES = VOCABULARY.statuses;
// A phase row may also be `parked`; a plan status may not.
export const PHASE_STATUSES = VOCABULARY.phaseStatuses;
// Legacy status values and the contract value each one is rewritten to when the plan is migrated.
export const LEGACY_STATUS = {
  pending: 'draft', proposed: 'draft', todo: 'ready', 'in-progress': 'running',
  completed: 'done', complete: 'done', landed: 'done', done: 'done', approved: 'ready', cancelled: 'withdrawn', archived: 'withdrawn',
  partial: 'draft', deferred: 'withdrawn',
};

export function resolveLegacyStatus(status) {
  if (typeof status !== 'string') return undefined;
  const s = status.trim();
  if (Object.hasOwn(LEGACY_STATUS, s)) return LEGACY_STATUS[s];
  const firstWord = s.split(/[\s(]/)[0];
  return Object.hasOwn(LEGACY_STATUS, firstWord) ? LEGACY_STATUS[firstWord] : undefined;
}
const PRIORITIES = VOCABULARY.priorities;
const TABLE_COLUMNS = VOCABULARY.tableColumns;
export const LANES = VOCABULARY.lanes;
export const FAST_LANE = VOCABULARY.fastLane;

// An Identity role: `<kind>:<name>`, e.g. `lead:S6A` or `head:lead-forgent-261119-1142-supervisor-l`.
const LEAD_ROLE = /^[a-z]+:[A-Za-z0-9][A-Za-z0-9._-]*$/;
// An Identity machine id; mirrors fgos_identity::machine::valid_machine_id.
const MACHINE_ID = /^[a-z0-9][a-z0-9-]{1,62}$/;

/**
 * The machines Identity knows, read through the `fgos identity` verbs and never from state files: this machine's
 * id (`identity machine`) and every machine whose key it pinned (`identity pins`). One read per run, kept in
 * `known`, which is `null` once Identity could not answer (never retried per plan; the caller warns once).
 * A test replaces `read` and calls `reset` around its case.
 */
export const IDENTITY = {
  known: undefined,
  warned: false,
  read() {
    const local = invokeHost(['identity', 'machine', '--json']).id;
    const pins = invokeHost(['identity', 'pins', '--json']).pins ?? [];
    return new Set([local, ...pins.map((pin) => pin.machineId)]);
  },
  reset() {
    this.known = undefined;
    this.warned = false;
  },
  /** `true`, `false`, or `'unreadable'`. */
  knows(host) {
    if (this.known === undefined) {
      try {
        this.known = this.read();
      } catch {
        this.known = null;
      }
    }
    return this.known === null ? 'unreadable' : this.known.has(host);
  },
};

function hostWarning(host) {
  const known = IDENTITY.knows(host);
  if (known === true) return undefined;
  if (known === 'unreadable') {
    if (IDENTITY.warned) return undefined;
    IDENTITY.warned = true;
    return 'Identity could not be read, so host was not checked against known machines';
  }
  return `host ${host} is not a machine Identity knows (not this machine, and no machine whose key it pinned)`;
}
// A backlog item id minted by Identity: `p-` plus 10 lowercase base32 characters.
const BACKLOG_ID = /^p-[a-z2-7]{10}$/;

/** The backlog ids among `source` whose row file under `backlogDir` has `status: done`; a missing directory or row names none. */
function doneBacklogRows(source, backlogDir) {
  let files;
  try { files = fs.readdirSync(backlogDir); } catch { return []; }
  return source.filter((s) => BACKLOG_ID.test(s)).filter((id) => {
    const name = files.find((f) => f.startsWith(`${id}-`) || f === `${id}.md`);
    if (!name) return false;
    const file = path.join(backlogDir, name);
    try { return readFrontmatter(fs.readFileSync(file, 'utf8'), file).meta.status === 'done'; } catch { return false; }
  });
}

/** The backlog ids named under a `## Named debt` heading of one closing report, up to the next heading. */
function namedDebtIds(text) {
  const ids = new Set();
  let inside = false;
  for (const line of text.split(/\r?\n/)) {
    const heading = line.match(/^#{1,6}\s+(\S.*)$/);
    if (heading) { inside = /^named debt\s*#*$/i.test(heading[1].trim()); continue; }
    if (inside) for (const id of line.match(/\bp-[a-z2-7]{10}\b/g) ?? []) ids.add(id);
  }
  return [...ids];
}

/** Errors for a source row a closing report names as debt while the plan does not list it in `keepOpen`. */
function keepOpenErrors(dir, source, keepOpen) {
  const reports = path.join(dir, 'reports');
  let names;
  try { names = fs.readdirSync(reports).filter((f) => /closing.*\.md$/i.test(f)).sort(); } catch { return []; }
  const errors = [];
  for (const name of names) {
    const text = readIfFile(path.join(reports, name));
    if (text === undefined) continue;
    for (const id of namedDebtIds(text)) {
      if (source.includes(id) && !keepOpen.includes(id)) errors.push(`reports/${name} names source row ${id} under Named debt, but keepOpen does not list it`);
    }
  }
  return errors;
}

const strings = (v) => Array.isArray(v) && v.every((s) => typeof s === 'string' && s.trim() !== '');

/**
 * Where the check gets the footprint, order and cycle judgement: the host's `fgos resource-check ... --json`, never a
 * rule of its own. `plan(dir)` judges one plan's phases; `portfolio(plansRoot, focus)` judges every plan under
 * `plansRoot`, narrowed to the plan named `focus` when given. Each answers the referee's document (`verdict`,
 * `findings`, `collisions`) or throws; a `reject` is an answer, not a failure. Without a host binary both throw by
 * name. A test replaces both.
 */
export const HOST_REFEREE = {
  /** One host call run in `cwd`: the `data` of the answer (an fgos.v1 envelope or a bare document). */
  call(args, cwd) {
    const hostBin = resolveHostBin();
    if (!hostBin) {
      throw new Error('Rust host binary unavailable: footprint, order and cycle judgement is `fgos resource-check` and has no fallback');
    }
    const ran = spawnSync(hostBin, ['resource-check', ...args, '--json'], { cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, timeout: 120000 });
    if (ran.error) throw new Error(`fgos resource-check ${args.join(' ')} could not run: ${ran.error.message}`);
    let doc;
    try { doc = JSON.parse(ran.stdout); } catch {
      throw new Error(`fgos resource-check ${args.join(' ')} gave no verdict (exit ${ran.status}): ${(ran.stderr || ran.stdout).trim().slice(0, 300)}`);
    }
    const data = doc?.contract === 'fgos.v1' ? doc.data : doc;
    if (typeof data?.verdict !== 'string' || !Array.isArray(data.findings)) {
      throw new Error(`fgos resource-check ${args.join(' ')} gave no verdict (exit ${ran.status}): ${(ran.stderr || '').trim().slice(0, 300)}`);
    }
    return data;
  },
  plan(dir) { return HOST_REFEREE.call(['--plan', path.resolve(dir)], process.cwd()); },
  portfolio(plansRoot, focus) {
    const root = path.resolve(plansRoot);
    // The door reads the `plans/` directory of its working directory.
    if (path.basename(root) !== 'plans') throw new Error(`the cross-plan judgement reads a directory named plans, not ${path.basename(root)}`);
    return HOST_REFEREE.call(['--portfolio', ...(focus ? ['--plan', focus] : [])], path.dirname(root));
  },
};
/** The seam the check reads through; a test replaces its `plan` and `portfolio`, never `HOST_REFEREE`. */
export const REFEREE = { plan: (dir) => HOST_REFEREE.plan(dir), portfolio: (root, focus) => HOST_REFEREE.portfolio(root, focus) };

const shown = (value) => (typeof value === 'string' ? value : JSON.stringify(value) ?? '').slice(0, 200);

/** The errors of a referee answer: one per blocking finding, naming code, nodes and evidence; a bare reject still fails. */
export function blockingErrorsOf(answer, scope) {
  const errors = answer.findings.filter((f) => f.class === 'blocking')
    .map((f) => `${scope}: ${f.code}${f.nodes?.length ? ` (${f.nodes.join(', ')})` : ''}${f.evidence === undefined ? '' : `: ${shown(f.evidence)}`}`);
  if (answer.verdict === 'reject' && !errors.length) errors.push(`${scope}: the referee rejected without naming a finding`);
  return errors;
}

/** The warnings of a portfolio answer for plan `dir`: one per overlap with another active plan, with the entries shared. */
export function overlapWarningsOf(answer, dir) {
  return (answer.collisions ?? []).filter((c) => c.a === dir || c.b === dir)
    .map((c) => `footprint overlaps another active plan ${c.a === dir ? c.b : c.a} on ${c.shared.join(', ')}`);
}

const cells = (line) => line.trim().replace(/^\|/, '').replace(/\|$/, '').split(/(?<!\\)\|/).map((c) => c.trim());
const links = (c) => c.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1');
const plain = (c) => links(c).replace(/[`*]/g, '').trim();
const idList = (c) => plain(c).split(/[,;]/).map((s) => s.trim()).filter((s) => s && !/^(-|none|—|n\/a)$/i.test(s));
// A footprint cell with no entry is a table shape error; whether each entry is a repo-relative path or glob is the referee's judgement.
const hasEntries = (c) => c.split(/,|<br\s*\/?>/i).some((e) => e.trim() !== '');

/**
 * The phase table of `body`: the one markdown table whose header names a footprint column, as `{ header, rows }`.
 * `null` when no table has one; `{ ambiguous: n }` when several do. Mirrors the supervisor's reader
 * (packages/supervision/rust/src/portfolio.rs, `read_phase_table`).
 */
export function findPhaseTable(body) {
  const lines = body.split(/\r?\n/);
  const found = [];
  for (let i = 0; i < lines.length; i++) {
    if (!lines[i].trimStart().startsWith('|')) continue;
    let j = i;
    while (j < lines.length && lines[j].trimStart().startsWith('|')) j++;
    const block = lines.slice(i, j);
    const header = cells(block[0]).map((h) => h.toLowerCase().replace(/[^a-z]/g, ''));
    if (header.includes('footprint')) found.push({ header, rows: block.slice(2).map((l) => cells(l)) });
    i = j;
  }
  if (found.length > 1) return { ambiguous: found.length };
  return found[0] ?? null;
}

const WAVE = /^\+?[0-9]+$/;
// `Parked: <reason>; lifts: <who>`, the line under a parked phase file's H1 (read by portfolio.rs `read_parked`).
const PARKED_LINE = /^Parked:\s*\S.*;\s*lifts:\s*\S/;
const readIfFile = (f) => { try { return fs.readFileSync(f, 'utf8'); } catch { return undefined; } };
function firstLineAfterH1(text) {
  const lines = text.split(/\r?\n/);
  const h1 = lines.findIndex((l) => l.startsWith('# '));
  if (h1 < 0) return '';
  return (lines.slice(h1 + 1).find((l) => l.trim()) ?? '').trim();
}
const HISTORICAL = new Set(['done', 'withdrawn']);

/** The id, linked phase file and lower-cased status of each row of a phase table, read one way for every check. */
function phaseRowsOf(table) {
  const at = (name) => table.header.indexOf(name);
  return table.rows.map((r) => ({
    id: plain(r[at('id')] ?? ''), status: plain(r[at('status')] ?? '').toLowerCase(),
    file: /\]\(([^)\s]+)\)/.exec(r[at('title')] ?? '')?.[1],
  }));
}

/**
 * Checks the phase table, as the supervisor's reader refuses it: a table that exists is read strictly whatever the
 * plan's status (a column missing, no rows, several tables with a footprint column, a wave that is not an integer
 * from 1, a duplicate id); a missing table is an error only for a plan that is `ready` or `running`.
 */
function checkPhaseTable(body, errors, status, dir) {
  const start = errors.length;
  const table = findPhaseTable(body);
  const strict = status === 'ready' || status === 'running';
  if (!table) { if (strict) errors.push('no phase table with a footprint column'); return; }
  if (table.ambiguous) { errors.push(`${table.ambiguous} tables have a footprint column: a plan has one phase table`); return; }
  const missing = TABLE_COLUMNS.filter((c) => !table.header.includes(c));
  if (missing.length) { errors.push(`phase table lacks columns: ${missing.join(', ')}`); return; }
  const at = (name) => table.header.indexOf(name);
  const phases = phaseRowsOf(table).map((p, n) => ({
    ...p, deps: idList(table.rows[n][at('dependson')] ?? ''), hasFootprint: hasEntries(table.rows[n][at('footprint')] ?? ''),
    wave: plain(table.rows[n][at('wave')] ?? ''),
  }));
  if (!phases.length) { errors.push('phase table has no rows'); return; }
  const byId = new Map();
  for (const p of phases) {
    if (!p.id) errors.push('phase row without an id');
    else if (byId.has(p.id)) errors.push(`phase id ${p.id} appears twice`);
    else byId.set(p.id, p);
    const wave = WAVE.test(p.wave) ? Number(p.wave) : NaN;
    p.wave = Number.isSafeInteger(wave) && wave >= 1 && wave <= 0xffffffff ? wave : NaN;
    if (Number.isNaN(p.wave)) errors.push(`phase ${p.id}: wave must be an integer from 1`);
    if (!p.hasFootprint) errors.push(`phase ${p.id}: footprint is empty`);
    if (!PHASE_STATUSES.includes(p.status)) errors.push(`phase ${p.id}: status "${p.status}" is not one of ${PHASE_STATUSES.join(', ')}`);
    else if (p.status === 'parked') {
      const text = p.file && dir ? readIfFile(path.join(dir, p.file)) : undefined;
      if (text === undefined || !PARKED_LINE.test(firstLineAfterH1(text))) errors.push(`phase ${p.id}: a parked phase's file carries \`Parked: <reason>; lifts: <q-id | plan dir | persona>\` directly under its H1`);
    }
  }
  for (const p of phases) for (const d of p.deps) {
    if (!byId.has(d)) errors.push(`phase ${p.id}: depends on unknown phase ${d}`);
  }
  // Order, layers, overlap and footprint entries are the referee's judgement, for phases that can still run: a
  // finished or withdrawn phase, and every phase of a finished or withdrawn plan, is history no lane can change.
  // A table the shape rules above already refuse is not sent.
  if (HISTORICAL.has(status) || errors.length > start) return;
  if (!phases.some((p) => !HISTORICAL.has(p.status))) return;
  try {
    const answer = REFEREE.plan(dir);
    // A footprint entry that is not a repo-relative path or glob fails a plan only once it is ready or running.
    if (!strict) {
      answer.findings = answer.findings.filter((f) => f.code !== 'footprint-entry-invalid');
      if (!answer.findings.some((f) => f.class === 'blocking')) answer.verdict = 'accept';
    }
    errors.push(...blockingErrorsOf(answer, 'phases'));
  } catch (e) { errors.push(`cannot judge the phases: ${e.message}`); }
}

export const PHASE_STEP_LIMIT = 8;

/** Top-level numbered steps under a phase file's `## Steps` heading (fenced code and indented lines do not count). */
export function countPhaseSteps(text) {
  let inSteps = false, fenced = false, count = 0;
  for (const line of text.split(/\r?\n/)) {
    if (/^\s*(```|~~~)/.test(line)) { fenced = !fenced; continue; }
    if (fenced) continue;
    if (/^##\s/.test(line)) { inSteps = /^##\s+Steps\s*$/i.test(line); continue; }
    if (inSteps && /^\d+\.\s/.test(line)) count += 1;
  }
  return count;
}

/** One warning per linked phase file with more than PHASE_STEP_LIMIT numbered steps; never an error. */
function phaseSizeWarnings(body, status, dir) {
  const table = findPhaseTable(body);
  if (!table || table.ambiguous || !dir || HISTORICAL.has(status)) return [];
  const warnings = [];
  for (const { file, status: rowStatus } of phaseRowsOf(table)) {
    if (HISTORICAL.has(rowStatus)) continue;
    const text = file ? readIfFile(path.join(dir, file)) : undefined;
    if (text === undefined) continue;
    const steps = countPhaseSteps(text);
    if (steps > PHASE_STEP_LIMIT) warnings.push(`phase file ${file} has ${steps} numbered steps (more than ${PHASE_STEP_LIMIT}): split the phase`);
  }
  return warnings;
}

/**
 * Where the check gets the component authority model: the host's `fgos authority model --json`, never a model
 * file (only the Rust crate reads the model). The answer is `{ authority: 'inactive' }` where the project has no
 * model, else the model itself. Read once per process; a test replaces `read`.
 */
export const AUTHORITY = {
  cache: undefined,
  read() {
    if (this.cache === undefined) {
      try { this.cache = { model: invokeHost(['authority', 'model', '--json']) }; } catch (err) { this.cache = { error: err }; }
    }
    if (this.cache.error) throw this.cache.error;
    return this.cache.model;
  },
  /**
   * One `fgos authority check --plan --input - --json` over the placement rows of a plan: the report document
   * (`{ ok, violations, problems, ... }`). A failing check exits 1 and still prints its report, so the report is
   * read from stdout whatever the exit status; a host that prints none is an error. A test replaces `checkPlan`.
   */
  checkPlan(rows) {
    const hostBin = resolveHostBin();
    if (!hostBin) throw new Error('Rust host binary unavailable');
    const args = ['authority', 'check', '--plan', '--input', '-', '--json', '--dir', process.cwd()];
    let stdout;
    try {
      stdout = execFileSync(hostBin, args, { input: JSON.stringify(rows), encoding: 'utf8', stdio: ['pipe', 'pipe', 'pipe'], maxBuffer: 16 * 1024 * 1024, timeout: 60000 });
    } catch (err) {
      stdout = err.stdout ? err.stdout.toString('utf8') : '';
      if (!stdout.trim()) throw new Error(err.stderr?.toString('utf8').trim() || err.message);
    }
    const envelope = JSON.parse(stdout);
    return envelope?.data ?? envelope;
  },
};

/** The question rows of the host's raw `questions ... --json` document (`{needsYou, questions: [...]}`, or a bare array). */
export function questionRowsOf(doc) {
  const list = Array.isArray(doc) ? doc : (doc?.data?.questions ?? doc?.questions);
  if (!Array.isArray(list)) throw new Error('the listing has no questions array');
  return list;
}

const ANSWERED_STATES = new Set(['answered', 'acked']);

/** `Map<id, state>` of the answered and acked rows of the host's raw listing; every other state is left out. */
export function answeredStatesOf(doc) {
  return new Map(questionRowsOf(doc).filter((q) => ANSWERED_STATES.has(q.state)).map((q) => [q.id, q.state]));
}

/** One host read of `fgos questions <args> --json`, parsed: the raw JSON document, not an fgos.v1 envelope. */
function hostQuestions(args) {
  const hostBin = resolveHostBin();
  if (!hostBin) throw new Error('Rust host binary unavailable');
  // The read takes seconds from a confined session: call the binary directly with a long timeout.
  const out = execFileSync(hostBin, ['questions', ...args, '--json', '--dir', process.cwd()], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 64 * 1024 * 1024, timeout: 60000 });
  return JSON.parse(out);
}

/** The `state` of the one question in the host's `questions show --json` document (`{question: {...}}`, enveloped or bare). */
export function shownStateOf(doc) {
  const question = doc?.data?.question ?? doc?.question;
  if (typeof question?.state !== 'string') throw new Error('the question has no state');
  return question.state;
}

/**
 * Where the check reads whether an owner question is answered. `read()` is one host read of the answered listing
 * (`fgos questions list --answered --json`, a few KB: the full `--all` listing is ~171 KB and a confined head's
 * request window refuses it `reply-too-large`), kept to answered and acked rows. That listing omits acked rows, so
 * `stateOf(id)` asks `fgos questions show <id> --json` for a cited id the map lacks. One read per process (and per
 * id), a failed one included; a question neither read knows counts as unanswered. A failed read throws and is
 * reported, never read as an empty set. A test replaces `read` and `show`.
 */
export const QUESTIONS = {
  cache: undefined,
  shown: new Map(),
  read() {
    if (this.cache === undefined) {
      try {
        this.cache = { map: answeredStatesOf(hostQuestions(['list', '--answered'])) };
      } catch (err) {
        this.cache = { error: new Error(`cannot read the answered owner questions (fgos questions list --answered --json): ${err.message}`) };
      }
    }
    if (this.cache.error) throw this.cache.error;
    return this.cache.map;
  },
  show(id) {
    if (!this.shown.has(id)) {
      try {
        this.shown.set(id, { state: shownStateOf(hostQuestions(['show', id])) });
      } catch (err) {
        this.shown.set(id, { error: new Error(`cannot read owner question ${id} (fgos questions show ${id} --json): ${err.message}`) });
      }
    }
    const entry = this.shown.get(id);
    if (entry.error) throw entry.error;
    return entry.state;
  },
  /** The state of `id`: from the answered map, else from `show`. */
  stateOf(id) {
    return this.read().get(id) ?? this.show(id);
  },
};

const NONE = /^none\.?$/i;
const QUESTION_ID = /\bq-[a-z0-9]+\b/i;

/** The table rows (header and separator dropped) of `lines`, plus the non-table prose lines that are not blank. */
function tableAndProse(lines) {
  const rows = lines.filter((l) => l.trimStart().startsWith('|')).map(cells);
  return { rows: rows.slice(2), prose: lines.map((l) => l.trim()).filter((l) => l && !l.startsWith('|')) };
}

/** Whether the first prose line opens with the word `None.`; text after it explains the answer. */
const startsWithNone = (prose) => NONE.test((prose[0] ?? '').replace(/[`*]/g, '').split(/\s/)[0]);

/** The list item a criterion line starts, or `null` when the line is not a top-level item. */
const TOP_LEVEL_ITEM = /^(?:\d+[.)]|[-*+])\s+(.*)$/;

/**
 * The Unattended-run rule for a `ready` plan (core/instructions/ready-plan-runs-unattended.md): the section exists;
 * Host steps is `None.` or a table whose rows each name an argv starting with `fgos ` and an executor; every
 * top-level acceptance criterion starts `[core]` or `[debt-ok]` (a release-provable core one is `[core][live-proof: <owner>]`); Beyond the rule is `None.` or a table whose rows
 * each name an answered `q-` id. Reads shape only: whether the permission table allows an argv is the validator's.
 */
function checkUnattendedRun(body, errors) {
  const section = readUnattendedRun(body);
  if (!section) { errors.push('missing section: unattended run'); return; }
  const { hostSteps, beyondTheRule } = section;
  if (!hostSteps) {
    errors.push('unattended run: missing subsection "Host steps" (write `None.` or a table of step, argv, executor)');
  } else {
    const { rows, prose } = tableAndProse(hostSteps);
    if (!rows.length && !startsWithNone(prose)) {
      errors.push('unattended run: Host steps is neither `None.` nor a table of step, argv, executor');
    }
    for (const row of rows) {
      const step = plain(row[0] ?? '') || '(unnamed step)';
      if (!/^fgos\s+\S/.test(plain(row[1] ?? ''))) errors.push(`unattended run: host step "${step}" has no argv starting with "fgos "`);
      if (!plain(row[2] ?? '')) errors.push(`unattended run: host step "${step}" has no executor`);
    }
  }
  const criteria = acceptanceCriteriaLines(body) ?? [];
  for (const line of criteria) {
    const item = TOP_LEVEL_ITEM.exec(line);
    if (!item) continue;
    if (!/^\[(core|debt-ok)\]/.test(item[1])) {
      errors.push(`unattended run: acceptance criterion is not marked [core] or [debt-ok]: ${item[1].slice(0, 80)}`);
    } else if (/^\[(?:core|debt-ok)\]\[live-proof\b/.test(item[1]) && !/^\[core\]\[live-proof:\s*[^\]\s][^\]]*\]/.test(item[1])) {
      errors.push(`unattended run: a live-proof criterion must be [core][live-proof: <owner>]: ${item[1].slice(0, 80)}`);
    }
  }
  if (!beyondTheRule) {
    errors.push('unattended run: missing subsection "Beyond the rule" (write `None.` or a table of item, question)');
    return;
  }
  const { rows, prose } = tableAndProse(beyondTheRule);
  // Prose after `None.` explains the answer; only a section with no table must lead with the word.
  if (!rows.length && !startsWithNone(prose)) {
    errors.push('unattended run: Beyond the rule is neither `None.` nor a table of item, question');
  }
  if (!rows.length) return;
  const stateOf = (id) => {
    try { return { state: QUESTIONS.stateOf(id) }; } catch (e) { return { error: e.message }; }
  };
  for (const row of rows) {
    const item = plain(row[0] ?? '') || '(unnamed item)';
    const id = QUESTION_ID.exec(row.slice(1).join(' '))?.[0];
    if (!id) { errors.push(`unattended run: beyond-the-rule item "${item}" names no q- question id`); continue; }
    const { state, error } = stateOf(id);
    if (error) errors.push(`unattended run: beyond-the-rule item "${item}" (${id}): cannot read the question store: ${error}`);
    else if (!ANSWERED_STATES.has(state)) errors.push(`unattended run: beyond-the-rule item "${item}" (${id}) is not answered (${state ?? 'unknown to the question store'})`);
  }
}

const DECLARE_KINDS = ['component', 'door', 'contract'];
const DECLARE_LINE = new RegExp(`^declare:\\s*(${DECLARE_KINDS.join('|')})\\s+[A-Za-z0-9][A-Za-z0-9-]*$`);

/** The ids a model row can be named by in an Authority map: component and contract ids, door slugs. */
function modelRowIds(model) {
  return new Set([
    ...(model.components ?? []).map((row) => row.id),
    ...(model.contracts ?? []).map((row) => row.id),
    ...(model.doors ?? []).map((row) => row.slug),
  ]);
}

/** The lines of the Authority map section of `body`: from its heading to the next heading; `null` when absent. */
function authorityMapLines(body) {
  const lines = body.split(/\r?\n/);
  const start = lines.findIndex((l) => /^#{1,6}\s/.test(l) && /authority map/i.test(l));
  if (start === -1) return null;
  const rest = lines.slice(start + 1);
  const end = rest.findIndex((l) => /^#{1,6}\s/.test(l));
  return end === -1 ? rest : rest.slice(0, end);
}

/**
 * The Authority-map rule for a `draft` or `ready` plan (plan-contract.md §3): the section exists, each row of its
 * table names a row of the model or a `declare: <kind> <id>` line, and a line that says `overlaps` carries
 * `survivor:`; a row whose Note carries `at: <path>` is placed by the host (`fgos authority check --plan`). Skipped where the project has no model, and for plans created before AUTHORITY_MAP_REQUIRED_FROM.
 */
function checkAuthorityMap(body, errors) {
  let model;
  try { model = AUTHORITY.read(); } catch (e) { errors.push(`cannot read the authority model: ${e.message}`); return; }
  if (model?.authority === 'inactive') return;
  const lines = authorityMapLines(body);
  if (lines === null) { errors.push('missing section: authority map'); return; }
  const known = modelRowIds(model ?? {});
  const tableRows = lines.filter((l) => l.trimStart().startsWith('|')).map(cells).slice(2);
  for (const row of tableRows) {
    const cell = row[1] ?? '';
    const tokens = /`/.test(cell) ? [...cell.matchAll(/`([^`]*)`/g)].map((m) => m[1].trim()) : plain(cell).split(/[,;]/).map((s) => s.trim());
    for (const token of tokens.filter(Boolean)) {
      if (/^declare:/i.test(token)) {
        if (!DECLARE_LINE.test(token)) errors.push(`authority map: "${token}" is not "declare: ${DECLARE_KINDS.join('|')} <id>"`);
      } else if (!known.has(token)) {
        errors.push(`authority map names "${token}", which is not a row of the model and not a declare: line`);
      }
    }
    if (!tokens.some(Boolean)) errors.push(`authority map: the row for "${plain(row[0] ?? '')}" names no model row`);
  }
  for (const line of lines.filter((l) => l.trimStart().startsWith('|'))) {
    if (/\boverlaps\b/i.test(line) && !/survivor:/i.test(line)) errors.push(`authority map: an overlap names no survivor (write "survivor: <id>; retired: <path>"): ${plain(line).slice(0, 80)}`);
  }
  const placements = placementRows(tableRows, model ?? {});
  if (placements.length) checkPlacements(placements, errors);
}

const LAYERING_VALUE = /\b([a-z][a-z-]*)=([A-Za-z0-9][A-Za-z0-9._-]*)/g;
const AT_NOTE = /\bat:\s*([^\s,;`]+)/i;
const USES_NOTE = /\buses:\s*([^;`]*)/i;

/**
 * The placement rows an Authority map asks the host to check: each table row whose Note carries `at: <path>`.
 * A `declare: component <id>` row also carries the layering values (`stack=..., hexagon=...`) of the new component;
 * `uses: <path>, <path>` names the files the new code is expected to depend on. Rows without `at:` yield nothing.
 */
function placementRows(tableRows, model) {
  const components = new Set((model.components ?? []).map((row) => row.id));
  const out = [];
  for (const row of tableRows) {
    const note = plain(row[2] ?? '');
    const at = AT_NOTE.exec(note)?.[1];
    if (!at) continue;
    const cell = row[1] ?? '';
    const tokens = /`/.test(cell) ? [...cell.matchAll(/`([^`]*)`/g)].map((m) => m[1].trim()) : plain(cell).split(/[,;]/).map((s) => s.trim());
    const declared = tokens.map((t) => /^declare:\s*component\s+(\S+)$/i.exec(t)?.[1]).find(Boolean);
    const component = declared ?? tokens.find((t) => components.has(t));
    const placed = { path: at };
    if (component) placed.component = component;
    if (declared) {
      const layerings = Object.fromEntries([...note.replace(AT_NOTE, '').replace(USES_NOTE, '').matchAll(LAYERING_VALUE)].map((m) => [m[1], m[2]]));
      if (Object.keys(layerings).length) placed.layerings = layerings;
    }
    const uses = USES_NOTE.exec(note)?.[1].split(',').map((s) => s.trim()).filter(Boolean);
    if (uses?.length) placed.uses = uses;
    out.push({ thing: plain(row[0] ?? ''), row: placed });
  }
  return out;
}

/** Errors for the rows `fgos authority check --plan` refused, each naming the Authority-map row it came from. */
function checkPlacements(rows, errors) {
  let report;
  try { report = AUTHORITY.checkPlan(rows.map((r) => r.row)); } catch (e) { errors.push(`cannot check the authority placement: ${e.message}`); return; }
  if (report?.authority === 'inactive' || report?.ok) return;
  const rowFor = (text) => rows.find((r) => text.includes(r.row.path)) ?? (rows.length === 1 ? rows[0] : undefined);
  const name = (r) => (r ? `authority map row "${r.thing}" (at: ${r.row.path})` : 'authority map');
  for (const v of report.violations ?? []) errors.push(`${name(rowFor(`${v.from} ${v.to}`))}: [${v.layering}/${v.rule}] ${v.from} (${v.fromValue}) -> ${v.to} (${v.toValue})`);
  for (const p of report.problems ?? []) errors.push(`${name(rowFor(p.detail ?? ''))}: [${p.code}] ${p.detail}`);
}

/**
 * Where the check reads `verify.regenerate.files`, once per process through the one config door (`src/config/facade.mjs`).
 * A test replaces `read` and calls `reset` around its case.
 */
export const VERIFY_CONFIG = {
  cache: undefined,
  read(projectRoot = process.cwd()) {
    if (this.cache === undefined) {
      try {
        const files = readConfig({ projectRoot, sections: ['verify'] }).value.verify?.regenerate?.files ?? [];
        this.cache = { files: Array.isArray(files) ? files : [] };
      } catch (err) {
        this.cache = { error: err };
      }
    }
    if (this.cache.error) throw this.cache.error;
    return this.cache.files;
  },
  reset() {
    this.cache = undefined;
  },
};

const canonicalizeWriteEntry = (raw) => nativeDoor().writeScope('canonicalize', { raw });
const matchesWriteScope = (candidate, scope) => scope.length > 0 && nativeDoor().writeScope('matchesIncludingStore', { path: candidate, scope });

function nonFileCodePathReason(raw, entry, projectRoot) {
  if (raw.trim().endsWith('/')) return 'is a directory';
  const segments = entry.split('/');
  const safeRel = entry !== '' && !path.isAbsolute(entry) && !entry.includes('\\') && !entry.includes('\0') && !segments.includes('..');
  if (safeRel) {
    try {
      const stat = fs.statSync(path.join(projectRoot, entry));
      return stat.isDirectory() ? 'is a directory' : undefined;
    } catch {
      // Missing on disk: fall through to extension check.
    }
  }
  const last = segments[segments.length - 1] ?? '';
  if (last === '.' || last === '..' || !last.includes('.')) return 'has no extension and does not exist';
  return undefined;
}

/**
 * Checks the fast-lane rules for a `lane: fast` plan at any status: at most `maxPhases` phases, at most `maxFiles`
 * concrete code paths (excluding `plans/<own dir>/` and generated `verify.regenerate.files`), no glob code path, no
 * directory or missing extensionless path, no guarded path or `plans/` path outside its own directory, no `declare:`
 * row in the Authority map, and no Beyond-the-rule table. Every error starts with `fast-lane:` and names the rule.
 */
function checkFastLane(dir, meta, body, errors, projectRoot = process.cwd()) {
  const table = findPhaseTable(body);
  if (table && !table.ambiguous && table.rows.length > FAST_LANE.maxPhases) {
    errors.push(`fast-lane: phase table has ${table.rows.length} rows (maxPhases is ${FAST_LANE.maxPhases})`);
  }
  if (strings(meta.footprint)) {
    const ownDir = `plans/${path.basename(path.resolve(dir))}`;
    const ownPrefix = `${ownDir}/`;
    let regenFiles = [];
    try {
      regenFiles = VERIFY_CONFIG.read(projectRoot);
    } catch (e) {
      errors.push(`fast-lane: cannot read verify.regenerate.files: ${e.message}`);
      return;
    }
    // Formatter globs (`**/*.rs`) keep Rust sources as real code paths rather than exempting them from maxFiles or guarded.
    const generatedRegen = regenFiles.filter((g) => !/\/\*\*\/\*\.rs$/.test(g));
    const codePaths = [];
    for (const raw of meta.footprint) {
      let entry;
      try {
        entry = canonicalizeWriteEntry(raw);
      } catch (err) {
        if (String(err?.code ?? '').startsWith('git-addon-')) throw err;
        errors.push(`fast-lane: footprint entry "${raw}" is invalid: ${err.message}`);
        continue;
      }
      if (entry === ownDir || entry.startsWith(ownPrefix)) continue;
      if (entry === 'plans' || entry.startsWith('plans/')) {
        errors.push(`fast-lane: footprint entry "${raw}" is a plans/ path outside ${ownPrefix}`);
        continue;
      }
      if (generatedRegen.includes(entry) || (!entry.includes('*') && matchesWriteScope(entry, generatedRegen))) continue;
      codePaths.push({ raw, entry });
    }
    for (const { raw, entry } of codePaths) {
      if (entry.includes('*')) {
        errors.push(`fast-lane: code path "${raw}" is a glob (code paths must name concrete files)`);
        continue;
      }
      if (matchesWriteScope(entry, FAST_LANE.guarded)) {
        errors.push(`fast-lane: code path "${raw}" matches a guarded path`);
        continue;
      }
      const dirReason = nonFileCodePathReason(raw, entry, projectRoot);
      if (dirReason) {
        errors.push(`fast-lane: code path "${raw}" ${dirReason} (code paths must name concrete files)`);
      }
    }
    if (codePaths.length > FAST_LANE.maxFiles) {
      errors.push(`fast-lane: ${codePaths.length} code paths exceed maxFiles (${FAST_LANE.maxFiles})`);
    }
  }
  const mapLines = authorityMapLines(body);
  if (mapLines) {
    const tableRows = mapLines.filter((l) => l.trimStart().startsWith('|')).map(cells).slice(2);
    for (const row of tableRows) {
      const cell = row[1] ?? '';
      const tokens = /`/.test(cell) ? [...cell.matchAll(/`([^`]*)`/g)].map((m) => m[1].trim()) : plain(cell).split(/[,;]/).map((s) => s.trim());
      for (const token of tokens.filter(Boolean)) {
        if (/^declare:/i.test(token)) {
          errors.push(`fast-lane: Authority map may not declare new components, doors or contracts (${token})`);
        }
      }
    }
  }
  const unattended = readUnattendedRun(body);
  if (unattended?.beyondTheRule) {
    const { rows } = tableAndProse(unattended.beyondTheRule);
    if (rows.length > 0) {
      errors.push(`fast-lane: Beyond the rule must be None., not a table (${rows.length} row(s))`);
    }
  }
}

function legacyStatusErrors(status) {
  if (!status) return ['status is missing; write "draft"'];
  if (!STATUSES.includes(status)) {
    const mapped = resolveLegacyStatus(status);
    return [`status "${status}" is not one of ${STATUSES.join(', ')}${mapped ? `; write "${mapped}"` : ''}`];
  }
  return [];
}

/**
 * Checks one plan directory against the contract.
 * @param {string} dir plan directory (holds plan.md)
 * @param {{ plansRoot?: string }} [opts] where the backlog rows are looked up; default the parent of `dir`
 * @returns {{ dir: string, legacy: boolean, unparseable?: boolean, meta: object, errors: string[] }} `legacy` is a plan without the contract marker
 */
export function checkPlanDir(dir, { plansRoot = path.dirname(path.resolve(dir)), projectRoot } = {}) {
  const resolvedPlansRoot = path.resolve(plansRoot);
  const resolvedProjectRoot = projectRoot
    ? path.resolve(projectRoot)
    : (path.basename(resolvedPlansRoot) === 'plans' ? path.dirname(resolvedPlansRoot) : process.cwd());
  const file = path.join(dir, 'plan.md');
  const errors = [];
  let parsed;
  const raw = fs.readFileSync(file, 'utf8');
  try { parsed = readFrontmatter(raw, file); } catch (e) {
    // A block the YAML door refuses is a contract error only for a plan that claims the contract.
    const claims = new RegExp(`^contract:\\s*${CONTRACT_MARKER}\\s*$`, 'm').test(raw);
    const { source } = cutFrontmatter(raw);
    const statusMatch = source.match(/^status:\s*([^\r\n#]+)/m);
    const status = statusMatch ? statusMatch[1].trim().replace(/^['"]|['"]$/g, '') : undefined;
    const legacyErrors = claims ? [] : legacyStatusErrors(status);
    return { dir, legacy: !claims, unparseable: true, meta: { status }, errors: [`frontmatter is not valid YAML: ${e.message}`], legacyErrors };
  }
  const { meta, body } = parsed;
  if (meta.contract !== CONTRACT_MARKER) {
    const legacyErrors = legacyStatusErrors(meta.status);
    return { dir, legacy: true, meta, errors: [`no \`contract: ${CONTRACT_MARKER}\` marker`], legacyErrors };
  }
  if (typeof meta.title !== 'string' || !meta.title.trim()) errors.push('title must be a non-empty string');
  if (!STATUSES.includes(meta.status)) {
    const mapped = resolveLegacyStatus(meta.status);
    errors.push(`status "${meta.status}" is not one of ${STATUSES.join(', ')}${mapped ? `; write "${mapped}"` : ''}`);
  }
  if (!PRIORITIES.includes(meta.priority)) errors.push(`priority must be one of ${PRIORITIES.join(', ')}`);
  if (!Array.isArray(meta.blockedBy) || !strings(meta.blockedBy)) errors.push('blockedBy must be a list of plan directory names');
  if (!Array.isArray(meta.source) || !strings(meta.source)) {
    errors.push('source must be a list of paths or backlog ids');
  } else if (typeof meta.created === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(meta.created) && meta.created >= BACKLOG_SOURCE_REQUIRED_FROM) {
    const hasBacklogId = meta.source.some((s) => BACKLOG_ID.test(s));
    if (!hasBacklogId) {
      errors.push('source must cite at least one backlog id (p-...)');
    }
  }
  if (meta.status === 'ready' && strings(meta.source ?? [])) {
    for (const id of doneBacklogRows(meta.source, path.join(plansRoot, 'backlog'))) errors.push(`source cites backlog row ${id}, which is already done`);
  }
  if (meta.keepOpen !== undefined && !strings(meta.keepOpen)) errors.push('keepOpen must be a list of backlog ids');
  if (meta.status === 'done' && typeof meta.created === 'string' && meta.created >= KEEP_OPEN_REQUIRED_FROM && strings(meta.source ?? [])) {
    errors.push(...keepOpenErrors(dir, meta.source, strings(meta.keepOpen ?? []) ? (meta.keepOpen ?? []) : []));
  }
  if (typeof meta.created !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(meta.created)) errors.push('created must be a YYYY-MM-DD string');
  if (meta.footprint !== undefined && !strings(meta.footprint)) errors.push('footprint must be a list of repo-relative paths or globs');
  if (meta.base !== undefined && !(typeof meta.base === 'string' && /^[0-9a-f]{40}$/.test(meta.base))) errors.push('base must be a full 40-character commit sha');
  if (meta.lead !== undefined && !(typeof meta.lead === 'string' && LEAD_ROLE.test(meta.lead))) errors.push('lead must be an Identity role such as lead:S6A or head:lead-<handle>-<plan>');
  const hostWellFormed = typeof meta.host === 'string' && MACHINE_ID.test(meta.host);
  if (meta.host !== undefined && !hostWellFormed) errors.push('host must be an Identity machine id (2-63 characters of a-z, 0-9 and -)');
  const footprintAtEveryStatus = typeof meta.created === 'string' && meta.created >= FOOTPRINT_REQUIRED_FROM;
  const footprintMissing = !Array.isArray(meta.footprint) || meta.footprint.length === 0;
  if (footprintAtEveryStatus && footprintMissing) {
    errors.push(`footprint is required at every status for a plan created on or after ${FOOTPRINT_REQUIRED_FROM}`);
  } else if ((meta.status === 'ready' || meta.status === 'running') && footprintMissing) {
    errors.push(`footprint is required when status is ${meta.status}`);
  }
  if (meta.status === 'ready' || meta.status === 'running') {
    if (meta.base === undefined) errors.push(`base is required when status is ${meta.status}`);
  }
  if (meta.status === 'running' && meta.lead === undefined) {
    errors.push('a running plan names its lead: write `lead: <role>` with status running');
  }
  for (const [name] of PLAN_SECTIONS) if (!hasSection(body, name)) errors.push(`missing section: ${name}`);
  checkPhaseTable(body, errors, meta.status, dir);
  const mapRequired = typeof meta.created === 'string' && meta.created >= AUTHORITY_MAP_REQUIRED_FROM;
  if ((meta.status === 'draft' || meta.status === 'ready') && mapRequired) checkAuthorityMap(body, errors);
  if (meta.status === 'ready' && typeof meta.created === 'string' && meta.created >= UNATTENDED_RUN_REQUIRED_FROM) checkUnattendedRun(body, errors);
  if (meta.lane !== undefined) {
    if (typeof meta.lane !== 'string' || !LANES.includes(meta.lane)) {
      errors.push(`lane "${meta.lane}" is not one of ${LANES.join(', ')}`);
    } else if (meta.lane === 'fast') {
      checkFastLane(dir, meta, body, errors, resolvedProjectRoot);
    }
  }
  const warnings = phaseSizeWarnings(body, meta.status, dir);
  if (hostWellFormed && (meta.status === 'ready' || meta.status === 'running')) {
    const warning = hostWarning(meta.host);
    if (warning) warnings.push(warning);
  }
  return { dir, legacy: false, meta, errors, warnings };
}

/**
 * Checks every plan directory under `root`; returns per-plan results plus the referee's portfolio answer, read once
 * over every plan (`portfolio`; `error` instead when it could not be read). Blocking findings are added to the
 * errors of each marked plan they name; a finding naming no plan is in `portfolioErrors`. Overlaps between active
 * plans are `overlaps`, a warning pair each.
 */
export function checkAll(root) {
  const results = [];
  for (const name of fs.readdirSync(root).sort()) {
    const dir = path.join(root, name);
    if (fs.statSync(dir).isDirectory() && fs.existsSync(path.join(dir, 'plan.md'))) results.push(checkPlanDir(dir, { plansRoot: root }));
  }
  const out = { results, overlaps: [], portfolioErrors: [] };
  let answer;
  try { answer = REFEREE.portfolio(root); } catch (e) { out.portfolioErrors.push(`cannot judge the plans together: ${e.message}`); return out; }
  const marked = new Map(results.filter((r) => !r.legacy).map((r) => [path.basename(r.dir), r]));
  out.overlaps = (answer.collisions ?? []).map(({ a, b, shared }) => ({ a, b, shared }));
  for (const f of answer.findings.filter((x) => x.class === 'blocking')) {
    const owners = (f.nodes ?? []).map((n) => marked.get(n)).filter(Boolean);
    const [error] = blockingErrorsOf({ verdict: 'accept', findings: [f] }, 'plans');
    if (!owners.length && !f.nodes?.length) out.portfolioErrors.push(error);
    for (const r of owners) r.errors.push(error);
  }
  if (answer.verdict === 'reject' && !answer.findings.some((f) => f.class === 'blocking')) out.portfolioErrors.push(...blockingErrorsOf(answer, 'plans'));
  return out;
}

function parseArgs(argv) {
  const flags = { plan: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--all') {
      flags.all = true;
    } else if (a === '--plan') {
      const val = argv[++i];
      if (val === undefined) return { error: 'a flag lacks its value' };
      flags.plan.push(val);
    } else if (a === '--root') {
      const val = argv[++i];
      if (val === undefined) return { error: 'a flag lacks its value' };
      flags.root = val;
    } else {
      return { error: `unknown argument ${a}` };
    }
  }
  const hasPlan = flags.plan.length > 0;
  if (Boolean(flags.all) === hasPlan) return { error: 'give exactly one of --all or --plan <dir>' };
  return { flags };
}

/** Errors that fail a plan in both `--all` and `--plan`: marked errors, or legacy status errors on a legacy plan. */
function resultErrors(r) {
  return r.legacy ? (r.legacyErrors ?? []) : r.errors;
}

export function main(argv, out = console.log) {
  const { flags, error } = parseArgs(argv);
  if (error) { out(`plan-contract-check: ${error}`); return 2; }
  try {
    if (flags.plan.length > 0) {
      let anyError = false;
      const plans = [...new Set(flags.plan)];
      for (const p of plans) {
        const dir = path.resolve(p);
        const r = checkPlanDir(dir, { plansRoot: flags.root ? path.resolve(flags.root) : undefined });
        const errors = [...resultErrors(r)];
        const warnings = [
          ...(r.warnings ?? []),
          ...(r.legacy ? r.errors.map((e) => `legacy plan: ${e}`) : []),
        ];
        // The referee judges this plan against every other one; a legacy plan is not a contract node.
        if (!r.legacy) {
          const name = path.basename(dir);
          try {
            const answer = REFEREE.portfolio(flags.root ? path.resolve(flags.root) : path.dirname(dir), name);
            // A blocking finding fails this plan only when it holds it: it names this plan or names no plan (the rule
            // of supervision's portfolio.rs `blocking_code`). Another plan's finding is that plan's to fix and is shown
            // as a warning, so one broken plan never refuses every other plan's land.
            const holds = (f) => !f.nodes?.length || f.nodes.includes(name);
            const blocking = answer.findings.filter((f) => f.class === 'blocking');
            const verdict = blocking.length && !blocking.some(holds) ? 'accept' : answer.verdict;
            errors.push(...blockingErrorsOf({ verdict, findings: answer.findings.filter(holds) }, 'plans'));
            warnings.push(...blockingErrorsOf({ verdict: 'accept', findings: blocking.filter((f) => !holds(f)) }, 'plans')
              .map((e) => `another plan's finding, not this plan's: ${e}`));
            warnings.push(...overlapWarningsOf(answer, name));
          } catch (e) { errors.push(`cannot judge the plans together: ${e.message}`); }
        }
        for (const e of errors) out(`ERROR ${path.basename(dir)}: ${e}`);
        for (const w of warnings) out(`WARN ${path.basename(dir)}: ${w}`);
        if (!errors.length) out(`ok ${path.basename(dir)}`);
        if (errors.length) anyError = true;
      }
      return anyError ? 1 : 0;
    }
    const { results, overlaps: clashes, portfolioErrors } = checkAll(path.resolve(flags.root ?? 'plans'));
    const legacy = results.filter((r) => r.legacy);
    const marked = results.filter((r) => !r.legacy);
    const failing = marked.filter((r) => resultErrors(r).length);
    for (const e of portfolioErrors) out(`ERROR ${e}`);
    for (const r of failing) for (const e of resultErrors(r)) out(`ERROR ${path.basename(r.dir)}: ${e}`);
    for (const r of marked) for (const w of r.warnings ?? []) out(`WARN ${path.basename(r.dir)}: ${w}`);
    for (const { a, b, shared } of clashes) out(`WARN active plans ${a} and ${b} share ${shared.join(', ')}`);
    const failingLegacy = legacy.filter((r) => resultErrors(r).length);
    for (const r of failingLegacy) for (const e of resultErrors(r)) out(`ERROR ${path.basename(r.dir)}: ${e}`);
    const byStatus = {};
    for (const r of legacy) {
      const s = r.meta?.status ? (resolveLegacyStatus(r.meta.status) ?? r.meta.status) : (r.unparseable ? 'unreadable' : 'missing');
      byStatus[s] = (byStatus[s] ?? 0) + 1;
    }
    const broken = legacy.filter((r) => r.unparseable).length;
    out(`plans ${results.length}: under contract ${marked.length} (failing ${failing.length}), legacy ${legacy.length}${failingLegacy.length ? ` (failing ${failingLegacy.length})` : ''} (${broken} with frontmatter that is not valid YAML; ${failingLegacy.length ? 'would migrate to' : 'by status'} ${Object.entries(byStatus).map(([k, v]) => `${k} ${v}`).join(', ') || 'none'})`);
    return failing.length || failingLegacy.length || portfolioErrors.length ? 1 : 0;
  } catch (e) {
    out(`plan-contract-check: ${e.message}`);
    return 2;
  }
}

if (isMainModule(import.meta.url)) process.exit(main(process.argv.slice(2)));
