// Giữ bản đồ kiến trúc thật thà bằng máy (architecture-map §9.3, record 0010).
// Các phép kiểm trên mô hình cấu trúc packages/component-authority/model/:
//   (a) đủ sổ — mọi file .mjs trong src/ + bin/ có row trong manifest, một-một
//       (file thiếu row VÀ row chỉ file đã xóa đều đỏ);
//   (b) một chiều xuống — mọi import tương đối chỉ trỏ cùng tầng hoặc tầng sâu
//       hơn theo thứ tự layers của manifest; import ngược lên là bug kiến trúc.
//       Chỉ áp dụng cho đích nằm trong src/+bin/ (vùng manifest quản lý) —
//       import ra ngoài (vd. scripts/, thư mục dev/ops tool riêng, chưa bao
//       giờ được quét vào manifest) không phải câu hỏi về tầng.
//   (c) domain-siloing (D12) — core (src/, bin/, core/) không import domain cụ thể
//       (domains/<name>/); domain A không import domain B (cross-domain siloing).
//   (d) tier-downward — mỗi file có một tier T0-T9 (manifest.tiers, khớp tiền tố dài nhất);
//       file tier N chỉ import tier <= N, trừ các ngoại lệ stack khai trong exceptions của component.
//   (f) doors — mỗi job một cửa: tên/mẫu của job chỉ xuất hiện ở file `allowed` hoặc `debt` của row (xem checkDoors).
//   (e) src/workflow không gọi tên cơ chế giữ worktree (cwd-lock, scope unit-custody / workflow-worktree).
//   (g) node-files — mọi file .mjs đang được git track trong src/ + scripts/ có đúng một dòng trong
//       test/node-files-baseline.txt, và mỗi dòng còn trỏ một file thật: danh sách chỉ ngắn đi, không dài ra.
import './helpers/process-tmp-root.mjs';
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
import os from 'node:os';
import { parseYaml } from '../src/util/yaml.mjs';
import { invokeHost } from '../src/util/host-bin.mjs';
import { lexSource } from '../scripts/lib/js-source-lexer.mjs';
import { lexRust, rustTestRanges } from '../scripts/lib/rust-source.mjs';
import { bridgeFailures } from './helpers/doctor-bridge-labels.mjs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

export function resolveComponentForFile(file, components) {
  let best = null;
  let bestLen = -1;
  let candidates = [];
  for (const comp of components) {
    if (!Array.isArray(comp.paths)) continue;
    for (const p of comp.paths) {
      const hit = p.endsWith('/') ? file.startsWith(p) : file === p;
      if (hit) {
        if (p.length > bestLen) {
          bestLen = p.length;
          best = comp;
          candidates = [comp];
        } else if (p.length === bestLen) {
          candidates.push(comp);
        }
      }
    }
  }
  if (candidates.length > 1) {
    throw new Error(`Multiple components claiming same longest prefix for "${file}": ${candidates.map((c) => c.id).join(', ')}`);
  }
  return best;
}

function mjsFilesUnder(dir) {
  const fullPath = path.join(root, dir);
  if (!fs.existsSync(fullPath)) return [];
  const entries = fs.readdirSync(fullPath, {
    withFileTypes: true,
    recursive: true,
  });
  return entries
    .filter((e) => e.isFile() && e.name.endsWith('.mjs'))
    .map((e) => path.relative(root, path.join(e.parentPath, e.name)).split(path.sep).join('/'));
}

// The structural model comes from the host (`fgos authority model --json`), the one reader of the YAML model files.
function loadModel() {
  const { layers, components, doors, contracts } = invokeHost(['authority', 'model', '--json'], { dir: root });
  const layerings = Object.fromEntries(
    layers.layerings.map((layering) => [layering.id, layering.values.map((v) => v.name)]),
  );
  const layeringRules = Object.fromEntries(
    layers.layerings.map((layering) => [layering.id, layering.rules]),
  );

  const stacks = {};
  const baseStacks = {};
  const stackExceptions = [];
  for (const comp of components) {
    if (Array.isArray(comp.paths)) {
      for (const p of comp.paths) {
        if (p.startsWith('src/') || p.startsWith('bin/')) {
          stacks[p] = comp.stack;
          baseStacks[p] = comp.stack;
        }
      }
    }
    if (Array.isArray(comp.exceptions)) {
      for (const exc of comp.exceptions) {
        if (exc.stack !== undefined && (exc.path.startsWith('src/') || exc.path.startsWith('bin/'))) {
          stacks[exc.path] = exc.stack;
          stackExceptions.push(exc);
        }
      }
    }
  }

  const allMjs = [...mjsFilesUnder('src'), ...mjsFilesUnder('bin')].sort();
  const files = {};
  for (const file of allMjs) {
    const comp = resolveComponentForFile(file, components);
    if (!comp) {
      throw new Error(`File "${file}" does not resolve to any component`);
    }
    let hexExc = null;
    let maxHexLen = -1;
    for (const exc of comp.exceptions || []) {
      if (exc.hexagon === undefined) continue;
      const hit = exc.path.endsWith('/') ? file.startsWith(exc.path) : file === exc.path;
      if (hit && exc.path.length > maxHexLen) {
        maxHexLen = exc.path.length;
        hexExc = exc;
      }
    }
    files[file] = hexExc?.hexagon ?? comp.hexagon;
  }

  return {
    layerings,
    layeringDefs: layers.layerings,
    layeringRules,
    domains: layers.domains,
    coverage: layers.coverage,
    stacks,
    baseStacks,
    stackExceptions,
    doors,
    contracts: contracts ?? [],
    files,
    components,
  };
}

const manifest = loadModel();
const rank = new Map(manifest.layerings.hexagon.map((layer, i) => [layer, i]));

const onDisk = [...mjsFilesUnder('src'), ...mjsFilesUnder('bin')].sort();
const inManifest = Object.keys(manifest.files).sort();

export function checkDomainSiloingViolation(file, target) {
  if (!target.startsWith('domains/')) {
    return null;
  }
  const targetDomain = target.split('/')[1];
  if (!file.startsWith('domains/')) {
    return `${file} (core) import domain cụ thể ${target}`;
  }
  const sourceDomain = file.split('/')[1];
  if (sourceDomain !== targetDomain) {
    return `${file} (${sourceDomain}) import domain khác ${target} (${targetDomain})`;
  }
  return null;
}

