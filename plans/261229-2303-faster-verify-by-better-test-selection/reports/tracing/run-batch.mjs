#!/usr/bin/env node
/**
 * Resumable batch runner for Phase 3 Rust tracing measurements.
 * Order: for each binary in turn: plain-1, traced-1, plain-2, traced-2, then the next binary.
 * Appends each finished measurement immediately as one JSON line to `<dataDir>/results.jsonl`,
 * skips measurements already present with the same binary content hash, ignores/repairs a torn
 * last line, deletes raw strace logs after recording their sizes, enforces a per-run timeout
 * (default 10 min) with SIGTERM -> grace -> SIGKILL cleanup, and stops starting new runs after
 * 18 minutes (exiting 0 with done/remaining counts).
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  ROUNDS,
  buildCargoTestEnv,
  defaultDataDir,
  dirStats,
  parseLibtestOutput,
  readCargoMetadata,
  readResultsJsonl,
  resolveCargoExe,
  runWithTimeout,
  sha256File,
} from './common.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WRAPPER = path.join(__dirname, 'strace-runner.sh');

function parseArgs(argv) {
  const opts = {
    cwd: process.cwd(),
    dataDir: null,
    binariesPath: null,
    resultsPath: null,
    logRoot: null,
    runTimeoutMs: 10 * 60 * 1000,
    stopAfterMs: 18 * 60 * 1000,
    graceMs: 500,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--cwd') opts.cwd = path.resolve(argv[++i]);
    else if (a === '--data-dir') opts.dataDir = path.resolve(argv[++i]);
    else if (a === '--binaries') opts.binariesPath = path.resolve(argv[++i]);
    else if (a === '--results') opts.resultsPath = path.resolve(argv[++i]);
    else if (a === '--log-dir') opts.logRoot = path.resolve(argv[++i]);
    else if (a === '--run-timeout-ms') opts.runTimeoutMs = Number(argv[++i]);
    else if (a === '--stop-after-ms') opts.stopAfterMs = Number(argv[++i]);
    else if (a === '--grace-ms') opts.graceMs = Number(argv[++i]);
    else if (a === '--help' || a === '-h') {
      console.log(
        'Usage: run-batch.mjs [--cwd dir] [--data-dir dir] [--binaries binaries.json] [--results results.jsonl] [--log-dir dir] [--run-timeout-ms 600000] [--stop-after-ms 1080000] [--grace-ms 500]'
      );
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${a}`);
    }
  }
  if (!Number.isFinite(opts.runTimeoutMs) || opts.runTimeoutMs <= 0) {
    throw new Error(`--run-timeout-ms must be positive, got: ${opts.runTimeoutMs}`);
  }
  if (!Number.isFinite(opts.stopAfterMs) || opts.stopAfterMs < 0) {
    throw new Error(`--stop-after-ms must be non-negative, got: ${opts.stopAfterMs}`);
  }
  if (!Number.isFinite(opts.graceMs) || opts.graceMs < 0) {
    throw new Error(`--grace-ms must be non-negative, got: ${opts.graceMs}`);
  }
  return opts;
}

function resolveExecutable(bin, targetDir) {
  if (fs.existsSync(bin.executable)) return bin.executable;
  if (bin.executableRelToTarget && targetDir) {
    const candidate = path.join(targetDir, bin.executableRelToTarget);
    if (fs.existsSync(candidate)) return candidate;
  }
  throw new Error(`Compiled binary missing for ${bin.id}: ${bin.executable} (run compile.mjs first)`);
}

function sanitizeId(id) {
  return id.replace(/[^A-Za-z0-9._-]+/g, '_');
}

function makeMeasurementKey(id, round, binaryHash) {
  return `${id}\0${round}\0${binaryHash}`;
}

async function main() {
  const batchStart = process.hrtime.bigint();
  const opts = parseArgs(process.argv.slice(2));
  const metadata = readCargoMetadata(opts.cwd);
  const targetDir = metadata.target_directory;
  const dataDir = opts.dataDir ?? defaultDataDir(targetDir);
  const binariesPath = opts.binariesPath ?? path.join(dataDir, 'binaries.json');
  const resultsPath = opts.resultsPath ?? path.join(dataDir, 'results.jsonl');
  const logRoot = opts.logRoot ?? path.join(dataDir, 'logs');

  console.log(`Tracing data dir: ${dataDir}`);

  if (!fs.existsSync(binariesPath)) {
    throw new Error(`Manifest not found: ${binariesPath} (run compile.mjs first)`);
  }
  const manifest = JSON.parse(fs.readFileSync(binariesPath, 'utf8'));
  const workspaceRoot = manifest.workspaceRoot ?? metadata.workspace_root;
  const effectiveTargetDir = manifest.targetDir ?? targetDir;

  fs.mkdirSync(path.dirname(resultsPath), { recursive: true });
  // Remove any stale raw logs left behind by an earlier SIGKILLed batch.
  fs.rmSync(logRoot, { recursive: true, force: true });
  const { records, hadTornLastLine } = readResultsJsonl(resultsPath, { repairTornLastLine: true });
  if (hadTornLastLine) {
    console.log(`Ignored and repaired torn last line in ${resultsPath}`);
  }

  const completedKeys = new Set();
  for (const rec of records) {
    completedKeys.add(makeMeasurementKey(rec.id, rec.round, rec.binaryHash));
  }

  // Verify all binaries exist and compute current content hashes so rebuilt binaries are re-measured.
  const binaryEntries = manifest.binaries.map((bin) => {
    const exe = resolveExecutable(bin, effectiveTargetDir);
    const currentHash = sha256File(exe);
    return { bin, exe, currentHash };
  });

  const totalMeasurements = binaryEntries.length * ROUNDS.length;
  let doneCount = 0;
  for (const { bin, currentHash } of binaryEntries) {
    for (const round of ROUNDS) {
      if (completedKeys.has(makeMeasurementKey(bin.id, round.name, currentHash))) {
        doneCount += 1;
      }
    }
  }

  const cargoExeByManifest = new Map();
  const getCargoExe = (manifestDir) => {
    if (!cargoExeByManifest.has(manifestDir)) {
      cargoExeByManifest.set(manifestDir, resolveCargoExe(manifestDir));
    }
    return cargoExeByManifest.get(manifestDir);
  };

  console.log(
    `Starting batch: ${doneCount}/${totalMeasurements} measurements already done, ${totalMeasurements - doneCount} remaining`
  );

  let stoppedAtLimit = false;
  for (const { bin, exe, currentHash } of binaryEntries) {
    const manifestDir = path.join(workspaceRoot, bin.manifestRelDir);
    const cargoExe = getCargoExe(manifestDir);

    for (const round of ROUNDS) {
      const key = makeMeasurementKey(bin.id, round.name, currentHash);
      if (completedKeys.has(key)) {
        continue;
      }

      const elapsedMs = Number(process.hrtime.bigint() - batchStart) / 1e6;
      if (elapsedMs >= opts.stopAfterMs) {
        stoppedAtLimit = true;
        break;
      }

      const runId = `fgos-m-${process.pid}-${Date.now()}-${crypto.randomBytes(4).toString('hex')}`;
      const env = buildCargoTestEnv(process.env, bin, effectiveTargetDir, workspaceRoot, cargoExe);
      env.FGOS_MEASURE_RUN_ID = runId;

      let cmd = exe;
      let args = [];
      let roundLogDir = null;
      if (round.traced) {
        roundLogDir = path.join(logRoot, `${sanitizeId(bin.id)}-${round.name}-${runId}`);
        fs.rmSync(roundLogDir, { recursive: true, force: true });
        fs.mkdirSync(roundLogDir, { recursive: true });
        env.FGOS_STRACE_LOG_DIR = roundLogDir;
        env.FGOS_STRACE_PLAIN = '0';
        cmd = WRAPPER;
        args = [exe];
      }

      const loadAvg = os.loadavg().map((v) => Math.round(v * 100) / 100);
      let run;
      let stats = { logFiles: 0, logBytes: 0 };
      try {
        run = await runWithTimeout({
          cmd,
          args,
          cwd: manifestDir,
          env,
          timeoutMs: opts.runTimeoutMs,
          graceMs: opts.graceMs,
          runId,
          logDir: roundLogDir,
        });
        if (round.traced) {
          stats = dirStats(roundLogDir);
        }
      } finally {
        if (roundLogDir) {
          fs.rmSync(roundLogDir, { recursive: true, force: true });
        }
      }

      if (run.spawnError) {
        throw new Error(`Could not measure ${bin.id} (${round.name}): ${run.spawnError.message}`);
      }
      if (round.traced && !run.timedOut && run.exitCode === 127 && run.stderr.includes('strace not found')) {
        throw new Error(`Could not measure ${bin.id} (${round.name}): strace not found on PATH`);
      }

      let record;
      if (run.timedOut) {
        record = {
          id: bin.id,
          package: bin.package,
          targetName: bin.targetName,
          targetKind: bin.targetKind,
          round: round.name,
          traced: round.traced,
          binaryHash: currentHash,
          recordedAt: new Date().toISOString(),
          loadAvg,
          timedOut: true,
          wallMs: null,
          exitCode: null,
          signal: null,
          red: false,
          passed: 0,
          failed: 0,
          ignored: 0,
          sawResultLine: false,
          failedTests: [],
          logFiles: stats.logFiles,
          logBytes: stats.logBytes,
        };
      } else {
        const parsed = parseLibtestOutput(run.stdout ?? '', run.stderr ?? '');
        const red =
          run.exitCode !== 0 ||
          run.signal !== null ||
          parsed.failed > 0 ||
          parsed.failedTests.length > 0;
        record = {
          id: bin.id,
          package: bin.package,
          targetName: bin.targetName,
          targetKind: bin.targetKind,
          round: round.name,
          traced: round.traced,
          binaryHash: currentHash,
          recordedAt: new Date().toISOString(),
          loadAvg,
          timedOut: false,
          wallMs: Math.round(run.wallMs * 100) / 100,
          exitCode: run.exitCode,
          signal: run.signal,
          red,
          passed: parsed.passed,
          failed: parsed.failed,
          ignored: parsed.ignored,
          sawResultLine: parsed.sawResultLine,
          failedTests: parsed.failedTests,
          logFiles: stats.logFiles,
          logBytes: stats.logBytes,
        };
      }

      fs.appendFileSync(resultsPath, JSON.stringify(record) + '\n');
      completedKeys.add(key);
      doneCount += 1;

      const timeDesc = record.timedOut ? 'TIMEOUT' : `${(record.wallMs / 1000).toFixed(2)}s`;
      const logDesc = round.traced ? ` logs=${stats.logFiles} (${stats.logBytes}B)` : '';
      console.log(
        `[${doneCount}/${totalMeasurements}] ${bin.id} ${round.name}: ${timeDesc} red=${record.red}${logDesc} load=${loadAvg[0]}`
      );
    }
    if (stoppedAtLimit) break;
  }

  // Remove empty logRoot if we created it
  if (fs.existsSync(logRoot)) {
    try {
      if (fs.readdirSync(logRoot).length === 0) {
        fs.rmdirSync(logRoot);
      }
    } catch {
      // ignore
    }
  }

  const remaining = totalMeasurements - doneCount;
  if (stoppedAtLimit && remaining > 0) {
    const elapsedSec = (Number(process.hrtime.bigint() - batchStart) / 1e9).toFixed(1);
    console.log(
      `Stopped at time limit (${elapsedSec}s): ${doneCount} measurements done, ${remaining} remain.`
    );
    process.exit(0);
  }

  console.log(`Batch complete: ${doneCount} measurements done, ${remaining} remain.`);
}

main().catch((err) => {
  console.error(err?.stack || err?.message || String(err));
  process.exit(1);
});
