// Every flag a sub-verb's handler really reads must be declared in that
// sub-verb's schema (the verb manifest's `subcommands.<sub>.parameters`), and
// every flag a sub-verb's schema declares must really be read by it -- an
// agent that only has `fgos <verb> <sub> --help --json` must neither miss a
// flag nor be offered one that is silently ignored.
//
// How (a static source read, no handler is run -- several sub-verbs spawn
// providers or start processes):
//   - the verb's `case '<verb>': {` block in runVerb (bin/fgos.mjs) is cut out
//     by brace matching (string- and comment-aware);
//   - inside it, each `if (sub === '<name>') {` block is that sub-verb's own
//     region; whatever is outside every such block is shared prelude/tail;
//   - flag reads are `flags.x`, `flags['x']`, and, in delegated parsers,
//     `flagValue('--x')`, `positiveIntFlag('--x')`, `rest.includes('--x')`;
//   - a bare `flags` handed to a function defined in bin/fgos.mjs is followed
//     into that function's body (recursively); a bare `flags` or `rawArgv`
//     handed anywhere else fails the test until DELEGATES below names the
//     region that function reads.
// Rules:
//   - a flag read in a sub-verb's region (or in what it delegates to) is in
//     that sub-verb's schema;
//   - a flag read in the shared region is in at least one sub-verb's schema
//     (it cannot tell which sub-verb reaches it); for a verb whose code
//     after the last sub-verb block is a sub-verb's body (FALLTHROUGH), that
//     tail is that sub-verb's own region;
//   - a flag in a sub-verb's schema is read in its region or the shared one;
//   - every sub-verb the registry lists has its own branch in the handler;
//   - GLOBAL flags (read by main() for every verb) are exempt both ways.
// Limits: a flag read in the shared region passes when ANY sub-verb declares
// it; nested modes inside one sub-verb, required-ness and types are not checked; a flag read through a computed key (`flags[name]`), or by code that
// only receives an object already built from flags, is invisible to this
// scan; regex literals containing braces would confuse the brace matcher.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { commandManifest } from '../helpers/command-manifest.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
// Each manifest command with what its route serves natively: `true` for the whole verb, else the sub-verbs it lists.
const ROUTES = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, 'packages/host-runtime/contracts/command-routes.json'), 'utf8'));
const COMMAND_REGISTRY = commandManifest().commands.map((command) => {
  const route = ROUTES[command.name];
  return { ...command, native: route.route_kind === 'native' ? true : route.native_subcommands };
});
const BIN = fs.readFileSync(path.join(REPO_ROOT, 'bin/fgos.mjs'), 'utf8');

const GLOBAL = new Set(['dir', 'json', 'help']);

// Sub-verbs whose handler hands the raw argv to another parser: the region of
// that parser which handles the sub-verb.
const DELEGATES = {};

// Verbs whose shared tail is itself one sub-verb's handler.
const FALLTHROUGH = { workflow: 'operations', tool: 'query', request: 'result' };

/** Index just past the `}` matching the `{` at `open`, skipping strings, templates and comments. */
function matchBrace(src, open) {
  assert.equal(src[open], '{');
  let depth = 0;
  const templateDepths = [];
  for (let i = open; i < src.length; i++) {
    const ch = src[i];
    const next = src[i + 1];
    if (ch === '/' && next === '/') { i = src.indexOf('\n', i); if (i < 0) break; continue; }
    if (ch === '/' && next === '*') { i = src.indexOf('*/', i + 2) + 1; continue; }
    if (ch === '\'' || ch === '"') {
      for (i += 1; i < src.length && src[i] !== ch; i++) if (src[i] === '\\') i++;
      continue;
    }
    if (ch === '`') {
      for (i += 1; i < src.length && src[i] !== '`'; i++) {
        if (src[i] === '\\') { i++; continue; }
        if (src[i] === '$' && src[i + 1] === '{') { templateDepths.push(depth); depth++; i++; break; }
      }
      continue;
    }
    if (ch === '{') depth++;
    if (ch === '}') {
      depth--;
      if (templateDepths.length && depth === templateDepths[templateDepths.length - 1]) {
        templateDepths.pop();
        // back inside the template literal: skip to its end or next `${`
        for (i += 1; i < src.length && src[i] !== '`'; i++) {
          if (src[i] === '\\') { i++; continue; }
          if (src[i] === '$' && src[i + 1] === '{') { templateDepths.push(depth); depth++; i++; break; }
        }
        continue;
      }
      if (depth === 0) return i + 1;
    }
  }
  throw new Error(`unbalanced block at ${open}`);
}

