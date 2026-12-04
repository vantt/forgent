#!/usr/bin/env node
// check-decision-citation-drift.mjs -- detects citation-format defects
// across backlog, retained specs, recursive platform specs/decisions, and
// --skills-dir roots (recursive, *.md) (tsk-37i D3): a bare ADR<n>/RUL<n>
// id with no one-line gloss immediately after it, or a D-local id (D<n>)
// cited anywhere outside its own CONTEXT.md at all (decision 0017 -- a
// D-local id is never cited outside its home, gloss or not; the only
// correct fix is inlining the content and deleting the id). A bare 4-digit
// id with no `ADR`/`RUL`/`D` prefix is not detected.
// The dead-framing family (a citation of a superseded decision) was retired
// on 2026-11-22: it read `superseded_by` from docs/decisions/NNNN-*.md
// frontmatter, a corpus retired by tsk-1lv-4, so it could never fire.
// Decisions in force come from the documentation area's pkm view instead.
// Detection only -- flags, never fixes. Ratchets against a checked-in
// baseline (tsk-37i D4/D8): --write-baseline snapshots every current
// finding of every kind; a bare run only fails on a finding NOT already
// in the baseline.
//
// tsk-1lv-1 additive exports (below `runCli`): the write-time sweep
// `fgos decision --relation supersedes:<id>` runs widens this file's own
// citation scan from backlog.md+platform specs/decisions only to
// docs/**+src/**+plugins/**, for an arbitrary relation id — see
// `collectWideSourceFiles`/`findWideCitationFindings`, which now live in
// src/state/retrospective-doors.mjs (their only callers are state-layer).

import fs from 'node:fs';
import path from 'node:path';
import { isMainModule } from './lib/is-main-module.mjs';
import { ownedFileSet } from './lib/git-ports.mjs';
import { ensureAddonForScript } from './lib/git-addon-stage.mjs';

const DEFAULT_BASELINE_PATH =
  'scripts/check-decision-citation-drift.baseline.json';
const CITATION_RE =
  /\b(ADR|RUL|D)(\d{1,4})\b(\s*(\([^)]*\)))?/g;

const ROLE_FIELD_LINE = /^\s*(?:\[[a-z_]+:: [^\]]*\]\s*)+$/;
const OWN_ID_HEADING = /^#{1,6}[ \t]+(?:D-)?(?:ADR|RUL)\d{1,4}\b/;

// Pure: does a parenthetical (including its own parens, e.g. "(D2, D4)")
// hold a real one-line gloss, or just a short list of other citation
// tokens / punctuation that is not itself a gloss?
export function isGlossed(parenWithBraces) {
  if (!parenWithBraces) return false;
  const inner = parenWithBraces.slice(1, -1).trim();
  if (inner.length === 0) return false;
  if (/^[A-Za-z0-9,/\-\s]{0,15}$/.test(inner)) return false;
  return true;
}