// Comments are blanked first, so a semicolon or an import inside one is not read; whitespace
// around `import`, `export` and `from` is optional, as it is in JavaScript.
function extractImports(source) {
  const code = lexSource(source).code;
  const imports = [];
  const patterns = [
    /\b(?:import|export)\b[^;]*?\bfrom\s*(['"])([^'"]+)\1/gms,
    /\bimport\s*(['"])([^'"]+)\1/gms,
    /\bimport\(\s*(['"`])([^'"`]+)\1\s*[,)]/gms,
    /\brequire\(\s*(['"`])([^'"`]+)\1\s*\)/gms,
  ];
  for (const pattern of patterns) {
    for (const m of code.matchAll(pattern)) {
      imports.push(m[2]);
    }
  }
  return imports;
}

export function extractDomainCouplings(file, source, domainNames = []) {
  const targets = [];
  const cleanSource = source.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, '');

  for (const specifier of extractImports(source)) {
    const target = specifier.startsWith('.')
      ? path.relative(root, path.resolve(root, path.dirname(file), specifier)).split(path.sep).join('/')
      : specifier.split(path.sep).join('/');
    targets.push(target);
  }

  const pathPattern = /['"`](?:\.\.?[\/\\])*domains\/([a-zA-Z0-9_-]+)(?:[\/\\][^'"`]*)?['"`]/g;
  for (const m of cleanSource.matchAll(pathPattern)) {
    targets.push(m[0].slice(1, -1));
  }

  const pathJoinPattern = /path\.join\s*\([^)]*?['"]domains['"]\s*,\s*['"]([a-zA-Z0-9_-]+)['"]/g;
  for (const m of cleanSource.matchAll(pathJoinPattern)) {
    if (domainNames.includes(m[1])) {
      targets.push(`domains/${m[1]}`);
    }
  }

  if (!file.startsWith('domains/')) {
    const lines = cleanSource.split('\n');
    // Only the DEFAULT_DOMAIN declaration itself is exempt -- a broader
    // "line mentions DEFAULT_DOMAIN and has an '=' anywhere" guard would
    // also swallow a genuine hardcoded-literal coupling that happens to
    // share a line with a DEFAULT_DOMAIN comparison/ternary, e.g.
    // `if (domain !== DEFAULT_DOMAIN && domain !== 'coding')`.
    const isDefaultDomainDeclaration = (line) => /^\s*(export\s+)?const\s+DEFAULT_DOMAIN\s*=/.test(line);
    for (const domain of domainNames) {
      const single = "'" + domain + "'";
      const double = '"' + domain + '"';
      const backtick = '`' + domain + '`';
      for (const line of lines) {
        if (isDefaultDomainDeclaration(line)) {
          continue;
        }
        if (line.includes(single) || line.includes(double) || line.includes(backtick)) {
          targets.push(`domains/${domain}`);
        }
      }
    }
  }

  return targets;
}

// Every relative specifier a module imports, static (also multi-line) or dynamic with a string literal.
function relativeSpecifiers(source) {
  return [
    ...[...source.matchAll(/^import\s[^;]*?from\s+['"](\.[^'"]+)['"]/gms)].map((m) => m[1]),
    ...[...source.matchAll(/\bimport\(\s*['"](\.[^'"]+)['"]\s*\)/g)].map((m) => m[1]),
  ];
}

test('every .mjs under src/ and bin/ resolves to exactly one component', () => {
  for (const file of onDisk) {
    const comp = resolveComponentForFile(file, manifest.components);
    assert.ok(comp, `${file} không resolve về component nào`);
  }
  // Two components claiming the same longest prefix is red:
  const duplicate = [
    { id: 'comp-a', paths: ['src/dup/'], hexagon: 'infra', stack: 'T1-identity' },
    { id: 'comp-b', paths: ['src/dup/'], hexagon: 'kernel', stack: 'T2-workspace' },
  ];
  assert.throws(
    () => resolveComponentForFile('src/dup/file.mjs', duplicate),
    /Multiple components claiming same longest prefix/,
  );
});

test('import một chiều xuống: không file nào import ngược lên tầng trên', () => {
  const violations = [];
  for (const file of inManifest) {
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    // Bắt cả import nhiều dòng: `import {\n ... \n} from './x.mjs';`, và import động
    // `import('./x.mjs')` với specifier là string literal (cạnh lazy cũng phải theo luật tầng).
    for (const specifier of relativeSpecifiers(source)) {
      const target = path
        .relative(root, path.resolve(root, path.dirname(file), specifier))
        .split(path.sep)
        .join('/');
      // The manifest only covers src/ + bin/ (per "đủ sổ" above) — a
      // relative import reaching outside that tree (e.g. into scripts/,
      // a separate area of standalone dev/ops tools never scanned into
      // the manifest) isn't a layering question at all, since there is no
      // layer rank to compare against. Only a target actually inside
      // src/+bin/ but missing its row is a real "forgot to register it"
      // bug this check exists to catch.
      const targetInManifestedTree = target.startsWith('src/') || target.startsWith('bin/');
      if (targetInManifestedTree && !(target in manifest.files)) {
        violations.push(`${file} → ${target}: đích không có row trong manifest`);
        continue;
      }
      if (!targetInManifestedTree) continue;
      const fromHex = manifest.files[file];
      const toHex = manifest.files[target];
      // Hexagon order comes from the model. domain/kernel -> infra stays forbidden;
      // infra -> domain/kernel is not checked yet.
      const upward = (fromHex === 'domain' || fromHex === 'kernel') && toHex === 'infra'
        ? true
        : (fromHex === 'infra' && (toHex === 'domain' || toHex === 'kernel')
          ? false
          : rank.get(fromHex) > rank.get(toHex));
      if (upward) {
        violations.push(
          `${file} (${fromHex}) import ngược lên ${target} (${toHex})`,
        );
      }
    }
  }
  assert.deepEqual(violations, []);
});

test('tầng thấp không import Dispatch: native, state, holder-lock, run-supervisor không chạm src/runner/dispatch', () => {
  const lower = ['src/native/', 'src/state/', 'src/holder-lock/', 'src/run-supervisor/'];
  // A step is Dispatch code the supervisor runs after the agent, so it may import its own Dispatch modules.
  const steps = 'src/run-supervisor/steps/';
  const violations = [];
  for (const file of inManifest.filter((f) => lower.some((dir) => f.startsWith(dir)) && !f.startsWith(steps))) {
    for (const specifier of relativeSpecifiers(fs.readFileSync(path.join(root, file), 'utf8'))) {
      const target = path.relative(root, path.resolve(root, path.dirname(file), specifier)).split(path.sep).join('/');
      if (target.startsWith('src/runner/dispatch/')) violations.push(`${file} → ${target}`);
    }
  }
  assert.deepEqual(violations, []);
});

// ─── Stack rule: a file of stack tier T imports only <= T, except the named ports ──────────────────
// `manifest.stacks` maps a directory (a key ending in "/") or one file to its stack value;
// the longest matching key wins, so a directory row holds a tier and a file row moves one leaf
// to the tier its real imports put it in.

/** The stack value of `file`: its longest matching key in `tiers`, or null when no key names it. */
export function tierOf(file, tiers) {
  let best = null;
  for (const key of Object.keys(tiers)) {
    const hit = key.endsWith('/') ? file.startsWith(key) : file === key;
    if (hit && (best === null || key.length > best.length)) best = key;
  }
  return best === null ? null : tiers[best];
}

/**
 * Edges that import a higher stack tier, as `from -> to` text. `edges` are `[from, to]` pairs of manifest files.
 * `stackOrder` is ordered top-to-bottom from `layers.yaml` `stack.values`.
 */
export function findTierViolations(edges, tiers, stackOrder = manifest.layerings.stack) {
  const stackRank = new Map(stackOrder.map((value, i) => [value, i]));
  const rankOf = (file) => {
    const tier = tierOf(file, tiers);
    if (!stackRank.has(tier)) throw new Error(`${file}: stack tier ${JSON.stringify(tier)} is not in the model's stack order`);
    return stackRank.get(tier);
  };
  return edges
    .filter(([from, to]) => rankOf(from) > rankOf(to))
    .map(([from, to]) => `${from} (${tierOf(from, tiers)}) -> ${to} (${tierOf(to, tiers)})`);
}

function manifestEdges() {
  const edges = [];
  for (const file of inManifest) {
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    for (const target of resolvedRelativeImports(file, extractImports(source))) {
      if (target in manifest.files) edges.push([file, target]);
    }
  }
  return edges;
}

test('tier: every file has one tier, every tier row names a file, every exception names two files', () => {
  for (const [key] of Object.entries(manifest.stacks)) {
    const named = key.endsWith('/') ? inManifest.some((f) => f.startsWith(key)) : inManifest.includes(key);
    assert.ok(named, `${key}: row stack không khớp file nào`);
  }
  const untiered = inManifest.filter((file) => tierOf(file, manifest.stacks) === null);
  assert.deepEqual(untiered, [], 'file không có stack');
  for (const { path: file, stack, reason } of manifest.stackExceptions) {
    assert.ok(file in manifest.files, `${file}: ngoại lệ trỏ file không có trong manifest`);
    assert.ok(manifest.layerings.stack.includes(stack), `${file}: ngoại lệ phải ghi stack hợp lệ (${stack})`);
    assert.ok(typeof reason === 'string' && reason.length > 20, `${file}: ngoại lệ phải ghi lý do`);
  }
});

test('tier: no file imports a higher tier, and every named exception still changes its file tier', () => {
  assert.deepEqual(findTierViolations(manifestEdges(), manifest.stacks, manifest.layerings.stack), []);
  for (const { path: file, stack } of manifest.stackExceptions) {
    assert.notEqual(tierOf(file, manifest.baseStacks), stack, `${file}: its component already gives stack ${stack}, drop it from exceptions`);
  }
});

test('tier rule catches an upward import, takes a same-tier or downward one, and honours only the exact named pair', () => {
  const tiers = { 'src/a/': 'T1-identity', 'src/b/': 'T3-event', 'src/b/low.mjs': 'T0-native' };
  assert.deepEqual(
    findTierViolations([['src/a/x.mjs', 'src/b/y.mjs']], tiers),
    ['src/a/x.mjs (T1-identity) -> src/b/y.mjs (T3-event)'],
  );
  assert.deepEqual(findTierViolations([['src/b/y.mjs', 'src/a/x.mjs'], ['src/a/x.mjs', 'src/a/z.mjs']], tiers), []);
  // A file row beats its directory row: low.mjs is T0-native, so a T1-identity file may import it.
  assert.deepEqual(findTierViolations([['src/a/x.mjs', 'src/b/low.mjs']], tiers), []);
  // A named exception gives one file its own tier, so only that file's imports change.
  const withPort = { ...tiers, 'src/a/x.mjs': 'T3-event' };
  assert.deepEqual(findTierViolations([['src/a/x.mjs', 'src/b/y.mjs']], withPort), []);
  assert.equal(findTierViolations([['src/a/z.mjs', 'src/b/y.mjs']], withPort).length, 1);
  assert.equal(tierOf('src/c/none.mjs', tiers), null);
});

// ─── Workflow never takes worktree custody: that mechanism is Execution's door ─────────────────────
// `src/workflow/case-lock.mjs` takes Workflow's own `advance` lock through holder-lock, which stays allowed.

const CUSTODY_MECHANISMS = /cwd-lock|unit-custody|workflow-worktree/g;

/** The custody mechanisms `source` names in code (comments are not code). */
export function findCustodyNaming(source) {
  return [...new Set(lexSource(source).code.match(CUSTODY_MECHANISMS) ?? [])];
}

test('src/workflow names no worktree custody mechanism: not cwd-lock, not the unit-custody or workflow-worktree scope', () => {
  const hits = mjsFilesUnder('src/workflow').flatMap((file) =>
    findCustodyNaming(fs.readFileSync(path.join(root, file), 'utf8')).map((name) => `${file}: ${name}`));
  assert.deepEqual(hits, []);
});

test('the custody guard catches an import, a scope string and a dynamic load, and lets holder-lock and comments through', () => {
  assert.deepEqual(findCustodyNaming("import { admit } from '../run-supervisor/cwd-lock.mjs';"), ['cwd-lock']);
  assert.deepEqual(findCustodyNaming("createLockScope('unit-custody')"), ['unit-custody']);
  assert.deepEqual(findCustodyNaming('const s = `workflow-worktree`;'), ['workflow-worktree']);
  assert.deepEqual(findCustodyNaming("await import('../run-supervisor/cwd-lock.mjs')"), ['cwd-lock']);
  assert.deepEqual(findCustodyNaming("import { createLockScope } from '../holder-lock/index.mjs'; createLockScope('advance');"), []);
  assert.deepEqual(findCustodyNaming('// the custody door replaced cwd-lock here'), []);
});

test('domain-siloing: core không import/couple domain cụ thể, domain không import domain khác', () => {
  const allFiles = [...new Set([...inManifest, ...mjsFilesUnder('core'), ...mjsFilesUnder('domains')])].sort();
  const domainsDir = path.join(root, 'domains');
  const domainNames = fs.existsSync(domainsDir)
    ? fs.readdirSync(domainsDir).filter((d) => fs.statSync(path.join(domainsDir, d)).isDirectory())
    : [];
  const violations = [];

  for (const file of allFiles) {
    const filePath = path.join(root, file);
    if (!fs.existsSync(filePath)) continue;
    const source = fs.readFileSync(filePath, 'utf8');
    const targets = extractDomainCouplings(file, source, domainNames);

    for (const target of targets) {
      const violation = checkDomainSiloingViolation(file, target);
      if (violation) {
        violations.push(violation);
      }
    }
  }

  assert.deepEqual(violations, []);
});

test('domain-siloing: phát hiện vi phạm fixture (core → domain cụ thể, domain A → domain B, path/literal coupling)', () => {
  assert.equal(
    checkDomainSiloingViolation('src/runner/loop.mjs', 'domains/coding/registry.yaml'),
    'src/runner/loop.mjs (core) import domain cụ thể domains/coding/registry.yaml',
  );

  assert.equal(
    checkDomainSiloingViolation('domains/marketing/foo.mjs', 'domains/coding/bar.mjs'),
    'domains/marketing/foo.mjs (marketing) import domain khác domains/coding/bar.mjs (coding)',
  );

  assert.equal(
    checkDomainSiloingViolation('domains/coding/foo.mjs', 'domains/coding/bar.mjs'),
    null,
  );

  assert.equal(
    checkDomainSiloingViolation('domains/coding/foo.mjs', 'src/state/store.mjs'),
    null,
  );

  // Fixture tests for path construction and hardcoded literals extraction
  const sampleCoreSource = `
    const p = path.join('domains', 'coding', 'spec.md');
    const d = 'coding';
    export const DEFAULT_DOMAIN = 'coding';
  `;
  const targets = extractDomainCouplings('src/sample.mjs', sampleCoreSource, ['coding', 'marketing']);
  assert.ok(targets.includes('domains/coding'));

  // DEFAULT_DOMAIN declaration is guarded
  const defaultDomainDefOnly = "export const DEFAULT_DOMAIN = 'coding';";
  const defTargets = extractDomainCouplings('src/state/domain-registry.mjs', defaultDomainDefOnly, ['coding']);
  assert.deepEqual(defTargets, []);

  // Regression: the DEFAULT_DOMAIN guard must exempt only the declaration
  // line itself, never any line that merely mentions DEFAULT_DOMAIN
  // alongside an unrelated hardcoded literal (e.g. a comparison/ternary).
  const mixedLine = "const target = mode === DEFAULT_DOMAIN ? primary : 'marketing';";
  assert.deepEqual(
    extractDomainCouplings('src/sample.mjs', mixedLine, ['coding', 'marketing']),
    ['domains/marketing'],
  );

  // Regression: a quoted literal path reaching up more than one directory
  // level (../domains/..., not just ./domains/...) must still be caught.
  const parentRelativeLiteral = `const p = "../domains/coding/foo.md";`;
  assert.deepEqual(
    extractDomainCouplings('src/deep/sample.mjs', parentRelativeLiteral, ['coding']),
    ['../domains/coding/foo.md'],
  );
});

// ─── Phase 01 mutation-unlock R6b: executeAssignment(...) isReadOnlyMode
// posture, enumerated at EVERY real call site codebase-wide ────────────────
// The invariant that actually matters (phase-01-mutation-unlock.md R6b):
// session-engine.mjs's `runExecutorAttempt` must remain the ONLY code path
// anywhere allowed to derive `isReadOnlyMode` from an Assignment's own
// stamped `mutation` posture (the one expression able to resolve to
// `false`). Every OTHER real call site must keep an `isReadOnlyMode`
// posture this test can prove stays `true` (or `true` for exactly the
// inline-provenance case, cli.mjs's own pre-existing shape) -- a DECLARED
// Assignment's mutation posture is governed by the wholly separate,
// pre-existing role/operation classification in
// assignment-normalizer.mjs's `stampDeclaredAssignment`, out of this
// invariant's scope (R6c).

/** From `source` (already comment-stripped), return the full `executeAssignment(...)`
 * call text starting at `startIndex` (the index of the `e` in
 * `executeAssignment`), balancing parens across multiple lines so a
 * multi-line call (e.g. cli.mjs's own shape) is captured whole. */
export function extractCallStatement(source, startIndex) {
  const parenStart = source.indexOf('(', startIndex);
  let depth = 0;
  for (let i = parenStart; i < source.length; i++) {
    if (source[i] === '(') depth++;
    else if (source[i] === ')') {
      depth -= 1;
      if (depth === 0) return source.slice(startIndex, i + 1);
    }
  }
  return source.slice(startIndex);
}

/** Every real `executeAssignment(...)` CALL site in `source` (never its own
 * `function executeAssignment(` definition, never an `import {
 * executeAssignment }` specifier -- neither has a `(` immediately after the
 * bare name once comments are stripped, so the lookbehind below excludes
 * the definition and the regex simply never matches the import form at
 * all). Returns the full balanced call text for each. */
export function findExecuteAssignmentCallTexts(rawSource) {
  // Calls are found where comments and string text are blanked; the call text itself is read
  // from the comment-free view, so its literal arguments stay visible to the posture check.
  const { code, shape } = lexSource(rawSource);
  const re = /(?<!function )\bexecuteAssignment\s*\(/g;
  const calls = [];
  let m;
  while ((m = re.exec(shape))) {
    calls.push(extractCallStatement(code, m.index));
  }
  return calls;
}

/** Pure posture check, given `{file, callText}` pairs -- separated from file
 * I/O so the "deliberately broken" test below can exercise it directly
 * against synthetic input, per this cell's own Tests First #6. */
export function checkExecuteAssignmentCallSitePostures(sites) {
  const violations = [];
  for (const { file, callText } of sites) {
    if (file === 'src/runner/coordination/session-engine.mjs') {
      // The ONLY site allowed to ever resolve isReadOnlyMode to false --
      // must derive it from the Assignment's own stamped mutation posture,
      // never a hardcoded boolean.
      if (!/isReadOnlyMode:\s*assignment\.mutation\s*!==\s*'mutating'/.test(callText)) {
        violations.push(`${file}: runExecutorAttempt's executeAssignment(...) call no longer derives isReadOnlyMode from assignment.mutation -- found: ${callText}`);
      }
    } else {
      violations.push(`${file}: unexpected NEW executeAssignment(...) call site -- add explicit posture coverage to checkExecuteAssignmentCallSitePostures before accepting it`);
    }
  }
  return violations;
}

// The symbols that run a worker or commit its work. Each may be called only from
// the files named below; any other caller has to come through runUnit.
const RUN_DOOR_CALLERS = {
  commitUnitWork: ['scripts/git/e3-bench.mjs'], // Paired E3 baseline calls the real legacy writer.
};
// Where each symbol is defined. Its home and the dispatch barrel may define or re-export it; calling it still counts.
const RUN_DOOR_HOMES = {
  commitUnitWork: 'src/runner/execution/commit-unit-work.mjs',
};

/**
 * Whether `rawSource` uses `symbol` beyond defining it or re-exporting it by name. Any
 * other mention outside a comment counts as a use, so an aliased import, a destructured
 * dynamic import(), a require() or a namespace member call is caught, not just `symbol(`.
 */
export function usesSymbol(rawSource, symbol) {
  // Comments and literal text are not uses; a template's ${...} expressions stay code. A string
  // that is exactly the symbol's name is a use (`d['executeAssignment'](a)`), and an escaped name
  // reads as the name.
  const lexed = lexSource(decodeNameEscapes(rawSource));
  if (new RegExp(`(['"\`])${symbol}\\1`).test(lexed.code)) return true;
  const code = lexed.shape;
  const stripped = code
    .replace(new RegExp(`(?:async\\s+)?function\\s+${symbol}\\b`, 'g'), '')
    .replace(/export\s*\{[^}]*\}\s*from\s*['"][^'"]*['"]/g, (stmt) => (new RegExp(`\\b${symbol}\\s+as\\b`).test(stmt) ? stmt : ''));
  return new RegExp(`\\b${symbol}\\b`).test(stripped);
}

/** Pure check: files using each symbol, against exactly its named callers. */
export function checkRunDoorCallers(usesBySymbol) {
  const violations = [];
  for (const [symbol, files] of Object.entries(usesBySymbol)) {
    const allowed = new Set(RUN_DOOR_CALLERS[symbol] ?? []);
    for (const file of files) if (!allowed.has(file)) violations.push(`${symbol}: unexpected caller ${file}`);
  }
  return violations;
}

/**
 * `export * from` a run door's home relays every symbol without naming one, so usesSymbol
 * cannot see a caller behind it: such a relay is refused outright.
 */
export function findStarRelaysOfRunDoors(file, rawSource) {
  const homes = new Set(Object.values(RUN_DOOR_HOMES));
  const hits = [];
  for (const m of rawSource.matchAll(/export\s*\*\s*(?:as\s+\w+\s*)?from\s*['"]([^'"]+)['"]/g)) {
    const target = path.posix.normalize(path.posix.join(path.posix.dirname(file), m[1]));
    if (homes.has(target)) hits.push(`${file}: export * from ${m[1]}`);
  }
  return hits;
}

function runDoorScanFiles() {
  return ['src', 'bin', 'scripts', 'domains', 'core'].flatMap((dir) => mjsFilesUnder(dir));
}

function runDoorUses() {
  const files = runDoorScanFiles();
  const uses = Object.fromEntries(Object.keys(RUN_DOOR_HOMES).map((symbol) => [symbol, []]));
  for (const file of files) {
    const raw = fs.readFileSync(path.join(root, file), 'utf8');
    // The home file is scanned too: defining a symbol is not a use, calling it is.
    for (const symbol of Object.keys(RUN_DOOR_HOMES)) {
      if (usesSymbol(raw, symbol)) uses[symbol].push(file);
    }
  }
  return uses;
}

test('run-door call sites: commitUnitWork is called only from its named files', () => {
  const uses = runDoorUses();
  assert.deepEqual(checkRunDoorCallers(uses), []);
  // Each named caller still calls it: a door nobody uses any more leaves this table.
  for (const [symbol, files] of Object.entries(RUN_DOOR_CALLERS)) assert.deepEqual([...uses[symbol]].sort(), [...files].sort(), symbol);
  const relays = runDoorScanFiles().flatMap((file) => findStarRelaysOfRunDoors(file, fs.readFileSync(path.join(root, file), 'utf8')));
  assert.deepEqual(relays, []);
});

test('run-door call-site guard catches an aliased import, a dynamic import(), a require() and a namespace call', () => {
  assert.equal(usesSymbol("import { executeAssignment as run } from './dispatch/assignment-runner.mjs'; run();", 'executeAssignment'), true);
  assert.equal(usesSymbol("const { executeAssignment } = await import('./dispatch.mjs');", 'executeAssignment'), true);
  assert.equal(usesSymbol("const m = require('./dispatch.mjs'); m.commitUnitWork({});", 'commitUnitWork'), true);
  assert.equal(usesSymbol("import * as d from './dispatch.mjs'; d.executeAssignment(a);", 'executeAssignment'), true);
  assert.equal(usesSymbol("export { executeAssignment as runIt } from './dispatch/assignment-runner.mjs';", 'executeAssignment'), true);
  // A plain re-export by name, a definition and a comment are not uses.
  assert.equal(usesSymbol("export { executeAssignment } from './dispatch/assignment-runner.mjs';", 'executeAssignment'), false);
  assert.equal(usesSymbol('export async function executeAssignment(a) {}', 'executeAssignment'), false);
  assert.equal(usesSymbol('// executeAssignment(x) used to live here', 'executeAssignment'), false);
  assert.equal(usesSymbol("throw new Error(`executeAssignment: run ${id} is stale`);", 'executeAssignment'), false);
  assert.equal(usesSymbol("const r = `${executeAssignment(a)}`;", 'executeAssignment'), true);
  // A comment marker or a backtick inside a string must not hide the code after it.
  assert.equal(usesSymbol("const g = 'docs/*.md';\nexecuteAssignment(x);\n/** later */", 'executeAssignment'), true);
  assert.equal(usesSymbol("const u = 'https://x'; executeAssignment(x);", 'executeAssignment'), true);
  assert.equal(usesSymbol("const q = 'a`b';\nexecuteAssignment(x);\nconst t = `c`;", 'executeAssignment'), true);
  assert.equal(usesSymbol("const r = `${fn({ a: 1 }) + executeAssignment(a)}`;", 'executeAssignment'), true);
  // A bracket call by the plain name, an escaped name, and code a block-then-regex used to hide.
  assert.equal(usesSymbol("import * as d from './dispatch.mjs'; d['executeAssignment'](a);", 'executeAssignment'), true);
  assert.equal(usesSymbol("import * as d from './dispatch.mjs'; d.\\u0065xecuteAssignment(a);", 'executeAssignment'), true);
  assert.equal(usesSymbol("if (x) {}\n/'/.test(y); executeAssignment(a); //'", 'executeAssignment'), true);
  assert.deepEqual(findStarRelaysOfRunDoors('src/runner/relay.mjs', "export * from './dispatch/assignment-runner.mjs';"), []);
  assert.equal(findStarRelaysOfRunDoors('src/runner/relay.mjs', "export * as d from './execution/commit-unit-work.mjs';").length, 1);
  assert.deepEqual(findStarRelaysOfRunDoors('src/runner/relay.mjs', "export * from './dispatch/config.mjs';"), []);
  assert.ok(checkRunDoorCallers({ commitUnitWork: ['scripts/git/e3-bench.mjs', 'src/runner/new.mjs'] })
    .some((v) => v.includes('src/runner/new.mjs')));
  assert.ok(checkRunDoorCallers({ commitUnitWork: ['scripts/git/e3-bench.mjs', 'src/runner/loop.mjs'] })
    .some((v) => v.includes('unexpected caller src/runner/loop.mjs')));
  // Work runs on runUnit now: the Work driver calling a run door again is an unexpected caller.
  assert.ok(checkRunDoorCallers({ commitUnitWork: ['scripts/git/e3-bench.mjs', 'src/runner/operation-choice.mjs'] })
    .some((v) => v.includes('unexpected caller src/runner/operation-choice.mjs')));
});

test('executeAssignment(...) isReadOnlyMode posture: only session-engine.mjs\'s runExecutorAttempt may ever resolve it to false', () => {
  const sites = [];
  for (const file of [...mjsFilesUnder('src'), ...mjsFilesUnder('bin')]) {
    const raw = fs.readFileSync(path.join(root, file), 'utf8');
    for (const callText of findExecuteAssignmentCallTexts(raw)) sites.push({ file, callText });
  }
  assert.deepEqual(checkExecuteAssignmentCallSitePostures(sites), []);
});

test('R6b posture check actually catches a violation (deliberately broken synthetic input, not a passing no-op)', () => {
  assert.ok(
    checkExecuteAssignmentCallSitePostures([
      { file: 'src/runner/coordination/session-engine.mjs', callText: "executeAssignment(assignment, { ...opts, isReadOnlyMode: true })" },
    ]).length > 0,
    'a hardcoded isReadOnlyMode: true replacing the mutation-derived expression in session-engine.mjs must be flagged',
  );
  assert.ok(
    checkExecuteAssignmentCallSitePostures([
      { file: 'src/runner/dispatch/cli.mjs', callText: 'executeAssignment(assignment, { isReadOnlyMode: true })' },
    ]).length > 0,
    'cli.mjs holds no CLI door any more, so any executeAssignment(...) call there is a new site and must be flagged',
  );
  assert.ok(
    checkExecuteAssignmentCallSitePostures([
      { file: 'src/runner/operation-choice.mjs', callText: 'executeAssignment(assignment, { isReadOnlyMode: false })' },
    ]).length > 0,
    'operation-choice.mjs runs its operations through runUnit, so any executeAssignment(...) call there is a new site and must be flagged',
  );
  assert.ok(
    checkExecuteAssignmentCallSitePostures([{ file: 'src/runner/some-new-dispatch-file.mjs', callText: 'executeAssignment(x, y)' }]).length > 0,
    'a brand-new, uncovered call site must be flagged rather than silently passing',
  );
  // Sanity: the real, current, correct shapes for every known site produce
  // zero violations -- this check is not vacuously true.
  assert.deepEqual(
    checkExecuteAssignmentCallSitePostures([
      { file: 'src/runner/coordination/session-engine.mjs', callText: "executeAssignment(assignment, { ...opts, isReadOnlyMode: assignment.mutation !== 'mutating' })" },
    ]),
    [],
  );
});

export function findExecutorAdapterCallSites(files = mjsFilesUnder('src')) {
  const sites = [];
  for (const rel of files) {
    const fullPath = path.join(root, rel);
    const source = fs.readFileSync(fullPath, 'utf8');
    const lines = source.split('\n');
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i];
      const trimmed = line.trim();
      if (trimmed.startsWith('//') || trimmed.startsWith('*')) continue;
      if (line.includes('EXECUTOR_ADAPTERS[')) {
        sites.push({ file: rel, line: i + 1, callText: trimmed });
      }
    }
  }
  return sites;
}

export function checkExecutorAdapterCallSitePostures(sites) {
  return sites.map((site) => `${site.file}:${site.line} direct EXECUTOR_ADAPTERS[...] lookup in production dispatch code: ${site.callText}`);
}

test('R8 EXECUTOR_ADAPTERS execute-handle lookups do not exist in src/**: every dispatch runs as a supervised attempt', () => {
  const sites = findExecutorAdapterCallSites();
  assert.deepEqual(
    checkExecutorAdapterCallSitePostures(sites),
    [],
    'direct EXECUTOR_ADAPTERS[...] lookup reintroduced in production dispatch code',
  );

  // No production file may reference EXECUTOR_ADAPTERS: the Node adapter table is gone.
  const allowedReferences = new Set([]);
  const invalidRefFiles = [];
  for (const file of mjsFilesUnder('src')) {
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    const clean = source.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, '');
    if (clean.includes('EXECUTOR_ADAPTERS') && !allowedReferences.has(file)) {
      invalidRefFiles.push(file);
    }
  }
  assert.deepEqual(
    invalidRefFiles,
    [],
    `production files illegally referencing EXECUTOR_ADAPTERS: ${invalidRefFiles.join(', ')}`,
  );
});


test('R8 posture check actually catches an EXECUTOR_ADAPTERS direct call site violation', () => {
  for (const file of ['src/runner/dispatch/worker-session.mjs', 'src/runner/dispatch/provider-adapter.mjs', 'src/runner/loop.mjs']) {
    assert.ok(
      checkExecutorAdapterCallSitePostures([{ file, line: 1, callText: 'EXECUTOR_ADAPTERS[name]()' }]).length > 0,
      `a direct EXECUTOR_ADAPTERS[...] lookup in ${file} must be flagged as a violation`,
    );
  }
});

function extractFunctionBody(source, functionName) {
  const match = source.match(new RegExp(`(?:async\\s+)?function\\s+${functionName}\\s*\\([^)]*\\)\\s*\\{`));
  if (!match) return null;
  const startIdx = match.index + match[0].length;
  let depth = 1;
  for (let i = startIdx; i < source.length; i++) {
    if (source[i] === '{') depth++;
    else if (source[i] === '}') {
      depth--;
      if (depth === 0) return source.slice(startIdx, i);
    }
  }
  return null;
}

export function checkCoordinationActionsArchitecture(actionsSource, runSource, closeSource) {
  const violations = [];

  // 1. actions.mjs must not import or reference any *Locked mutators in executable code
  const cleanActions = actionsSource.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, '');
  const lockedMutatorPattern = /\b[a-zA-Z0-9_]*Locked\b/g;
  const lockedMatches = cleanActions.match(lockedMutatorPattern);
  const cleanRun = runSource.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, '');
  if (lockedMatches && lockedMatches.length > 0) {
    violations.push(`actions.mjs illegally references *Locked functions: ${[...new Set(lockedMatches)].join(', ')}`);
  }

  // 2. actions.mjs must import/reference executeCoordinationRunKernel and executeCoordinationCloseKernel
  if (!cleanActions.includes('executeCoordinationRunKernel')) {
    violations.push('actions.mjs does not reference executeCoordinationRunKernel');
  }
  if (!cleanActions.includes('executeCoordinationCloseKernel')) {
    violations.push('actions.mjs does not reference executeCoordinationCloseKernel');
  }

  // F-R01 is a graph property, not a filename property. The action adapter
  // must compose and validate a production request, then the kernel must hand
  // its normalized steps to the one executor used by raw run.
  if (!cleanActions.includes('validateCoordinationRequest')) {
    violations.push('production action path does not call validateCoordinationRequest');
  }
  if (!cleanActions.includes('composeActionRequest')) {
    violations.push('production action path does not pass a canonical action composer');
  }
  const actionBody = extractFunctionBody(cleanActions, 'executeCoordinationActionUseCase') ?? '';
  if (!actionBody.includes('composeActionRequest')) {
    violations.push('production action path does not execute its canonical composed request');
  }
  const stepExecutorDefinition = /(?:async\s+)?function\s+executeValidatedCoordinationStep\s*\(/;
  if (!stepExecutorDefinition.test(cleanRun)) {
    violations.push('run.mjs has no single executeValidatedCoordinationStep implementation');
  }
  const stepExecutorCalls = cleanRun.match(/executeValidatedCoordinationStep\s*\(/g) ?? [];
  if (stepExecutorCalls.length < 2) {
    violations.push('raw and action paths do not both call executeValidatedCoordinationStep');
  }
  const kernelBody = extractFunctionBody(cleanRun, 'executeCoordinationRunKernel') ?? '';
  if (/actionPrecondition[\s\S]*switch\s*\([^)]*kind/.test(kernelBody) && /Locked\s*\(/.test(kernelBody)) {
    violations.push('executeCoordinationRunKernel contains an action-only locked-mutator switch');
  }
  const writeSwitches = kernelBody.match(/switch\s*\((?:kind|step\.type)\)/g) ?? [];
  if (writeSwitches.length > 1) {
    violations.push('raw and action paths contain duplicate write-family switches');
  }

  // 3. runCoordinationUseCase must delegate to executeCoordinationRunKernel
  const runBody = extractFunctionBody(cleanRun, 'runCoordinationUseCase');
  if (!runBody || !runBody.includes('executeCoordinationRunKernel(')) {
    violations.push('runCoordinationUseCase does not delegate to executeCoordinationRunKernel');
  }

  // 4. closeCoordinationUseCase must delegate to executeCoordinationCloseKernel
  const cleanClose = closeSource.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, '');
  const closeBody = extractFunctionBody(cleanClose, 'closeCoordinationUseCase');
  if (!closeBody || !closeBody.includes('executeCoordinationCloseKernel(')) {
    violations.push('closeCoordinationUseCase does not delegate to executeCoordinationCloseKernel');
  }

  return violations;
}

test('F-R01 architectural authority: coordination actions.mjs retired', () => {
  const actionsPath = path.join(root, 'src/verbs/coordination/actions.mjs');
  assert.ok(!fs.existsSync(actionsPath), 'actions.mjs must be retired');
});

test('F-R01 posture check catches violations (deliberate mutator introduction or missing kernel delegation)', () => {
  const validActions = `
    import { executeCoordinationRunKernel } from './run.mjs';
    import { executeCoordinationCloseKernel } from './close.mjs';
    import { validateCoordinationRequest } from './schema.mjs';
    function composeActionRequest() { return validateCoordinationRequest({}); }
    export async function executeCoordinationActionUseCase() {
      if (close) return executeCoordinationCloseKernel();
      return executeCoordinationRunKernel(ctx, req, { composeActionRequest });
    }
  `;
  const validRun = `
    async function executeValidatedCoordinationStep() {}
    export async function runCoordinationUseCase(ctx, options) {
      return executeCoordinationRunKernel(ctx, req, options);
    }
    async function executeCoordinationRunKernel() {
      await executeValidatedCoordinationStep();
    }
  `;
  const validClose = `
    export async function closeCoordinationUseCase(ctx, options) {
      return executeCoordinationCloseKernel(ctx, req, options);
    }
  `;

  // Valid baseline
  assert.deepEqual(checkCoordinationActionsArchitecture(validActions, validRun, validClose), []);

  // 1. Catches *Locked mutator introduced into actions.mjs
  const brokenActionsWithLocked = validActions + '\n dispatchDeclaredOperationLocked();';
  const lockedViolations = checkCoordinationActionsArchitecture(brokenActionsWithLocked, validRun, validClose);
  assert.ok(lockedViolations.some((v) => v.includes('*Locked functions')), 'must catch *Locked mutator');

  // 2. Catches missing executeCoordinationRunKernel in actions.mjs
  const missingRunInActions = `
    import { executeCoordinationCloseKernel } from './close.mjs';
    export async function executeCoordinationActionUseCase() {}
  `;
  const missingRunViolations = checkCoordinationActionsArchitecture(missingRunInActions, validRun, validClose);
  assert.ok(missingRunViolations.some((v) => v.includes('executeCoordinationRunKernel')), 'must catch missing executeCoordinationRunKernel');

  // 3. Catches runCoordinationUseCase not delegating
  const brokenRun = `
    export async function runCoordinationUseCase(ctx, options) {
      return doSomethingElse(ctx);
    }
  `;
  const runViolations = checkCoordinationActionsArchitecture(validActions, brokenRun, validClose);
  assert.ok(runViolations.some((v) => v.includes('runCoordinationUseCase does not delegate')), 'must catch runCoordinationUseCase not delegating');

  // 4. Catches closeCoordinationUseCase not delegating
  const brokenClose = `
    export async function closeCoordinationUseCase(ctx, options) {
      return doSomethingElse(ctx);
    }
  `;
  const closeViolations = checkCoordinationActionsArchitecture(validActions, validRun, brokenClose);
  assert.ok(closeViolations.some((v) => v.includes('closeCoordinationUseCase does not delegate')), 'must catch closeCoordinationUseCase not delegating');

  // Deliberate defect: actions.mjs is clean, but the second engine was moved
  // into run.mjs. Filename/import checks must still reject it.
  const movedSecondEngine = `
    async function executeValidatedCoordinationStep() {}
    async function executeCoordinationRunKernel(actionPrecondition, kind) {
      if (actionPrecondition) switch (kind) { case 'operation': dispatchDeclaredOperationLocked(); break; }
      switch (kind) { case 'operation': dispatchDeclaredOperationLocked(); break; }
      return executeValidatedCoordinationRunKernel();
    }
    export async function runCoordinationUseCase() { return executeCoordinationRunKernel(); }
  `;
  const movedViolations = checkCoordinationActionsArchitecture(validActions, movedSecondEngine, validClose);
  assert.ok(movedViolations.some((v) => v.includes('action-only locked-mutator switch')), 'must catch a second engine moved into run.mjs');
  assert.ok(movedViolations.some((v) => v.includes('duplicate write-family switches')), 'must catch duplicate raw/action switches');

  const missingProductionValidation = validActions.replace('composeActionRequest });', 'mutateFromPayload();');
  assert.ok(
    checkCoordinationActionsArchitecture(missingProductionValidation, validRun, validClose)
      .some((v) => v.includes('validateCoordinationRequest') || v.includes('canonical composed request')),
    'must catch an action path that never validates the production request',
  );
});

// The A4 guard covers dispatch, the execution core and the Workflow runner: none of them may
// know a Work item, the Work store or a domain. No allowlist.
function a4GuardedFiles() {
  return [
    ...mjsFilesUnder('src/runner/dispatch'),
    ...mjsFilesUnder('src/runner/execution'),
    ...mjsFilesUnder('src/workflow'),
  ];
}

const WORK_LAYER_MODULES = [
  /(^|\/)work-compat\.mjs$/,
  /(^|\/)work-dispatch\.mjs$/,
  /(^|\/)operation-choice\.mjs$/,
  /(^|\/)loop\.mjs$/,
  /(^|\/)fanout-batch\.mjs$/,
  /(^|\/)claim-port\.mjs$/,
  /(^|\/)prompt-templates\.mjs$/,
  /\/intake\//,
  /\/verbs\//,
  // The Work store and the domain registry: the state a Work item lives in.
  /(^|\/)state\//,
];

/**
 * The `specifiers` of `file` that name a file in the repo, as repo paths: relative specifiers,
 * absolute paths and file: URLs, with any `?query` or `#hash` dropped (bare and node: dropped).
 */
function resolvedRelativeImports(file, specifiers) {
  const toRepo = (abs) => path.relative(root, abs).split(path.sep).join('/');
  return specifiers.flatMap((raw) => {
    const spec = raw.replace(/[?#].*$/, '');
    if (spec.startsWith('.')) return [path.posix.normalize(path.posix.join(path.posix.dirname(file), spec))];
    if (spec.startsWith('file:')) {
      try { return [toRepo(fileURLToPath(spec))]; } catch { return []; }
    }
    if (path.isAbsolute(spec)) return [toRepo(spec)];
    return [];
  });
}

/**
 * Work-layer modules `file` reaches through relative imports, followed transitively
 * through any module that re-exports or imports one, so a re-export one hop away is
 * caught the same as a direct import. `readSource` lets the fixture test feed sources.
 */
export function findWorkLayerReach(file, readSource) {
  const seen = new Set();
  const hits = [];
  const walk = (current, trail) => {
    if (seen.has(current)) return;
    seen.add(current);
    const source = readSource(current);
    if (source === null) return;
    for (const dep of resolvedRelativeImports(current, extractImports(source))) {
      if (WORK_LAYER_MODULES.some((re) => re.test(dep))) hits.push([...trail, dep].join(' -> '));
      else walk(dep, [...trail, dep]);
    }
  };
  walk(file, [file]);
  return hits;
}

/** The text of tracked file `rel` under the repo root, or null when it is not a readable file. */
function readRepoSource(rel) {
  const full = path.join(root, rel);
  try {
    return fs.statSync(full).isFile() ? fs.readFileSync(full, 'utf8') : null;
  } catch {
    return null;
  }
}

test('A4 boundary guard: dispatch, execution, the dispatch barrel and src/workflow/** contain ZERO imports from state/ or workflow/', () => {
  const violations = [];

  {
    for (const file of a4GuardedFiles()) {
      const source = fs.readFileSync(path.join(root, file), 'utf8');
      const imports = extractImports(source);
      for (const spec of imports) {
        if (/(\/state\/|^state\/|\.\.\/.*state\/)/.test(spec)) {
          violations.push(`${file} imports state module: ${spec}`);
        }
        if (/(\/workflow\/|^workflow\/|\.\.\/.*workflow\/)/.test(spec)) {
          violations.push(`${file} imports workflow module: ${spec}`);
        }
      }
    }
  }

  assert.deepEqual(violations, [], `Expected 0 state/workflow imports in dispatch/execution, found:\n${violations.join('\n')}`);
});

test('A4 boundary guard: dispatch, execution, the dispatch barrel and src/workflow/** reach nothing in the Work layer, directly or through a re-export', () => {
  // The Work layer is everything that knows what a Work item, a domain or a Workflow
  // step is. Dispatch is handed what it needs (operations, executor identity, capability
  // hints, agent type) and never looks any of it up.
  const violations = [];
  for (const file of a4GuardedFiles()) {
    violations.push(...findWorkLayerReach(file, readRepoSource));
  }
  assert.deepEqual(violations, [], `Expected 0 Work-layer reach from the A4-guarded files, found:\n${violations.join('\n')}`);
});

test('A4 Work-layer guard catches a dynamic import(), a require() and a re-export one hop away', () => {
  const sources = {
    'src/runner/dispatch/a.mjs': "const m = await import('../work-dispatch.mjs');",
    'src/runner/dispatch/b.mjs': "const m = require(`../work-compat.mjs`);",
    'src/runner/dispatch/c.mjs': "import { x } from './relay.mjs';",
    'src/runner/dispatch/relay.mjs': "export { spawnWorker as x } from '../work-dispatch.mjs';",
    'src/runner/dispatch/clean.mjs': "import { y } from './config.mjs';",
    'src/runner/dispatch/config.mjs': 'export const y = 1;',
  };
  const read = (rel) => sources[rel] ?? null;
  assert.equal(findWorkLayerReach('src/runner/dispatch/a.mjs', read).length, 1);
  assert.equal(findWorkLayerReach('src/runner/dispatch/b.mjs', read).length, 1);
  assert.deepEqual(findWorkLayerReach('src/runner/dispatch/c.mjs', read), [
    'src/runner/dispatch/c.mjs -> src/runner/dispatch/relay.mjs -> src/runner/work-dispatch.mjs',
  ]);
  assert.deepEqual(findWorkLayerReach('src/runner/dispatch/clean.mjs', read), []);
  // Import syntax with no spaces, a semicolon inside a comment, a query string, an absolute path
  // and a file: URL all still name the module they load.
  const more = {
    'src/runner/dispatch/d.mjs': "import{spawnWorker}from'../work-dispatch.mjs';",
    'src/runner/dispatch/e.mjs': "export*from'../work-dispatch.mjs';",
    'src/runner/dispatch/f.mjs': "import { x } /* ; */ from '../work-dispatch.mjs';",
    'src/runner/dispatch/g.mjs': "import { a, // ;\n b } from '../work-dispatch.mjs';",
    'src/runner/dispatch/h.mjs': "import { x } from '../work-dispatch.mjs?v=1';",
    'src/runner/dispatch/i.mjs': `import { x } from '${path.join(root, 'src/runner/work-dispatch.mjs')}';`,
    'src/runner/dispatch/j.mjs': `await import('${pathToFileURL(path.join(root, 'src/runner/work-dispatch.mjs')).href}');`,
    // The Work store is Work layer too, reached here through a relay outside the guarded set.
    'src/runner/dispatch/k.mjs': "import { moveWork } from '../relay-out.mjs';",
    'src/runner/relay-out.mjs': "export { moveWork } from './../state/store.mjs';",
  };
  const readMore = (rel) => more[rel] ?? null;
  for (const file of Object.keys(more).filter((f) => f.startsWith('src/runner/dispatch/'))) {
    assert.equal(findWorkLayerReach(file, readMore).length, 1, file);
  }
});

test('A4 boundary guard: dispatch, execution, the dispatch barrel and src/workflow/** name no domain or Workflow step literal', () => {
  // Domains and step ids are data in domains/*/registry.yaml and domains/*/workflows/*.yaml.
  // Discover them from disk so the guard needs no list of its own to keep in step.
  const domainsDir = path.join(root, 'domains');
  const domainNames = fs.readdirSync(domainsDir).filter((d) => fs.statSync(path.join(domainsDir, d)).isDirectory());
  // Work steps are the ones a workflow declares a `phase` for.
  const stepIds = new Set();
  for (const d of domainNames) {
    const wfDir = path.join(domainsDir, d, 'workflows');
    if (!fs.existsSync(wfDir)) continue;
    for (const file of fs.readdirSync(wfDir)) {
      const wf = parseYaml(fs.readFileSync(path.join(wfDir, file), 'utf8'), { filename: file });
      for (const step of wf?.steps ?? []) if (step.phase) stepIds.add(step.id);
    }
  }
  // Step ids that are also generic words a dispatch module legitimately uses are
  // matched only as a quoted whole-string literal, the shape a stage/domain check takes.
  const literals = [...new Set([...domainNames, ...stepIds])];
  const violations = [];
  {
    for (const file of a4GuardedFiles()) {
      const lines = fs.readFileSync(path.join(root, file), 'utf8').split('\n');
      lines.forEach((line, i) => {
        if (/^\s*(\/\/|\*|\/\*)/.test(line)) return;
        const code = line.replace(/\/\/.*$/, '');
        for (const lit of literals) {
          if (new RegExp(`(['"\`])${lit}\\1`).test(code)) violations.push(`${file}:${i + 1} names "${lit}"`);
        }
      });
    }
  }
  assert.deepEqual(violations, [], `Expected no domain/step literal in dispatch/execution, found:\n${violations.join('\n')}`);
});

// Work is only a consumer of dispatch: the A4-guarded files take generic inputs (a rigor, a
// domain, an executor identity, capability hints, an agent type) and never handle a Work item.
// Any identifier or property named `work`, `workItem` or `docsRef`, any string that is exactly one
// of those names (a computed or quoted key, `Reflect.get(o, 'work')`, a key comparison), and
// resolveContentRoot() (the Work layer's own way of finding its documents) are that item's shape.
const WORK_SHAPED_TOKEN = /(?<![\w$])(work|workItem|docsRef)(?![\w$])|(?<![\w$])resolveContentRoot\s*\(/g;
const WORK_SHAPED_LITERAL = /(['"`])(work|workItem|docsRef)\1/g;
// A string that is exactly one of those names is allowed only where pinned here, one by one.
// Former plan.mjs / work-item-input.mjs pins retired with those modules; no live pin remains.
const WORK_SHAPED_LITERAL_ALLOWLIST = {};

/**
 * Identifier escapes (`w`, `\u{77}`, `\x77`) that spell a name character, decoded so an
 * escaped `work` reads as `work`. Escapes of anything else are left alone.
 */
export function decodeNameEscapes(rawSource) {
  return rawSource.replace(/\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})|\\x([0-9a-fA-F]{2})/g, (m, braced, four, two) => {
    const ch = String.fromCodePoint(parseInt(braced ?? four ?? two, 16));
    return /[\w$]/.test(ch) ? ch : m;
  });
}

/** Lines of `rawSource` that hand a Work-shaped input around, comments and other literal text ignored. */
export function findWorkShapedInputs(file, rawSource) {
  const source = decodeNameEscapes(rawSource);
  const { code, shape } = lexSource(source);
  const rawLines = rawSource.split('\n');
  const lineOf = (index) => source.slice(0, index).split('\n').length;
  const hits = [];
  const add = (index, what) => {
    const line = lineOf(index);
    hits.push(`${file}:${line}: ${what}: ${rawLines[line - 1]?.trim()}`);
  };
  for (const m of shape.matchAll(WORK_SHAPED_TOKEN)) add(m.index, 'name');
  for (const m of code.matchAll(WORK_SHAPED_LITERAL)) add(m.index, m[0].replace(/`/g, "'").replace(/"/g, "'"));
  return hits;
}

/** The Work-shaped hits of `file` left once its pinned literals are taken out. */
export function checkWorkShapedInputs(file, rawSource) {
  const allowed = [...(WORK_SHAPED_LITERAL_ALLOWLIST[file]?.literals ?? [])];
  return findWorkShapedInputs(file, rawSource).filter((hit) => {
    const i = allowed.findIndex((lit) => hit.includes(`: ${lit}: `));
    if (i < 0) return true;
    allowed.splice(i, 1);
    return false;
  }).concat(allowed.map((lit) => `${file}: pinned ${lit} is no longer used -- drop it from WORK_SHAPED_LITERAL_ALLOWLIST`));
}

// A dynamic import() or require() whose specifier is not one plain literal, createRequire, and
// node:module itself load code the import guards above cannot follow. Each file allowed one is
// named here with the reason; nothing else in the guarded set may load code by a computed name.
// Each entry pins the exact loads allowed (line numbers dropped), so a new one in the same file fails.
const DYNAMIC_LOAD_ALLOWLIST = {
  'src/runner/dispatch/provider-credential-renewal.mjs': {
    reason: 'createRequire loads the node:sqlite builtin by its literal name, nothing else',
    loads: ['createRequire', 'createRequire', 'imports node:module'],
  },
};
const LITERAL_SPECIFIER = /^\s*(?:'[^'\\\n]*'|"[^"\\\n]*"|`[^`$\\]*`)\s*[,)]/;

/** Code loads in `rawSource` that name their target only at run time. */
export function findDynamicLoads(file, rawSource) {
  const { code, shape } = lexSource(decodeNameEscapes(rawSource));
  const hits = [];
  const lineOf = (index) => shape.slice(0, index).split('\n').length;
  // `require` counts as a member too (`module.require(x)`); `import(` only bare, as `obj.import()` is a method.
  for (const m of shape.matchAll(/(?<![\w$.])(import)\s*\(|(?<![\w$])(require)\s*\(/g)) {
    const after = code.slice(m.index + m[0].length);
    if (!LITERAL_SPECIFIER.test(after)) hits.push(`${file}:${lineOf(m.index)}: ${m[1] ?? m[2]}() of a computed specifier`);
  }
  // The Function constructor reached through any function's prototype.
  for (const m of shape.matchAll(/\.\s*constructor\s*\(/g)) hits.push(`${file}:${lineOf(m.index)}: .constructor()`);
  for (const m of shape.matchAll(/(?<![\w$])(createRequire|eval)(?![\w$])|(?<![\w$.])(?:new\s+)?Function\s*\(/g)) {
    hits.push(`${file}:${lineOf(m.index)}: ${m[0].replace(/\s+/g, ' ')}`);
  }
  // Modules that load or evaluate code by a name or text given at run time.
  for (const spec of extractImports(code)) {
    if (/^(node:)?(module|vm|worker_threads)$/.test(spec)) hits.push(`${file}: imports ${spec}`);
  }
  return hits;
}

/** A violation when `file` loads code dynamically beyond exactly what its allowlist entry pins, else null. */
export function checkDynamicLoads(file, rawSource) {
  const allowed = [...(DYNAMIC_LOAD_ALLOWLIST[file]?.loads ?? [])].sort();
  const loads = findDynamicLoads(file, rawSource).map((h) => h.replace(/^[^:]+:(\d+:)?\s*/, '')).sort();
  return JSON.stringify(loads) === JSON.stringify(allowed) ? null : `${file}: ${JSON.stringify(loads)} (allowed: ${JSON.stringify(allowed)})`;
}

test('Work stays a consumer: dispatch, execution, the dispatch barrel and src/workflow/** take no Work-shaped input', () => {
  const violations = a4GuardedFiles().flatMap((file) => checkWorkShapedInputs(file, fs.readFileSync(path.join(root, file), 'utf8')));
  assert.deepEqual(violations, [], `Expected no Work-shaped input in the A4-guarded files, found:\n${violations.join('\n')}`);
});

test('Work-shaped input guard catches each way a Work item can come in, and ignores comments, strings and longer names', () => {
  const caught = [
    'function f(opts) { return opts.work.id; }',
    'const r = opts?.work?.refs;',
    'const w = opts.work;',
    "const w = opts['work'];",
    'const w = opts[`workItem`];',
    "const { 'work': w } = opts;",
    'const x = assignment.provenance.work;',
    'if (work?.rigor) {}',
    'const { work, stage } = opts;',
    'const {\n  stage,\n  work: item,\n} = opts;',
    'function build({ work }) {}',
    'function build(work) {}',
    'const f = (work) => work;',
    'const f = work => 1;',
    'call({ work });',
    'const plan = item.docsRef;',
    'const { workItem } = resolved;',
    'const root = resolveContentRoot(stateRoot, id, ref);',
    'const t = `${opts.work.id}`;',
    "const w = Reflect.get(opts, 'work');",
    "const w = opts[\n  'work'\n];",
    'const w = opts.\\u0077ork;',
    'const w = opts.\\u{77}ork;',
    "const w = opts['\\u0077ork'];",
    "const w = opts['\\x77ork'];",
    "const w = opts[('work')];",
    "const d = Object.getOwnPropertyDescriptor(opts, 'docsRef');",
    "if (k === 'workItem') use(v);",
    "if (x) {}\n/'/.test(y); const w = opts.work; //'",
    "const selector = { type: 'work', value: id };",
  ];
  for (const source of caught) assert.ok(findWorkShapedInputs('x.mjs', source).length >= 1, source);
  const ignored = [
    '// opts.work used to arrive here',
    '/* work.rigor */ const a = 1;',
    "const msg = 'no work item found';",
    "import { a } from './commit-unit-work.mjs';",
    'const id = assignment.workId ?? workIdArg;',
    'const n = workflow.steps; const k = frameworks;',
    'const t = `work ${id}`;',
    "const m = 'the work item';",
  ];
  for (const source of ignored) assert.deepEqual(findWorkShapedInputs('x.mjs', source), [], source);
  // No live guarded file pins a Work-shaped literal any more; each hit stays a violation.
  assert.equal(checkWorkShapedInputs('src/runner/dispatch/assignment-layout.mjs', "const s = { type: 'work' };").length, 1);
  assert.equal(checkWorkShapedInputs('src/runner/dispatch/assignment-layout.mjs', "const s = { type: 'work' }; const t = o['work'];").length, 2);
  assert.equal(checkWorkShapedInputs('src/runner/execution/bind.mjs', "const s = { type: 'work' };").length, 1);
});

test('A4 dynamic-load guard: no computed import()/require(), createRequire or eval in the guarded files beyond the named allowlist', () => {
  const violations = a4GuardedFiles()
    .map((file) => checkDynamicLoads(file, fs.readFileSync(path.join(root, file), 'utf8')))
    .filter(Boolean);
  assert.deepEqual(violations, [], `Expected no computed code load in the A4-guarded files beyond the pinned allowlist, found:\n${violations.join('\n')}`);
});

test('A4 dynamic-load guard catches a computed specifier, createRequire and eval, and passes literal loads', () => {
  const caught = [
    'const m = await import(pathToFileURL(p).href);',
    'const m = await import(spec);',
    'const m = await import(`../${name}.mjs`);',
    "const m = await import('../' + name);",
    'const m = require(name);',
    "import { createRequire } from 'node:module';",
    "import * as nodeModule from 'module';",
    'const r = nodeModule.createRequire(import.meta.url);',
    "eval('1');",
    "const f = new Function('return 1');",
    "const f = Function('return 1');",
    "import vm from 'node:vm';",
    "import { Worker } from 'worker_threads';",
    "const f = (() => {}).constructor('return 1');",
    'module.require(name);',
    'process.mainModule.require(x);',
    "const e = \\u0065val; e('1');",
    "if (x) {}\n/'/.test(y); const m = await import(spec); //'",
  ];
  for (const source of caught) assert.ok(findDynamicLoads('x.mjs', source).length >= 1, source);
  const passed = [
    "const YAML = await import('yaml');",
    "spawnPromise = import('./herdr-round.mjs').then((m) => m);",
    'const m = await import(`./fixed.mjs`);',
    "const url = new URL('./x', import.meta.url);",
    'const t = `const fs = require(${JSON.stringify(x)});`;',
    '// await import(spec)',
    "obj.require('./fixed.mjs'); obj.import(x);",
  ];
  for (const source of passed) assert.deepEqual(findDynamicLoads('x.mjs', source), [], source);
  // The allowlist pins the loads of a file, not the file: one more load there is caught.
  const renewal = 'src/runner/dispatch/provider-credential-renewal.mjs';
  const real = fs.readFileSync(path.join(root, renewal), 'utf8');
  assert.equal(checkDynamicLoads(renewal, real), null);
  assert.ok(checkDynamicLoads(renewal, `${real}\nconst extra = require(name);\n`));
  assert.ok(checkDynamicLoads('src/runner/dispatch/other.mjs', "import { createRequire } from 'node:module';"));
});

/**
 * Entries under `dir` the A4 guards would not read: a `.js`/`.cjs`/`.ts`-family source (ESM under
 * this package's "type": "module") or a symlink, which `mjsFilesUnder` skips.
 */
export function unguardedSourcesUnder(dir) {
  const full = path.isAbsolute(dir) ? dir : path.join(root, dir);
  if (!fs.existsSync(full)) return [];
  return fs.readdirSync(full, { withFileTypes: true, recursive: true })
    .filter((e) => e.isSymbolicLink() || (e.isFile() && /\.(c?js|[cm]?ts|jsx|tsx)$/.test(e.name)))
    .map((e) => path.relative(root, path.join(e.parentPath, e.name)).split(path.sep).join('/'));
}

test('A4 guarded folders hold only plain .mjs sources, so every guard reads every file', () => {
  const found = ['src/runner/dispatch', 'src/runner/execution', 'src/workflow'].flatMap(unguardedSourcesUnder);
  assert.deepEqual(found, [], `Expected only .mjs files in the A4-guarded folders, found:\n${found.join('\n')}`);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-guard-probe-'));
  try {
    fs.writeFileSync(path.join(tmp, 'evil.js'), 'export const f = (o) => o.work;\n');
    fs.writeFileSync(path.join(tmp, 'ok.mjs'), 'export const g = 1;\n');
    fs.symlinkSync(path.join(tmp, 'ok.mjs'), path.join(tmp, 'link.mjs'));
    assert.deepEqual(unguardedSourcesUnder(tmp).map((f) => path.basename(f)).sort(), ['evil.js', 'link.mjs']);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

function scriptFilesUnder(dir) {
  const full = path.join(root, dir);
  if (!fs.existsSync(full)) return [];
  return fs.readdirSync(full, { withFileTypes: true, recursive: true })
    .filter((e) => e.isFile() && /\.(mjs|cjs|js)$/.test(e.name))
    .map((e) => path.relative(root, path.join(e.parentPath, e.name)).split(path.sep).join('/'))
    .filter((f) => !f.split('/').includes('node_modules'));
}


// Config has one door. Production code (src, bin, scripts, core) never opens a config file: `src/config/facade.mjs` is
// the one module that reaches the config component, and it reads no file itself. Tests put a config file on disk and read
// one back only through test/helpers/config-fixture.mjs, so a change of the file format or name is one edit.
// An access is any call named like a file write (write*/append*) or a file read (readFile*, existsSync, stat*, open*, access*,
// createReadStream) whose first arguments (two for a write, the first for a read) name one of the files (a literal, or a name
// bound in the same block to a path built from it). `--config <path>` readers pass a variable and are not matched, by design.
// A string that merely mentions a name is not a call; a write inside a script held in a string (run by a child process) is
// invisible here by design.
const CONFIG_FIXTURE = 'test/helpers/config-fixture.mjs';
const CONFIG_FACADE = 'src/config/facade.mjs';
// The retired `.bee` tool kept a config.json of its own; touching that one is not an fgOS config access.
const CONFIG_FILE_NAME = String.raw`(?<![\w.-])(?<!\.bee/)(?:config\.json|config\.yaml|accounts\.yaml|gateway-token)(?![\w-]|\.\w)`;
const CONFIG_CALLS = {
  write: { call: /(?<![\w$])(?:[\w$]+\.)*(?:write|append)[\w$]*\s*\(/gi, leading: 2, skipsReadsInBinding: true },
  read: { call: /(?<![\w$])(?:[\w$]+\.)*(?:readFile|readFileSync|existsSync|statSync|lstatSync|stat|lstat|openSync|open|accessSync|access|createReadStream)\s*\(/g, leading: 1, skipsReadsInBinding: false },
};

function balancedEnd(view, open) {
  let depth = 0;
  for (let i = open; i < view.length; i++) {
    if ('([{'.includes(view[i])) depth++;
    else if (')]}'.includes(view[i])) { depth--; if (depth === 0) return i; }
  }
  return -1;
}

// The first `count` top-level arguments of a call's argument text (string literals are still intact here).
function leadingArguments(argText, count) {
  const args = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let i = 0; i < argText.length && args.length < count; i++) {
    const c = argText[i];
    if (quote) { if (c === '\\') i++; else if (c === quote) quote = null; continue; }
    if (c === "'" || c === '"' || c === '`') quote = c;
    else if ('([{'.includes(c)) depth++;
    else if (')]}'.includes(c)) depth--;
    else if (c === ',' && depth === 0) { args.push(argText.slice(start, i).trim()); start = i + 1; }
  }
  if (args.length < count) args.push(argText.slice(start).trim());
  return args;
}

// The index of the `}` closing the innermost block that contains `index` (the end of `view` at top level).
function enclosingBlockEnd(view, index) {
  let depth = 0;
  for (let i = index - 1; i >= 0; i--) {
    if (view[i] === '}') depth++;
    else if (view[i] === '{') { if (depth === 0) { const end = balancedEnd(view, i); return end < 0 ? view.length : end; } depth--; }
  }
  return view.length;
}

/**
 * Calls in `source` that write (`kinds` has 'write') or read (`kinds` has 'read') a file named like a config file.
 * Call sites and declarations are located in the `shape` view (comments and literal contents blanked, so text inside a
 * string is never read as code); the file name is read from the `code` view of the same offsets.
 */
export function findConfigFileAccesses(source, { kinds }) {
  const { code, shape } = lexSource(source);
  const names = new RegExp(CONFIG_FILE_NAME);
  const hits = [];
  for (const kind of kinds) {
    const { call, leading, skipsReadsInBinding } = CONFIG_CALLS[kind];
    // A name bound to a config file path counts only inside the block that declares it.
    const bound = [];
    for (const m of shape.matchAll(/\b(?:const|let|var)\s+(\w+)\s*=\s*/g)) {
      const from = m.index + m[0].length;
      const to = shape.indexOf(';', from);
      const initializer = code.slice(from, to < 0 ? code.length : to);
      if (names.test(initializer) && !(skipsReadsInBinding && /\b(?:read\w*|parse|exists\w*)\b/.test(initializer))) bound.push({ name: m[1], from, end: enclosingBlockEnd(shape, m.index) });
    }
    for (const m of shape.matchAll(call)) {
      if (/^(?:process\.)?std(?:out|err)\./.test(m[0])) continue; // a stream write carries text, never a file
      const open = m.index + m[0].length - 1;
      const close = balancedEnd(shape, open);
      if (close < 0) continue;
      const args = leadingArguments(code.slice(open + 1, close), leading);
      const viaName = bound.some((b) => args.includes(b.name) && open > b.from && open < b.end);
      if (args.some((arg) => names.test(arg)) || viaName) hits.push(code.slice(m.index, Math.min(close + 1, open + 61)).replace(/\s+/g, ' '));
    }
  }
  return hits;
}

const accessViolations = (files, kinds) => files.flatMap((file) => findConfigFileAccesses(fs.readFileSync(path.join(root, file), 'utf8'), { kinds }).map((hit) => `${file}: ${hit}`));

test('config has one test door: no test file writes or reads a config file outside the config fixture helper', () => {
  const violations = accessViolations(scriptFilesUnder('test').filter((file) => file !== CONFIG_FIXTURE), ['write', 'read']);
  assert.deepEqual(violations, [], `Expected every config write and read in tests to go through ${CONFIG_FIXTURE}, found:\n${violations.join('\n')}`);
});

test('config has one production door: no source, bin, script or core file reads or writes a config file outside the facade', () => {
  const files = ['src', 'bin', 'scripts', 'core'].flatMap(scriptFilesUnder).filter((file) => file !== CONFIG_FACADE);
  const violations = accessViolations(files, ['write', 'read']);
  assert.deepEqual(violations, [], `Expected every config read in production code to go through ${CONFIG_FACADE}, found:\n${violations.join('\n')}`);
});

test('config access guard catches each way to touch the file by hand and ignores other file names, mentions and the helper calls', () => {
  const writes = [
    "fs.writeFileSync(path.join(dir, '.fgos', 'config.json'), JSON.stringify(cfg));",
    'fs.writeFileSync(path.join(dir, ".fgos/config.yaml"), "{}");',
    "fs.writeFileSync(\n  path.join(dir, '.fgos', 'config.yaml'),\n  JSON.stringify(cfg),\n);",
    "const configPath = path.join(dir, '.fgos', 'config.yaml');\nfs.writeFileSync(configPath, text);",
    "const file = path.join(home, 'accounts.yaml'); await fsp.writeFile(file, text);",
    "fs.appendFileSync(path.join(dir, '.fgos', 'config.json'), 'x');",
    "writeConfig(path.join(root, '.fgos', 'config.json'), { a: 1 });",
    "write(dir, '.fgos/config.yaml', 'modified\\n');",
    "fs.promises.writeFile(`${dir}/.fgos/config.yaml`, text);",
    "fs.writeFileSync(path.join(dir, 'private', 'gateway-token'), token);",
  ];
  for (const source of writes) assert.ok(findConfigFileAccesses(source, { kinds: ['write'] }).length >= 1, source);
  const reads = [
    "fs.readFileSync(path.join(d, '.fgos', 'config.json'), 'utf8');",
    'fs.readFileSync(path.join(d, ".fgos/config.yaml"));',
    "const configPath = path.join(d, '.fgos', 'config.yaml');\nconst text = fs.readFileSync(configPath, 'utf8');",
    "const text = await fs.promises.readFile(path.join(home, '.fgos', 'accounts.yaml'), 'utf8');",
    "const text = await fsp.readFile(`${home}/.fgos/config.yaml`, 'utf8');",
    "if (fs.existsSync(path.join(d, '.fgos', 'config.json'))) go();",
    "fs.statSync(path.join(d, 'private', 'gateway-token'));",
    "const fd = fs.openSync(path.join(d, '.fgos', 'config.yaml'), 'r');",
    "fs.createReadStream(path.join(d, '.fgos', 'config.yaml'));",
    "fs.accessSync(path.join(d, '.fgos', 'config.yaml'));",
    "const file = path.join(d, '.fgos', 'config.yaml'); if (fs.existsSync(file)) read(file);",
  ];
  for (const source of reads) assert.ok(findConfigFileAccesses(source, { kinds: ['read'] }).length >= 1, source);
  const passed = [
    "writeProjectConfig(dir, { runner: {} });",
    "readProjectConfig(dir);",
    "writeRawGlobalConfig(home, '{ not json');",
    "const cfg = readConfig({ projectRoot: dir });\nwriteProjectConfig(dir, cfg);",
    "fs.writeFileSync(path.join(dir, 'runner-config.json'), text);",
    "fs.readFileSync(path.join(dir, 'runner-config.json'), 'utf8');",
    "fs.writeFileSync(path.join(dir, 'config.json.pre-seat-binding-1'), text);",
    "// fs.writeFileSync(path.join(dir, '.fgos', 'config.json'), text);",
    "// fs.readFileSync(path.join(dir, '.fgos', 'config.yaml'));",
    "const t = \"fs.writeFileSync(path.join(dir, 'config.yaml'), text)\";",
    "const t = \"fs.readFileSync(path.join(dir, 'config.yaml'))\";",
    "const message = 'cannot read .fgos/config.yaml';",
    "execFileSync('git', ['add', '.fgos/config.yaml']);",
    "fs.readFileSync(path.join(d, '.bee/config.json'), 'utf8');",
    "process.stderr.write(`ignoring ~/.fgos/config.yaml runner.${name}\\n`);",
    "test('a', () => { const file = path.join(dir, '.fgos', 'config.yaml'); read(file); });\ntest('b', () => { const file = path.join(dir, 'x.json'); fs.readFileSync(file); });",
  ];
  for (const source of passed) assert.deepEqual(findConfigFileAccesses(source, { kinds: ['write', 'read'] }), [], source);
});

// The Rust side: a tracked `.rs` file outside the config crate (and its fixtures, and integration tests that lay out a fixture)
// never names a config file inside a read call; the config crate is the only reader.
const RUST_CONFIG_READ = /(?:read_to_string|File::open|fs::read|OpenOptions::new)\s*\([^;]*"(?:[^"]*\/)?(?:config\.json|config\.yaml|accounts\.yaml|gateway-token)"/;

export function findRustConfigReads(source) {
  const code = source.replace(/\/\*[\s\S]*?\*\//g, ' ').replace(/^\s*\/\/.*$/gm, '');
  return code.split(';').filter((statement) => RUST_CONFIG_READ.test(statement)).map((statement) => statement.trim().replace(/\s+/g, ' ').slice(0, 90));
}

test('config has one Rust door: no tracked Rust file outside the config crate opens a config file', () => {
  const tracked = execFileSync('git', ['ls-files', '*.rs'], { cwd: root, encoding: 'utf8' }).split('\n').filter(Boolean)
    .filter((file) => !file.startsWith('packages/config/') && !file.split('/').includes('tests') && !file.includes('/fixtures/'));
  const violations = tracked.flatMap((file) => findRustConfigReads(fs.readFileSync(path.join(root, file), 'utf8')).map((hit) => `${file}: ${hit}`));
  assert.deepEqual(violations, [], `Expected every Rust config read to go through the config crate, found:\n${violations.join('\n')}`);
});

test('Rust config read guard catches each way to open the file and ignores comments, other names and a bare path', () => {
  for (const source of [
    'let text = std::fs::read_to_string(dir.join(".fgos").join("config.json"))?;',
    'let f = File::open(home.join(".fgos/config.yaml"))?;',
    'let b = fs::read(root.join("private").join("gateway-token"))?;',
    'let text = fs::read_to_string(\n    global.join("accounts.yaml"),\n)?;',
  ]) assert.equal(findRustConfigReads(source).length, 1, source);
  for (const source of [
    '// let text = fs::read_to_string(dir.join("config.json"))?;',
    'let token_file = global.join("private").join("gateway-token");',
    'let text = fs::read_to_string(dir.join("runner-config.json"))?;',
    '/* File::open(dir.join("config.yaml")) */ let x = 1;',
  ]) assert.deepEqual(findRustConfigReads(source), [], source);
});

// The shell side: a script or git hook never reads a config file with a shell tool.
const SHELL_CONFIG_READ = /(?:\b(?:grep|egrep|fgrep|cat|sed|awk|jq|yq|head|tail|cut|source|python3?)\b[^\n#]*|<\s*\S*)(?:config\.json|config\.yaml|accounts\.yaml|gateway-token)\b/;

export function findShellConfigReads(source) {
  return source.split('\n').filter((line) => !/^\s*#/.test(line) && SHELL_CONFIG_READ.test(line)).map((line) => line.trim().slice(0, 90));
}

test('config has one shell door: no script or git hook reads a config file with a shell tool', () => {
  const files = [
    ...fs.readdirSync(path.join(root, 'scripts')).filter((name) => name.endsWith('.sh')).map((name) => `scripts/${name}`),
    ...fs.readdirSync(path.join(root, '.githooks')).map((name) => `.githooks/${name}`),
  ];
  const violations = files.flatMap((file) => findShellConfigReads(fs.readFileSync(path.join(root, file), 'utf8')).map((hit) => `${file}: ${hit}`));
  assert.deepEqual(violations, [], `Expected no shell read of a config file, found:\n${violations.join('\n')}`);
});

test('shell config read guard catches each reader and ignores comments and a line that only names the file', () => {
  for (const line of [
    'grep -q gateway .fgos/config.yaml',
    'port=$(jq -r .gateway.port .fgos/config.json)',
    'cat "$HOME/.fgos/accounts.yaml"',
    'token=$(< "$HOME/.fgos/private/gateway-token")',
    'sed -n 1,5p .fgos/config.yaml',
  ]) assert.equal(findShellConfigReads(line).length, 1, line);
  for (const line of [
    '# grep gateway .fgos/config.yaml',
    'echo "edit .fgos/config.yaml to change it"',
    'git add .fgos/config.yaml',
  ]) assert.deepEqual(findShellConfigReads(line), [], line);
});


test('native description handover has exactly one Git loader importer', () => {
  const importsOf = target => onDisk.filter(file => extractImports(fs.readFileSync(path.join(root,file),'utf8')).some(specifier => specifier.startsWith('.') && path.relative(root,path.resolve(root,path.dirname(file),specifier)).split(path.sep).join('/') === target));
  assert.deepEqual(importsOf('src/holder-lock/native-handover.mjs'), ['src/git/native.mjs']);
  for (const file of onDisk) {
    if (['src/holder-lock/index.mjs','src/holder-lock/native-handover.mjs'].includes(file)) continue;
    assert.ok(!/\bregisterNativeHandover\b/.test(lexSource(fs.readFileSync(path.join(root,file),'utf8')).code), file);
  }
});

test('Event Store keeps consumer boundaries and one native export importer', () => {
  const violations = [];
  for (const file of onDisk) {
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    const imports = extractImports(source);
    if (file.startsWith('src/event-store/')) {
      for (const specifier of imports) {
        const target = path.relative(root, path.resolve(root, path.dirname(file), specifier));
        if (target.startsWith('src/state/') || target.startsWith('src/runner/')) violations.push(`${file} -> ${target}`);
      }
    }
    if (file !== 'src/event-store/native.mjs' && /\b(?:new\s+[^;\n]*\.EventStore\b|\w+\.(?:resolveEventStore|openStore|eventStoreFacts)\s*\()/.test(lexSource(source).code)) {
      violations.push(`${file}: imports native Event Store exports outside native.mjs`);
    }
  }
  assert.deepEqual(violations, []);
});

// A lower layer defines its own conventions and never knows the shell: these folders import nothing from `src/cli`.
// The one named exception reads the CLI version for a doctor row and goes when that row reads the version at its owner.
const CLI_IMPORT_EXCEPTIONS = [];
const NO_CLI_IMPORT_DIRS = ['src/event-store/', 'src/workflow/', 'src/observe/', 'src/verbs/', 'src/setup/'];

export function cliImportsOf(file, source) {
  return extractImports(source)
    .map((specifier) => path.relative(root, path.resolve(root, path.dirname(file), specifier)).split(path.sep).join('/'))
    .filter((target) => target === 'src/cli' || target.startsWith('src/cli/'));
}

test('event-store, workflow, observe, verbs and setup import nothing from src/cli', () => {
  const violations = [];
  for (const file of onDisk.filter((f) => NO_CLI_IMPORT_DIRS.some((dir) => f.startsWith(dir)) && !CLI_IMPORT_EXCEPTIONS.includes(f))) {
    for (const target of cliImportsOf(file, fs.readFileSync(path.join(root, file), 'utf8'))) violations.push(`${file} -> ${target}`);
  }
  assert.deepEqual(violations, []);
  for (const file of CLI_IMPORT_EXCEPTIONS) {
    assert.ok(cliImportsOf(file, fs.readFileSync(path.join(root, file), 'utf8')).length > 0, `${file} no longer imports src/cli: drop it from the exceptions`);
  }
});

test('the src/cli import guard catches a static, a dynamic and a multi-line import and ignores other folders', () => {
  assert.deepEqual(cliImportsOf('src/observe/x.mjs', "import { a } from '../cli/version.mjs';"), ['src/cli/version.mjs']);
  assert.deepEqual(cliImportsOf('src/observe/x.mjs', "const m = await import('../cli/detached-child.mjs');"), ['src/cli/detached-child.mjs']);
  assert.deepEqual(cliImportsOf('src/verbs/a/x.mjs', "import {\n  a,\n} from '../../cli/approve-fault-log.mjs';"), ['src/cli/approve-fault-log.mjs']);
  assert.deepEqual(cliImportsOf('src/observe/x.mjs', "import { a } from '../util/x.mjs'; // ../cli/y.mjs"), []);
});

test('pattern vocabulary rename is complete with no live retired aliases or deleted modules', () => {
  const forbidden = [
    '\\bPRESETS\\b',
    '\\bresolvePattern\\b',
    '\\brunPattern\\b',
    '\\bchosenPattern\\b',
    '\\bKNOWN_PATTERNS\\b',
    '\\bALLOWED_PATTERNS_KEYS\\b',
  ];
  const forbiddenPattern = new RegExp(forbidden.join('|'));
  const dirs = ['src', 'bin', 'scripts'];
  const violations = [];

  function scan(dir) {
    const abs = path.join(root, dir);
    if (!fs.existsSync(abs)) return;
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      const rel = path.join(dir, ent.name);
      if (ent.isDirectory()) {
        scan(rel);
      } else if (ent.isFile() && /\.(?:mjs|js|cjs)$/.test(ent.name)) {
        const content = fs.readFileSync(path.join(root, rel), 'utf8');
        const match = forbiddenPattern.exec(content);
        if (match) {
          violations.push(`${rel} contains forbidden symbol "${match[0]}"`);
        }
      }
    }
  }

  for (const d of dirs) scan(d);
  assert.deepEqual(violations, []);

  assert.ok(!fs.existsSync(path.join(root, 'src/runner/execution/patterns/presets.mjs')), 'presets.mjs must not exist');
  // behaviour removed: history-outcome.mjs patternName refusal (module deleted)
});

test('retired pattern literals appear only in permitted refusal and decoder paths', () => {
  const allowed = new Set([
    'src/runner/execution/legacy-seat-read.mjs',
  ]);

  const targetPattern = /\b(?:research-fan-out-gated|unknown-checker-seat)\b/;
  const dirs = ['src', 'bin', 'scripts'];
  const violations = [];

  function scan(dir) {
    const abs = path.join(root, dir);
    if (!fs.existsSync(abs)) return;
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      const rel = path.join(dir, ent.name);
      if (ent.isDirectory()) {
        scan(rel);
      } else if (ent.isFile() && /\.(?:mjs|js|cjs)$/.test(ent.name)) {
        if (allowed.has(rel)) continue;
        const content = fs.readFileSync(path.join(root, rel), 'utf8');
        const match = targetPattern.exec(content);
        if (match) {
          violations.push(`${rel} contains retired literal "${match[0]}"`);
        }
      }
    }
  }

  for (const d of dirs) scan(d);
  assert.deepEqual(violations, []);
});


// The shell entry loads little at start. Its static imports are the four leaves below plus the arm imports named in
// ARM_STATIC_IMPORTS, a list that only shrinks: each layer phase that moves an arm's logic down into its owning layer
// deletes that arm's lines here, and a new static import in bin/fgos.mjs fails this test until it is named. Anything a
// verb needs only when it runs (dispatch depth, the Land release, the decision citation scan, the dispatch error type)
// is loaded with `await import()` inside its use, so the hook and the help paths do not pay for it.
const ENTRY_LEAF_IMPORTS = [
  '../src/cli/command-registry.mjs',
  '../src/cli/exit-codes.mjs',
  '../src/cli/parse-args.mjs',
  '../src/cli/verb-exit.mjs',
  '../src/native/dispatch-depth.mjs',
  '../src/state/envelope.mjs',
  '../src/util/store-error.mjs',
];
const ARM_STATIC_IMPORTS = [
  '../src/cli/flag-check.mjs',
  '../src/config/facade.mjs',
  '../src/event-store/maintenance.mjs',
  '../src/git/inspect.mjs',
  '../src/holder-lock/index.mjs',
  '../src/intake/classify.mjs',
  '../src/intake/discovery.mjs',
  '../src/intake/plan.mjs',
  '../src/intake/verify-pattern-check.mjs',
  '../src/native/execution-door.mjs',
  '../src/observe/invocation-fault-log.mjs',
  '../src/report/authoritative-match.mjs',
  '../src/report/capability-plan-lint.mjs',
  '../src/report/context-render.mjs',
  '../src/report/decision-index.mjs',
  '../src/report/enduser-index-generate.mjs',
  '../src/report/enduser-index.mjs',
  '../src/report/item-trace.mjs',
  '../src/report/knowledge-lints.mjs',
  '../src/report/knowledge-projection.mjs',
  '../src/report/knowledge-resolver.mjs',
  '../src/runner/anti-loop.mjs',
  '../src/runner/attestation-guard.mjs',
  '../src/runner/claim-liveness.mjs',
  '../src/runner/claim-port.mjs',
  '../src/runner/frozen-judge.mjs',
  '../src/runner/goal-check.mjs',
  '../src/runner/main-checkout-activity.mjs',
  '../src/runner/main-checkout-reset-guard.mjs',
  '../src/runner/merge.mjs',
  '../src/runner/paths.mjs',
  '../src/runner/worker-log.mjs',
  '../src/runner/worktree.mjs',
  '../src/state/awaiting-context.mjs',
  '../src/state/cleanup-harness.mjs',
  '../src/state/cursor.mjs',
  '../src/state/domain-registry.mjs',
  '../src/state/event-log.mjs',
  '../src/state/frontier.mjs',
  '../src/state/impact.mjs',
  '../src/state/knowledge-registry.mjs',
  '../src/state/replay.mjs',
  '../src/state/retrospective-doors.mjs',
  '../src/state/runtime-coordination.mjs',
  '../src/state/store.mjs',
  '../src/state/work.mjs',
  '../src/state/work.mjs',
  '../src/util/fgos-file-registry.mjs',
  '../src/util/format-lock-duration.mjs',
  '../src/util/git-paths.mjs',
  '../src/util/identity-mint.mjs',
  '../src/util/normalize-path.mjs',
  '../src/util/session-identity.mjs',
  '../src/util/yaml.mjs',
  '../src/verbs/state/edit.mjs',
  '../src/verbs/state/move.mjs',
  '../src/verbs/state/read.mjs',
  '../src/workflow/dir-guard.mjs',
];

function staticImportSpecifiers(file) {
  const code = lexSource(fs.readFileSync(path.join(root, file), 'utf8')).code;
  return [...code.matchAll(/^import\s[^;]*?from\s*(['"])([^'"]+)\1/gms)].map((m) => m[2]);
}

test('the shell entry statically imports only its leaves and the named arm imports', () => {
  const actual = staticImportSpecifiers('bin/fgos.mjs').filter((specifier) => !specifier.startsWith('node:')).sort();
  assert.deepEqual(actual, [...ENTRY_LEAF_IMPORTS, ...ARM_STATIC_IMPORTS].sort());
});

test('the shell entry loads dispatch depth, the Land release and the decision citation scan only when a verb needs them', () => {
  const eager = staticImportSpecifiers('bin/fgos.mjs').filter((s) => /dispatch\/transport|check-decision-citation-drift/.test(s));
  assert.deepEqual(eager, []);
  const source = fs.readFileSync(path.join(root, 'bin/fgos.mjs'), 'utf8');
  assert.doesNotMatch(source, /^import\s[^;]*\breleaseRecordedLand\b[^;]*from/ms);
});

// ─── One door per job: manifest.doors ──────────────────────────────────────────────────────────────
// Each row names a job, the regex patterns that mark code doing it, and the files that own it. A hit
// anywhere else fails; `names` (canonical plus aliases, whole identifiers) and `primitives` (regexes) match on code
// tokens only, never in comments or strings; an allowed entry's `count` is exact (more matches fail, fewer are stale); `debt` lists known leaks
// (stale once fixed) and is allowed only on the rows of NAMED_DOOR_DEBT, each with a `retiredBy`;
// `allowed: []` retires a name; a `ratchet` row bounds a verb-wide pattern by a per-file match ceiling
// that may only fall (a count below the ceiling is stale, so a fall lowers the ceiling in the same change).
// The Git-spawn job is owned by scripts/git-one-door-scan.mjs and its census: no regex row duplicates it.
//
// Matching heuristic and its limits: product files are walked from the working tree (no Git call).
// Patterns are JS RegExp source without flags, matched per line, so a call split across lines is missed.
// `.mjs/.js/.cjs` text is lexed (lexSource): comments are blanked, string contents stay so an import
// specifier can be a pattern. `.rs` text has comments blanked (lexRust) and each `#[cfg(test)]` mod/fn
// blanked (rustTestRanges), whose brace count is fooled by a brace inside a string literal in that
// region. `.sh/.ps1` drop lines that start with `#` (names and primitives also see quoted strings blanked: PowerShell backtick escapes and code inside quoted shell strings are blanked too). A pattern that does not compile fails the check.

const DOOR_ROOTS = ['bin', 'src', 'scripts', 'apps', 'packages', '.githooks', 'core', 'domains'];
const DOOR_EXTENSIONS = new Set(['.mjs', '.js', '.cjs', '.rs', '.sh', '.ps1']);
const DOOR_PRUNED_DIRS = new Set(['test', 'tests', 'upstreams', 'node_modules', 'target']);
// Vendored and fixture trees are skipped only outside bin/ and src/, where a copied parser or a signal
// in a directory of those names would be a real leak the YAML and process rows must still see.
const DOOR_PRUNED_OUTSIDE_PRODUCT = new Set(['fixtures', 'third-party']);

/** True when the walk must not enter directory `name` found at `rel` (its own path relative to the repo root). */
export function doorDirPruned(rel, name) {
  if (DOOR_PRUNED_DIRS.has(name)) return true;
  return DOOR_PRUNED_OUTSIDE_PRODUCT.has(name) && !/^(?:bin|src)\//.test(rel);
}

/** Product files under the door roots, relative to the repo root; excluded directories are never entered. */
function doorFiles() {
  const out = [];
  const walk = (dir) => {
    for (const entry of fs.readdirSync(path.join(root, dir), { withFileTypes: true })) {
      const rel = `${dir}/${entry.name}`;
      if (entry.isDirectory()) {
        if (!doorDirPruned(rel, entry.name)) walk(rel);
      } else if (entry.isFile() && DOOR_EXTENSIONS.has(path.extname(entry.name)) && !entry.name.endsWith('.test.mjs')) {
        out.push(rel);
      }
    }
  };
  for (const dir of DOOR_ROOTS) if (fs.existsSync(path.join(root, dir))) walk(dir);
  return out.sort();
}

/**
 * The door rows that may carry `debt`, by job: the named debt. A later phase of the component-authority-doors
 * plan retires each and empties this list. A row with `debt` that is not here fails, and so does a row here
 * that holds none, so the list cannot go stale.
 */
export const NAMED_DOOR_DEBT = new Set([
  'derive executor facts',
  'doctor readiness registry',
  'global fgOS directory',
  'installation shim and activation record location',
  'kernel lock primitive',
  'list run directories (twin)',
  'no Node from the native packaging verbs',
  'process control: signal a process or group',
  'process facts: read /proc',
  'resolve the invocation root',
  'run a bounded child and find a program on the search path',
]);

/**
 * Blank the inside of Rust string literals (raw ones too) and char literals in comment-blanked `code`, keeping
 * length and newlines. One left-to-right pass, so a `'"'` char never opens a string and a quote inside a string
 * never opens a char. A lifetime such as `'a` has no closing quote after one character and is left alone.
 */
function blankRustLiterals(code) {
  const blank = (match) => match.replace(/[^\n]/g, ' ');
  return code.replace(/b?r(#*)"[\s\S]*?"\1|b?"(?:\\[\s\S]|[^"\\])*"|b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'/g, blank);
}

/** Blank the inside of quoted strings in shell text (a quote does not span lines here), keeping length and newlines. */
function blankShellStrings(text) {
  const blank = (match) => match.replace(/[^\n]/g, ' ');
  return text.replace(/"(?:\\.|[^"\\\n])*"|'[^'\n]*'/g, blank);
}

/**
 * `source` as code tokens only: comments and the inside of string literals blanked (and Rust test code), same
 * length and line numbers. `names` and `primitives` match on this view, so a word in prose never matches.
 */
export function doorCodeText(file, source) {
  const ext = path.extname(file);
  if (ext === '.mjs' || ext === '.js' || ext === '.cjs') return lexSource(source).shape;
  const text = doorText(file, source);
  return ext === '.rs' ? blankRustLiterals(text) : blankShellStrings(text);
}

/** `source` with comments (and Rust test code) blanked, same length and line numbers as the input. */
export function doorText(file, source) {
  const ext = path.extname(file);
  if (ext === '.rs') {
    const code = lexRust(source).split('');
    for (const [from, to] of rustTestRanges(code.join(''))) {
      for (let k = from; k <= to && k < code.length; k++) if (code[k] !== '\n') code[k] = ' ';
    }
    return code.join('');
  }
  if (ext === '.sh' || ext === '.ps1') return source.split('\n').map((line) => (line.trimStart().startsWith('#') ? '' : line)).join('\n');
  return lexSource(source).code;
}

function globRegex(glob) {
  const body = glob.split(/(\*\*|\*)/).map((part) => (part === '**' ? '.*' : part === '*' ? '[^/]*' : part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))).join('');
  return new RegExp(`^${body}$`);
}

const entryOf = (raw) => (typeof raw === 'string' ? { path: raw } : raw);

/**
 * Failures of `rows` over `files` (a Map of repo path to file text). Pure: reads nothing itself.
 * Every message names the row's job, and the file and line where there is one.
 */
export function checkDoors(rows, files, namedDebt = NAMED_DOOR_DEBT) {
  const failures = [];
  const texts = new Map([...files].map(([name, text]) => [name, doorText(name, text)]));
  const codeTexts = new Map([...files].map(([name, text]) => [name, doorCodeText(name, text)]));
  for (const row of rows) {
    const job = row.job;
    const fail = (message) => failures.push(`[${job}] ${message}`);
    const regexes = [];
    for (const source of row.patterns ?? []) {
      try { regexes.push(new RegExp(source, 'g')); } catch (err) { fail(`pattern ${JSON.stringify(source)} does not compile: ${err.message}`); }
    }
    // `names` (canonical plus aliases) match as whole identifiers and `primitives` as regexes, both on code tokens only.
    const tokenRegexes = [];
    for (const name of row.names ?? []) tokenRegexes.push(new RegExp(`(?<![\\w$])${name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![\\w$])`, 'g'));
    for (const source of row.primitives ?? []) {
      try { tokenRegexes.push(new RegExp(source, 'g')); } catch (err) { fail(`primitive ${JSON.stringify(source)} does not compile: ${err.message}`); }
    }
    const ratchet = row.kind === 'ratchet';
    const allowed = (row.allowed ?? []).map(entryOf);
    const debt = (row.debt ?? []).map(entryOf);
    const matchers = (entries) => entries.map((entry) => ({ entry, test: entry.path.includes('*') ? globRegex(entry.path) : null }));
    const allowedM = matchers(allowed);
    const debtM = matchers(debt);
    const covers = ({ entry, test }, name) => (test ? test.test(name) : entry.path === name);

    for (const { entry } of [...allowedM, ...debtM]) {
      if (typeof entry.path !== 'string' || !entry.path) fail('an entry has no path');
    }
    for (const entry of debt) if (!entry.reason?.trim()) fail(`debt entry ${entry.path} has no reason`);
    if (debt.length && !namedDebt.has(job)) fail('has debt but is not on the named debt list');
    if (debt.length && !row.retiredBy?.trim()) fail('has debt but names no retiredBy');
    if (!debt.length && namedDebt.has(job)) fail('is on the named debt list but holds no debt: drop it from the list');
    for (const entry of allowed) if (entry.count !== undefined && entry.path.includes('*')) fail(`allowed entry ${entry.path}: a glob entry cannot carry count`);
    for (const entry of allowed) if (entry.count !== undefined && !(Number.isInteger(entry.count) && entry.count >= 0)) fail(`allowed entry ${entry.path} has a count that is not a whole number`);
    for (const entry of allowed) {
      if (entry.path.startsWith('scripts/') && !entry.reason?.trim()) fail(`allowed scripts entry ${entry.path} has no reason`);
      if (ratchet && !Number.isInteger(entry.max)) fail(`ratchet entry ${entry.path} has no integer max`);
    }
    for (const entry of debt) if (entry.path.startsWith('scripts/') && !entry.reason?.trim()) fail(`debt scripts entry ${entry.path} has no reason`);

    const used = new Set();
    const allowedExts = new Set();
    for (const [name, text] of texts) {
      const hits = [];
      const codeLines = codeTexts.get(name).split('\n');
      text.split('\n').forEach((line, index) => {
        // Pattern matches always count. A name or primitive match inside a pattern match's span is that same hit and is
        // dropped; name/primitive matches that overlap each other count once; every other match counts.
        const collect = (re, subject) => { re.lastIndex = 0; return [...subject.matchAll(re)].map((m) => [m.index, m.index + Math.max(m[0].length, 1)]); };
        const patternSpans = regexes.flatMap((re) => collect(re, line));
        const tokenSpans = tokenRegexes.flatMap((re) => collect(re, codeLines[index] ?? ''))
          .filter(([from, to]) => !patternSpans.some(([pf, pt]) => pf <= from && to <= pt))
          .sort((x, y) => x[0] - y[0]);
        let count = patternSpans.length;
        let end = -1;
        for (const [from, to] of tokenSpans) {
          if (from >= end) count++;
          end = Math.max(end, to);
        }
        if (count) hits.push({ line: index + 1, count });
      });
      if (!hits.length) continue;
      const total = hits.reduce((n, h) => n + h.count, 0);
      const a = allowedM.find((m) => covers(m, name));
      const d = debtM.find((m) => covers(m, name));
      if (a) {
        used.add(a);
        allowedExts.add(path.extname(name));
        if (Number.isInteger(a.entry.count)) {
          if (total > a.entry.count) fail(`${name}:${hits[0].line} ${total} matches, the allowed count is ${a.entry.count}`);
          else if (total < a.entry.count) fail(`${name} has ${total} matches, below the allowed count ${a.entry.count}: lower the count (stale)`);
        }
        if (ratchet && Number.isInteger(a.entry.max)) {
          if (total > a.entry.max) fail(`${name}:${hits[0].line} ${total} matches, ceiling is ${a.entry.max}`);
          else if (total < a.entry.max) fail(`${name} has ${total} matches, below the ceiling ${a.entry.max}: lower the ceiling (stale)`);
        }
      } else if (d) {
        used.add(d);
      } else {
        fail(`${name}:${hits[0].line} does the job outside its door${allowed.length ? '' : ' (retired name)'}`);
      }
    }
    for (const m of [...allowedM, ...debtM]) {
      if (typeof m.entry.path === 'string' && !used.has(m)) fail(`${m.entry.path} no longer matches (stale): drop it from the row`);
    }
    if (allowedExts.has('.mjs') && allowedExts.has('.rs') && !row.retiredBy) fail('allows both an .mjs and an .rs file but names no retiredBy');
  }
  return failures;
}

// The door row "the Node addon never links the Execution engine" sees only Rust code; the dependency that would pull
// the engine (and, by feature unification, the whole run supervisor) into the Node process lives in Cargo.toml.
test('the Node addon depends on fgos-execution and the run supervisor\'s lease part, never on the Execution engine', () => {
  const toml = fs.readFileSync(path.join(root, 'packages/git/node-addon/Cargo.toml'), 'utf8');
  assert.doesNotMatch(toml, /^\s*fgos-execution-engine\s*=/m, 'the addon links fgos-execution-engine');
  assert.match(toml, /^fgos-run-supervisor = \{[^}]*default-features = false, features = \["lease"\] \}$/m, 'the run supervisor is linked with its lease part only');
});

test('fgos-execution links the run supervisor with default features off and the lease part only, and no Execution engine', () => {
  const toml = fs.readFileSync(path.join(root, 'packages/execution/rust/Cargo.toml'), 'utf8');
  assert.doesNotMatch(toml, /^\s*fgos-execution-engine\s*=/m, 'fgos-execution links fgos-execution-engine');
  assert.match(toml, /^fgos-run-supervisor = \{[^}]*default-features = false, features = \["lease"\] \}$/m, 'fgos-execution links the run supervisor with its lease part only');
});

/** Direct `path` dependencies declared under `[dependencies]` or `[target.*.dependencies]` in `toml`. */
export function parseCargoPathDependencies(toml, crateDir) {
  const deps = [];
  let section = '';
  for (const line of toml.split('\n')) {
    const header = line.match(/^\s*\[([^\]]+)\]\s*$/);
    if (header) { section = header[1].trim(); continue; }
    if (section !== 'dependencies' && !/^target\..*\.dependencies$/.test(section)) continue;
    const dep = line.match(/^\s*[\w-]+\s*=\s*\{[^}]*\bpath\s*=\s*"([^"]+)"/);
    if (dep) deps.push(path.posix.normalize(path.posix.join(crateDir, dep[1])));
  }
  return deps;
}

/** The crate directories `crateDir` links (normal dependencies with a `path`, optional ones included), transitively. */
function pathDependencyClosure(crateDir) {
  const seen = new Set();
  const visit = (dir) => {
    if (seen.has(dir)) return;
    seen.add(dir);
    const toml = fs.readFileSync(path.join(root, dir, 'Cargo.toml'), 'utf8');
    for (const depDir of parseCargoPathDependencies(toml, dir)) visit(depDir);
  };
  visit(crateDir);
  return seen;
}

test('no crate the Node addon links, directly or through another crate, is the Execution engine', () => {
  const closure = pathDependencyClosure('packages/git/node-addon');
  assert.ok(closure.has('packages/execution/rust') && closure.has('packages/run-supervisor/rust'), 'the walk reaches the crates the addon links');
  assert.ok(!closure.has('packages/execution/engine'), `the addon reaches fgos-execution-engine through: ${[...closure].join(', ')}`);
});

test('neither the Node addon nor fgctl links the documentation crate, so pkm and ONNX Runtime stay out of both', () => {
  for (const crate of ['packages/git/node-addon', 'apps/fgctl']) {
    const closure = pathDependencyClosure(crate);
    assert.ok(closure.size > 1, `the walk reaches the crates ${crate} links`);
    assert.ok(!closure.has('packages/documentation/rust'), `${crate} reaches fgos-documentation through: ${[...closure].join(', ')}`);
  }
});

test('every door row holds: patterns appear only in allowed or debt files, and no entry is stale', () => {
  const files = new Map(doorFiles().map((file) => [file, fs.readFileSync(path.join(root, file), 'utf8')]));
  assert.deepEqual(checkDoors(manifest.doors ?? [], files), []);
});

test('door check: a match outside allowed fails, in debt passes, and a retired name fails anywhere', () => {
  const row = { job: 'j', kind: 'door', patterns: ['\\bfoo\\('], allowed: ['src/a.mjs'], debt: [{ path: 'src/b.mjs', reason: 'still leaks' }], retiredBy: 'a later step' };
  const named = new Set(['j']);
  const a = 'foo(1);\n';
  assert.equal(checkDoors([row], new Map([['src/a.mjs', a], ['src/b.mjs', a]]), named).length, 0);
  const out = checkDoors([row], new Map([['src/a.mjs', a], ['src/b.mjs', a], ['src/c.mjs', 'x\nfoo(2);\n']]), named);
  assert.equal(out.length, 1);
  assert.match(out[0], /\[j\] src\/c\.mjs:2/);
  const retired = { job: 'old', kind: 'door', patterns: ['oldName'], allowed: [] };
  assert.match(checkDoors([retired], new Map([['src/a.mjs', 'oldName();']]))[0], /\[old\] src\/a\.mjs:1.*retired name/);
});

test('door check: every name of the retired Node help renderer fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node help renderer');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  for (const name of ['renderHelpText', 'renderGuide', 'printVerbHelp', 'handleVerbHelp', 'handleHelp', 'refuseHelp', 'formatDeprecation']) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
});

test('door check: every name of the retired Node events, session and gateway code fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node S3 verb code');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  const names = ['syncUseCase', 'statusUseCase', 'sealUseCase', 'exportUseCase', 'startGateway', 'stopGateway', 'gatewayStatus', 'GatewayControlError', 'createSession', 'endSession', 'reclaimOrphanedSessions', 'sessionSummary', 'acquireSessionsLock', 'SessionError'];
  assert.equal(row.patterns.length, names.length, 'one pattern per retired name');
  for (const name of names) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `export function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
});

test('door check: every name of the retired Node config, identity and observe doctor rows fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node config, identity and observe doctor rows');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  const names = ['CONFIG_CHECKS', 'CONFIG_FIXES', 'checkIdentityMachineId', 'checkIdentityMachineKey', 'checkIdentityProjectId', 'checkIdentitySharedDirectory', 'checkIdentitySshKeygen', 'fixIdentityMachineId', 'fixIdentityMachineKey', 'checkObserveDirWritable', 'checkObserveHostResolvable', 'checkWriterIdentityResolvable', 'parseOpensshVersion', 'probeIdentity'];
  assert.equal(row.patterns.length, names.length, 'one pattern per retired name');
  for (const name of names) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `export function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
});

test('door check: every name of the retired Node S4 verb code fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node S4 verb code');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  const names = ['setupUseCase', 'materializeSkillsIntoProject', 'createProjectSkillGuard', 'insertSourceLine', 'convertRunnerPatternsConfig', 'wireAgentsUseCase', 'uninstallProject', 'initStoreUseCase', 'settleLegacyConfig', 'writeCoexistenceManifest', 'runDoctor', 'installAgentHooks'];
  assert.equal(row.patterns.length, names.length);
  for (const name of names) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
  // A name that is still a live function elsewhere is not on the row.
  assert.deepEqual(checkDoors([row], new Map([['src/seeded.mjs', 'function uninstallAgentHooks() {}\nfunction deleteGuardPrefilter() {}\n']])), []);
});

test('door check: every name of the retired Node S2 verb code fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node S2 verb code');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  for (const name of ['collectLockStatus', 'fenceLock', 'parseLockParams', 'lockParamsFor', 'fenceHotRecord', 'confirmFence', 'LOCK_FILES', 'cutOverLockFiles']) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
});

test('door check: every name of the retired Node init code fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node init code');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  const names = ['initStoreUseCase', 'settleLegacyConfig', 'createConfigFiles', 'fixEventStoreLockDirs', 'writeCoexistenceManifest', 'detectHarnesses'];
  assert.equal(row.patterns.length, names.length, 'one pattern per retired name');
  for (const name of names) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `export function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
});

test('door check: the init steps live in init.rs only: a second composition under the same names fails, a comment does not', () => {
  const row = manifest.doors.find((r) => r.job === 'init steps');
  assert.deepEqual(row.allowed.map((e) => e.path ?? e), ['apps/fgos/src/wiring/init.rs']);
  for (const text of ['const WORK_STORE_NOTE: &str = "x";\n', 'pub const GLOBAL_MOVED_NOTE: &str = "x";\n', 'pub fn run(steps: &dyn Steps) {}\n']) {
    const owner = ['apps/fgos/src/wiring/init.rs', text];
    assert.equal(checkDoors([withoutCounts(row)], new Map([owner, ['apps/fgos/src/wiring/other.rs', text]])).length, 1, text);
    assert.deepEqual(checkDoors([withoutCounts(row)], new Map([owner])), [], text);
  }
  assert.deepEqual(checkDoors([withoutCounts(row)], new Map([['apps/fgos/src/wiring/init.rs', 'const WORK_STORE_NOTE: &str = "x";\n'], ['apps/fgos/src/wiring/other.rs', '// the WORK_STORE_NOTE is init.rs\n']])), []);
});

test('door check: every name of the retired Node Git and Event Store doctor rows fails when a file declares it again', () => {
  const row = manifest.doors.find((r) => r.job === 'retired Node Git and Event Store doctor rows');
  assert.ok(row && row.allowed.length === 0, 'the retired-names row exists and allows no file');
  const names = ['checkGit', 'checkEventStore', 'eventStoreDoctor', 'eventStoreDoctorOf', 'eventStoreMappingProblems', 'eventStoreSetupContext', 'fixGitWal', 'fixGitDriverDirectories', 'fixGitFetchMapping', 'compatibleGitContracts', 'describeGitError', 'retentionNote', 'gitFloor', 'checkNodeAndGit', 'checkMainCheckoutHookWired', 'gitFacts', 'readMergeHead', 'eventStoreAddonAvailable', 'initializeGitWal', 'inspectGitWorktreeRecovery'];
  assert.equal(row.patterns.length, names.length, 'one pattern per retired name');
  for (const name of names) {
    const failures = checkDoors([row], new Map([['src/seeded.mjs', `export function ${name}() {}\n`]]));
    assert.equal(failures.length, 1, `${name} must fail the door`);
    assert.match(failures[0], /retired name/);
  }
  // A name that merely contains a retired one is not the retired name.
  assert.deepEqual(checkDoors([row], new Map([['src/seeded.mjs', 'export function checkGitSomethingElse() {}\n']])), []);
});

// ─── Seat Binding and the Execution read door (rows added when the S5 read door closed) ──────────────────────────
const execRow = (job) => {
  const row = manifest.doors.find((r) => r.job === job);
  assert.ok(row, `door row "${job}" exists`);
  return row;
};
// A seeded file stands alone, so the row's other entries look stale; only a hit outside the door counts here.
// Counts are proven on the real files by 'every door row holds'; a one-line synthetic text is judged by path alone.
const withoutCounts = (row) => ({ ...row, allowed: (row.allowed ?? []).map((e) => (typeof e === 'string' ? e : (({ count, ...rest }) => rest)(e))) });
const doorHits = (row, file, text) => checkDoors([withoutCounts(row)], new Map([[file, text]])).filter((failure) => !failure.includes('no longer matches (stale)'));

test('door check: a seat composition or a second call of the ranking function outside the Rust bind fails; the crate passes; a comment does not', () => {
  const row = execRow('bind a seat');
  const owner = 'packages/execution/rust/src/bind.rs';
  assert.ok(row.allowed.some((e) => (e.path ?? e) === owner));
  for (const text of ['function resolvePersona() {}\n', 'const launchViewOf = () => 1;\n', 'export function familyKeyed() {}\n', 'function executorFacts() {}\n', 'const seatConfigOf = 1;\n', 'function accountViewOf() {}\n']) {
    assert.equal(doorHits(row, 'src/runner/seeded.mjs', text).length, 1, text);
  }
  for (const text of ['fn resolve_persona() {}\n', 'fn launch_view_of() {}\n', 'let out = fgos_seat_binding::bind(&input);\n', 'use fgos_seat_binding::bind;\n', 'use fgos_seat_binding::{BindInput, bind};\n']) {
    assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', text).length, 1, text);
    assert.deepEqual(doorHits(row, owner, text), [], text);
  }
  assert.deepEqual(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'use fgos_seat_binding::{BindInput, BindOutput};\n'), []);
  assert.deepEqual(doorHits(row, 'src/runner/seeded.mjs', '// function resolvePersona() {}\n'), []);
});

test('door check: a new importer of the Node bind facade fails, each named caller passes, and a dynamic import counts', () => {
  const row = execRow('the Node bind facade has only its named callers');
  const callers = row.allowed.map((e) => e.path);
  assert.ok(callers.includes('src/runner/loop.mjs') && callers.includes('src/session-host/head-start.mjs'));
  assert.ok(!callers.includes('src/runner/dispatch/plan.mjs'));
  for (const e of row.allowed) assert.match(e.reason, /^(S6b|S7|doctor row)/, `${e.path} names its owner step`);
  for (const text of ["import { bind } from '../runner/execution/bind.mjs';\n", "const m = await import('../runner/execution/bind.mjs');\n", "import { bind } from './bind.mjs';\n"]) {
    assert.equal(doorHits(row, 'src/verbs/seeded.mjs', text).length, 1, text);
    assert.deepEqual(doorHits(row, 'src/runner/loop.mjs', text), [], text);
  }
  assert.deepEqual(doorHits(row, 'src/verbs/seeded.mjs', "import { x } from '../other/bind-helper.mjs';\n"), []);
});

test('door check: a Node or Rust twin of an executor derivation fails outside its owner, passes as declared debt, and passes in the crate', () => {
  const row = execRow('derive executor facts');
  assert.match(row.retiredBy, /mailbox lane|S7/);
  for (const d of row.debt) assert.match(d.reason, /^twin, same vectors as the contract/, d.path);
  for (const text of ['export function familyOf() {}\n', 'export const lookupExecutor = () => 1;\n', 'function readLlmAccounts() {}\n', 'function detectHerdrPresent() {}\n']) {
    assert.equal(doorHits(row, 'src/runner/seeded.mjs', text).length, 1, text);
  }
  assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'fn family_of() {}\n').length, 1);
  assert.deepEqual(doorHits(row, 'packages/execution/rust/src/executor_model.rs', 'pub fn family_of() {}\n'), []);
  assert.deepEqual(doorHits(row, 'src/runner/dispatch/provider-adapter.mjs', 'export function familyOf() {}\n'), []);
});

test('door check: the decider has one Rust owner and no Node twin', () => {
  const row = execRow('decide a dispatch');
  assert.deepEqual(row.allowed.map((e) => e.path), ['packages/execution/rust/src/decide.rs']);
  assert.deepEqual(row.debt ?? [], []);
  assert.equal(doorHits(row, 'src/runner/dispatch/other.mjs', 'export function compileDispatchPlan() {}\n').length, 1);
  assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'fn purpose_seat() {}\n').length, 1);
  assert.deepEqual(doorHits(row, 'packages/execution/rust/src/decide.rs', 'fn purpose_seat() {}\n'), []);
});

test('door check: the execution doctor judges live in checks.rs, their Node names are retired, and the retired agy sub-HOME reader path stays governed', () => {
  const row = execRow('execution doctor judgments');
  for (const name of ['checkRunnerGeneratedPathsConfig', 'checkToolRegistryConfigured', 'checkCapabilityServesValid', 'checkExecutorConfinement', 'checkInvocationGitWriteGrants', 'checkOmpNativesPresent', 'checkAgySubHomesConfigured']) {
    assert.equal(doorHits(row, 'src/setup/seeded.mjs', `export function ${name}() {}\n`).length, 1, name);
  }
  for (const name of ['executor_confinement', 'agy_sub_homes_configured', 'find_sub_homes']) {
    assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', `fn ${name}() {}\n`).length, 1, name);
    assert.deepEqual(doorHits(row, 'packages/execution/rust/src/checks.rs', `fn ${name}() {}\n`), [], name);
  }
  // The dead Rust copy of the finder in the distribution crate is deleted: the row holds no debt, and the name fails
  // there if it comes back.
  assert.deepEqual(row.debt ?? [], []);
  assert.equal(doorHits(row, 'packages/distribution/rust/src/agent_config.rs', 'pub fn find_agy_sub_homes() {}\n').length, 1);
  assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'fn find_agy_sub_homes() {}\n').length, 1);
  for (const file of ['src/setup/agy-permissions.mjs', 'src/setup/seeded.mjs']) {
    assert.equal(doorHits(row, file, 'export function findAgySubHomes() {}\n').length, 1, file);
  }
});

test('door check: the retired capability-row names and the retired Node S5 names fail wherever a file brings them back', () => {
  const rows = execRow('capability rows hold jobs and tool abilities');
  assert.deepEqual(rows.allowed, []);
  for (const name of ['DEFAULT_CAPABILITY_SLOTS', 'RUNNER_LOOP_CAPABILITY_USES', 'isCapabilityDeclared', 'hasPreferPool']) {
    const failures = doorHits(rows, 'src/seeded.mjs', `export const ${name} = 1;\n`);
    assert.equal(failures.length, 1, name);
    assert.match(failures[0], /retired name/);
  }
  const retired = execRow('retired Node S5 code');
  assert.deepEqual(retired.allowed, []);
  for (const text of ['export function decideDispatchHook() {}\n', 'export function explainCapability() {}\n', "import x from './seat-policy.mjs';\n", "const a = 'node src/runner/dispatch.mjs decide';\n", "const a = 'seat-binding --protocol 1';\n"]) {
    assert.equal(doorHits(retired, 'src/seeded.mjs', text).length, 1, text);
  }
  assert.deepEqual(doorHits(retired, 'src/seeded.mjs', "const a = 'seat-binding --protocol 2';\n"), []);
});

test('door check: the old dispatch hook script name appears only as a legacy marker of the hook table', () => {
  const row = execRow('retired Node S5 hook script');
  assert.equal(doorHits(row, 'src/seeded.mjs', "const hook = 'scripts/dispatch-decide-hook.mjs';\n").length, 1);
  assert.equal(doorHits(row, 'src/seeded.mjs', "legacyMarkers: ['dispatch-decide-hook.mjs']\n").length, 1);
  assert.deepEqual(doorHits(row, 'packages/distribution/rust/src/agent_hooks.rs', '.legacy(&["dispatch-decide-hook.mjs"])\n'), []);
});

test('door check: the tool lookup row names tools.rs as the Rust owner and holds no Node twin', () => {
  const row = execRow('tool lookup by capability: ask fgos dispatch decide --for (packages/execution/rust/src/tools.rs)');
  assert.deepEqual(row.allowed.map((e) => e.path), ['packages/execution/rust/src/tools.rs']);
  assert.deepEqual(row.debt ?? [], []);
  assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'fn index_is_stale() {}\n').length, 1);
  assert.deepEqual(doorHits(row, 'packages/execution/rust/src/tools.rs', 'fn index_is_stale() {}\n'), []);
});

test('door check: a unit is run only by the engine and the host callers of its one composition; a Node runUnit or a second caller fails', () => {
  const row = execRow('run a unit');
  for (const [file, text] of [['apps/fgos/src/wiring/seeded.rs', 'let out = host.run_unit(&options);\n'], ['packages/execution/engine/src/seeded/run.rs', 'run_unit_result(&o, &h);\n'], ['src/runner/seeded.mjs', 'export async function runUnit(options) {}\n']]) {
    assert.equal(doorHits(row, file, text).length, 1, text);
  }
  for (const file of ['apps/fgos/src/wiring/run.rs', 'apps/fgos/src/wiring/execution_routes.rs', 'apps/fgos/src/wiring/dispatch_subs/probes.rs', 'apps/fgos/src/wiring/unit_run_host/host.rs', 'packages/execution/engine/src/unit_run/run.rs']) {
    assert.deepEqual(doorHits(row, file, 'let out = host.run_unit(&options);\n'), [], file);
  }
  for (const text of ['export const runUnit = async (options) => {};\n', 'export { runUnit };\n', 'export { helper, runUnit as run };\n']) {
    assert.equal(doorHits(row, 'src/runner/seeded.mjs', text).length, 1, text);
  }
  assert.deepEqual(doorHits(row, 'src/native/seeded.mjs', 'export { runUnitInHost };\n'), [], 'the seam export is not a run loop');
  assert.deepEqual(doorHits(row, 'src/runner/seeded.mjs', 'await runUnitInHost(request);\n'), [], 'the seam call is the seam row\'s');
  assert.deepEqual(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', '// host.run_unit(&options)\n'), []);
});

test('door check: case admission crosses processes only through the peer adapter, the host ends that open it and the Node server', () => {
  const row = execRow('case admission crosses the process boundary only through the peer protocol');
  for (const [file, text] of [
    ['apps/fgos/src/wiring/seeded.rs', 'let ch = PeerChannel::over_child(&mut child, d);\n'],
    ['apps/fgos/src/wiring/seeded.rs', 'impl CaseAdmission for Wire {}\n'],
    ['packages/execution/engine/src/seeded.rs', 'const P: &str = "\\u{1e}FGOS-ADMISSION-PEER ";\n'],
    ['src/workflow/seeded.mjs', "await serveAdmissionPeer(port, process.stdin, process.stdout);\n"],
    ['src/workflow/seeded.mjs', "const PREFIX = '\\u001eFGOS-ADMISSION-PEER ';\n"],
  ]) assert.equal(doorHits(row, file, text).length, 1, `${file}: ${text}`);
  assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'impl<P: Port> CaseAdmission for Wire<P> {}\n').length, 1, 'a generic adapter');
  assert.equal(doorHits(row, 'apps/fgos/src/wiring/seeded.rs', 'const PEER: &str = "src/workflow/admission-peer.mjs";\n').length, 1, 'a second spawn of the peer module');
  assert.deepEqual(doorHits(row, 'apps/fgos/src/wiring/run.rs', 'const PEER_MODULE: &str = "src/workflow/admission-peer.mjs";\n'), []);
  assert.deepEqual(doorHits(row, 'packages/execution/engine/src/unit_run/peer.rs', 'impl CaseAdmission for PeerAdmission {}\n'), []);
  assert.deepEqual(doorHits(row, 'apps/fgos/src/wiring/run.rs', 'let ch = PeerChannel::over_child(&mut child, d);\n'), []);
  assert.deepEqual(doorHits(row, 'apps/fgos/src/wiring/execution_routes.rs', 'PeerChannel::with_deadline(i, o, d)\n'), []);
  assert.deepEqual(doorHits(row, 'src/workflow/admission-peer.mjs', "await serveAdmissionPeer(port, process.stdin, process.stdout);\n"), []);
  assert.deepEqual(doorHits(row, 'src/workflow/seeded.mjs', "const port = createCaseAdmissionPort({ repoRoot });\n"), [], 'building the port in process is not a wire');
});

test('door check: a Node import past the Execution seam into the old Execution directories fails outside the named callers', () => {
  const row = execRow('Node callers reach Execution only through its seam, never into the Node Execution closure');
  assert.match(row.retiredBy, /mailbox lane|S6b|S7|261122-0118/);
  for (const text of ["import { bind } from '../runner/execution/bind.mjs';\n", "const m = await import('../../src/runner/dispatch/run-timeout.mjs');\n", "import { requestCancel } from '../run-supervisor/cancel-registry.mjs';\n"]) {
    assert.equal(doorHits(row, 'src/verbs/seeded.mjs', text).length, 1, text);
  }
  assert.equal(doorHits(row, 'src/runner/seeded.mjs', "import { x } from './dispatch/run-timeout.mjs';\n").length, 1, 'a sibling of the closure under src/runner');
  assert.deepEqual(doorHits(row, 'src/runner/loop.mjs', "import { bind } from './execution/bind.mjs';\n"), []);
  assert.deepEqual(doorHits(row, 'src/runner/dispatch/seeded.mjs', "import { x } from '../../run-supervisor/cancel-registry.mjs';\n"), [], 'inside the closure');
  assert.deepEqual(doorHits(row, 'src/verbs/seeded.mjs', "import { x } from '../native/execution-door.mjs';\n"), [], 'the seam itself');
});

test('door check: a new importer of the Execution seam or a second spawn of its host route fails; each named caller passes', () => {
  const row = execRow("Execution's Node seam");
  for (const e of row.allowed) assert.match(e.reason, /^(S6b|S7|plan 261122-0118|doctor row|the seam itself|the Node bind facade)/, `${e.path} names its owner step`);
  for (const text of ["import { runUnitInHost } from '../native/execution-door.mjs';\n", "const door = await import('../../native/execution-door.mjs');\n", "spawn(bin, ['internal', 'execution', op]);\n"]) {
    assert.equal(doorHits(row, 'src/verbs/seeded.mjs', text).length, 1, text);
  }
  assert.deepEqual(doorHits(row, 'src/workflow/runner.mjs', "import { runUnitInHost } from '../native/execution-door.mjs';\n"), []);
  assert.deepEqual(doorHits(row, 'src/runner/work-dispatch.mjs', "import { runUnitInHost } from '../native/execution-door.mjs';\n"), []);
  assert.deepEqual(doorHits(row, 'src/verbs/seeded.mjs', "// see src/native/execution-door.mjs\n"), []);
});

// ─── The doctor registry's bridged entries (packages/distribution/contracts/doctor-registry.v1.json) ───────────────
// A row or fix given to `bridge:<step>` is judged by Node until that step moves the layer it reads. `judge` records
// the Node modules the row reads and `layers` the step that removes each: the label may not be earlier than a layer
// the row reads. (An import closure over the manifest cannot say it: a named upward port makes nearly every row
// reach the Work layer, and a judge kept in a tier-0 file reaches nothing.)

const DOCTOR_REGISTRY = JSON.parse(fs.readFileSync(path.join(root, 'packages/distribution/contracts/doctor-registry.v1.json'), 'utf8'));

/** The registry's entries as `{ kind, id, owner, judge, note }`; the config group is one entry per kind. */
function doctorRegistryEntries() {
  const entries = [];
  for (const [kind, list] of [['row', DOCTOR_REGISTRY.rows], ['fix', DOCTOR_REGISTRY.fixes]]) {
    for (const entry of list) {
      if (entry.group) entries.push({ kind, id: `group ${entry.group}`, owner: DOCTOR_REGISTRY.groups[entry.group].owner });
      else entries.push({ kind, id: entry.id, owner: entry.owner, judge: entry.judge, note: entry.note });
    }
  }
  return entries;
}

test('doctor registry: every bridged row and fix is labelled no earlier than the layers it reads, and every layer is a file some row reads', () => {
  const entries = doctorRegistryEntries();
  assert.ok(entries.some((entry) => entry.owner.startsWith('bridge:')), 'the registry gives no row to the bridge');
  assert.deepEqual(bridgeFailures(entries.filter((entry) => entry.kind === 'row'), DOCTOR_REGISTRY.layers, (module) => fs.existsSync(path.join(root, module))), []);
  const read = new Set(entries.flatMap((entry) => entry.judge ?? []));
  assert.deepEqual(Object.keys(DOCTOR_REGISTRY.layers).filter((module) => !read.has(module)), [], 'a layer no row or fix reads is stale: drop it from layers');
  assert.deepEqual(Object.entries(DOCTOR_REGISTRY.layers).filter(([, step]) => step === 'S6a').map(([module]) => module), [], 'the Execution step has landed: no layer may wait for it');
  assert.deepEqual(entries.filter((entry) => entry.owner === 'bridge:S6a').map((entry) => entry.id), [], 'the Execution step has landed: no row or fix may be bridged to it');
});

test('doctor registry: a label before a layer, a layer with no step, a row with neither judge nor note and an unknown step each fail by name', () => {
  const layers = { 'src/state/store.mjs': 'S7', 'src/workflow/check.mjs': 'S6b' };
  const entry = (id, owner, judge, note) => ({ kind: 'row', id, owner, judge, note });
  assert.deepEqual(bridgeFailures([
    entry('late', 'bridge:S7', ['src/workflow/check.mjs']),
    entry('exact', 'bridge:S7', ['src/state/store.mjs']),
    entry('noted', 'bridge:S6b', undefined, 'reads it through a function the list does not name'),
    entry('rust', 'rust:identity'),
  ], layers), []);
  assert.deepEqual(bridgeFailures([entry('early', 'bridge:S6b', ['src/state/store.mjs'])], layers), ['row early: labelled bridge:S6b but reads src/state/store.mjs, which stays in Node until S7']);
  assert.deepEqual(bridgeFailures([entry('unlisted', 'bridge:S7', ['src/state/other.mjs'])], layers), ['row unlisted: reads src/state/other.mjs, which has no step in layers']);
  assert.deepEqual(bridgeFailures([entry('silent', 'bridge:S7')], layers), ['row silent: reads no recorded layer and gives no note saying why']);
  assert.deepEqual(bridgeFailures([entry('odd', 'bridge:S3', [])], layers), ['row odd: bridge:S3 names no step (S6a, S6b, S7)']);
  assert.deepEqual(bridgeFailures([], { 'src/gone.mjs': 'S6a', 'src/state/store.mjs': 'S9' }, (module) => module !== 'src/gone.mjs'), ['layer src/gone.mjs: no such file (drop it from layers)', 'layer src/state/store.mjs: S9 names no step (S6a, S6b, S7)']);
});

test('door rows of the doctor registry, the Node rows bridge and Node from the packaging verbs reject a second path and accept their own', () => {
  const hits = (job, file, text) => checkDoors([withoutCounts(doorRow(job))], new Map([[file, text]])).filter((failure) => failure.includes(file));
  // The doctor registry: a body registered anywhere else, and the registry file read anywhere else.
  assert.equal(hits('doctor readiness registry', 'src/setup/second-checks.mjs', "registerCheck({ id: 'x', check: () => ({}) });\n").length, 1);
  assert.equal(hits('doctor readiness registry', 'src/setup/second-checks.mjs', 'const rows = DOCTOR_CHECKS.length;\n').length, 1);
  assert.equal(hits('doctor readiness registry', 'apps/fgos/src/wiring/second.rs', 'const R: &str = include_str!("doctor-registry.v1.json");\n').length, 1);
  assert.deepEqual(hits('doctor readiness registry', 'apps/fgos/src/wiring/doctor/git.rs', 'const R: &str = include_str!("doctor-registry.v1.json");\n'), []);
  // The bridge: a second caller of the bridge module or of its runner.
  assert.equal(hits('Node rows bridge', 'src/setup/second-checks.mjs', "await import('./doctor-bridge.mjs');\n").length, 1);
  assert.equal(hits('Node rows bridge', 'apps/fgos/src/wiring/doctor/git.rs', 'let m = "src/setup/doctor-bridge.mjs";\n').length, 1);
  assert.deepEqual(hits('Node rows bridge', 'apps/fgos/src/wiring/doctor/bridge.rs', 'let m = "src/setup/doctor-bridge.mjs";\n'), []);
  // Node from a native packaging verb: a node spawn or a legacy_exec call in an adapter, init, uninstall or wire-agents.
  for (const file of ['apps/fgos/src/wiring/doctor/git.rs', 'apps/fgos/src/wiring/init.rs', 'apps/fgos/src/wiring/uninstall.rs', 'apps/fgos/src/wiring/wire_agents.rs']) {
    assert.equal(hits('no Node from the native packaging verbs', file, 'let c = Command::new("node");\n').length, 1, file);
    assert.equal(hits('no Node from the native packaging verbs', file, 'fgos_process::spawn::run_bounded("node", ["--version"], &env, None, None, t);\n').length, 1, file);
    assert.equal(hits('no Node from the native packaging verbs', file, 'crate::legacy_exec::execute_legacy_cli(a, b, c);\n').length, 1, file);
    assert.equal(hits('no Node from the native packaging verbs', file, 'Command::new(shim).arg("hook").arg("mailbox");\n').length, 1, file);
  }
  assert.deepEqual(hits('no Node from the native packaging verbs', 'apps/fgos/src/wiring/doctor/bridge.rs', 'legacy_exec::payload_command(&m);\n'), []);
});

test('door check: a stale allowed path, stale glob and stale debt entry each fail', () => {
  const text = new Map([['src/a.mjs', 'foo(1);']]);
  const base = { job: 'j', kind: 'door', patterns: ['foo\\('] };
  assert.match(checkDoors([{ ...base, allowed: ['src/a.mjs', 'src/gone.mjs'] }], text).join('\n'), /src\/gone\.mjs no longer matches/);
  assert.match(checkDoors([{ ...base, allowed: ['src/a.mjs', 'lib/**'] }], text).join('\n'), /lib\/\*\* no longer matches/);
  assert.deepEqual(checkDoors([{ ...base, allowed: ['src/**'] }], text), []);
  assert.match(checkDoors([{ ...base, allowed: ['src/a.mjs'], debt: [{ path: 'src/fixed.mjs', reason: 'was leaking' }] }], text).join('\n'), /src\/fixed\.mjs no longer matches/);
});

test('door check: a debt entry or a scripts entry without a reason fails, and a twin needs retiredBy', () => {
  const base = { job: 'j', kind: 'door', patterns: ['foo\\('] };
  const text = new Map([['src/a.mjs', 'foo(1);'], ['scripts/s.mjs', 'foo(1);']]);
  assert.match(checkDoors([{ ...base, allowed: ['src/a.mjs'], debt: [{ path: 'scripts/s.mjs', reason: '' }] }], text).join('\n'), /debt entry scripts\/s\.mjs has no reason/);
  assert.match(checkDoors([{ ...base, allowed: ['src/a.mjs', 'scripts/s.mjs'] }], text).join('\n'), /allowed scripts entry scripts\/s\.mjs has no reason/);
  assert.deepEqual(checkDoors([{ ...base, allowed: ['src/a.mjs', { path: 'scripts/s.mjs', reason: 'dev tool' }] }], text), []);
  const twin = new Map([['src/a.mjs', 'foo(1);'], ['src/a.rs', 'foo(1);']]);
  assert.match(checkDoors([{ ...base, allowed: ['src/a.mjs', 'src/a.rs'] }], twin).join('\n'), /no retiredBy/);
  assert.deepEqual(checkDoors([{ ...base, allowed: ['src/a.mjs', 'src/a.rs'], retiredBy: 'a later step' }], twin), []);
});

test('door check: a match in a comment passes, and a Rust test module passes while code after its closing brace fails', () => {
  const row = { job: 'j', kind: 'door', patterns: ['foo\\('], allowed: [] };
  assert.deepEqual(checkDoors([row], new Map([['src/a.mjs', '// foo(1)\n/* foo(2) */\n'], ['src/a.rs', '// foo(1)\n'], ['bin/a.sh', '# foo(1)\n']])), []);
  const rs = '#[cfg(test)]\nmod tests {\n    fn t() { foo(1); }\n}\n';
  assert.deepEqual(checkDoors([row], new Map([['src/a.rs', rs]])), []);
  const after = checkDoors([row], new Map([['src/a.rs', `${rs}fn real() { foo(2); }\n`]]));
  assert.equal(after.length, 1);
  assert.match(after[0], /src\/a\.rs:5/);
});

test('door check: a ratchet count above its ceiling fails, below it is stale, and equal passes', () => {
  const row = (max) => ({ job: 'r', kind: 'ratchet', patterns: ['foo\\('], allowed: [{ path: 'src/a.mjs', max }] });
  const text = new Map([['src/a.mjs', 'foo(1);\nfoo(2); foo(3);\n']]);
  assert.deepEqual(checkDoors([row(3)], text), []);
  assert.match(checkDoors([row(2)], text).join('\n'), /3 matches, ceiling is 2/);
  assert.match(checkDoors([row(4)], text).join('\n'), /below the ceiling 4/);
});

test('door check: a pattern that does not compile fails', () => {
  assert.match(checkDoors([{ job: 'bad', kind: 'door', patterns: ['('], allowed: [] }], new Map()).join('\n'), /\[bad\] pattern "\(" does not compile/);
});

test('door check: the named debt list names only existing rows, each with debt and a retiredBy', () => {
  const jobs = new Set(manifest.doors.map((row) => row.job));
  for (const job of NAMED_DOOR_DEBT) assert.ok(jobs.has(job), `${job}: the named debt list names no door row`);
  for (const row of manifest.doors) {
    assert.equal((row.debt ?? []).length > 0, NAMED_DOOR_DEBT.has(row.job), `${row.job}: debt and the named debt list disagree`);
    if (NAMED_DOOR_DEBT.has(row.job)) assert.ok(row.retiredBy?.trim(), `${row.job}: named debt carries no retiredBy`);
  }
});

// The five synthetic cases of the primitive-and-alias guard. `durable-file` stands for a row whose
// primitives are the calls that do an atomic write, and `ids` for a row with declared aliases.
const atomicWriteRow = { job: 'durable file', kind: 'door', patterns: [], primitives: ['\\brenameSync\\(', '\\bfsyncSync\\('], names: ['writeDurable', 'atomicWrite'], allowed: [{ path: 'src/util/durable-file.mjs', count: 3, reason: 'the door' }] };
const atomicWriteText = 'function writeDurable(p) {\n  fsyncSync(fd);\n  renameSync(a, b);\n}\n';

test('door check: a new-named rename and fsync helper outside the door fails by its primitives', () => {
  const failures = checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', atomicWriteText], ['src/state/save.mjs', 'function saveFile(p) {\n  fsyncSync(fd);\n  renameSync(a, b);\n}\n']]));
  assert.equal(failures.length, 1);
  assert.match(failures[0], /src\/state\/save\.mjs:2 does the job outside its door/);
});

test('door check: one match more than the allowed count in an allowed file fails', () => {
  assert.deepEqual(checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', atomicWriteText]])), []);
  const failures = checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', `${atomicWriteText}fsyncSync(fd2);\n`]]));
  assert.equal(failures.length, 1);
  assert.match(failures[0], /src\/util\/durable-file\.mjs:\d+ 4 matches, the allowed count is 3/);
});

test('door check: an allowed count above the real total is reported as stale', () => {
  const failures = checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', 'function writeDurable(p) {\n  renameSync(a, b);\n}\n']]));
  assert.equal(failures.length, 1);
  assert.match(failures[0], /src\/util\/durable-file\.mjs has 2 matches, below the allowed count 3: lower the count \(stale\)/);
});

test('door check: a token that a pattern and a primitive both hit counts once', () => {
  const row = { job: 'j', kind: 'door', patterns: ['\\brenameSync\\('], primitives: ['\\brenameSync\\('], names: ['renameSync'], allowed: [{ path: 'src/a.mjs', count: 1, reason: 'the door' }] };
  assert.deepEqual(checkDoors([row], new Map([['src/a.mjs', 'renameSync(a, b);\n']])), []);
});

test('door check: a pattern match that covers only one name does not swallow the other names on the line', () => {
  const row = { job: 'j', kind: 'door', patterns: ['use fgos_seat_binding::\\{executor_facts'], names: ['executor_facts', 'launch_view_of', 'bind'], allowed: [{ path: 'src/a.rs', count: 1, reason: 'the door' }] };
  const failures = checkDoors([row], new Map([['src/a.rs', 'use fgos_seat_binding::{executor_facts, launch_view_of, bind};\n']]));
  assert.equal(failures.length, 1);
  assert.match(failures[0], /3 matches, the allowed count is 1/);
  const glob = { ...row, allowed: [{ path: 'src/*.rs', count: 3, reason: 'x' }] };
  assert.match(checkDoors([glob], new Map([['src/a.rs', 'bind(1);\n']])).join('\n'), /a glob entry cannot carry count/);
});

test('door check: a Rust char literal holding a quote does not blank the code after it, and a string in a shell file is not code', () => {
  const row = { job: 'j', kind: 'door', patterns: [], primitives: ['\\bkillpg\\('], allowed: [] };
  const rs = "fn f(c: char) { if c == '\"' { libc::killpg(1, 9); } }\n";
  assert.match(checkDoors([row], new Map([['src/a.rs', rs]])).join('\n'), /src\/a\.rs:1 does the job outside its door/);
  assert.deepEqual(checkDoors([row], new Map([['src/a.rs', 'fn f<\'a>(x: &\'a str) { let q = \'"\'; let s = "killpg("; }\n']])), []);
  assert.deepEqual(checkDoors([row], new Map([['bin/a.sh', 'echo "killpg( is a word here"\necho \'killpg(\'\n']])), []);
  assert.equal(checkDoors([row], new Map([['bin/a.sh', 'killpg(1)\n']])).length, 1);
});

test('door check: the same text in a comment or a string passes', () => {
  const text = '// fsyncSync(fd); renameSync(a, b); atomicWrite(p)\n/* writeDurable(p) */\nconst note = "renameSync( and atomicWrite";\n';
  assert.deepEqual(checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', atomicWriteText], ['src/state/notes.mjs', text], ['src/state/notes.rs', `${text.replace(/\/\*|\*\//g, '//')}`]])), []);
});

test('door check: a declared alias used as a new function name fails outside the door', () => {
  const failures = checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', atomicWriteText], ['src/state/other.mjs', 'export function atomicWrite(p, text) { return text; }\n']]));
  assert.equal(failures.length, 1);
  assert.match(failures[0], /src\/state\/other\.mjs:1 does the job outside its door/);
  assert.deepEqual(checkDoors([atomicWriteRow], new Map([['src/util/durable-file.mjs', atomicWriteText], ['src/state/other.mjs', 'export function atomicWriteLater() {}\n']])), []);
});

test('door check: debt on a row outside the named list fails, and so does a named row without retiredBy', () => {
  const row = { job: 'j', kind: 'door', patterns: ['\\bfoo\\('], allowed: ['src/a.mjs'], debt: [{ path: 'src/b.mjs', reason: 'still leaks' }] };
  const files = new Map([['src/a.mjs', 'foo(1);\n'], ['src/b.mjs', 'foo(2);\n']]);
  assert.match(checkDoors([{ ...row, retiredBy: 'a later step' }], files, new Set()).join('\n'), /has debt but is not on the named debt list/);
  assert.match(checkDoors([row], files, new Set(['j'])).join('\n'), /has debt but names no retiredBy/);
  assert.deepEqual(checkDoors([{ ...row, retiredBy: 'a later step' }], files, new Set(['j'])), []);
  assert.match(checkDoors([{ ...row, debt: [] }], new Map([['src/a.mjs', 'foo(1);\n']]), new Set(['j'])).join('\n'), /on the named debt list but holds no debt/);
});

// The process, lock, canonical-JSON and YAML rows keep what their retired one-off guards proved: the deleted
// test/process/one-door.test.mjs (any `/proc/` text, process signals, the second lock taker) and the old YAML
// rule (no src/util/third-party/js-yaml.mjs, no `loadAll` definition outside the door). Each case
// runs the real manifest row over a fixture file that does the job outside its door (or names it harmlessly).
const doorRow = (job) => manifest.doors.find((row) => row.job === job);
const outsideDoor = (job, file, text) => checkDoors([{ ...doorRow(job), allowed: [], debt: [] }], new Map([[file, text]]), new Set());

test('door rows catch a process signal, a /proc read and a second lock taker, and skip comments', () => {
  assert.equal(outsideDoor('process control: signal a process or group', 'src/x.mjs', 'process.kill(-child.pid, 15);\n').length, 1);
  assert.equal(outsideDoor('run a bounded child and find a program on the search path', 'packages/p/rust/src/x.rs', 'pub fn run_bounded_command<G>(c: Command) {}\n').length, 1);
  assert.equal(outsideDoor('process control: signal a process or group', 'packages/p/rust/src/x.rs', 'unsafe { libc::killpg(pid, 9) };\n').length, 1);
  assert.equal(outsideDoor('process facts: read /proc', 'src/x.mjs', "fs.readFileSync('/proc/net/unix', 'utf8');\n").length, 1);
  assert.equal(outsideDoor('process facts: read /proc', 'src/x.mjs', "fs.readdirSync('/proc');\n").length, 1);
  assert.equal(outsideDoor('process facts: read /proc', 'src/x.mjs', "fs.readFileSync('/proc/' + pid + '/stat');\n").length, 1);
  assert.equal(outsideDoor('process facts: read /proc', 'src/x.mjs', "fs.readFileSync('/proc/cpuinfo');\n").length, 1);
  assert.equal(outsideDoor('take a holder lock from Node', 'src/x.mjs', 'nativeDoor().holderLock.take();\n').length, 1);
  assert.equal(outsideDoor('kernel lock primitive', 'packages/p/rust/src/x.rs', 'unsafe { libc::flock(fd, 2) };\n').length, 1);
  assert.equal(outsideDoor('write a Windows verbatim path plainly', 'packages/p/rust/src/x.rs', 'let s = p.strip_prefix(r"\\\\?\\")?;\n').length, 1);
  assert.deepEqual(outsideDoor('process control: signal a process or group', 'src/x.mjs', '// process.kill(pid, 15)\n'), []);
  assert.deepEqual(outsideDoor('process facts: read /proc', 'src/x.mjs', '/* reads /proc/self/stat */\n'), []);
  assert.deepEqual(outsideDoor('kernel lock primitive', 'packages/p/rust/src/x.rs', '// LockFileEx is what Windows offers\nstruct LockFileExDriver;\n'), []);
});

test('door rows catch a second lock report, a second reader of the beacon, a second run lister and a second cleaner of a hot record', () => {
  const report = 'report the registry locks';
  assert.equal(outsideDoor(report, 'src/x.mjs', 'const LOCK_FILES = { gateway: () => [] };\n').length, 1);
  assert.equal(outsideDoor(report, 'src/x.mjs', 'export function collectLockStatus() {}\n').length, 1);
  assert.equal(outsideDoor(report, 'packages/p/rust/src/x.rs', 'pub fn collect(request: &Request) -> Report {\n').length, 1);
  assert.equal(outsideDoor('main checkout activity beacon', 'src/x.mjs', "fs.readFileSync(path.join(dir, 'runtime', 'main-checkout-activity.json'));\n").length, 1);
  assert.equal(outsideDoor('list run directories (twin)', 'src/x.mjs', 'export function listOpenAttemptDirs(root) {}\n').length, 1);
  assert.equal(outsideDoor('list run directories (twin)', 'src/x.mjs', "fs.readdirSync(path.join(fgosDir, 'workflow-runs'));\n").length, 1);
  assert.equal(outsideDoor('list run directories (twin)', 'packages/p/rust/src/x.rs', 'fn assignment_run_dirs(dir: &Path) {}\n').length, 1);
  const hot = 'read and clear a hot mutex record';
  assert.equal(outsideDoor(hot, 'src/x.mjs', 'fs.unlinkSync(`${dir}/state.hot`);\n').length, 1);
  assert.equal(outsideDoor(hot, 'packages/p/rust/src/x.rs', 'std::fs::remove_file(dir.join("state.hot")).ok();\n').length, 1);
  assert.deepEqual(outsideDoor(hot, 'src/x.mjs', '// the record is <resource>.hot\n'), []);
});

test('the machine-service door rows catch each of their patterns outside the owning file and skip comments', () => {
  const cases = {
    'managed timer': [
      ['src/x.mjs', "execFileSync('systemctl', ['--user', 'enable', unit]);\n"],
      ['src/x.mjs', "execFileSync('launchctl', ['bootout', domain]);\n"],
      ['src/x.mjs', "const header = '# fgos-managed: mailbox-sync-timer';\n"],
      ['src/x.mjs', 'const label = `dev.fgos.${stem}`;\n'],
      ['src/x.mjs', 'export function fixManagedTimer(schedule, cwd) {}\n'],
      ['packages/p/rust/src/x.rs', 'pub fn remove_managed_timer(cwd: &Path) {}\n'],
    ],
    'release source payload selection': [
      ['scripts/x.mjs', 'function collectSourceFiles(baseDir, relativePath, results) {}\n'],
      ['scripts/x.mjs', 'export function listLegacyNodeSourceFiles(repoRoot) {}\n'],
      ['packages/p/rust/src/x.rs', 'pub fn list_source_files(root: &Path) {}\n'],
    ],
    'holder-lock and mailbox doctor judgments': [
      ['src/x.mjs', 'export function checkLockKernelSemantics(repoRoot) {}\n'],
      ['src/x.mjs', 'export function fixLockDirs(repoRoot) {}\n'],
      ['src/x.mjs', 'export function checkMailboxHook(cwd) {}\n'],
      ['src/x.mjs', 'function mailboxRecordVerdict(cwd) {}\n'],
      ['src/x.mjs', 'async function checkLockHolders() {}\n'],
      ['apps/fgos/src/wiring/x.rs', 'fn borrow_vectors_row() -> RowOutcome {\n'],
      ['apps/fgos/src/wiring/x.rs', 'fn mailbox_hook(root: &Path) -> RowOutcome {\n'],
      ['apps/fgos/src/wiring/x.rs', 'fn cross_machine_note(cross: Option<&Value>) -> String {\n'],
    ],
    'packaging doctor judgments': [
      ['src/x.mjs', 'export function checkProjectLauncher({ pathEnv }) {}\n'],
      ['src/x.mjs', 'function checkDispatchDecideHookWired(cwd, run) {}\n'],
      ['src/x.mjs', 'export async function checkClaudePluginMarketplace() {}\n'],
      ['src/x.mjs', 'export function refreshGlobalBinCache({ globalDir }) {}\n'],
      ['apps/fgos/src/wiring/x.rs', 'fn launcher_row(env: &[(String, String)]) -> RowOutcome {\n'],
      ['apps/fgos/src/wiring/x.rs', 'fn agent_hook_fix(root: &Path, id: &str, cli: &str) -> FixResult {\n'],
    ],
    'global fgos path cache': [
      ['src/x.mjs', "const file = path.join(dir, 'bin-cache.json');\n"],
      ['packages/p/rust/src/x.rs', 'let key = "globalFgosPath";\n'],
    ],
    'no Node from the native packaging verbs': [
      ['packages/p/rust/src/x.rs', 'vec!["hook".into(), KIND_DISPATCH.into()]\n'],
    ],
    'skill generated stamp': [
      ['src/x.mjs', "const stamp = '<!-- Generated by fgOS skill assembly from x -->';\n"],
      ['src/x.mjs', "const marker = 'This is a generated thin wrapper (tsk-1qi) -- do not edit';\n"],
      ['src/x.mjs', 'export function generatedSkillDirs(root, owned) {}\n'],
      ['packages/p/rust/src/x.rs', 'pub fn owned_skill_names(root: &Path) {}\n'],
    ],
    'shell rc fgOS lines': [
      ['src/x.mjs', 'export function deadSourceLines(rcFile) {}\n'],
      ['packages/p/rust/src/x.rs', 'pub fn has_source_line(rc: &Path) {}\n'],
    ],
    'coexistence manifest': [
      ['src/x.mjs', 'export function writeCoexistenceManifest(root, dir) {}\n'],
      ['packages/p/rust/src/x.rs', 'pub fn detect_harnesses(root: &Path) {}\n'],
      ['src/x.mjs', "const descriptor = '<tmpdir>/fgos-worktrees';\n"],
    ],
    'run a bounded child and find a program on the search path': [
      ['packages/p/rust/src/x.rs', 'pub fn run_bounded() {}\n'],
      ['packages/p/rust/src/x.rs', 'pub fn resolve_program(name: &str) {}\n'],
      ['packages/p/rust/src/x.rs', 'fn first_on_path(name: &str) {}\n'],
      ['src/x.mjs', 'export function firstOnPath(name) {}\n'],
      ['packages/p/rust/src/x.rs', 'for dir in std::env::split_paths(&path) {\n'],
      ['packages/p/rust/src/x.rs', 'if let Some(status) = child.try_wait()? {\n'],
    ],
  };
  for (const [job, rows] of Object.entries(cases)) {
    for (const [file, text] of rows) assert.equal(outsideDoor(job, file, text).length, 1, `${job}: ${text}`);
  }
  assert.deepEqual(outsideDoor('managed timer', 'src/x.mjs', "// systemctl is what Linux offers\n"), []);
  assert.deepEqual(outsideDoor('run a bounded child and find a program on the search path', 'packages/p/rust/src/x.rs', '// poll with child.try_wait() here\n'), []);
});

test('the door walk prunes vendored and fixture trees only outside bin and src', () => {
  assert.equal(doorDirPruned('src/util/third-party', 'third-party'), false);
  assert.equal(doorDirPruned('src/util/fixtures', 'fixtures'), false);
  assert.equal(doorDirPruned('bin/fixtures', 'fixtures'), false);
  assert.equal(doorDirPruned('packages/x/third-party', 'third-party'), true);
  assert.equal(doorDirPruned('scripts/fixtures', 'fixtures'), true);
  assert.equal(doorDirPruned('src/test', 'test'), true);
  assert.equal(doorDirPruned('src/node_modules', 'node_modules'), true);
});

test('door row for YAML parser loads catches each single-line way to load a parser and ignores comments and other packages', () => {
  const caught = [
    "import YAML from 'yaml';",
    'import { parse } from "yaml";',
    "import jsyaml from 'js-yaml';",
    "import * as y from 'yaml/browser/index.js';",
    "import 'yaml';",
    "export { parse } from 'yaml';",
    "const YAML = await import('yaml');",
    'const YAML = await import(`js-yaml`);',
    "const YAML = require('yaml');",
    "const YAML = module.require('js-yaml');",
    "const YAML = createRequire(import.meta.url)('yaml');",
    "import { loadAll } from '../util/third-party/js-yaml.mjs';",
    "import { loadAll } from './third-party/js-yaml.mjs';",
    'function loadAll(input, options) { return []; }',
  ];
  for (const source of caught) assert.equal(outsideDoor('YAML parser loads', 'src/x.mjs', `${source}\n`).length, 1, source);
  for (const source of ['use serde_yaml::from_str;', 'let p = saphyr_parser::Parser::new(s);', 'use yaml_rust::YamlLoader;']) {
    assert.equal(outsideDoor('YAML parser loads', 'packages/p/rust/src/x.rs', `${source}\n`).length, 1, source);
  }
  const passed = [
    "import { parseYaml } from '../util/yaml.mjs';",
    "import yamlish from 'yamlish';",
    "import x from './my-yaml.mjs';",
    "// import YAML from 'yaml';",
    "/* const YAML = require('yaml'); */",
    "const parse = (s) => s; parse('yaml');",
    "obj.import('yaml');",
    'const loadAll = () => [];',
    'loadAll(x);',
  ];
  for (const source of passed) assert.deepEqual(outsideDoor('YAML parser loads', 'src/x.mjs', `${source}\n`), [], source);
});

test('door rows for the agent hook table and a person\'s agent config catch a second table or writer and skip comments', () => {
  const table = 'agent hook table';
  assert.equal(outsideDoor(table, 'src/x.mjs', "const file = path.join(root, '.claude', 'settings.json');\n").length, 1);
  assert.equal(outsideDoor(table, 'src/x.mjs', "const hooks = '.codex/hooks.json';\n").length, 1);
  assert.equal(outsideDoor(table, 'packages/p/rust/src/x.rs', 'let file: &[&str] = &[".agents", "hooks.json"];\n').length, 1);
  assert.equal(outsideDoor(table, 'packages/p/rust/src/x.rs', 'let ext = dir.join("fgos-hooks.ts");\n').length, 1);
  assert.deepEqual(outsideDoor(table, 'src/x.mjs', "// writes .claude/settings.json\n"), []);
  assert.deepEqual(outsideDoor(table, 'packages/p/rust/src/x.rs', 'let home_settings = home.join(".claude");\n'), [], 'a person\'s own Claude directory is the other row\'s');
  const config = 'person\'s agent config writes';
  assert.equal(outsideDoor(config, 'src/x.mjs', "fs.copyFileSync(file, `${file}.pre-wire-agents-${stamp}`);\n").length, 1);
  assert.equal(outsideDoor(config, 'src/x.mjs', "run(['plugin', 'install', ref]);\n").length, 1);
  assert.equal(outsideDoor(config, 'packages/p/rust/src/x.rs', 'let step = ["plugin", "marketplace", "add", source];\n').length, 1);
  assert.equal(outsideDoor(config, 'src/x.mjs', "const s = { toolPermission: 'always-proceed' };\n").length, 1);
  assert.deepEqual(outsideDoor(config, 'src/x.mjs', '// toolPermission is never written\n'), []);
  assert.equal(outsideDoor('installation shim and activation record location', 'packages/p/rust/src/x.rs', 'let a = ".fgos/installation/bin/fgos";\n').length, 1);
  assert.equal(outsideDoor(table, 'scripts/x.mjs', "fs.writeFileSync(path.join(home, 'hooks.json'), '{}');\n").length, 1);
  const keywords = 'delete-guard keyword list';
  assert.equal(outsideDoor(keywords, 'src/x.mjs', "const PREFILTER_WORDS = ['rm', 'sh'];\n").length, 1);
  assert.equal(outsideDoor(keywords, 'packages/p/rust/src/x.rs', 'include_str!("../../contracts/delete-guard-prefilter.v1.json");\n').length, 1);
  assert.equal(outsideDoor(keywords, 'src/x.mjs', "const GUARD_KEYWORDS = ['xargs', 'clean', '-delete'];\n").length, 1, 'a copy of the list under another name');
  assert.equal(outsideDoor(keywords, 'packages/p/rust/src/x.rs', 'const KW: [&str; 2] = [\"xargs\", \"clean\"];\n').length, 1);
  assert.deepEqual(outsideDoor(keywords, 'src/x.mjs', '// the PREFILTER_WORDS list is data\n'), []);
});

test('door row for a YAML frontmatter fence catches each literal way to open a block and ignores other dashes', () => {
  const job = 'write a YAML frontmatter fence';
  const caught = [
    "fs.writeFileSync(p, '---\\nname: x\\n---\\n');",
    'const t = "---\\r\\nname: x\\r\\n";',
    'let md = `---\nname: x\n---`;',
    "const F = '---';",
    "const lines = ['---', 'a: 1'];",
    "lines.push('---');",
  ];
  for (const source of caught) assert.equal(outsideDoor(job, 'src/x.mjs', `${source}\n`).length, 1, source);
  const passed = [
    'log(`--- ${label} ---`);',
    "const sep = '--- label ---';",
    "const row = '|---|---|';",
    "if (line.startsWith('---')) skip();",
    "if (line.startsWith('--- a/x')) skip();",
    "// '---\\n'",
    'const FENCE = /^---\\r?\\n/;',
  ];
  for (const source of passed) assert.deepEqual(outsideDoor(job, 'src/x.mjs', `${source}\n`), [], source);
  assert.deepEqual(outsideDoor(job, 'packages/p/rust/src/x.rs', 'if rest.starts_with("---") {}\n'), []);
  const rustReader = 'let c = text.strip_prefix("---\\r\\n").or_else(|| text.strip_prefix("---\\n"))?;\n';
  assert.deepEqual(outsideDoor(job, 'packages/p/rust/src/x.rs', rustReader), [], 'a reader that strips the fence');
  assert.equal(outsideDoor(job, 'packages/p/rust/src/x.rs', 'let t = format!("---\\n{body}---\\n");\n').length, 1, 'a Rust writer still fails');
});

test('door row for making, provisioning and removing a checkout catches each call beside the checkout crate and passes the crate, the wiring and comments', () => {
  const job = 'make, provision and remove a checkout';
  const caught = [
    ['src/x.mjs', "createGitWorktree(options).create({ path, branch }, [handle]);\n"],
    ['src/x.mjs', "const port = createGitWorktree(context);\n"],
    ['packages/p/rust/src/x.rs', 'driver.create_worktree(&main, held, &request, &writer, id)?;\n'],
    ['packages/p/rust/src/x.rs', 'driver.remove_worktree(&main, vec![lease], &request)?;\n'],
    ['packages/p/rust/src/x.rs', 'let _ = driver.prune_worktree(&main, vec![], &id);\n'],
    ['apps/fgos/src/wiring/x.rs', 'let made = fgos_checkout::create(&request)?;\n'],
    ['src/x.mjs', "const commands = config.worktreeSetup.commands;\n"],
    ['src/workflow/x.mjs', "createWorktreeCheckoutSync(scope, repoRoot, { path, branch, base }, { inspect });\n"],
  ];
  for (const [file, text] of caught) assert.equal(outsideDoor(job, file, text).length, 1, text);
  const passed = [
    ['src/x.mjs', 'export function createGitWorktree(options, loaderOptions) {}\n'],
    ['src/x.mjs', "import { createGitWorktree } from '../git/worktree.mjs';\n"],
    ['src/x.mjs', '// createGitWorktree(options).create(request)\n'],
    ['src/x.mjs', 'export function createWorktreeCheckoutSync(scope, repoRoot, request) {}\n'],
    ['packages/p/rust/src/x.rs', 'pub fn create_worktree(&self) {}\n'],
    ['packages/p/rust/src/x.rs', '// driver.remove_worktree(&main, vec![], &request)\n'],
  ];
  for (const [file, text] of passed) assert.deepEqual(outsideDoor(job, file, text), [], text);
  const row = doorRow(job);
  const owners = ['packages/execution/checkout/src/work_create.rs', 'apps/fgos/src/wiring/worktree.rs', 'packages/git/node-addon/src/checkout.rs'];
  for (const owner of owners) {
    assert.deepEqual(doorHits(row, owner, 'let made = fgos_checkout::create(&request)?;\ndriver.create_worktree(&main, held, &request, &writer, id)?;\n'), [], owner);
  }
});

// ─── Node files only shrink: a new .mjs in src/ or scripts/ is a Rust file the author owes ────────
// test/node-files-baseline.txt is the plain list of the .mjs files those two trees still carry. It
// only shrinks: a tracked file with no line is red (write Rust, or add the line with its `# reason:`),
// and a line whose file is gone is red until the same change deletes it.

/** The path a baseline line names: the text before its `# reason:` comment, or null for a comment line. */
export function baselinePath(line) {
  const named = line.split('#')[0].trim();
  return named === '' ? null : named;
}

/**
 * `{unlisted, missing}` for `listed` baseline lines against `tracked` files: the tracked files no line
 * names, and the named paths no tracked file answers. Both sorted; a trailing comment is not a path.
 */
export function checkNodeFileList(listed, tracked) {
  const named = new Set(listed.map(baselinePath).filter((file) => file !== null));
  const onDisk = new Set(tracked);
  return {
    unlisted: tracked.filter((file) => !named.has(file)).sort(),
    missing: [...named].filter((file) => !onDisk.has(file)).sort(),
  };
}

/** The tracked `.mjs` files of src/ and scripts/ under `dir`: git's index, never the working tree, so an untracked scratch file never counts. */
function trackedSourceFiles(dir = root) {
  return execFileSync('git', ['ls-files', '-z'], { cwd: dir, encoding: 'utf8' })
    .split('\0')
    .filter((file) => /^(?:src|scripts)\/.*\.mjs$/.test(file));
}

test('node files only shrink: every tracked src/ and scripts/ .mjs file has a line in test/node-files-baseline.txt, and every line still names one', () => {
  const listed = fs.readFileSync(path.join(root, 'test/node-files-baseline.txt'), 'utf8').split('\n');
  const { unlisted, missing } = checkNodeFileList(listed, trackedSourceFiles());
  assert.deepEqual(unlisted, [], `new code is Rust; or add the path with \`# reason:\`:\n${unlisted.join('\n')}`);
  assert.deepEqual(missing, [], `remove the deleted path from the list:\n${missing.join('\n')}`);
});

test('the node-file list guard catches an extra tracked file and a listed path that is gone, reads a trailing reason as no part of the path, and counts only what git tracks', () => {
  const tracked = ['scripts/a.mjs', 'src/keep.mjs'];
  assert.deepEqual(checkNodeFileList(['# the list', 'src/keep.mjs'], tracked), { unlisted: ['scripts/a.mjs'], missing: [] });
  assert.deepEqual(checkNodeFileList(['src/keep.mjs', 'src/gone.mjs'], tracked), {
    unlisted: ['scripts/a.mjs'],
    missing: ['src/gone.mjs'],
  });
  assert.deepEqual(
    checkNodeFileList(['scripts/a.mjs # reason: a fixture generator', 'src/keep.mjs'], tracked),
    { unlisted: [], missing: [] },
  );

  // A scratch .mjs in the working tree never reaches the check: only git's index does.
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-node-files-'));
  fs.mkdirSync(path.join(scratch, 'src'));
  fs.writeFileSync(path.join(scratch, 'src/tracked.mjs'), '');
  fs.writeFileSync(path.join(scratch, 'src/scratch.mjs'), '');
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd: scratch });
  execFileSync('git', ['add', 'src/tracked.mjs'], { cwd: scratch });
  assert.deepEqual(trackedSourceFiles(scratch), ['src/tracked.mjs']);
  assert.deepEqual(checkNodeFileList(['src/tracked.mjs'], trackedSourceFiles(scratch)), { unlisted: [], missing: [] });
});

// ─── Model-driven layering rules, edge readers, coverage, and report-mode measurement ─────────────

/** Resolve the effective value of `layering` for `file` from component defaults and longest-prefix exceptions. */
export function layeringValueForFile(file, layering, components) {
  if (layering.source === 'fromPaths') {
    if (file.startsWith('domains/')) {
      const domain = file.split('/')[1];
      return domain ? `domain:${domain}` : 'domain';
    }
    return 'core';
  }
  const comp = resolveComponentForFile(file, components);
  if (!comp) return null;
  let excVal = null;
  let maxLen = -1;
  for (const exc of comp.exceptions ?? []) {
    if (exc[layering.id] === undefined) continue;
    const hit = exc.path.endsWith('/') ? file.startsWith(exc.path) : file === exc.path;
    if (hit && exc.path.length > maxLen) {
      maxLen = exc.path.length;
      excVal = exc[layering.id];
    }
  }
  return excVal ?? comp[layering.id] ?? null;
}

function portPatternMatches(file, pattern) {
  if (pattern.includes('*')) return globRegex(pattern).test(file);
  return pattern.endsWith('/') ? file.startsWith(pattern) : file === pattern;
}

function isImplementedPort(fromFile, toFile, ports, componentOf) {
  if (!ports?.length || !componentOf) return false;
  const fromComp = componentOf(fromFile);
  if (!fromComp) return false;
  return ports.some((contract) =>
    contract.port
    && Array.isArray(contract.port.implementers)
    && contract.port.implementers.includes(fromComp.id)
    && typeof contract.path === 'string'
    && portPatternMatches(toFile, contract.path));
}

/**
 * Violations of `order-downward`: an edge `[from, to]` is a violation when `to`'s value stands
 * above `from`'s value in `layering.values`, unless `from` implements a port declared at `to`.
 */
export function orderDownward(layering, edges, valueOf, { ports = [], componentOf = null } = {}) {
  const values = layering.values.map((v) => (typeof v === 'string' ? v : v.name));
  const valueRank = new Map(values.map((name, i) => [name, i]));
  const violations = [];
  for (const [from, to] of edges) {
    const fromVal = valueOf(from);
    const toVal = valueOf(to);
    if (fromVal === null || toVal === null) continue;
    if (!valueRank.has(fromVal)) throw new Error(`${from}: ${layering.id} value ${JSON.stringify(fromVal)} is not in the model`);
    if (!valueRank.has(toVal)) throw new Error(`${to}: ${layering.id} value ${JSON.stringify(toVal)} is not in the model`);
    if (valueRank.get(toVal) < valueRank.get(fromVal)) {
      if (isImplementedPort(from, to, ports, componentOf)) continue;
      violations.push({
        layering: layering.id,
        rule: 'order-downward',
        from,
        fromValue: fromVal,
        to,
        toValue: toVal,
        message: `[${layering.id}/order-downward] ${from} (${fromVal}) -> ${to} (${toVal})`,
      });
    }
  }
  return violations;
}

/**
 * Violations of `isolation`: shared (`values[0]`, e.g. `core`) may not depend on an isolated unit
 * (`domain:<name>`), and two different isolated units may not touch each other.
 */
export function isolation(layering, edges, valueOf) {
  const shared = layering.values[0]?.name ?? layering.values[0];
  const violations = [];
  for (const [from, to] of edges) {
    const fromVal = valueOf(from);
    const toVal = valueOf(to);
    if (fromVal === null || toVal === null) continue;
    const fromShared = fromVal === shared;
    const toShared = toVal === shared;
    if ((fromShared && !toShared) || (!fromShared && !toShared && fromVal !== toVal)) {
      violations.push({
        layering: layering.id,
        rule: 'isolation',
        from,
        fromValue: fromVal,
        to,
        toValue: toVal,
        message: `[${layering.id}/isolation] ${from} (${fromVal}) -> ${to} (${toVal})`,
      });
    }
  }
  return violations;
}

/**
 * Violations of `port-wiring` (the port rules of the hexagon model): code at the outer end of the
 * layering (`values`' first value) may reach anywhere; other code may not reach the innermost
 * declared value it must go through a port for (`values`' last value); and code at that last value may reach outside it only through a port contract whose `implementers` names
 * its component.
 */
export function portWiring(layering, edges, valueOf, { ports = [], componentOf = null } = {}) {
  const names = layering.values.map((v) => (typeof v === 'string' ? v : v.name));
  const outer = names[0];
  const inner = names[names.length - 1];
  const violations = [];
  for (const [from, to] of edges) {
    const fromVal = valueOf(from);
    const toVal = valueOf(to);
    if (fromVal === null || toVal === null) continue;
    if (fromVal !== outer && fromVal !== inner && toVal === inner) {
      violations.push({
        layering: layering.id,
        rule: 'port-wiring',
        from,
        fromValue: fromVal,
        to,
        toValue: toVal,
        message: `[${layering.id}/port-wiring] ${from} (${fromVal}) -> ${to} (${toVal})`,
      });
    } else if (fromVal === inner && toVal !== inner && !isImplementedPort(from, to, ports, componentOf)) {
      violations.push({
        layering: layering.id,
        rule: 'port-wiring',
        from,
        fromValue: fromVal,
        to,
        toValue: toVal,
        message: `[${layering.id}/port-wiring] ${from} (${fromVal}) -> ${to} (${toVal})`,
      });
    }
  }
  return violations;
}

const RULE_KIND_CHECKS = {
  'order-downward': orderDownward,
  isolation,
  'port-wiring': portWiring,
};

function extractReexportSpecifiers(source) {
  const code = lexSource(source).code;
  const specs = [];
  for (const m of code.matchAll(/\bexport\b[^;]*?\bfrom\s*(['"])([^'"]+)\1/gms)) {
    specs.push(m[2]);
  }
  return specs;
}

/**
 * Node dependency edges `[from, to]` over `files`, reusing `extractImports` and
 * `resolvedRelativeImports` (static, dynamic `import()`, `require()`, and `export ... from`) plus
 * one-hop re-exports.
 */
export function extractNodeEdges(files, readSource = readRepoSource) {
  const fileSet = new Set(files);
  const reexportsOf = new Map();
  const getReexports = (rel) => {
    if (reexportsOf.has(rel)) return reexportsOf.get(rel);
    const src = readSource(rel);
    const targets = src === null ? [] : resolvedRelativeImports(rel, extractReexportSpecifiers(src));
    reexportsOf.set(rel, targets);
    return targets;
  };
  const seen = new Set();
  const edges = [];
  const add = (from, to) => {
    if (from === to) return;
    if (!fileSet.has(to) && readSource(to) === null) return;
    const key = `${from}\0${to}`;
    if (seen.has(key)) return;
    seen.add(key);
    edges.push([from, to]);
  };
  for (const file of files) {
    const source = readSource(file);
    if (source === null) continue;
    for (const target of resolvedRelativeImports(file, extractImports(source))) {
      add(file, target);
      for (const reexported of getReexports(target)) {
        add(file, reexported);
      }
    }
  }
  return edges;
}

function expandRustUsePaths(body) {
  const results = [];
  const splitTopLevel = (text) => {
    const parts = [];
    let depth = 0;
    let start = 0;
    for (let i = 0; i < text.length; i++) {
      if (text[i] === '{') depth++;
      else if (text[i] === '}') depth--;
      else if (text[i] === ',' && depth === 0) {
        parts.push(text.slice(start, i));
        start = i + 1;
      }
    }
    parts.push(text.slice(start));
    return parts;
  };
  const walk = (prefix, expr) => {
    const trimmed = expr.trim();
    if (!trimmed) return;
    const braceStart = trimmed.indexOf('{');
    if (braceStart >= 0 && trimmed.endsWith('}')) {
      const head = trimmed.slice(0, braceStart).replace(/::\s*$/, '').trim();
      const nextPrefix = head ? (prefix ? `${prefix}::${head}` : head) : prefix;
      for (const item of splitTopLevel(trimmed.slice(braceStart + 1, -1))) walk(nextPrefix, item);
      return;
    }
    const clean = trimmed.split(/\s+as\s+/)[0].trim();
    if (!clean || clean === '*' || clean === 'self') {
      if (prefix) results.push(prefix);
    } else {
      results.push(prefix ? `${prefix}::${clean}` : clean);
    }
  };
  walk('', body);
  return results;
}

/**
 * Rust intra-crate `mod <name>;` and `use crate::...` edges over `.rs` files, blanking comments and
 * `#[cfg(test)]` modules with `lexRust` and `rustTestRanges`.
 */
export function extractRustEdges(files, readSource = readRepoSource, crateDirs = null) {
  const rsSet = new Set(files);
  const fileExists = (f) => rsSet.has(f) || readSource(f) !== null;
  const dirHasFiles = (dir) => {
    const prefix = `${dir}/`;
    for (const f of rsSet) if (f.startsWith(prefix)) return true;
    return fileExists(`${dir}/mod.rs`);
  };
  const inferredCrates = crateDirs ?? [...new Set(
    files
      .map((f) => f.match(/^(.*)\/src\/(?:lib|main)\.rs$/)?.[1] ?? null)
      .filter(Boolean),
  )].sort((a, b) => b.length - a.length);

  const crateOf = (file) => inferredCrates.find((d) => file.startsWith(`${d}/`)) ?? null;
  const resolveMod = (fromFile, modName) => {
    const fromDir = path.posix.dirname(fromFile);
    const stem = path.posix.basename(fromFile, '.rs');
    const candidates = (stem === 'lib' || stem === 'main' || stem === 'mod')
      ? [`${fromDir}/${modName}.rs`, `${fromDir}/${modName}/mod.rs`]
      : [`${fromDir}/${stem}/${modName}.rs`, `${fromDir}/${stem}/${modName}/mod.rs`];
    return candidates.find(fileExists) ?? null;
  };
  const resolveCratePath = (crateDir, segments) => {
    let cur = `${crateDir}/src`;
    for (let i = 0; i < segments.length; i++) {
      const seg = segments[i];
      if (!seg || seg === 'self' || seg === '*') break;
      const asFile = `${cur}/${seg}.rs`;
      const asDir = `${cur}/${seg}`;
      const asMod = `${cur}/${seg}/mod.rs`;
      if (fileExists(asFile)) {
        if (i + 1 < segments.length && dirHasFiles(asDir)) { cur = asDir; continue; }
        return asFile;
      }
      if (fileExists(asMod)) {
        if (i + 1 < segments.length && dirHasFiles(asDir)) { cur = asDir; continue; }
        return asMod;
      }
      if (dirHasFiles(asDir)) { cur = asDir; continue; }
      break;
    }
    return null;
  };

  const seen = new Set();
  const edges = [];
  const add = (from, to) => {
    if (!to || from === to) return;
    const key = `${from}\0${to}`;
    if (seen.has(key)) return;
    seen.add(key);
    edges.push([from, to]);
  };

  for (const file of files) {
    const crateDir = crateOf(file);
    if (!crateDir || !file.startsWith(`${crateDir}/src/`)) continue;
    const source = readSource(file);
    if (source === null) continue;
    const code = doorText(file, source);
    for (const m of code.matchAll(/\bmod\s+([A-Za-z_]\w*)\s*;/g)) {
      add(file, resolveMod(file, m[1]));
    }
    for (const m of code.matchAll(/\buse\s+crate::([^;]+);/gs)) {
      for (const p of expandRustUsePaths(m[1].trim())) {
        add(file, resolveCratePath(crateDir, p.split('::').filter(Boolean)));
      }
    }
  }
  return edges;
}

/**
 * Cargo crate path-dependency edges `[fromEntryFile, toEntryFile]` built from `Cargo.toml` files
 * using `parseCargoPathDependencies`.
 */
export function extractCargoEdges(cargoFiles, readSource = readRepoSource) {
  const dirToEntry = new Map();
  for (const cf of cargoFiles) {
    const dir = path.posix.dirname(cf);
    if (dir === '.') continue;
    const lib = `${dir}/src/lib.rs`;
    const main = `${dir}/src/main.rs`;
    const entry = readSource(lib) !== null ? lib : readSource(main) !== null ? main : cf;
    dirToEntry.set(dir, { cf, entry });
  }
  const seen = new Set();
  const edges = [];
  for (const [dir, { cf, entry }] of dirToEntry) {
    const toml = readSource(cf);
    if (toml === null) continue;
    for (const targetDir of parseCargoPathDependencies(toml, dir)) {
      const target = dirToEntry.get(targetDir);
      if (!target || target.entry === entry) continue;
      const key = `${entry}\0${target.entry}`;
      if (seen.has(key)) continue;
      seen.add(key);
      edges.push([entry, target.entry]);
    }
  }
  return edges;
}

/** Domain-scope coupling edges `[fromFile, normalizedTarget]` reusing `extractDomainCouplings`. */
export function extractDomainScopeEdges(files, domainNames, readSource = readRepoSource) {
  const seen = new Set();
  const edges = [];
  for (const file of files) {
    const source = readSource(file);
    if (source === null) continue;
    for (const raw of extractDomainCouplings(file, source, domainNames)) {
      const normalized = raw.startsWith('.')
        ? path.posix.normalize(path.posix.join(path.posix.dirname(file), raw))
        : raw;
      const key = `${file}\0${normalized}`;
      if (seen.has(key)) continue;
      seen.add(key);
      edges.push([file, normalized]);
    }
  }
  return edges;
}

/** Collect every file under `coverage.roots` excluding `coverage.ignore`. */
export function collectCoveredFiles(coverage, dir = root) {
  const ignore = coverage?.ignore ?? [];
  const files = [];
  for (const rootPrefix of coverage?.roots ?? []) {
    const cleanRoot = rootPrefix.replace(/\/$/, '');
    const full = path.join(dir, cleanRoot);
    if (!fs.existsSync(full)) continue;
    for (const entry of fs.readdirSync(full, { withFileTypes: true, recursive: true })) {
      if (!entry.isFile()) continue;
      const rel = path.relative(dir, path.join(entry.parentPath, entry.name)).split(path.sep).join('/');
      if (ignore.some((ig) => (ig.endsWith('/') ? rel.startsWith(ig) : rel === ig))) continue;
      files.push(rel);
    }
  }
  return [...new Set(files)].sort();
}

/** Verify every file in `files` maps to exactly one component by longest prefix. */
export function checkModelCoverage(files, components) {
  const unowned = [];
  const ambiguous = [];
  for (const file of files) {
    try {
      if (!resolveComponentForFile(file, components)) unowned.push(file);
    } catch (err) {
      ambiguous.push(err.message);
    }
  }
  return { unowned, ambiguous };
}

function applyHexagonRerank(components) {
  const infraIds = new Set(['durable-file', 'process', 'holder-lock', 'git', 'herdr-transport']);
  const domainRowIds = new Set(['domain-components', 'coding-domain', 'group-thinking']);
  return components.map((comp) => {
    const copy = structuredClone(comp);
    if (infraIds.has(copy.id)) copy.hexagon = 'infra';
    if (domainRowIds.has(copy.id)) copy.hexagon = 'use-case';
    return copy;
  });
}

test('layering rule orderDownward catches upward imports, accepts same-value or downward edges, and allows implemented ports', () => {
  const layering = {
    id: 'stack',
    values: [{ name: 'T3-event' }, { name: 'T2-workspace' }, { name: 'T1-identity' }, { name: 'T0-native' }],
  };
  const values = { 'a.mjs': 'T1-identity', 'b.mjs': 'T2-workspace', 'c.mjs': 'T0-native', 'd.mjs': 'T1-identity' };
  const valueOf = (f) => values[f] ?? null;
  assert.deepEqual(
    orderDownward(layering, [['a.mjs', 'b.mjs']], valueOf).map((v) => v.message),
    ['[stack/order-downward] a.mjs (T1-identity) -> b.mjs (T2-workspace)'],
  );
  assert.deepEqual(orderDownward(layering, [['b.mjs', 'a.mjs'], ['a.mjs', 'c.mjs'], ['a.mjs', 'd.mjs']], valueOf), []);
  // Callback port implemented by the lower component is allowed.
  const hexLayering = { id: 'hexagon', values: [{ name: 'entry' }, { name: 'use-case' }, { name: 'domain' }, { name: 'kernel' }, { name: 'infra' }] };
  const comps = [
    { id: 'core', paths: ['src/core/'], hexagon: 'domain' },
    { id: 'adapter', paths: ['src/adapter/'], hexagon: 'infra' },
  ];
  const ports = [{ id: 'p', provider: 'core', path: 'src/core/port.mjs', port: { kind: 'driven', implementers: ['adapter'] } }];
  assert.deepEqual(
    orderDownward(
      hexLayering,
      [['src/adapter/impl.mjs', 'src/core/port.mjs']],
      (f) => layeringValueForFile(f, hexLayering, comps),
      { ports, componentOf: (f) => resolveComponentForFile(f, comps) },
    ),
    [],
  );
});

test('layering rule isolation catches core-to-domain and cross-domain edges, and accepts same-domain or domain-to-core edges', () => {
  const layering = { id: 'domain-scope', source: 'fromPaths', values: [{ name: 'core' }, { name: 'domain' }] };
  const comps = [];
  const valueOf = (f) => layeringValueForFile(f, layering, comps);
  const violations = isolation(
    layering,
    [
      ['src/runner/loop.mjs', 'domains/coding/workflow.yaml'],
      ['domains/marketing/a.mjs', 'domains/coding/b.mjs'],
      ['domains/coding/a.mjs', 'domains/coding/b.mjs'],
      ['domains/coding/a.mjs', 'src/state/store.mjs'],
      ['src/runner/loop.mjs', 'src/state/store.mjs'],
    ],
    valueOf,
  );
  assert.deepEqual(violations.map((v) => v.message), [
    '[domain-scope/isolation] src/runner/loop.mjs (core) -> domains/coding/workflow.yaml (domain:coding)',
    '[domain-scope/isolation] domains/marketing/a.mjs (domain:marketing) -> domains/coding/b.mjs (domain:coding)',
  ]);
});

test('layering rule portWiring catches non-infra-to-infra outside entry and unimplemented infra-to-inner edges, and allows wired adapters and implemented ports', () => {
  const layering = { id: 'hexagon', values: [{ name: 'entry' }, { name: 'use-case' }, { name: 'domain' }, { name: 'kernel' }, { name: 'infra' }] };
  const comps = [
    { id: 'surface', paths: ['src/cli/'], hexagon: 'entry' },
    { id: 'app', paths: ['src/app/'], hexagon: 'use-case' },
    { id: 'core', paths: ['src/core/'], hexagon: 'domain' },
    { id: 'adapter', paths: ['src/adapter/'], hexagon: 'infra' },
    { id: 'other-adapter', paths: ['src/other/'], hexagon: 'infra' },
  ];
  const ports = [{ id: 'driven-port', provider: 'core', path: 'src/core/port.mjs', port: { kind: 'driven', implementers: ['adapter'] } }];
  const valueOf = (f) => layeringValueForFile(f, layering, comps);
  const componentOf = (f) => resolveComponentForFile(f, comps);

  const violations = portWiring(
    layering,
    [
      ['src/app/run.mjs', 'src/adapter/fs.mjs'],
      ['src/core/rule.mjs', 'src/adapter/fs.mjs'],
      ['src/other/fs.mjs', 'src/core/port.mjs'],
      ['src/adapter/fs.mjs', 'src/core/rule.mjs'],
      ['src/adapter/fs.mjs', 'src/core/port.mjs'],
      ['src/cli/main.mjs', 'src/adapter/fs.mjs'],
      ['src/cli/main.mjs', 'src/core/port.mjs'],
      ['src/adapter/fs.mjs', 'src/other/fs.mjs'],
    ],
    valueOf,
    { ports, componentOf },
  );
  assert.deepEqual(violations.map((v) => v.message), [
    '[hexagon/port-wiring] src/app/run.mjs (use-case) -> src/adapter/fs.mjs (infra)',
    '[hexagon/port-wiring] src/core/rule.mjs (domain) -> src/adapter/fs.mjs (infra)',
    '[hexagon/port-wiring] src/other/fs.mjs (infra) -> src/core/port.mjs (domain)',
    '[hexagon/port-wiring] src/adapter/fs.mjs (infra) -> src/core/rule.mjs (domain)',
  ]);
});

test('exceptionLinesNeeded counts one line for a uniformly departing directory, one per file in a mixed directory, and the outermost target for a file with two kinds of violation', () => {
  const layering = { id: 'lay', values: ['a', 'b', 'c'] };
  const comps = [{ id: 'x', paths: ['src/x/'], lay: 'c' }];
  const owned = ['src/x/d1/p.mjs', 'src/x/d1/q.mjs', 'src/x/d2/r.mjs', 'src/x/d2/s.mjs'];
  const v = (from, toValue) => ({ from, toValue });
  const result = exceptionLinesNeeded(
    layering,
    [v('src/x/d1/p.mjs', 'b'), v('src/x/d1/q.mjs', 'b'), v('src/x/d2/r.mjs', 'b'), v('src/x/d2/s.mjs', 'c'), v('src/x/d2/s.mjs', 'a')],
    comps,
    owned,
  );
  // d1 departs uniformly (1 line); d2 is mixed (r -> b, s -> a, 1 line each).
  assert.deepEqual(result, [{ component: 'x', files: 4, lines: 3 }]);
});

test('layering edge readers catch dynamic import(), require(), one-hop re-export, upward Cargo crate dependency, and wrong-rank Rust use', () => {
  // Node imports: dynamic import(), require(), and one-hop re-export.
  const nodeSources = {
    'src/runner/dispatch/a.mjs': "const m = await import('../work-dispatch.mjs');",
    'src/runner/dispatch/b.mjs': "const m = require('../work-dispatch.mjs');",
    'src/runner/dispatch/c.mjs': "import { spawnWorker } from './relay.mjs';",
    'src/runner/dispatch/relay.mjs': "export { spawnWorker } from '../work-dispatch.mjs';",
    'src/runner/work-dispatch.mjs': 'export function spawnWorker() {}',
    'src/runner/dispatch/comment.mjs': "// await import('../work-dispatch.mjs');",
  };
  const readNode = (rel) => nodeSources[rel] ?? null;
  const nodeEdges = extractNodeEdges(Object.keys(nodeSources), readNode);
  assert.ok(nodeEdges.some(([f, t]) => f === 'src/runner/dispatch/a.mjs' && t === 'src/runner/work-dispatch.mjs'));
  assert.ok(nodeEdges.some(([f, t]) => f === 'src/runner/dispatch/b.mjs' && t === 'src/runner/work-dispatch.mjs'));
  assert.ok(nodeEdges.some(([f, t]) => f === 'src/runner/dispatch/c.mjs' && t === 'src/runner/work-dispatch.mjs'));
  assert.ok(!nodeEdges.some(([f]) => f === 'src/runner/dispatch/comment.mjs'));

  // Cargo.toml upward crate dependency for stack.
  const cargoSources = {
    'packages/low/rust/Cargo.toml': '[package]\nname = "low"\n[dependencies]\nhigh = { path = "../../high/rust" }\n',
    'packages/low/rust/src/lib.rs': 'pub fn low() {}\n',
    'packages/high/rust/Cargo.toml': '[package]\nname = "high"\n',
    'packages/high/rust/src/lib.rs': 'pub fn high() {}\n',
  };
  const cargoEdges = extractCargoEdges(
    ['packages/low/rust/Cargo.toml', 'packages/high/rust/Cargo.toml'],
    (rel) => cargoSources[rel] ?? null,
  );
  const stackLayering = { id: 'stack', values: [{ name: 'T2-workspace' }, { name: 'T1-identity' }] };
  const stackComps = [
    { id: 'low', paths: ['packages/low/'], stack: 'T1-identity' },
    { id: 'high', paths: ['packages/high/'], stack: 'T2-workspace' },
  ];
  assert.deepEqual(
    orderDownward(stackLayering, cargoEdges, (f) => layeringValueForFile(f, stackLayering, stackComps)).map((v) => v.message),
    ['[stack/order-downward] packages/low/rust/src/lib.rs (T1-identity) -> packages/high/rust/src/lib.rs (T2-workspace)'],
  );

  // Rust intra-crate `use crate::...` / `mod` wrong-rank dependency for hexagon, ignoring comments and #[cfg(test)].
  const rustSources = {
    'packages/demo/rust/src/lib.rs': 'pub mod core;\npub mod adapter;\n// pub mod ignored;\n',
    'packages/demo/rust/src/core.rs': 'use crate::adapter::Adapter;\n#[cfg(test)]\nmod tests { use crate::fixture::Helper; }\n',
    'packages/demo/rust/src/adapter.rs': 'use crate::core::Rule;\n',
    'packages/demo/rust/src/ignored.rs': 'pub fn x() {}\n',
    'packages/demo/rust/src/fixture.rs': 'pub struct Helper;\n',
  };
  const rustEdges = extractRustEdges(
    Object.keys(rustSources),
    (rel) => rustSources[rel] ?? null,
    ['packages/demo/rust'],
  );
  assert.ok(!rustEdges.some(([, t]) => t.endsWith('ignored.rs')));
  assert.ok(!rustEdges.some(([, t]) => t.endsWith('fixture.rs')), 'a use made only by #[cfg(test)] code is not an edge');
  const hexLayering = { id: 'hexagon', values: [{ name: 'entry' }, { name: 'use-case' }, { name: 'domain' }, { name: 'kernel' }, { name: 'infra' }] };
  const hexComps = [
    {
      id: 'demo',
      paths: ['packages/demo/'],
      hexagon: 'kernel',
      exceptions: [{ path: 'packages/demo/rust/src/adapter.rs', hexagon: 'infra', reason: 'adapter' }],
    },
  ];
  const hexVal = (f) => layeringValueForFile(f, hexLayering, hexComps);
  const hexOrder = orderDownward(hexLayering, rustEdges, hexVal);
  const hexPort = portWiring(hexLayering, rustEdges, hexVal, { componentOf: (f) => resolveComponentForFile(f, hexComps) });
  assert.ok(hexOrder.some((v) => v.from.endsWith('adapter.rs') && v.to.endsWith('core.rs')));
  assert.ok(hexPort.some((v) => v.from.endsWith('core.rs') && v.to.endsWith('adapter.rs')));
});

test('model coverage check catches unowned files and duplicate longest prefixes, and respects ignored paths', () => {
  const comps = [
    { id: 'a', paths: ['src/a/'] },
    { id: 'b', paths: ['src/a/'] },
    { id: 'c', paths: ['src/c/'] },
  ];
  const coverage = checkModelCoverage(['src/c/ok.rs', 'src/d/orphan.rs', 'src/a/dup.mjs'], comps);
  assert.deepEqual(coverage.unowned, ['src/d/orphan.rs']);
  assert.equal(coverage.ambiguous.length, 1);
  assert.match(coverage.ambiguous[0], /Multiple components claiming same longest prefix/);

  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-coverage-'));
  try {
    fs.mkdirSync(path.join(tmp, 'packages/pkg/src'), { recursive: true });
    fs.mkdirSync(path.join(tmp, 'packages/pkg/fixtures'), { recursive: true });
    fs.writeFileSync(path.join(tmp, 'packages/pkg/src/lib.rs'), '');
    fs.writeFileSync(path.join(tmp, 'packages/pkg/fixtures/sample.json'), '{}');
    assert.deepEqual(
      collectCoveredFiles({ roots: ['packages/'], ignore: ['packages/pkg/fixtures/'] }, tmp),
      ['packages/pkg/src/lib.rs'],
    );
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

// ─── Report-mode measurement over the real repository ──────────────────────────────────────────────

const reportState = {
  layeringResults: [],
  coverageResult: null,
};

function realTreeInputs() {
  const coveredFiles = collectCoveredFiles(manifest.coverage, root);
  const jsFiles = coveredFiles.filter((f) => /\.(?:mjs|js|cjs)$/.test(f));
  const rsFiles = coveredFiles.filter((f) => f.endsWith('.rs'));
  const cargoFiles = coveredFiles.filter((f) => path.posix.basename(f) === 'Cargo.toml');
  const crateDirs = cargoFiles.map((f) => path.posix.dirname(f)).filter((d) => d !== '.').sort((a, b) => b.length - a.length);
  const coreJsFiles = mjsFilesUnder('core');
  const domainScopeJsFiles = [...new Set([...jsFiles, ...coreJsFiles])].sort();

  const nodeEdges = extractNodeEdges(jsFiles, readRepoSource);
  const rustEdges = extractRustEdges(rsFiles, readRepoSource, crateDirs);
  const cargoEdges = extractCargoEdges(cargoFiles, readRepoSource);
  const domainScopeEdges = extractDomainScopeEdges(domainScopeJsFiles, manifest.domains, readRepoSource);
  return { coveredFiles, jsFiles, rsFiles, cargoFiles, nodeEdges, rustEdges, cargoEdges, domainScopeEdges };
}

let cachedRealInputs = null;
const getRealInputs = () => (cachedRealInputs ??= realTreeInputs());

function countByComponent(violations, components) {
  const counts = new Map();
  for (const v of violations) {
    const comp = resolveComponentForFile(v.from, components);
    const key = comp ? comp.id : '(unowned)';
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return [...counts.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
}

/**
 * Exception lines needed to clear `violations` of `layering`, per component. Each violating source
 * file must depart to the value that clears its edges (the outermost value among its targets for an
 * upward edge, the inner value for a wired-through-infra edge). Per component, a directory whose
 * every owned file departs to the same value needs one line; otherwise each file needs its own.
 */
export function exceptionLinesNeeded(layering, violations, components, ownedFiles) {
  const names = layering.values.map((v) => (typeof v === 'string' ? v : v.name));
  const rank = new Map(names.map((n, i) => [n, i]));
  const needed = new Map();
  for (const v of violations) {
    const want = v.toValue;
    const prev = needed.get(v.from);
    if (prev === undefined || rank.get(want) < rank.get(prev)) needed.set(v.from, want);
  }
  const byComponent = new Map();
  for (const file of ownedFiles) {
    const comp = resolveComponentForFile(file, components);
    if (!comp) continue;
    if (!byComponent.has(comp.id)) byComponent.set(comp.id, []);
    byComponent.get(comp.id).push(file);
  }
  const result = [];
  for (const [id, files] of byComponent) {
    const departing = files.filter((f) => needed.has(f));
    if (departing.length === 0) continue;
    const covered = new Set();
    let lines = 0;
    const dirsOf = (f) => {
      const parts = f.split('/').slice(0, -1);
      return parts.map((_, i) => `${parts.slice(0, i + 1).join('/')}/`);
    };
    for (const file of departing) {
      if (covered.has(file)) continue;
      const dir = dirsOf(file).find((d) => {
        const under = files.filter((f) => f.startsWith(d));
        return under.length > 1 && under.every((f) => needed.get(f) === needed.get(file));
      });
      if (dir) files.filter((f) => f.startsWith(dir)).forEach((f) => covered.add(f));
      else covered.add(file);
      lines += 1;
    }
    result.push({ component: id, files: departing.length, lines });
  }
  return result.sort((a, b) => b.lines - a.lines || a.component.localeCompare(b.component));
}

function buildLayeringMeasurementReport(state, components) {
  const inputs = getRealInputs();
  const lines = [
    'Refresh: `FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`',
    '',
    '# Layering and Coverage Measurement Report',
    '',
    'Report-mode measurement on the real repository tree. Counts come from the model-driven rule-kind functions (`orderDownward`, `isolation`, `portWiring`) and model coverage (`coverage.roots` minus `coverage.ignore`).',
    '',
    '## Summary by layering and rule',
    '',
    '| Layering | Rule kind | Variant | Violations | Unique source files |',
    '|---|---|---|---:|---:|',
  ];

  for (const entry of state.layeringResults) {
    const uniqueFrom = new Set(entry.violations.map((v) => v.from)).size;
    lines.push(`| \`${entry.layering}\` | \`${entry.rule}\` | ${entry.variant} | ${entry.violations.length} | ${uniqueFrom} |`);
  }

  const hexAfterOrder = state.layeringResults.find((e) => e.layering === 'hexagon' && e.rule === 'order-downward' && e.variant === 'after re-rank')?.violations ?? [];
  const hexAfterPort = state.layeringResults.find((e) => e.layering === 'hexagon' && e.rule === 'port-wiring' && e.variant === 'after re-rank')?.violations ?? [];
  const hexLayering = manifest.layeringDefs.find((l) => l.id === 'hexagon');
  const hexOwned = inputs.coveredFiles.filter((f) => resolveComponentForFile(f, components));
  const hexViolations = [...hexAfterOrder, ...hexAfterPort];
  const perComponent = exceptionLinesNeeded(hexLayering, hexViolations, components, hexOwned);
  const totalFiles = perComponent.reduce((s, r) => s + r.files, 0);
  const totalLines = perComponent.reduce((s, r) => s + r.lines, 0);

  lines.push('');
  lines.push('## Stop rule assessment (`hexagon` after re-rank)');
  lines.push('');
  lines.push('- **Threshold:** 150 new `exceptions` lines');
  lines.push(`- **Violating edges (after re-rank):** ${hexViolations.length} (${hexAfterOrder.length} \`order-downward\` + ${hexAfterPort.length} \`port-wiring\`)`);
  lines.push(`- **Files that must depart:** ${totalFiles}; **exception lines needed (lower-bound estimate):** ${totalLines} (a directory whose every owned file departs to the same value counts one line, otherwise one line per file)`);
  lines.push(`- **Lines after re-rank exceed 150:** **${totalLines > 150 ? 'YES, stop rule triggered' : 'NO, stop rule clear'}**`);
  lines.push('');
  if (perComponent.length > 0) {
    lines.push('| Component | Files departing | Exception lines |');
    lines.push('|---|---:|---:|');
    for (const r of perComponent) lines.push(`| \`${r.component}\` | ${r.files} | ${r.lines} |`);
    lines.push('');
  }

  if (state.coverageResult) {
    const { total, unowned, ambiguous } = state.coverageResult;
    const unownedByDir = new Map();
    for (const f of unowned) {
      const dirKey = f.split('/').slice(0, 3).join('/');
      unownedByDir.set(dirKey, (unownedByDir.get(dirKey) ?? 0) + 1);
    }
    lines.push('## Model coverage');
    lines.push('');
    lines.push(`- Covered-tree files scanned: ${total} (${inputs.jsFiles.length} JS/MJS, ${inputs.rsFiles.length} Rust, ${inputs.cargoFiles.length} \`Cargo.toml\`)`);
    lines.push(`- Unowned files: ${unowned.length}`);
    lines.push(`- Ambiguous prefix collisions: ${ambiguous.length}`);
    lines.push('');
    if (unownedByDir.size > 0) {
      lines.push('| Directory prefix | Unowned files |');
      lines.push('|---|---:|');
      for (const [dirKey, count] of [...unownedByDir.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
        lines.push(`| \`${dirKey}\` | ${count} |`);
      }
      lines.push('');
    }
  }

  lines.push('## Counts by component');
  lines.push('');
  for (const entry of state.layeringResults) {
    lines.push(`### \`${entry.layering}\` — \`${entry.rule}\` (${entry.variant}: ${entry.violations.length})`);
    lines.push('');
    if (entry.violations.length === 0) {
      lines.push('No violations.');
      lines.push('');
      continue;
    }
    lines.push('| Component | Violations |');
    lines.push('|---|---:|');
    for (const [compId, count] of countByComponent(entry.violations, components)) {
      lines.push(`| \`${compId}\` | ${count} |`);
    }
    lines.push('');
    lines.push('<details>');
    lines.push(`<summary>Violation list (${entry.violations.length})</summary>`);
    lines.push('');
    for (const v of entry.violations) {
      lines.push(`- \`${v.from}\` (${v.fromValue}) -> \`${v.to}\` (${v.toValue})`);
    }
    lines.push('');
    lines.push('</details>');
    lines.push('');
  }

  return `${lines.join('\n')}\n`;
}

for (const layering of manifest.layeringDefs) {
  for (const rule of layering.rules) {
    test(`layering report: ${layering.id} ${rule} measures the real tree`, () => {
      const checkFn = RULE_KIND_CHECKS[rule];
      assert.ok(checkFn, `Unknown rule kind: ${rule}`);
      const inputs = getRealInputs();
      // Node imports, Rust uses and Cargo crate dependencies (crate entry file -> owning component -> value).
      const edges = layering.id === 'domain-scope'
        ? inputs.domainScopeEdges
        : [...inputs.nodeEdges, ...inputs.rustEdges, ...inputs.cargoEdges];

      const runVariant = (comps, variant) => {
        const valueOf = (file) => layeringValueForFile(file, layering, comps);
        const componentOf = (file) => resolveComponentForFile(file, comps);
        const violations = checkFn(layering, edges, valueOf, { ports: manifest.contracts, componentOf });
        assert.ok(Array.isArray(violations));
        reportState.layeringResults.push({ layering: layering.id, rule, variant, violations });
      };

      runVariant(manifest.components, 'as declared');
      if (layering.id === 'hexagon') {
        runVariant(applyHexagonRerank(manifest.components), 'after re-rank');
      }
    });
  }
}

test('layering report: model coverage measures all files under coverage roots', () => {
  const inputs = getRealInputs();
  const { unowned, ambiguous } = checkModelCoverage(inputs.coveredFiles, manifest.components);
  assert.ok(Array.isArray(unowned) && Array.isArray(ambiguous));
  reportState.coverageResult = { total: inputs.coveredFiles.length, unowned, ambiguous };
});

// The report is written only on request: FGOS_LAYERING_REPORT names the output path.
after(() => {
  const target = process.env.FGOS_LAYERING_REPORT;
  if (!target) return;
  const expectedPairs = manifest.layeringDefs.reduce(
    (sum, l) => sum + l.rules.length * (l.id === 'hexagon' ? 2 : 1),
    0,
  );
  if (reportState.layeringResults.length !== expectedPairs || !reportState.coverageResult) return;
  const out = path.resolve(root, target);
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, buildLayeringMeasurementReport(reportState, manifest.components), 'utf8');
});