function blockAt(src, headerIndex) {
  const open = src.indexOf('{', headerIndex);
  return src.slice(open, matchBrace(src, open));
}

function functionBody(src, name) {
  const at = src.search(new RegExp(`(?:^|\\n)(?:export\\s+)?(?:async\\s+)?function\\s+${name}\\s*\\(`));
  if (at < 0) return null;
  // skip the parameter list, whose defaults may hold braces
  let i = src.indexOf('(', at);
  for (let depth = 0; i < src.length; i++) {
    if (src[i] === '(') depth++;
    if (src[i] === ')' && --depth === 0) break;
  }
  return blockAt(src, i);
}

function caseBlock(src, label) {
  const at = src.indexOf(`case '${label}': {`);
  assert.ok(at >= 0, `case '${label}' not found`);
  return blockAt(src, at);
}

function verbCase(verb) {
  const runVerb = functionBody(BIN, 'runVerb');
  assert.ok(runVerb, 'runVerb not found in bin/fgos.mjs');
  return caseBlock(runVerb, verb);
}

function flagReads(text) {
  const names = new Set();
  const patterns = [
    /(?<![\w$.])flags\.([A-Za-z_$][\w$]*)/g,
    /(?<![\w$.])flags\[\s*['"]([^'"]+)['"]\s*\]/g,
    /\b(?:flagValue|positiveIntFlag)\(\s*['"]--([^'"]+)['"]/g,
    /\brest\.includes\(\s*['"]--([^'"]+)['"]/g,
  ];
  for (const pattern of patterns) for (const m of text.matchAll(pattern)) names.add(m[1]);
  return names;
}

/** Functions a bare `flags`/`rawArgv` argument is handed to. */
function handoffs(text, identifier) {
  const callees = new Set();
  for (const m of text.matchAll(new RegExp(`(?<![\\w$.'"])${identifier}(?![\\w$.\\[])`, 'g'))) {
    let depth = 0;
    for (let i = m.index - 1; i >= 0; i--) {
      const ch = text[i];
      if (ch === ')' || ch === ']' || ch === '}') depth++;
      else if (ch === '(' || ch === '[' || ch === '{') {
        if (depth > 0) { depth--; continue; }
        // an unmatched `{`/`[` means `flags` sits in a literal, not a call argument
        if (ch === '(') {
          const name = /([A-Za-z_$][\w$]*)\s*$/.exec(text.slice(Math.max(0, i - 80), i));
          if (name && !['if', 'for', 'while', 'switch', 'catch', 'return'].includes(name[1])) callees.add(name[1]);
        }
        break;
      } else if (ch === ';') break;
    }
  }
  return callees;
}

/** Flags read by a region, following bare `flags` into functions defined in bin/fgos.mjs. */
function regionReads(text, where, seen = new Set()) {
  const reads = flagReads(text);
  for (const callee of handoffs(text, 'flags')) {
    if (seen.has(callee)) continue;
    seen.add(callee);
    const body = functionBody(BIN, callee);
    assert.ok(body, `${where} hands \`flags\` to ${callee}(), which is not a function in bin/fgos.mjs -- add it to DELEGATES`);
    for (const name of regionReads(body, `${where} -> ${callee}`, seen)) reads.add(name);
  }
  return reads;
}

function subRegions(verb, caseText, subs) {
  const regions = {};
  let shared = caseText;
  let tailStart = 0;
  for (const m of caseText.matchAll(/if \(sub === '([a-z-]+)'\) \{/g)) {
    const block = blockAt(caseText, m.index);
    regions[m[1]] = block;
    shared = shared.replace(block, '{}');
    tailStart = caseText.indexOf(block, m.index) + block.length;
  }
  // What follows the last sub-verb block runs only when no block matched.
  if (FALLTHROUGH[verb]) regions[FALLTHROUGH[verb]] = caseText.slice(tailStart);
  for (const sub of Object.keys(regions)) {
    assert.ok(subs.includes(sub), `${verb}: handler branches on sub-verb "${sub}" that the registry does not list`);
  }
  return { regions, shared };
}

const MULTI = COMMAND_REGISTRY.filter((entry) => entry.subcommands && entry.native !== true);
const NATIVE = COMMAND_REGISTRY.filter((entry) => entry.subcommands && entry.native === true);

test('the drift scan covers the verbs that branch on a positional sub-verb', () => {
  // The payload serves no multi-verb since merge left (harden 5f), so the Node scan below has nothing to read.
  assert.deepEqual(MULTI.map((e) => e.name).sort(), []);
  assert.deepEqual(NATIVE.map((e) => e.name).sort(), ['agents', 'authority', 'backlog', 'config', 'convention', 'dispatch', 'doc', 'events', 'friction', 'gate', 'gateway', 'git', 'identity', 'knowledge', 'lock', 'mailbox', 'metrics', 'migrate', 'questions', 'request', 'search-space', 'session', 'supervisor', 'topic', 'watcher', 'workflow', 'worktree']);
});

// A verb that lists sub-verbs in `native` serves those in the Rust host: the Node handler holds no branch for them
// (a branch would be a second path).
const nativeSubsOf = (entry) => (Array.isArray(entry.native) ? entry.native : []);

for (const entry of MULTI) {
  test(`${entry.name}: flags read by each sub-verb's handler match that sub-verb's schema`, () => {
    const natives = nativeSubsOf(entry);
    const subs = Object.keys(entry.subcommands).filter((sub) => !natives.includes(sub));
    const caseText = verbCase(entry.name);
    const { regions, shared } = subRegions(entry.name, caseText, Object.keys(entry.subcommands));
    for (const sub of subs) {
      assert.ok(regions[sub] !== undefined, `${entry.name}: the registry lists sub-verb "${sub}" but the handler has no branch for it`);
    }
    const sharedReads = regionReads(shared, `${entry.name} (shared)`);
    const problems = [];
    // A flag a natively served sub-verb accepts is one the verb accepts: the shared prelude may read it (the retired-door hint reads --for).
    const declaredAnywhere = new Set(natives.flatMap((sub) => Object.keys(entry.subcommands[sub].parameters.properties)));
    for (const sub of subs) {
      const schema = entry.subcommands[sub].parameters;
      const declared = new Set(Object.keys(schema.properties));
      for (const name of declared) declaredAnywhere.add(name);
      const positional = new Set(schema.positional ?? []);
      const own = regions[sub] !== undefined ? regionReads(regions[sub], `${entry.name} ${sub}`) : new Set();
      const delegate = DELEGATES[`${entry.name} ${sub}`];
      if (delegate) {
        for (const name of flagReads(delegate())) own.add(name);
      } else if (regions[sub] !== undefined) {
        assert.equal(handoffs(regions[sub], 'rawArgv').size, 0, `${entry.name} ${sub} hands rawArgv to a parser -- add it to DELEGATES`);
      }
      for (const name of own) {
        if (!GLOBAL.has(name) && !declared.has(name)) problems.push(`${entry.name} ${sub} reads --${name}, not in its schema`);
      }
      for (const name of declared) {
        if (GLOBAL.has(name) || own.has(name) || sharedReads.has(name)) continue;
        if (positional.has(name)) continue; // read as positional[n], not as a flag
        problems.push(`${entry.name} ${sub} declares --${name}, which its handler never reads`);
      }
    }
    for (const name of sharedReads) {
      if (!GLOBAL.has(name) && !declaredAnywhere.has(name)) problems.push(`${entry.name} reads --${name} outside any sub-verb, not in any sub-verb's schema`);
    }
    assert.deepEqual(problems, []);
  });
}

test('the scanner sees what it claims to: known reads in known regions', () => {
  const session = NATIVE_SOURCES.session.shared();
  for (const name of ['name', 'role', 'wake-at', 'base', 'no-enter']) assert.ok(rustFlags(session).has(name), name);
});

// Native verbs (the Rust host runs them; `--help` is answered from this
// registry). Same rule, read from the Rust sources: the sub-verb list equals
// the crate's AVAILABLE_SUBCOMMANDS, and the `"--flag"` literals in a
// sub-verb's own Rust region equal its schema's flags. Regions: metrics -> its
// metrics_cli/<sub>.rs file; friction -> its match arm in friction_cli.rs;
// lock -> the flags its wiring file reads from the shared parser (`parsed.flag("<name>")`);
// config, convention, events, identity and questions -> one parser shared by every sub-verb (cli_projector.rs),
// authority -> one parser in apps/fgos/src/wiring/authority.rs (`project_authority_request`),
// migrate -> one parser in apps/fgos/src/wiring/migrate.rs (`project_migrate_request`),
// backlog -> its one sub-verb's parser in apps/fgos/src/wiring/portfolio.rs (`project_backlog_request`),
// its sub-verb names in the crate's BACKLOG_SUBCOMMANDS,
// gate -> one parser in apps/fgos/src/wiring/human_gate.rs (`project_request`),
// mailbox -> one parser in apps/fgos/src/wiring/mailbox_verbs.rs, so
// its flags must equal the union of the sub-verbs' schemas; its sub-verb names
// live in mailbox_surface.rs, shared by every platform build; worktree -> its sub-verb's match arm in
// `project_worktree_request` (apps/fgos/src/wiring/worktree.rs), which also names a flag through its two readers
// `named_value(&call, "x", ..)` and `truthy(&call, "x")`.
const RUST = (rel) => fs.readFileSync(path.join(REPO_ROOT, rel), 'utf8');
// topic, knowledge, doc, workflow and search-space read their flags through local helpers (`request.arg(1, "x")`, `need("x", ..)`,
// `field("x", ..)`, a name table) that no one pattern covers. That each sub-verb's schema equals the flags the argv
// gate accepts is test/cli/unknown-flag-rejection.test.mjs's; here every schema flag must be named in the verb's
// wiring (`named`), so a flag no handler reads any more is caught.
const NATIVE_SOURCES = {
  topic: {
    subs: RUST('apps/fgos/src/wiring/knowledge.rs'),
    constant: 'TOPIC_SUBCOMMANDS',
    named: ['apps/fgos/src/wiring/knowledge.rs'],
  },
  knowledge: {
    subs: RUST('apps/fgos/src/wiring/knowledge.rs'),
    constant: 'KNOWLEDGE_SUBCOMMANDS',
    named: ['apps/fgos/src/wiring/knowledge.rs', 'apps/fgos/src/wiring/knowledge_views.rs'],
  },
  doc: {
    subs: RUST('apps/fgos/src/routing.rs'),
    constant: 'DOC_SUBCOMMANDS',
    named: ['apps/fgos/src/wiring/knowledge.rs', 'apps/fgos/src/wiring/doc_locate.rs'],
  },
  workflow: {
    subs: RUST('apps/fgos/src/wiring/workflow.rs'),
    constant: 'SUBCOMMANDS',
    named: ['apps/fgos/src/wiring/workflow.rs'],
  },
  'search-space': {
    subs: RUST('apps/fgos/src/wiring/search_space.rs'),
    constant: 'SUBCOMMANDS',
    named: ['apps/fgos/src/wiring/search_space.rs'],
  },
  agents: {
    subs: RUST('apps/fgos/src/wiring/agents.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/agents.rs');
      const start = src.indexOf('pub fn project_agents_request');
      return src.slice(start, src.indexOf('fn names_in', start));
    },
  },
  metrics: {
    subs: RUST('packages/observe/rust/src/metrics_cli/mod.rs'),
    region: (sub) => {
      const file = path.join(REPO_ROOT, `packages/observe/rust/src/metrics_cli/${sub}.rs`);
      if (!fs.existsSync(file)) return '';
      // Only the sub-verb's own code: its tests name flags the parser must refuse.
      const src = fs.readFileSync(file, 'utf8');
      const tests = src.indexOf('#[cfg(test)]');
      return tests >= 0 ? src.slice(0, tests) : src;
    },
  },
  friction: {
    subs: RUST('packages/observe/rust/src/friction_cli.rs'),
    region: (sub, subs) => {
      const src = RUST('packages/observe/rust/src/friction_cli.rs');
      const start = src.indexOf(`"${sub}" =>`);
      assert.ok(start >= 0, `friction_cli.rs has no "${sub}" arm`);
      const ends = subs.map((other) => src.indexOf(`"${other}" =>`, start + 1)).filter((i) => i > start);
      return src.slice(start, Math.min(...ends, src.indexOf('"--help" |', start)));
    },
  },
  identity: {
    subs: RUST('packages/identity/rust/src/provider.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/cli_projector.rs');
      const start = src.indexOf('fn project_identity_request');
      return src.slice(start, src.indexOf('fn project_convention_request', start));
    },
  },
  lock: {
    subs: RUST('apps/fgos/src/wiring/lock_fence.rs'),
    shared: () => [...RUST('apps/fgos/src/wiring/lock_fence.rs').matchAll(/\.flag\("([a-z][a-z-]*)"\)/g)].map((m) => `"--${m[1]}"`).join(' '),
  },
  mailbox: {
    subs: RUST('apps/fgos/src/wiring/mailbox_surface.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/mailbox_verbs.rs');
      const start = src.indexOf('pub fn project_mailbox_request');
      return src.slice(start, src.indexOf('pub struct MailboxAnswer', start));
    },
  },
  // dispatch -> decide and explain share one projector (project_dispatch_request, apps/fgos/src/wiring/dispatch_decide.rs);
  // every other sub-verb is its entry function in apps/fgos/src/wiring/dispatch_subs/<file>.rs plus the functions that
  // read its flags for it (run_id_of for the run-scoped ones, Raw::dirs for the probes).
  dispatch: {
    subs: RUST('apps/fgos/src/wiring/dispatch_subs.rs'),
    region: (sub) => {
      const fnBody = (rel, name) => {
        const src = RUST(rel);
        const at = src.indexOf(`fn ${name}(`);
        assert.ok(at >= 0, `${rel} has no fn ${name}`);
        return blockAt(src, at);
      };
      const subFile = (file) => `apps/fgos/src/wiring/dispatch_subs/${file}.rs`;
      const runId = () => fnBody('apps/fgos/src/wiring/dispatch_subs.rs', 'run_id_of');
      // The decide projector names a flag through its two readers `text_flag(&call, "x")` and `present("x")`. A flag
      // the other of the pair declares is that one's read; any other read stays and must be in this sub-verb's schema.
      const decide = (own) => () => {
        const accepted = (name) => Object.keys(COMMAND_REGISTRY.find((e) => e.name === 'dispatch').subcommands[name].parameters.properties);
        const pair = new Set([...accepted('decide'), ...accepted('explain')]);
        const mine = new Set(accepted(own));
        return [...fnBody('apps/fgos/src/wiring/dispatch_decide.rs', 'project_dispatch_request')
          .matchAll(/\btext_flag\(&call, "([a-z][a-z-]*)"\)|\bpresent\("([a-z][a-z-]*)"\)/g)]
          .map((m) => m[1] ?? m[2])
          .filter((name) => mine.has(name) || !pair.has(name))
          .map((name) => `"--${name}"`).join(' ');
      };
      const regions = {
        decide: decide('decide'),
        explain: decide('explain'),
        'show-run': () => fnBody(subFile('observe'), 'show_run') + runId(),
        watch: () => fnBody(subFile('observe'), 'watch') + runId(),
        recover: () => fnBody(subFile('recover'), 'recover') + fnBody(subFile('recover'), 'apply_params_of') + runId(),
        inspect: () => fnBody(subFile('inspect'), 'inspect'),
        reconcile: () => ['reconcile', 'quarantine', 'clear_quarantine'].map((name) => fnBody(subFile('reconcile'), name)).join('\n'),
        'probe-account': () => fnBody(subFile('probes'), 'probe_account') + fnBody(subFile('probes'), 'dirs'),
        'probe-session': () => fnBody(subFile('probes'), 'probe_session') + fnBody(subFile('probes'), 'dirs'),
      };
      assert.ok(regions[sub], `dispatch: no Rust region named for sub-verb "${sub}"`);
      return regions[sub]();
    },
  },
  // gateway -> one projector (project_gateway_request) over the three sub-verbs, none of which takes a flag of its own.
  gateway: {
    subs: RUST('apps/fgos/src/wiring/gateway_control.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/gateway_control.rs');
      const start = src.indexOf('pub fn project_gateway_request');
      return src.slice(start, src.indexOf('fn serve(', start));
    },
  },
  events: {
    subs: RUST('apps/fgos/src/wiring/events.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/cli_projector.rs');
      const start = src.indexOf('fn project_events_request');
      return src.slice(start, src.indexOf('/// `fgos config show', start));
    },
  },
  config: {
    subs: RUST('packages/config/rust/src/provider.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/cli_projector.rs');
      const start = src.indexOf('fn project_config_request');
      return src.slice(start, src.indexOf('fn project_identity_request', start));
    },
  },
  git: {
    subs: RUST('apps/fgos/src/wiring/git_incidents.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/git_incidents.rs');
      const start = src.indexOf('pub fn project_git_request');
      return src.slice(start, src.indexOf('/// What a request answers', start));
    },
  },
  worktree: {
    subs: RUST('apps/fgos/src/wiring/worktree.rs'),
    region: (sub, subs) => {
      const src = RUST('apps/fgos/src/wiring/worktree.rs');
      const start = src.indexOf(`Some("${sub}") =>`);
      assert.ok(start >= 0, `worktree.rs has no "${sub}" arm`);
      const ends = subs.map((other) => src.indexOf(`Some("${other}") =>`, start + 1)).filter((i) => i > start);
      return src.slice(start, Math.min(...ends, src.indexOf('Some(other) =>', start)));
    },
  },
  // gate -> one parser shared by every sub-verb (project_request in apps/fgos/src/wiring/human_gate.rs).
  gate: {
    subs: RUST('apps/fgos/src/wiring/human_gate.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/human_gate.rs');
      const start = src.indexOf('pub fn project_request');
      assert.ok(start >= 0, 'human_gate.rs has no fn project_request');
      return src.slice(start, matchBrace(src, src.indexOf('{', start)) + 1);
    },
  },
  questions: {
    subs: RUST('apps/fgos/src/wiring/questions.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/cli_projector.rs');
      const start = src.indexOf('fn project_questions_request');
      return src.slice(start, src.indexOf('fn project_events_request', start));
    },
  },
  // watcher and supervisor -> apps/fgos/src/wiring/supervision.rs, each with its own sub-verb list; only `watcher tune` and
  // `supervisor raise` take flags (`supervisor handled` takes its event ids as positionals), read where each parses its call.
  watcher: {
    subs: RUST('apps/fgos/src/wiring/supervision.rs'),
    constant: 'WATCHER_SUBCOMMANDS',
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/supervision.rs');
      const start = src.indexOf('fn tune_command');
      return src.slice(start, src.indexOf('/// Lines `session read`', start));
    },
  },
  supervisor: {
    subs: RUST('apps/fgos/src/wiring/supervision.rs'),
    constant: 'SUPERVISOR_SUBCOMMANDS',
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/supervision.rs');
      const start = src.indexOf('Some("raise") =>');
      // `widen` reads its flags in a parser of its own.
      const widen = src.indexOf('fn widen_command(');
      return src.slice(start, src.indexOf('Some("wake") =>', start)) + src.slice(widen, src.indexOf('\nfn ', widen + 1));
    },
  },
  convention: {
    subs: RUST('packages/convention/rust/src/lib.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/cli_projector.rs');
      const start = src.indexOf('fn project_convention_request');
      return src.slice(start, src.indexOf('#[cfg(test)]', start));
    },
  },
  authority: {
    subs: RUST('apps/fgos/src/wiring/authority.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/authority.rs');
      const start = src.indexOf('pub fn project_authority_request');
      return src.slice(start, src.indexOf('#[cfg(test)]', start));
    },
  },
  migrate: {
    subs: RUST('apps/fgos/src/wiring/migrate.rs'),
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/migrate.rs');
      const start = src.indexOf('pub fn project_migrate_request');
      return src.slice(start, src.indexOf('/// What a run did', start));
    },
  },
  request: {
    subs: RUST('apps/fgos/src/wiring/head_relay.rs'),
    constant: 'REQUEST_SUBCOMMANDS',
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/head_relay.rs');
      const start = src.indexOf('pub fn project_request_result');
      assert.ok(start >= 0, 'head_relay.rs has no fn project_request_result');
      return src.slice(start, src.indexOf('fn answer_request_result', start));
    },
  },
  // session -> apps/fgos/src/wiring/supervision.rs: the host's own parser (`session_verb` and `head_session_verb`)
  // and, for a confined head, the request frame the host builds in apps/fgos/src/routing.rs (`--base` is read only there).
  session: {
    subs: RUST('apps/fgos/src/wiring/supervision.rs'),
    constant: 'SESSION_SUBCOMMANDS',
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/supervision.rs');
      const start = src.indexOf('fn session_verb(');
      assert.ok(start >= 0, 'supervision.rs has no fn session_verb');
      const routing = RUST('apps/fgos/src/routing.rs');
      const frames = routing.indexOf('"session start" => {');
      assert.ok(frames >= 0, 'routing.rs has no "session start" request frame');
      return src.slice(start, src.indexOf('fn list_of(', start)) + routing.slice(frames, routing.indexOf('"release run" => {', frames));
    },
  },
  backlog: {
    subs: RUST('apps/fgos/src/wiring/portfolio.rs'),
    constant: 'BACKLOG_SUBCOMMANDS',
    shared: () => {
      const src = RUST('apps/fgos/src/wiring/portfolio.rs');
      const start = src.indexOf('pub fn project_backlog_request');
      assert.ok(start >= 0, 'portfolio.rs has no fn project_backlog_request');
      const links = src.indexOf('const LINK_FLAGS');
      assert.ok(links >= 0 && links < start, 'portfolio.rs has no LINK_FLAGS table before project_backlog_request');
      return src.slice(links, src.indexOf('];', links) + 2) + src.slice(start, matchBrace(src, src.indexOf('{', start)) + 1);
    },
  },
};

