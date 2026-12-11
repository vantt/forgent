// head-plan.mjs -- the plan a lead or planner head belongs to, read at the trunk tip.
//
// One reader for the grant of a head and for the request route's bindings: a head name of persona `lead` or `planner`
// is the project handle cut to the prefix limit, `-`, and the plan directory cut to fill the name limit
// (`packages/supervision/contracts/plan-vocabulary.v1.json` `headName`, the rule `portfolio.rs` `head_name` writes). It is
// resolved back by the unique prefix among the plans that are not `done` or `withdrawn`, and the plan's `footprint`
// comes from `plan.md` as the trunk tip holds it, never from the working file a head may have edited.

import fs from 'node:fs';
import path from 'node:path';
import { readFrontmatter } from '../config/yaml.mjs';
import { createGitInspect, gitPortOptions, readRepoFacts } from '../git/inspect.mjs';
import { fgosDirFromRoot } from '../convention/fgos-file-registry.mjs';

const VOCABULARY = JSON.parse(fs.readFileSync(new URL('../../packages/supervision/contracts/plan-vocabulary.v1.json', import.meta.url), 'utf8'));
const PROJECT_PREFIX = VOCABULARY.headName.projectPrefix;
const NAME_MAX = VOCABULARY.headName.max;
const HASH_CHARS = VOCABULARY.headName.hashChars;
const ENDED = new Set(['done', 'withdrawn']);
const PLAN_PERSONAS = new Set(['lead', 'planner']);
const PLANS_DIR = 'plans';
const MAX_PLAN_BYTES = 4 * 1024 * 1024;
const LIST_PAGE = 2000;

export class HeadPlanError extends Error {
  constructor(code, message) {
    super(message);
    this.name = 'HeadPlanError';
    this.code = code;
  }
}

/**
 * The project handle Identity reports (`fgos identity project`): `handle` of the tracked `.fgos/project.json`, read from this
 * checkout or, in a linked worktree that lacks it, from the main checkout. Throws `plan-not-found` when no handle is minted.
 */
export function projectHandleOf(projectRoot) {
  const candidates = [path.join(fgosDirFromRoot(projectRoot), 'project.json')];
  try {
    const { trustedMainRoot } = readRepoFacts(projectRoot);
    if (trustedMainRoot) candidates.push(path.join(fgosDirFromRoot(trustedMainRoot), 'project.json'));
  } catch { /* not a git checkout: only the first candidate */ }
  for (const file of candidates) {
    let record;
    try { record = JSON.parse(fs.readFileSync(file, 'utf8')); } catch { continue; }
    if (typeof record?.handle === 'string' && record.handle !== '') return record.handle;
  }
  throw new HeadPlanError('plan-not-found', 'this project has no minted handle (.fgos/project.json), so no head name can be resolved to a plan');
}

const cut = (text, max) => [...text].slice(0, max).join('');

/** The low `chars` hex digits of the FNV-1a 32-bit hash of `text`, the tag `portfolio.rs` `name_tag` writes. */
export function nameTag(text, chars = HASH_CHARS) {
  let hash = 0x811c9dc5;
  for (const byte of Buffer.from(text, 'utf8')) hash = Math.imul(hash ^ byte, 0x01000193) >>> 0;
  return hash.toString(16).padStart(8, '0').slice(-chars);
}

/** The head name of a plan directory, the rule `portfolio.rs` `head_name` writes: a directory that fits is kept whole, a longer one is cut to leave room for `-` and its tag. */
export function headNameOf(handle, dir) {
  const prefix = cut(handle, PROJECT_PREFIX).replace(/-+$/, '');
  const room = Math.max(0, NAME_MAX - ([...prefix].length + 1));
  if ([...dir].length <= room) return `${prefix}-${dir}`;
  const tag = nameTag(dir);
  return `${prefix}-${cut(dir, Math.max(0, room - (tag.length + 1))).replace(/-+$/, '')}-${tag}`;
}

