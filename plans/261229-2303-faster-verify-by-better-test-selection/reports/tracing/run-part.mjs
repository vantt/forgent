#!/usr/bin/env node
/**
 * Run one part of the compiled Rust test binaries twice plain and twice traced in turns:
 * plain-1 -> traced-1 -> plain-2 -> traced-2
 * Records per binary: wall time (ms), exit code, signal, test counts, failing test names, and strace log size/count.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WRAPPER = path.join(__dirname, 'strace-runner.sh');

function parseArgs(argv) {
  const opts = {
    part: null,
    total: null,
    budgetMs: 30 * 60 * 1000,
    binariesPath: path.join(__dirname, 'binaries.json'),
    outPath: null,
    logRoot: null,
    cleanLogs: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--part') opts.part = Number(argv[++i]);
    else if (a === '--total') opts.total = Number(argv[++i]);
    else if (a === '--budget-ms') opts.budgetMs = Number(argv[++i]);
    else if (a === '--binaries') opts.binariesPath = path.resolve(argv[++i]);
    else if (a === '--out') opts.outPath = path.resolve(argv[++i]);
    else if (a === '--log-dir') opts.logRoot = path.resolve(argv[++i]);
    else if (a === '--clean-logs') opts.cleanLogs = true;
    else if (a === '--help' || a === '-h') {
      console.log(
        'Usage: run-part.mjs --part <1..N> [--total N] [--budget-ms 1800000] [--binaries binaries.json] [--out part-XX.json] [--log-dir dir] [--clean-logs]'
      );
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${a}`);
    }
  }
  if (!Number.isInteger(opts.part) || opts.part < 1) {
    throw new Error(`--part must be a positive integer, got: ${opts.part}`);
  }
  if (!Number.isFinite(opts.budgetMs) || opts.budgetMs <= 0) {
    throw new Error(`--budget-ms must be a positive number, got: ${opts.budgetMs}`);
  }
  return opts;
}

function repoRootFromCwd() {
  const res = spawnSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' });
  if (res.status === 0 && res.stdout.trim()) return res.stdout.trim();
  return process.cwd();
}

function parseLibtestOutput(stdout, stderr) {
  const failedTests = [];
  let passed = 0;
  let failed = 0;
  let ignored = 0;
  let sawResultLine = false;

  for (const line of stdout.split('\n')) {
    const failMatch = line.match(/^test (.+?) \.\.\. FAILED(?:\s.*)?$/);
    if (failMatch) {
      failedTests.push(failMatch[1]);
    }
    if (line.startsWith('test result:')) {
      sawResultLine = true;
      const p = line.match(/(\d+)\s+passed/);
      const f = line.match(/(\d+)\s+failed/);
      const ig = line.match(/(\d+)\s+ignored/);
      if (p) passed += Number(p[1]);
      if (f) failed += Number(f[1]);
      if (ig) ignored += Number(ig[1]);
    }
  }

  return {
    passed,
    failed,
    ignored,
    sawResultLine,
    failedTests: [...new Set(failedTests)],
    stderrTail: stderr.trim().slice(-2000),
  };
}

function dirStats(dir) {
  if (!fs.existsSync(dir)) return { logFiles: 0, logBytes: 0 };
  let logFiles = 0;
  let logBytes = 0;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const st = fs.statSync(path.join(dir, entry.name));
    logFiles += 1;
    logBytes += st.size;
  }
  return { logFiles, logBytes };
}

function sanitizeId(id) {
  return id.replace(/[^A-Za-z0-9._-]+/g, '_');
}

function resolveExecutable(bin, targetDir, repoRoot) {
  if (fs.existsSync(bin.executable)) return bin.executable;
  if (bin.executableRelToTarget && targetDir) {
    const candidate = path.join(targetDir, bin.executableRelToTarget);
    if (fs.existsSync(candidate)) return candidate;
  }
  throw new Error(`Compiled binary missing for ${bin.id}: ${bin.executable} (run compile.mjs first in this worktree)`);
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (!fs.existsSync(opts.binariesPath)) {
    throw new Error(`Manifest not found: ${opts.binariesPath} (run compile.mjs first)`);
  }
  const manifest = JSON.parse(fs.readFileSync(opts.binariesPath, 'utf8'));
  const totalParts = opts.total ?? manifest.totalParts;
  if (opts.part > totalParts) {
    throw new Error(`--part ${opts.part} exceeds totalParts ${totalParts}`);
  }

  const repoRoot = repoRootFromCwd();
  const targetDir = process.env.CARGO_TARGET_DIR ?? manifest.targetDir;
  const partStr = String(opts.part).padStart(2, '0');
  const outPath = opts.outPath ?? path.join(__dirname, 'runs', `part-${partStr}.json`);
  const logRoot =
    opts.logRoot ??
    path.join(targetDir || (process.env.TMPDIR ?? '/tmp'), 'tracing-measure-logs', `part-${partStr}`);

  // Select binaries for this part; re-partition deterministically if --total overrides manifest.totalParts.
  const selected = manifest.binaries.filter((b, idx) =>
    opts.total ? (idx % opts.total) + 1 === opts.part : b.part === opts.part
  );

  for (const bin of selected) {
    resolveExecutable(bin, targetDir, repoRoot);
  }

  const rounds = [
    { name: 'plain-1', traced: false },
    { name: 'traced-1', traced: true },
    { name: 'plain-2', traced: false },
    { name: 'traced-2', traced: true },
  ];

  const resultsById = new Map();
  for (const bin of selected) {
    resultsById.set(bin.id, {
      id: bin.id,
      package: bin.package,
      targetName: bin.targetName,
      targetKind: bin.targetKind,
      sourceScan: bin.sourceScan,
      rounds: {},
    });
  }

  const depsDir = path.join(targetDir, 'debug', 'deps');
  const debugDir = path.join(targetDir, 'debug');

  const partStart = process.hrtime.bigint();
  const checkRemainingBudget = (context) => {
    const elapsedMs = Number(process.hrtime.bigint() - partStart) / 1e6;
    const remainingMs = opts.budgetMs - elapsedMs;
    if (remainingMs <= 0) {
      throw new Error(
        `[part ${partStr}] exceeded ${opts.budgetMs}ms budget (${elapsedMs.toFixed(0)}ms elapsed) ${context}; split into more parts with --total`
      );
    }
    return remainingMs;
  };

  for (const round of rounds) {
    checkRemainingBudget(`before round ${round.name}`);
    console.log(`[part ${partStr}] starting round ${round.name} (${selected.length} binaries)`);
    for (const bin of selected) {
      const remainingMs = checkRemainingBudget(`before ${round.name} ${bin.id}`);
      const exe = resolveExecutable(bin, targetDir, repoRoot);
      const manifestDir = path.join(repoRoot, bin.manifestRelDir);
      const env = { ...process.env };
      env.CARGO_MANIFEST_DIR = manifestDir;
      env.CARGO_PKG_NAME = bin.package;
      env.CARGO_PKG_VERSION = bin.version;
      env.LD_LIBRARY_PATH = [depsDir, debugDir, env.LD_LIBRARY_PATH].filter(Boolean).join(':');
      env.PATH = [debugDir, env.PATH].filter(Boolean).join(':');
      // Never inherit Cargo runner env into inner cargo calls inside tests
      delete env.CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER;

      let cmd = exe;
      let args = [];
      let roundLogDir = null;
      if (round.traced) {
        roundLogDir = path.join(logRoot, round.name, sanitizeId(bin.id));
        fs.rmSync(roundLogDir, { recursive: true, force: true });
        fs.mkdirSync(roundLogDir, { recursive: true });
        env.FGOS_STRACE_LOG_DIR = roundLogDir;
        env.FGOS_STRACE_PLAIN = '0';
        cmd = WRAPPER;
        args = [exe];
      }

      const t0 = process.hrtime.bigint();
      const run = spawnSync(cmd, args, {
        cwd: manifestDir,
        env,
        encoding: 'utf8',
        maxBuffer: 64 * 1024 * 1024,
        timeout: Math.max(1, Math.ceil(remainingMs)),
      });
      const wallMs = Number(process.hrtime.bigint() - t0) / 1e6;

      if (run.error) {
        if (run.error.code === 'ETIMEDOUT') {
          throw new Error(
            `[part ${partStr}] exceeded ${opts.budgetMs}ms budget during ${round.name} ${bin.id}; split into more parts with --total`
          );
        }
        throw new Error(`Failed to spawn ${cmd} for ${bin.id}: ${run.error.message}`);
      }

      const parsed = parseLibtestOutput(run.stdout ?? '', run.stderr ?? '');
      const stats = round.traced ? dirStats(roundLogDir) : { logFiles: 0, logBytes: 0 };
      if (round.traced && opts.cleanLogs && roundLogDir) {
        fs.rmSync(roundLogDir, { recursive: true, force: true });
      }

      const red = run.status !== 0 || run.signal !== null || parsed.failed > 0 || parsed.failedTests.length > 0;
      resultsById.get(bin.id).rounds[round.name] = {
        wallMs: Math.round(wallMs * 100) / 100,
        exitCode: run.status,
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
      console.log(
        `  [${round.name}] ${bin.id}: ${(wallMs / 1000).toFixed(2)}s exit=${run.status ?? run.signal} red=${red}${
          round.traced ? ` logs=${stats.logFiles} (${stats.logBytes}B)` : ''
        }`
      );
    }
  }
  const totalWallMs = Number(process.hrtime.bigint() - partStart) / 1e6;
  if (totalWallMs > opts.budgetMs) {
    throw new Error(
      `[part ${partStr}] finished in ${totalWallMs.toFixed(0)}ms, exceeding ${opts.budgetMs}ms budget; split into more parts with --total`
    );
  }

  const payload = {
    part: opts.part,
    totalParts,
    budgetMs: opts.budgetMs,
    recordedAt: new Date().toISOString(),
    totalWallMs: Math.round(totalWallMs * 100) / 100,
    binaryCount: selected.length,
    binaries: [...resultsById.values()],
  };

  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, JSON.stringify(payload, null, 2) + '\n');
  console.log(
    `[part ${partStr}] finished ${selected.length} binaries x 4 rounds in ${(totalWallMs / 1000).toFixed(1)}s -> ${outPath}`
  );
}

main();