function rustSubcommands(src, constant = 'AVAILABLE_SUBCOMMANDS') {
  const m = new RegExp(`${constant}: &\\[&str\\] =\\s*&\\[([^\\]]*)\\]`).exec(src);
  assert.ok(m, `${constant} not found`);
  return [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]);
}

// A flag is named as a `"--x"` literal, or, where the shared parser's output is read, as `.flag("x")` or a read of it
// by name (`value("x")`, `switch("x")`, `text("x")`, `has("x")`, `named("x", ...)`, `named_value(&call, "x", ...)` or `(call, ...)`,
// `truthy(&call, "x")`, `list_of(call, "x")`, `repeated_list_of(call, "x")`, `optional("x")`, and a request frame's
// `text(&mut args, "key", "x")`).
const rustFlags = (text) => new Set([...text.matchAll(/"--([a-z][a-z-]*)"|\.flag\("([a-z][a-z-]*)"\)|\b(?:value|switch|text|named|has|number)\("([a-z][a-z-]*)"[,)]|\b(?:named_value|truthy)\(\s*&?call,\s*"([a-z][a-z-]*)"[,)]|\b(?:repeated_)?list_of\(\s*call,\s*"([a-z][a-z-]*)"[,)]|\(\s*"([a-z][a-z-]*)",\s*"[a-z][A-Za-z]*"\s*\)|\boptional\("([a-z][a-z-]*)"\)|\btext\(&mut args,\s*"[a-zA-Z]+",\s*"([a-z][a-z-]*)"\)/g)].map((m) => m[1] ?? m[2] ?? m[3] ?? m[4] ?? m[5] ?? m[6] ?? m[7] ?? m[8]).filter((n) => !GLOBAL.has(n)));
const schemaFlags = (spec) => Object.keys(spec.parameters.properties).filter((n) => !(spec.parameters.positional ?? []).includes(n));