/** The directory part of a head name that carries a tag (`<prefix>-<cut dir>-<tag>`), or null. */
const taggedDirPrefixOf = (rest) => new RegExp(`^(.+)-[0-9a-f]{${HASH_CHARS}}$`).exec(rest)?.[1] ?? null;

/** The readable subject of a head's tab: a plan directory without its leading date and time (`work-data-model`). */
export const subjectOfDir = (dir) => dir.replace(/^\d{6}-\d{4}-/, '');

// ---- default ports: the trunk tip through Git Inspect --------------------------------------------

async function trunkReader(projectRoot) {
  const { createGitInspect, gitPortOptions } = await import('../git/inspect.mjs');
  const inspect = createGitInspect(gitPortOptions(projectRoot));
  const trunk = inspect.resolveTrunk();
  if (trunk.kind !== 'known') throw new HeadPlanError('plan-not-found', 'the trunk of this project is not known, so no plan can be read at its tip');
  return { inspect, revision: inspect.resolveCommit({ name: trunk.value }) };
}

/** The plan directories under `plans/` at the trunk tip whose name starts with `dirPrefix`, as `plan.md` shows them. */
async function defaultListPlanDirs(projectRoot, dirPrefix) {
  const { inspect, revision } = await trunkReader(projectRoot);
  const dirs = new Set();
  let cursor = null;
  do {
    const page = inspect.listTree({ revision, prefix: `${PLANS_DIR}/${dirPrefix}`, max: LIST_PAGE, ...(cursor ? { cursor } : {}) });
    for (const entry of page.entries) {
      const match = /^plans\/([^/]+)\/plan\.md$/.exec(Buffer.from(entry.path).toString('utf8'));
      if (match) dirs.add(match[1]);
    }
    cursor = page.complete ? null : page.nextCursor;
  } while (cursor);
  return [...dirs];
}

/** The text of `plans/<dir>/plan.md` at the trunk tip, or null when the tip has none. */
async function defaultReadPlan(projectRoot, dir) {
  const { inspect, revision } = await trunkReader(projectRoot);
  const [read] = inspect.pathsAtRevision({ revision, paths: [[...Buffer.from(`${PLANS_DIR}/${dir}/plan.md`)]], maxBlobBytes: MAX_PLAN_BYTES });
  if (read?.value.kind === 'present') return Buffer.from(read.value.bytes).toString('utf8');
  if (read?.value.kind === 'absent') return null;
  throw new HeadPlanError('plan-not-found', `plans/${dir}/plan.md at the trunk tip could not be read: ${read?.value.kind ?? 'no answer'}`);
}

const footprintOf = (text, dir) => {
  const footprint = readFrontmatter(text, `plans/${dir}/plan.md`).meta.footprint;
  return Array.isArray(footprint) ? footprint.filter((entry) => typeof entry === 'string' && entry.trim() !== '') : [];
};

/** The text of a plan's `plan.md` frontmatter `footprint` list, for a caller that holds the file text already. */
export const footprintOfPlanText = (text, dir = '') => footprintOf(text, dir);

/** Whether `persona` and `name` spell a lead or planner head of this project (the handle prefix, `-`, a plan directory prefix); no plan is read. */
export function isPlanHeadName(projectRoot, persona, name, ports = {}) {
  const prefix = cut(ports.handle ?? projectHandleOf(projectRoot), PROJECT_PREFIX).replace(/-+$/, '');
  return PLAN_PERSONAS.has(persona) && typeof name === 'string' && name.startsWith(`${prefix}-`) && name.length > prefix.length + 1;
}

