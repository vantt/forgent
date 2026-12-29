#!/usr/bin/env node
/**
 * Aggregate `<dataDir>/binaries.json` and `<dataDir>/results.jsonl` into
 * `reports/tracing/result.md` and `reports/tracing/result.json`.
 * Refuses, naming what is missing, while any measurement is absent.
 * Supports `--check` to verify every binary in binaries.json appears once in result.md.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  ROUNDS,
  defaultDataDir,
  readCargoMetadata,
  readResultsJsonl,
  resolveExecutableIfExists,
  sha256File,
} from './common.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

function parseArgs(argv) {
  const opts = {
    cwd: process.cwd(),
    dataDir: null,
    binariesPath: null,
    resultsPath: null,
    outMd: path.join(__dirname, 'result.md'),
    outJson: path.join(__dirname, 'result.json'),
    check: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--cwd') opts.cwd = path.resolve(argv[++i]);
    else if (a === '--data-dir') opts.dataDir = path.resolve(argv[++i]);
    else if (a === '--binaries') opts.binariesPath = path.resolve(argv[++i]);
    else if (a === '--results') opts.resultsPath = path.resolve(argv[++i]);
    else if (a === '--out-md') opts.outMd = path.resolve(argv[++i]);
    else if (a === '--out-json') opts.outJson = path.resolve(argv[++i]);
    else if (a === '--check') opts.check = true;
    else if (a === '--help' || a === '-h') {
      console.log(
        'Usage: summarize.mjs [--cwd dir] [--data-dir dir] [--binaries binaries.json] [--results results.jsonl] [--out-md result.md] [--out-json result.json] [--check]'
      );
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${a}`);
    }
  }
  return opts;
}

function avg(a, b) {
  return (a + b) / 2;
}

function formatSec(ms) {
  return (ms / 1000).toFixed(2);
}

function formatRunPair(r1, r2) {
  const fmt = (r) => (r.timedOut ? 'timeout' : formatSec(r.wallMs));
  return `${fmt(r1)} / ${fmt(r2)}`;
}

function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

function sameSortedSet(a, b) {
  const sa = [...new Set(a)].sort();
  const sb = [...new Set(b)].sort();
  if (sa.length !== sb.length) return false;
  return sa.every((v, i) => v === sb[i]);
}

function resolvePaths(opts) {
  let dataDir = opts.dataDir;
  if (!dataDir && (!opts.binariesPath || (!opts.check && !opts.resultsPath))) {
    const metadata = readCargoMetadata(opts.cwd);
    dataDir = defaultDataDir(metadata.target_directory);
  }
  return {
    dataDir,
    binariesPath: opts.binariesPath ?? path.join(dataDir, 'binaries.json'),
    resultsPath: opts.resultsPath ?? (dataDir ? path.join(dataDir, 'results.jsonl') : null),
  };
}

function checkOutputs(manifest, outMd, outJson) {
  if (!fs.existsSync(outMd)) {
    throw new Error(`Missing output markdown: ${outMd}`);
  }
  if (!fs.existsSync(outJson)) {
    throw new Error(`Missing output JSON: ${outJson}`);
  }

  const md = fs.readFileSync(outMd, 'utf8');
  const lines = md.split('\n');
  const tableHeaderIdx = lines.findIndex((l) => l.trim() === '## Per-binary measurements');
  if (tableHeaderIdx === -1) {
    throw new Error(`Missing '## Per-binary measurements' section in ${outMd}`);
  }

  const counts = new Map();
  for (let i = tableHeaderIdx + 1; i < lines.length; i += 1) {
    const line = lines[i].trim();
    if (line.startsWith('## ')) break;
    if (!line.startsWith('| `')) continue;
    const cols = line
      .split('|')
      .slice(1, -1)
      .map((c) => c.trim());
    if (cols.length < 9) {
      throw new Error(`Malformed table row in ${outMd}: ${line}`);
    }
    const idMatch = cols[0].match(/^`(.+)`$/);
    if (!idMatch) {
      throw new Error(`Invalid binary cell in ${outMd}: ${cols[0]}`);
    }
    const id = idMatch[1];
    if (!cols[1] || !cols[2] || !cols[8]) {
      throw new Error(`Missing time or decision in ${outMd} for ${id}`);
    }
    counts.set(id, (counts.get(id) ?? 0) + 1);
  }

  const expectedIds = manifest.binaries.map((b) => b.id);
  const missing = expectedIds.filter((id) => (counts.get(id) ?? 0) === 0);
  const duplicated = [...counts.entries()].filter(([, n]) => n > 1).map(([id, n]) => `${id} (${n}x)`);
  const extra = [...counts.keys()].filter((id) => !expectedIds.includes(id));

  if (missing.length > 0 || duplicated.length > 0 || extra.length > 0) {
    const parts = [];
    if (missing.length > 0) parts.push(`missing(${missing.length}): ${missing.slice(0, 10).join(', ')}`);
    if (duplicated.length > 0) parts.push(`duplicate(${duplicated.length}): ${duplicated.slice(0, 10).join(', ')}`);
    if (extra.length > 0) parts.push(`unexpected(${extra.length}): ${extra.slice(0, 10).join(', ')}`);
    throw new Error(`result.md check failed: ${parts.join('; ')}`);
  }

  const jsonData = JSON.parse(fs.readFileSync(outJson, 'utf8'));
  if (!Array.isArray(jsonData.rows) || jsonData.rows.length !== expectedIds.length) {
    throw new Error(
      `result.json row count mismatch: expected ${expectedIds.length}, got ${jsonData.rows?.length}`
    );
  }

  console.log(`Check passed: ${expectedIds.length} binaries present once each in ${outMd} and ${outJson}.`);
}

function summarize(manifest, resultsPath, outMd, outJson, dataDir = null) {
  if (!fs.existsSync(resultsPath)) {
    throw new Error(`Missing results file: ${resultsPath}`);
  }
  const { records, hadTornLastLine } = readResultsJsonl(resultsPath, { repairTornLastLine: false });
  if (hadTornLastLine) {
    console.warn(`warning: ignoring torn last line in ${resultsPath}`);
  }

  // Index latest record per (id, round, binaryHash) and track observed hashes per id
  const byIdRoundHash = new Map();
  const latestHashById = new Map();
  const hashesSeenById = new Map();
  for (const rec of records) {
    byIdRoundHash.set(`${rec.id}\0${rec.round}\0${rec.binaryHash}`, rec);
    latestHashById.set(rec.id, rec.binaryHash);
    let seen = hashesSeenById.get(rec.id);
    if (!seen) {
      seen = new Set();
      hashesSeenById.set(rec.id, seen);
    }
    seen.add(rec.binaryHash);
  }

  const effectiveTargetDir = manifest.targetDir ?? (dataDir ? path.dirname(dataDir) : null);
  const missing = [];
  const roundsById = new Map();

  for (const expected of manifest.binaries) {
    const exe = resolveExecutableIfExists(expected, effectiveTargetDir);
    let targetHash = null;
    if (exe) {
      targetHash = sha256File(exe);
    } else if (expected.contentHash) {
      const latestHash = latestHashById.get(expected.id);
      const seen = hashesSeenById.get(expected.id);
      if (latestHash && latestHash !== expected.contentHash && seen?.has(expected.contentHash)) {
        targetHash = latestHash;
      } else {
        targetHash = expected.contentHash;
      }
    } else {
      targetHash = latestHashById.get(expected.id) ?? null;
    }

    const rounds = {};
    for (const r of ROUNDS) {
      const rec = targetHash ? byIdRoundHash.get(`${expected.id}\0${r.name}\0${targetHash}`) : undefined;
      if (!rec) {
        missing.push(`${expected.id} (${r.name})`);
      } else {
        rounds[r.name] = rec;
      }
    }
    roundsById.set(expected.id, rounds);
  }

  if (missing.length > 0) {
    const preview = missing.slice(0, 20).join(', ');
    const more = missing.length > 20 ? ` ... and ${missing.length - 20} more` : '';
    throw new Error(
      `Refusing to summarize: ${missing.length} measurement(s) missing: ${preview}${more}`
    );
  }

  const rows = [];
  const untraced = [];
  const trunkRed = [];
  const plainDisagreements = [];

  for (const expected of manifest.binaries) {
    const rounds = roundsById.get(expected.id);
    const p1 = rounds['plain-1'];
    const p2 = rounds['plain-2'];
    const t1 = rounds['traced-1'];
    const t2 = rounds['traced-2'];

    const plainTimedOut = Boolean(p1.timedOut || p2.timedOut);
    const tracedTimedOut = Boolean(t1.timedOut || t2.timedOut);
    const timedOutOnlyTraced = !plainTimedOut && tracedTimedOut;

    const plainMeanMs =
      !p1.timedOut && !p2.timedOut && typeof p1.wallMs === 'number' && typeof p2.wallMs === 'number'
        ? avg(p1.wallMs, p2.wallMs)
        : null;
    const tracedMeanMs =
      !t1.timedOut && !t2.timedOut && typeof t1.wallMs === 'number' && typeof t2.wallMs === 'number'
        ? avg(t1.wallMs, t2.wallMs)
        : null;

    const deltaMs = plainMeanMs !== null && tracedMeanMs !== null ? tracedMeanMs - plainMeanMs : null;
    const ratio =
      plainMeanMs !== null && tracedMeanMs !== null && plainMeanMs > 0 ? tracedMeanMs / plainMeanMs : null;
    const pct = ratio !== null ? (ratio - 1) * 100 : null;

    const plainFailures = [...new Set([...(p1.failedTests ?? []), ...(p2.failedTests ?? [])])];
    const tracedFailures = [...new Set([...(t1.failedTests ?? []), ...(t2.failedTests ?? [])])];
    const newTracedFailures = tracedFailures.filter((t) => !plainFailures.includes(t));

    const plainRed = Boolean(p1.red || p2.red);
    const tracedRed = Boolean(t1.red || t2.red);

    const plainDisagree =
      Boolean(p1.red) !== Boolean(p2.red) ||
      Boolean(p1.timedOut) !== Boolean(p2.timedOut) ||
      !sameSortedSet(p1.failedTests ?? [], p2.failedTests ?? []);

    if (plainDisagree) {
      plainDisagreements.push({
        id: expected.id,
        plain1: {
          red: Boolean(p1.red),
          timedOut: Boolean(p1.timedOut),
          failedTests: p1.failedTests ?? [],
        },
        plain2: {
          red: Boolean(p2.red),
          timedOut: Boolean(p2.timedOut),
          failedTests: p2.failedTests ?? [],
        },
      });
    }

    const wholeRedOnlyTraced = !plainRed && tracedRed;
    const newTestFailureInRedBinary = plainRed && newTracedFailures.length > 0;
    const redOnlyTraced = wholeRedOnlyTraced || newTestFailureInRedBinary || timedOutOnlyTraced;
    const slowRule =
      plainMeanMs !== null && tracedMeanMs !== null && tracedMeanMs > plainMeanMs * 1.2 && deltaMs > 5000;

    let decision = 'traced';
    let untracedReason = null;
    if (wholeRedOnlyTraced) {
      decision = 'untraced (new-red)';
      untracedReason = 'new-red';
    } else if (newTestFailureInRedBinary) {
      decision = 'untraced (new-traced-failure)';
      untracedReason = 'new-traced-failure';
    } else if (timedOutOnlyTraced) {
      decision = 'untraced (traced-timeout)';
      untracedReason = 'traced-timeout';
    } else if (slowRule) {
      decision = 'untraced (slow)';
      untracedReason = 'slow';
    }

    if (untracedReason) {
      untraced.push({
        id: expected.id,
        targetName: expected.targetName,
        package: expected.package,
        reason: untracedReason,
      });
    }

    const redBoth = plainRed && tracedRed;
    if (redBoth) {
      trunkRed.push({
        id: expected.id,
        plainFailures,
        tracedFailures,
        plainDisagree,
      });
    }

    const avgLogBytes = avg(t1.logBytes ?? 0, t2.logBytes ?? 0);
    const avgLogFiles = avg(t1.logFiles ?? 0, t2.logFiles ?? 0);
    const scanOwn = Boolean(expected.sourceScan?.markedOwn);
    const scanWithLinked = Boolean(expected.sourceScan?.markedWithLinked);
    const scanCategories = Object.entries(expected.sourceScan?.withLinked ?? {})
      .filter(([, v]) => v)
      .map(([k]) => k);

    rows.push({
      id: expected.id,
      package: expected.package,
      targetName: expected.targetName,
      targetKind: expected.targetKind,
      plain1Ms: p1.timedOut ? null : p1.wallMs,
      plain2Ms: p2.timedOut ? null : p2.wallMs,
      traced1Ms: t1.timedOut ? null : t1.wallMs,
      traced2Ms: t2.timedOut ? null : t2.wallMs,
      plain1TimedOut: Boolean(p1.timedOut),
      plain2TimedOut: Boolean(p2.timedOut),
      traced1TimedOut: Boolean(t1.timedOut),
      traced2TimedOut: Boolean(t2.timedOut),
      plainMeanMs,
      tracedMeanMs,
      deltaMs,
      pct,
      plainRed,
      tracedRed,
      plainDisagree,
      redOnlyTraced,
      timedOutOnlyTraced,
      redBoth,
      plainFailures,
      tracedFailures,
      newTracedFailures,
      avgLogBytes,
      avgLogFiles,
      scanOwn,
      scanWithLinked,
      scanCategories,
      decision,
      plainDisplay: formatRunPair(p1, p2),
      tracedDisplay: formatRunPair(t1, t2),
    });
  }

  const timedRows = rows.filter((r) => r.plainMeanMs !== null && r.tracedMeanMs !== null);
  const totalPlainMs = timedRows.reduce((s, r) => s + r.plainMeanMs, 0);
  const totalTracedMs = timedRows.reduce((s, r) => s + r.tracedMeanMs, 0);
  const totalLogBytes = rows.reduce((s, r) => s + r.avgLogBytes, 0);
  const ownMarkedCount = rows.filter((r) => r.scanOwn).length;
  const linkedMarkedCount = rows.filter((r) => r.scanWithLinked).length;
  const totalPct = totalPlainMs > 0 ? (((totalTracedMs / totalPlainMs) - 1) * 100).toFixed(1) : '0.0';

  const lines = [];
  lines.push('# Phase 3: Rust tracing measurement result');
  lines.push('');
  lines.push(`Measured at: ${new Date().toISOString()}`);
  lines.push(`Binaries measured: ${rows.length} (plain-1, traced-1, plain-2, traced-2 per binary)`);
  lines.push(`Total plain wall (mean per non-timed-out binary sum): ${formatSec(totalPlainMs)} s`);
  lines.push(`Total traced wall (mean per non-timed-out binary sum): ${formatSec(totalTracedMs)} s (${totalPct}%)`);
  lines.push(`Mean strace log total per full run: ${formatBytes(totalLogBytes)}`);
  lines.push(`Source scan marked: ${ownMarkedCount} own-crate, ${linkedMarkedCount} including linked crates`);
  lines.push('');

  lines.push('## `verify.tests.rust.untraced` candidates');
  lines.push('');
  lines.push(
    'Rule: red only when traced (including a traced-only test failure in an already-red plain binary, or a run that timed out only when traced), or traced mean > 20% and > 5s slower than plain mean.'
  );
  lines.push('');
  if (untraced.length === 0) {
    lines.push('- (none)');
  } else {
    for (const u of untraced) {
      lines.push(`- \`${u.id}\` (${u.reason})`);
    }
  }
  lines.push('');

  lines.push('## Plain runs that disagree (flaky)');
  lines.push('');
  if (plainDisagreements.length === 0) {
    lines.push('- (none)');
  } else {
    for (const d of plainDisagreements) {
      const fmtSide = (s) =>
        s.timedOut
          ? 'timeout'
          : s.red
            ? `red (${s.failedTests.join(', ') || 'non-zero exit'})`
            : 'green';
      lines.push(`- \`${d.id}\`: plain-1=${fmtSide(d.plain1)}, plain-2=${fmtSide(d.plain2)}`);
    }
  }
  lines.push('');

  lines.push('## Trunk reds (red in both plain and traced)');
  lines.push('');
  if (trunkRed.length === 0) {
    lines.push('- (none)');
  } else {
    for (const t of trunkRed) {
      const note = t.plainDisagree ? ' [plain runs disagreed]' : '';
      lines.push(`- \`${t.id}\`: ${t.plainFailures.join(', ') || '(non-zero exit without named test)'}${note}`);
    }
  }
  lines.push('');

  lines.push('## Per-binary measurements');
  lines.push('');
  lines.push('| binary | plain 1/2 (s) | traced 1/2 (s) | delta | log size (files) | source scan | plain red | new traced red | decision |');
  lines.push('|---|---|---|---|---|---|---|---|---|');
  for (const r of rows) {
    const dStr =
      r.deltaMs !== null && r.pct !== null
        ? `${r.deltaMs >= 0 ? '+' : ''}${formatSec(r.deltaMs)}s (${r.pct >= 0 ? '+' : ''}${r.pct.toFixed(1)}%)`
        : r.timedOutOnlyTraced
          ? 'traced-timeout'
          : 'timeout';
    const lStr = `${formatBytes(r.avgLogBytes)} (${r.avgLogFiles.toFixed(0)})`;
    const sStr = r.scanWithLinked ? `${r.scanCategories.join(',')}${r.scanOwn ? ' (own)' : ' (linked)'}` : 'clean';
    const prStr = r.plainTimedOut
      ? 'timeout'
      : r.plainRed
        ? r.plainFailures.join(', ') || 'red'
        : '-';
    let ntrStr = '-';
    if (r.timedOutOnlyTraced) {
      ntrStr = r.newTracedFailures.length > 0 ? `timeout; ${r.newTracedFailures.join(', ')}` : 'timeout';
    } else if (r.redOnlyTraced) {
      ntrStr = r.newTracedFailures.join(', ') || 'red';
    }
    lines.push(`| \`${r.id}\` | ${r.plainDisplay} | ${r.tracedDisplay} | ${dStr} | ${lStr} | ${sStr} | ${prStr} | ${ntrStr} | ${r.decision} |`);
  }
  lines.push('');

  fs.mkdirSync(path.dirname(outMd), { recursive: true });
  fs.mkdirSync(path.dirname(outJson), { recursive: true });
  fs.writeFileSync(outMd, lines.join('\n'));
  fs.writeFileSync(
    outJson,
    JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        totalBinaries: rows.length,
        totalPlainMs,
        totalTracedMs,
        totalLogBytes,
        untraced,
        plainDisagreements,
        trunkRed,
        rows,
      },
      null,
      2
    ) + '\n'
  );
  console.log(`Wrote ${outMd} and ${outJson} (${rows.length} binaries, ${untraced.length} untraced, ${plainDisagreements.length} flaky plain)`);
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  const { dataDir, binariesPath, resultsPath } = resolvePaths(opts);

  if (!fs.existsSync(binariesPath)) {
    throw new Error(`Missing binaries manifest: ${binariesPath}`);
  }
  const manifest = JSON.parse(fs.readFileSync(binariesPath, 'utf8'));

  if (opts.check) {
    checkOutputs(manifest, opts.outMd, opts.outJson);
    return;
  }

  summarize(manifest, resultsPath, opts.outMd, opts.outJson, dataDir);
}

try {
  main();
} catch (err) {
  console.error(err?.message || String(err));
  process.exit(1);
}
