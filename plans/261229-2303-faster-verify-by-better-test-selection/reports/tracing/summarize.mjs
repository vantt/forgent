#!/usr/bin/env node
/**
 * Aggregate all part-XX.json measurement files and binaries.json into reports/tracing/result.md
 * and compute the verify.tests.rust.untraced list using Step 4's exact rule:
 *   red only when traced, OR traced wall time > plain * 1.20 AND (traced - plain) > 5000ms.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

function parseArgs(argv) {
  const opts = {
    binariesPath: path.join(__dirname, 'binaries.json'),
    runsDir: path.join(__dirname, 'runs'),
    outMd: path.join(__dirname, 'result.md'),
    outJson: path.join(__dirname, 'result.json'),
  };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--binaries') opts.binariesPath = path.resolve(argv[++i]);
    else if (a === '--runs-dir') opts.runsDir = path.resolve(argv[++i]);
    else if (a === '--out-md') opts.outMd = path.resolve(argv[++i]);
    else if (a === '--out-json') opts.outJson = path.resolve(argv[++i]);
    else if (a === '--help' || a === '-h') {
      console.log('Usage: summarize.mjs [--binaries binaries.json] [--runs-dir runs] [--out-md result.md]');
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

function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (!fs.existsSync(opts.binariesPath)) {
    throw new Error(`Missing ${opts.binariesPath}`);
  }
  const manifest = JSON.parse(fs.readFileSync(opts.binariesPath, 'utf8'));
  const byId = new Map();

  for (let p = 1; p <= manifest.totalParts; p += 1) {
    const file = path.join(opts.runsDir, `part-${String(p).padStart(2, '0')}.json`);
    if (!fs.existsSync(file)) {
      throw new Error(`Missing part result file: ${file}`);
    }
    const partData = JSON.parse(fs.readFileSync(file, 'utf8'));
    for (const bin of partData.binaries) {
      if (byId.has(bin.id)) {
        throw new Error(`Duplicate binary measurement: ${bin.id}`);
      }
      byId.set(bin.id, bin);
    }
  }

  for (const expected of manifest.binaries) {
    if (!byId.has(expected.id)) {
      throw new Error(`Missing measurement for binary: ${expected.id}`);
    }
  }

  const rows = [];
  const untraced = [];
  const trunkRed = [];

  for (const expected of manifest.binaries) {
    const rec = byId.get(expected.id);
    const p1 = rec.rounds['plain-1'];
    const p2 = rec.rounds['plain-2'];
    const t1 = rec.rounds['traced-1'];
    const t2 = rec.rounds['traced-2'];
    if (!p1 || !p2 || !t1 || !t2) {
      throw new Error(`Incomplete rounds for ${expected.id}`);
    }

    const plainMs = avg(p1.wallMs, p2.wallMs);
    const tracedMs = avg(t1.wallMs, t2.wallMs);
    const deltaMs = tracedMs - plainMs;
    const ratio = plainMs > 0 ? tracedMs / plainMs : 1;
    const pct = (ratio - 1) * 100;

    const plainRed = p1.red || p2.red;
    const tracedRed = t1.red || t2.red;
    const plainFailures = [...new Set([...p1.failedTests, ...p2.failedTests])];
    const tracedFailures = [...new Set([...t1.failedTests, ...t2.failedTests])];
    const newTracedFailures = tracedFailures.filter((t) => !plainFailures.includes(t));
    const redOnlyTraced = !plainRed && tracedRed;
    const redBoth = plainRed && tracedRed;

    const slowRule = tracedMs > plainMs * 1.2 && deltaMs > 5000;

    let decision = 'traced';
    if (redOnlyTraced) {
      decision = 'untraced (new-red)';
      untraced.push({ id: expected.id, targetName: expected.targetName, package: expected.package, reason: 'new-red' });
    } else if (slowRule) {
      decision = 'untraced (slow)';
      untraced.push({ id: expected.id, targetName: expected.targetName, package: expected.package, reason: 'slow' });
    }

    if (redBoth) {
      trunkRed.push({
        id: expected.id,
        plainFailures,
        tracedFailures,
      });
    }

    const avgLogBytes = avg(t1.logBytes, t2.logBytes);
    const avgLogFiles = avg(t1.logFiles, t2.logFiles);

    rows.push({
      id: expected.id,
      package: expected.package,
      targetName: expected.targetName,
      targetKind: expected.targetKind,
      plain1Ms: p1.wallMs,
      plain2Ms: p2.wallMs,
      traced1Ms: t1.wallMs,
      traced2Ms: t2.wallMs,
      plainMeanMs: plainMs,
      tracedMeanMs: tracedMs,
      deltaMs,
      pct,
      plainRed,
      tracedRed,
      redOnlyTraced,
      redBoth,
      plainFailures,
      newTracedFailures,
      avgLogBytes,
      avgLogFiles,
      scanOwn: expected.sourceScan.markedOwn,
      scanWithLinked: expected.sourceScan.markedWithLinked,
      scanCategories: Object.entries(expected.sourceScan.withLinked)
        .filter(([, v]) => v)
        .map(([k]) => k),
      decision,
    });
  }

  const totalPlainMs = rows.reduce((s, r) => s + r.plainMeanMs, 0);
  const totalTracedMs = rows.reduce((s, r) => s + r.tracedMeanMs, 0);
  const totalLogBytes = rows.reduce((s, r) => s + r.avgLogBytes, 0);
  const ownMarkedCount = rows.filter((r) => r.scanOwn).length;
  const linkedMarkedCount = rows.filter((r) => r.scanWithLinked).length;

  const lines = [];
  lines.push('# Phase 3: Rust tracing measurement result');
  lines.push('');
  lines.push(`Measured at: ${new Date().toISOString()}`);
  lines.push(`Binaries measured: ${rows.length} (twice plain, twice traced, alternating)`);
  lines.push(`Total plain wall (mean per binary sum): ${formatSec(totalPlainMs)} s`);
  lines.push(`Total traced wall (mean per binary sum): ${formatSec(totalTracedMs)} s (${(((totalTracedMs / totalPlainMs) - 1) * 100).toFixed(1)}%)`);
  lines.push(`Mean strace log total per full run: ${formatBytes(totalLogBytes)}`);
  lines.push(`Source scan marked: ${ownMarkedCount} own-crate, ${linkedMarkedCount} including linked crates`);
  lines.push('');

  lines.push('## `verify.tests.rust.untraced` candidates');
  lines.push('');
  lines.push('Rule: red only when traced, or traced mean > 20% and > 5s slower than plain mean.');
  lines.push('');
  if (untraced.length === 0) {
    lines.push('- (none)');
  } else {
    for (const u of untraced) {
      lines.push(`- \`${u.id}\` (${u.reason})`);
    }
  }
  lines.push('');

  lines.push('## Trunk reds (red in both plain and traced)');
  lines.push('');
  if (trunkRed.length === 0) {
    lines.push('- (none)');
  } else {
    for (const t of trunkRed) {
      lines.push(`- \`${t.id}\`: ${t.plainFailures.join(', ') || '(non-zero exit without named test)'}`);
    }
  }
  lines.push('');

  lines.push('## Per-binary measurements');
  lines.push('');
  lines.push('| binary | plain 1/2 (s) | traced 1/2 (s) | delta | log size (files) | source scan | plain red | new traced red | decision |');
  lines.push('|---|---|---|---|---|---|---|---|---|');
  for (const r of rows) {
    const pStr = `${formatSec(r.plain1Ms)} / ${formatSec(r.plain2Ms)}`;
    const tStr = `${formatSec(r.traced1Ms)} / ${formatSec(r.traced2Ms)}`;
    const dStr = `${r.deltaMs >= 0 ? '+' : ''}${formatSec(r.deltaMs)}s (${r.pct >= 0 ? '+' : ''}${r.pct.toFixed(1)}%)`;
    const lStr = `${formatBytes(r.avgLogBytes)} (${r.avgLogFiles.toFixed(0)})`;
    const sStr = r.scanWithLinked ? `${r.scanCategories.join(',')}${r.scanOwn ? ' (own)' : ' (linked)'}` : 'clean';
    const prStr = r.plainRed ? (r.plainFailures.join(', ') || 'red') : '-';
    const ntrStr = r.redOnlyTraced ? (r.newTracedFailures.join(', ') || 'red') : '-';
    lines.push(`| \`${r.id}\` | ${pStr} | ${tStr} | ${dStr} | ${lStr} | ${sStr} | ${prStr} | ${ntrStr} | ${r.decision} |`);
  }
  lines.push('');

  fs.writeFileSync(opts.outMd, lines.join('\n'));
  fs.writeFileSync(
    opts.outJson,
    JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        totalBinaries: rows.length,
        totalPlainMs,
        totalTracedMs,
        totalLogBytes,
        untraced,
        trunkRed,
        rows,
      },
      null,
      2
    ) + '\n'
  );
  console.log(`Wrote ${opts.outMd} and ${opts.outJson} (${rows.length} binaries, ${untraced.length} untraced)`);
}

main();