/**
 * The plan a `lead-*` or `planner-*` head belongs to: `{ dir, footprint }`, the footprint read from `plan.md` at the
 * trunk tip. A name that is the handle prefix plus a prefix of exactly one live plan directory resolves (with no live one, a
 * single `done` plan it prefixes, the plan its land just closed); none is
 * `plan-not-found`, more than one `plan-ambiguous`; a persona that does not own a plan is `plan-not-found`.
 *
 * `ports` (for a test): `handle` (the project handle, default the folder name of `projectRoot`),
 * `listPlanDirs(projectRoot, dirPrefix) -> dir[]`, `readPlan(projectRoot, dir) -> text | null`.
 */
export async function planOfHead(projectRoot, persona, name, ports = {}) {
  if (!PLAN_PERSONAS.has(persona)) throw new HeadPlanError('plan-not-found', `persona ${JSON.stringify(persona)} owns no plan (lead and planner do)`);
  const prefix = cut(ports.handle ?? projectHandleOf(projectRoot), PROJECT_PREFIX).replace(/-+$/, '');
  if (typeof name !== 'string' || !name.startsWith(`${prefix}-`) || name.length === prefix.length + 1) {
    throw new HeadPlanError('plan-not-found', `${JSON.stringify(name)} is not a head name of this project (${prefix}-<plan>)`);
  }
  const rest = name.slice(prefix.length + 1);
  const handle = ports.handle ?? projectHandleOf(projectRoot);
  const listPlanDirs = ports.listPlanDirs ?? defaultListPlanDirs;
  const readPlan = ports.readPlan ?? defaultReadPlan;
  const plansOf = async (dirs) => {
    const found = [];
    for (const dir of dirs.sort()) {
      const text = await readPlan(projectRoot, dir);
      if (text !== null) found.push({ dir, text, status: String(readFrontmatter(text, `plans/${dir}/plan.md`).meta.status ?? '') });
    }
    return found;
  };
  // A name is a unique prefix of one live plan directory; a name that ends in a tag (a long directory was cut) is the exact name one directory writes.
  let dirPrefix = rest;
  let scanned = await plansOf((await listPlanDirs(projectRoot, rest)).filter((d) => d.startsWith(rest)));
  const tagged = taggedDirPrefixOf(rest);
  if (!scanned.some((p) => !ENDED.has(p.status)) && tagged !== null) {
    dirPrefix = tagged;
    scanned = await plansOf((await listPlanDirs(projectRoot, tagged)).filter((d) => d.startsWith(tagged) && headNameOf(handle, d) === name));
  }
  let live = scanned.filter((p) => !ENDED.has(p.status));
  // A plan that went `done` in the land that closed it: its lead still has doors to finish its branch, so when no live plan
  // matches, exactly one `done` plan (never a withdrawn one) is the head's plan.
  if (live.length === 0) {
    const closed = scanned.filter((p) => p.status === 'done');
    if (closed.length === 1) live = closed;
  }
  if (live.length === 0) throw new HeadPlanError('plan-not-found', `no plan that is not done or withdrawn starts with ${JSON.stringify(dirPrefix)} at the trunk tip`);
  if (live.length > 1) throw new HeadPlanError('plan-ambiguous', `${live.length} plans start with ${JSON.stringify(dirPrefix)}: ${live.map((p) => p.dir).join(', ')}`);
  const meta = readFrontmatter(live[0].text, `plans/${live[0].dir}/plan.md`).meta;
  const domain = domainOf(meta);
  return { dir: live[0].dir, status: String(meta.status ?? ''), footprint: footprintOf(live[0].text, live[0].dir), ...(domain ? { domain } : {}) };
}

/** The `domain` an item's frontmatter names, decided at intake; never guessed. */
function domainOf(meta) {
  return typeof meta?.domain === 'string' && meta.domain.trim() ? meta.domain.trim() : null;
}

// ---- the task of a head: a plan for a lead, a discussion for a planner or shaper ------------------------

const DISCUSSION_PERSONAS = new Set(['planner', 'shaper']);
const DISCUSSION_ROOT = 'plans/discussions';
const DISCUSSION_FILE = 'DISCUSSION.md';
const DISCUSSION_ID_PREFIX = /^ds-[a-z2-7]{10}-/;
const BACKLOG_ROOT = 'plans/backlog';
const BACKLOG_ROW_KEY = /^p-[a-z2-7]{10}$/;