export function findCitationFormatFindings(sourceFiles) {
  const findings = [];
  for (const { file, lines } of sourceFiles) {
    const isOwnContext = file.endsWith('/CONTEXT.md') ||
      file === 'CONTEXT.md';
    let inFence = false;
    lines.forEach((line, idx) => {
      if (/^\s*```/.test(line)) {
        inFence = !inFence;
        return;
      }
      if (inFence) return;
      // A role-field line (`[valid_from:: …] [replaces:: D-ADR0061]`, projected by `fgos decision-index`) is data
      // for pkm, not prose: a gloss would break its format.
      if (ROLE_FIELD_LINE.test(line)) return;
      // A heading that leads with its own decision id names that decision; it cites nothing. Only that leading
      // id is skipped: another id later in the heading is still a citation.
      const ownIdEnd = OWN_ID_HEADING.exec(line)?.[0].length ?? -1;

      const ln = idx + 1;
      CITATION_RE.lastIndex = 0;
      let m;
      while ((m = CITATION_RE.exec(line)) !== null) {
        if (m.index + m[1].length + m[2].length === ownIdEnd) continue;
        const kind = m[1];
        const num = m[2];
        const paren = m[4];

        if (kind === 'D') {
          if (!isOwnContext) {
            findings.push({
              kind: 'd-local-outside-home',
              file,
              line: ln,
              text: line.trim(),
              id: `D${num}`,
              message:
                `${file}:${ln}: cites D-local id D${num} ` +
                'outside its own CONTEXT.md (decision 0017 -- ' +
                'inline the content, delete the id)',
            });
          }
          continue;
        }

        if (!isGlossed(paren)) {
          findings.push({
            kind: 'bare-citation',
            file,
            line: ln,
            text: line.trim(),
            id: `${kind}${num}`,
            message:
              `${file}:${ln}: cites ${kind}${num} with no gloss ` +
              '-- self-contained citation must be ' +
              '"<ID> (<one-line gloss>)"',
          });
        }
      }
    });
  }
  return findings;
}

// Content-keyed (not line-keyed, tsk-3x8 F1): a line inserted or deleted
// earlier in the file shifts every later `line` number, which would make
// an already-baselined finding look "new" under a line-keyed baseline
// (the mechanism check-decision-codes.mjs's own content-keyed baseline
// already avoids). `id` stays in the key alongside `text` because one
// line can carry more than one citation finding (e.g. two ids cited on
// the same line) -- `text` alone would collapse those into one entry.
function findingKey(f) {
  return `${f.kind}:${f.id}:${f.text}`;
}

// Occurrence-count consumption (tsk-6at), not membership: a file can
// legitimately carry two or more findings whose kind/id/text are all
// identical (a repeated citation phrase, a templated table row). Baseline
// membership alone (`.includes`) would treat every such repeat as
// "already known" forever, silently missing a genuinely new Nth
// occurrence once at least one had ever been baselined. Consuming one
// baseline occurrence per matching finding restores the per-occurrence
// accounting the old line-keyed formula got for free.
export function findNewFindings(findings, baseline) {
  // Object.create(null) (tsk-1pf): a plain `{}` literal would let a
  // source file path literally equal to "__proto__" return
  // Object.prototype itself from `remaining[f.file]` below (truthy, not
  // undefined), which then throws on `.get()`/`.set()`.
  const remaining = Object.create(null);
  for (const [file, keys] of Object.entries(baseline)) {
    const counts = new Map();
    for (const key of keys) {
      counts.set(key, (counts.get(key) || 0) + 1);
    }
    remaining[file] = counts;
  }
  return findings.filter((f) => {
    const counts = remaining[f.file];
    if (!counts) return true;
    const key = findingKey(f);
    const left = counts.get(key) || 0;
    if (left > 0) {
      counts.set(key, left - 1);
      return false;
    }
    return true;
  });
}

export function baselineFromFindings(findings) {
  // Object.create(null) (tsk-1pf): same __proto__ guard as findNewFindings
  // above -- `baseline[f.file] = []` on a plain `{}` would reassign the
  // prototype instead of creating a normal property.
  const baseline = Object.create(null);
  for (const f of findings) {
    if (!baseline[f.file]) baseline[f.file] = [];
    baseline[f.file].push(findingKey(f));
  }
  return baseline;
}

function collectMarkdownFiles(dir) {
  const results = [];
  if (!fs.existsSync(dir)) return results;
  function walk(current) {
    for (const entry of fs.readdirSync(current, {
      withFileTypes: true,
    })) {
      const full = path.join(current, entry.name);
      if (entry.isDirectory()) {
        walk(full);
      } else if (
        entry.isFile() &&
        entry.name.endsWith('.md')
      ) {
        results.push(full);
      }
    }
  }
  walk(dir);
  return results;
}

function loadSourceFiles(
  backlogPath,
  specsDir,
  skillsDirs,
  cwd,
) {
  const sources = [];
  if (fs.existsSync(backlogPath)) {
    const backlogFiles = fs.statSync(backlogPath).isDirectory()
      ? collectMarkdownFiles(backlogPath).sort()
      : [backlogPath];
    for (const full of backlogFiles) {
      sources.push({
        file: path.relative(cwd, full).replaceAll('\\', '/'),
        lines: fs.readFileSync(full, 'utf8').split('\n'),
      });
    }
  }
  // Read set under the platform root: area specs, decision narratives and the
  // platform foundations; retired history trees are never scanned.
  for (const full of collectMarkdownFiles(specsDir)) {
    const rel = `/${path.relative(specsDir, full).replaceAll('\\', '/')}`;
    if (rel.split('/').includes('history')) continue;
    if (!(rel.endsWith('/spec.md') || rel.includes('/decisions/') ||
          rel === '/platform-foundations.md')) continue;
    const file = path.relative(cwd, full).replaceAll('\\', '/');
    sources.push({ file, lines: fs.readFileSync(full, 'utf8').split('\n') });
  }
  // Files git ignores belong to another tool (installed skill kits), not to this repository.
  const owned = ownedFileSet(cwd);
  const isOwned = (full) => !owned || owned.has(path.relative(cwd, full).replaceAll('\\', '/'));
  for (const dir of skillsDirs) {
    for (const full of collectMarkdownFiles(dir).filter(isOwned)) {
      sources.push({
        file: path.relative(cwd, full).replaceAll('\\', '/'),
        lines: fs.readFileSync(full, 'utf8').split('\n'),
      });
    }
  }
  return sources;
}

function loadBaseline(baselinePath) {
  if (!fs.existsSync(baselinePath)) return Object.create(null);
  return JSON.parse(fs.readFileSync(baselinePath, 'utf8'));
}

function parseArgs(argv) {
  const backlogIdx = argv.indexOf('--backlog');
  const specsIdx = argv.indexOf('--specs-dir');
  const baselineIdx = argv.indexOf('--baseline');
  const skillsDirs = [];
  argv.forEach((a, i) => {
    if (a === '--skills-dir') skillsDirs.push(argv[i + 1]);
  });
  return {
    backlogPath:
      backlogIdx >= 0
        ? argv[backlogIdx + 1]
        : 'plans/backlog',
    specsDir:
      specsIdx >= 0 ? argv[specsIdx + 1] : 'docs/platform',
    skillsDirs,
    baselinePath:
      baselineIdx >= 0
        ? argv[baselineIdx + 1]
        : DEFAULT_BASELINE_PATH,
    writeBaseline: argv.includes('--write-baseline'),
  };
}

export function runCli(argv, cwd, log = console.log) {
  const {
    backlogPath,
    specsDir,
    skillsDirs,
    baselinePath,
    writeBaseline,
  } = parseArgs(argv);
  const sourceFiles = loadSourceFiles(
    path.resolve(cwd, backlogPath),
    path.resolve(cwd, specsDir),
    skillsDirs.map((d) => path.resolve(cwd, d)),
    cwd,
  );
  const findings = findCitationFormatFindings(
    sourceFiles,
  );
  const resolvedBaselinePath = path.resolve(
    cwd,
    baselinePath,
  );

  if (writeBaseline) {
    const baseline = baselineFromFindings(findings);
    fs.writeFileSync(
      resolvedBaselinePath,
      JSON.stringify(baseline, null, 2) + '\n',
    );
    log(
      `check-decision-citation-drift: wrote baseline with ` +
        `${findings.length} known finding(s) across ` +
        `${Object.keys(baseline).length} file(s).`,
    );
    return 0;
  }

  if (findings.length === 0) {
    log(
      'check-decision-citation-drift: no findings.',
    );
    return 0;
  }

  const baseline = loadBaseline(resolvedBaselinePath);
  const newFindings = findNewFindings(findings, baseline);

  if (newFindings.length === 0) {
    log(
      `check-decision-citation-drift: no new findings ` +
        `(${findings.length} baselined).`,
    );
    return 0;
  }
  log(
    `check-decision-citation-drift: ` +
      `${newFindings.length} finding(s):`,
  );
  for (const f of newFindings) {
    log(`  - ${f.message}`);
  }
  return 1;
}

if (isMainModule(import.meta.url)) {
  // Staged here, never at module scope: bin/fgos.mjs imports this file and must not build Rust on every start.
  ensureAddonForScript();
  process.exitCode = runCli(process.argv.slice(2), process.cwd());
}