for (const entry of NATIVE) {
  test(`${entry.name} (native): sub-verbs and their flags match the Rust sources`, () => {
    const source = NATIVE_SOURCES[entry.name];
    const subs = rustSubcommands(source.subs, source.constant);
    assert.deepEqual(Object.keys(entry.subcommands).sort(), [...subs].sort(), `${entry.name}: registry sub-verbs != AVAILABLE_SUBCOMMANDS`);
    const problems = [];
    if (source.named) {
      const wiring = source.named.map((rel) => {
        const src = RUST(rel);
        const tests = src.indexOf('#[cfg(test)]');
        return tests >= 0 ? src.slice(0, tests) : src;
      }).join('\n');
      for (const sub of subs) {
        for (const name of schemaFlags(entry.subcommands[sub])) {
          if (!GLOBAL.has(name) && !wiring.includes(`"${name}"`)) problems.push(`${entry.name} ${sub} declares --${name}, which its Rust wiring never names`);
        }
      }
      assert.deepEqual(problems, []);
      return;
    }
    if (source.shared) {
      const declared = new Set(Object.values(entry.subcommands).flatMap(schemaFlags));
      // a positional parameter may also be accepted as a flag (questions show --id), as in the per-region rule below
      const positional = new Set(Object.values(entry.subcommands).flatMap((spec) => spec.parameters.positional ?? []));
      const read = [...rustFlags(source.shared())].filter((name) => declared.has(name) || !positional.has(name));
      assert.deepEqual([...declared].sort(), read.sort(), `${entry.name}: schema flags != the shared Rust parser's flags`);
      return;
    }
    for (const sub of subs) {
      const read = rustFlags(source.region(sub, subs));
      const declared = new Set(schemaFlags(entry.subcommands[sub]));
      // a positional parameter may also be accepted as a flag (friction show --subject)
      const accepted = new Set(Object.keys(entry.subcommands[sub].parameters.properties));
      for (const name of read) if (!accepted.has(name)) problems.push(`${entry.name} ${sub} reads --${name}, not in its schema`);
      for (const name of declared) if (!read.has(name)) problems.push(`${entry.name} ${sub} declares --${name}, which its Rust handler never reads`);
    }
    assert.deepEqual(problems, []);
  });
}