/** The branch name of a discussion: `discussion/<dir>`. */
export function discussionBranchOf(dir) {
  return `discussion/${dir}`;
}

/** The linked worktree path of a discussion: `<parent of projectRoot>/<project dir name>-worktrees/<dir>`. */
export function discussionWorktreeOf(projectRoot, dir) {
  const resolved = path.resolve(projectRoot);
  return path.join(path.dirname(resolved), `${path.basename(resolved)}-worktrees`, dir);
}

/** The topic of a discussion directory: its name without the `ds-<id>-` prefix a migrated discussion carries. */
function topicOfDiscussionDir(dir) {
  return dir.replace(DISCUSSION_ID_PREFIX, '');
}

/** The feature directories of `root` (a path relative to the project) that hold a DISCUSSION.md. */
function defaultListDiscussionDirs(projectRoot, root) {
  let entries;
  try { entries = fs.readdirSync(path.join(projectRoot, root), { withFileTypes: true }); } catch { return []; }
  return entries.filter((e) => e.isDirectory() && fs.existsSync(path.join(projectRoot, root, e.name, DISCUSSION_FILE))).map((e) => e.name).sort();
}

/** The backlog row files `plans/backlog/<id>-*.md` of one row id in the checkout, sorted. */
function defaultListBacklogRows(projectRoot, id) {
  let entries;
  try { entries = fs.readdirSync(path.join(projectRoot, BACKLOG_ROOT), { withFileTypes: true }); } catch { return []; }
  return entries.filter((e) => e.isFile() && e.name.startsWith(`${id}-`) && e.name.endsWith('.md')).map((e) => e.name).sort();
}

/** The `discussion/` branch prefix: a shaper lands `--branch discussion/<dir>`, the dir being the full `ds-<id>-<slug>` name. */
const DISCUSSION_BRANCH_PREFIX = 'discussion/';

/** The discussion directory names under `root` at the tip of `branch` (`git ls-tree` through the Git Inspect port) that hold a DISCUSSION.md. */
function branchTipDiscussionDirs(projectRoot, root, branch) {
  const inspect = createGitInspect(gitPortOptions(projectRoot));
  let revision;
  try { revision = inspect.resolveCommit({ name: `refs/heads/${branch}` }); } catch { return []; }
  if (typeof revision !== 'string') return [];
  const dirs = new Set();
  let cursor = null;
  do {
    const page = inspect.listTree({ revision, prefix: `${root}/`, max: LIST_PAGE, ...(cursor ? { cursor } : {}) });
    for (const entry of page.entries) {
      const rel = Buffer.from(entry.path).toString('utf8').slice(root.length + 1).split('/');
      if (rel.length === 2 && rel[1] === DISCUSSION_FILE) dirs.add(rel[0]);
    }
    cursor = page.complete ? null : page.nextCursor;
  } while (cursor);
  return [...dirs].sort();
}

function branchTipReadDiscussion(projectRoot, branch, file) {
  const inspect = createGitInspect(gitPortOptions(projectRoot));
  try {
    const revision = inspect.resolveCommit({ name: `refs/heads/${branch}` });
    const [read] = inspect.pathsAtRevision({ revision, paths: [[...Buffer.from(file)]], maxBlobBytes: MAX_PLAN_BYTES });
    return read?.value.kind === 'present' ? Buffer.from(read.value.bytes).toString('utf8') : null;
  } catch { return null; }
}

/**
 * The discussion a `planner-*` or `shaper-*` head belongs to: `{ kind: 'discussion', dir, path }`, the path relative to the
 * project. The name is the feature directory or a prefix of it, with the project handle prefix and `-` optional in front.
 * A directory spelled exactly wins over longer ones that merely start with it; none is `discussion-not-found`, more than
 * one `task-ambiguous`. With `ports.branch` = `discussion/<dir>` the discussion is read at that branch's tip, not in the
 * main checkout, and only the exact full `<dir>` resolves, and the head's own name must resolve by the same rule (unique prefix of topic or directory) to that discussion (else `land-branch-not-own`), so a discussion that exists only on its branch is found.
 * `ports` (for a test): `branch`, `handle`, `listDiscussionDirs(projectRoot, root) -> dir[]`, `readDiscussion(projectRoot, file) -> text | null`,
 * `listBacklogRows(projectRoot, id) -> file[]`.
 * A name that is a backlog row id (`p-<10 base32>`, after the handle prefix) resolves, for a planner, to the one row file
 * `plans/backlog/<id>-*.md` as `{ kind: 'backlog', dir: <id>, path }` (none `row-not-found`, several `task-ambiguous`); a shaper
 * is refused `row-not-shapeable`. It checks no status: the planner claim door decides whether the row is a planner input.
 */
export function discussionOfHead(projectRoot, persona, name, ports = {}) {
  if (!DISCUSSION_PERSONAS.has(persona)) throw new HeadPlanError('discussion-not-found', `persona ${JSON.stringify(persona)} owns no discussion (planner and shaper do)`);
  const handle = ports.handle ?? (() => { try { return projectHandleOf(projectRoot); } catch { return null; } })();
  const prefix = handle === null ? null : cut(handle, PROJECT_PREFIX).replace(/-+$/, '');
  const branchDir = typeof ports.branch === 'string' && ports.branch.startsWith(DISCUSSION_BRANCH_PREFIX) ? ports.branch.slice(DISCUSSION_BRANCH_PREFIX.length) : null;
  const nameKey = prefix !== null && typeof name === 'string' && name.startsWith(`${prefix}-`) && name.length > prefix.length + 1 ? name.slice(prefix.length + 1) : name;
  if (branchDir === null && typeof nameKey === 'string' && BACKLOG_ROW_KEY.test(nameKey)) {
    if (persona !== 'planner') throw new HeadPlanError('row-not-shapeable', `${nameKey} is a backlog row; a shaper needs a discussion`);
    const files = (ports.listBacklogRows ?? defaultListBacklogRows)(projectRoot, nameKey);
    if (files.length === 0) throw new HeadPlanError('row-not-found', `no backlog row ${BACKLOG_ROOT}/${nameKey}-*.md`);
    if (files.length > 1) throw new HeadPlanError('task-ambiguous', `${files.length} backlog rows start with ${nameKey}: ${files.map((f) => `${BACKLOG_ROOT}/${f}`).join(', ')}`);
    const file = `${BACKLOG_ROOT}/${files[0]}`;
    const text = (ports.readDiscussion ?? defaultReadDiscussion)(projectRoot, file);
    const domain = text === null ? null : domainOf(readFrontmatter(text, file).meta);
    return { kind: 'backlog', dir: nameKey, path: file, ...(domain ? { domain } : {}) };
  }
  const list = ports.listDiscussionDirs ?? (branchDir !== null ? (root, dir) => branchTipDiscussionDirs(root, dir, ports.branch) : defaultListDiscussionDirs);
  const dirs = list(projectRoot, DISCUSSION_ROOT);
  // One rule for a head name: an exact directory or topic wins, else every directory or topic it prefixes.
  const resolveName = (key) => {
    if (typeof key !== 'string' || key === '') return [];
    const found = [];
    for (const dir of dirs) {
      const topic = topicOfDiscussionDir(dir);
      if (dir.startsWith(key) || topic.startsWith(key)) found.push({ dir, topic });
    }
    const exact = found.filter((f) => f.dir === key || f.topic === key);
    return exact.length > 0 ? exact : found;
  };
  const refuseAmbiguous = (key, hits) => {
    if (hits.length > 1) throw new HeadPlanError('task-ambiguous', `${hits.length} discussions start with ${JSON.stringify(key)}: ${hits.map((h) => `${DISCUSSION_ROOT}/${h.dir}`).join(', ')}`);
  };
  const key = branchDir !== null ? branchDir : nameKey;
  const hits = branchDir !== null ? dirs.filter((d) => d === branchDir).map((dir) => ({ dir, topic: topicOfDiscussionDir(dir) })) : resolveName(key);
  if (hits.length === 0) throw new HeadPlanError('discussion-not-found', `no discussion directory starts with ${JSON.stringify(key)} under ${DISCUSSION_ROOT}`);
  refuseAmbiguous(key, hits);
  if (branchDir !== null) {
    const own = resolveName(nameKey);
    refuseAmbiguous(nameKey, own);
    if (own.length !== 1 || own[0].dir !== hits[0].dir) {
      throw new HeadPlanError('land-branch-not-own', `branch ${JSON.stringify(ports.branch)} holds discussion ${hits[0].dir}, which is not the discussion of head ${JSON.stringify(name)}`);
    }
  }
  const file = `${DISCUSSION_ROOT}/${hits[0].dir}/${DISCUSSION_FILE}`;
  const text = (ports.readDiscussion ?? (branchDir !== null ? (root, f) => branchTipReadDiscussion(root, ports.branch, f) : defaultReadDiscussion))(projectRoot, file);
  const domain = text === null ? null : domainOf(readFrontmatter(text, file).meta);
  return { kind: 'discussion', dir: hits[0].dir, path: file, ...(domain ? { domain } : {}) };
}

function defaultReadDiscussion(projectRoot, file) {
  try { return fs.readFileSync(path.join(projectRoot, file), 'utf8'); } catch { return null; }
}

/** The plan task of a planner name that resolves to exactly one plan whose status is `draft`; null for no match or another status; an ambiguous name throws `plan-ambiguous`. */
async function draftPlanOfPlanner(projectRoot, persona, name, ports) {
  let plan;
  try {
    plan = await (ports.planOfHead ?? planOfHead)(projectRoot, persona, name, ports);
  } catch (error) {
    if (error instanceof HeadPlanError && error.code !== 'plan-ambiguous') return null;
    throw error;
  }
  if (plan.status !== 'draft') return null;
  return { kind: 'plan', dir: plan.dir, path: `${PLANS_DIR}/${plan.dir}/plan.md`, footprint: plan.footprint, ...(plan.domain ? { domain: plan.domain } : {}) };
}

/**
 * The task a head name is bound to, or null for a persona that has none (secretary, supervisor): a lead's live plan
 * (`{ kind: 'plan', dir, path, footprint }`), a planner's or shaper's discussion, or a planner's backlog row (`{ kind: 'backlog', dir: <row id>, path }`). A bound persona whose name matches
 * nothing throws `HeadPlanError`. `ports` as for `planOfHead` and `discussionOfHead`.
 */
export async function taskOfHead(projectRoot, persona, name, ports = {}) {
  if (persona === 'lead') {
    const plan = await (ports.planOfHead ?? planOfHead)(projectRoot, persona, name, ports);
    return { kind: 'plan', dir: plan.dir, path: `${PLANS_DIR}/${plan.dir}/plan.md`, footprint: plan.footprint, ...(plan.domain ? { domain: plan.domain } : {}) };
  }
  if (persona === 'planner') {
    try {
      return discussionOfHead(projectRoot, persona, name, ports);
    } catch (error) {
      // A planner name that matches no discussion may name a draft plan the planner takes to ready.
      if (!(error instanceof HeadPlanError) || error.code !== 'discussion-not-found') throw error;
      const draft = await draftPlanOfPlanner(projectRoot, persona, name, ports);
      if (draft === null) throw error;
      return draft;
    }
  }
  if (DISCUSSION_PERSONAS.has(persona)) return discussionOfHead(projectRoot, persona, name, ports);
  return null;
}
