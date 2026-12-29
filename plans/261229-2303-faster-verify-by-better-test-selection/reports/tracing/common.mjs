/**
 * Shared helpers for Phase 3 Rust tracing measurement scripts.
 */
import { spawn, spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

export const ROUNDS = [
  { name: 'plain-1', traced: false },
  { name: 'traced-1', traced: true },
  { name: 'plain-2', traced: false },
  { name: 'traced-2', traced: true },
];

/**
 * Ask `cargo metadata` for workspace_root, target_directory, and packages.
 */
export function readCargoMetadata(cwd = process.cwd()) {
  const res = spawnSync(
    'cargo',
    ['metadata', '--no-deps', '--format-version', '1', '--offline'],
    { cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }
  );
  if (res.status !== 0) {
    const detail = (res.stderr || res.stdout || '').trim();
    throw new Error(`cargo metadata failed (exit ${res.status}): ${detail}`);
  }
  return JSON.parse(res.stdout);
}

/**
 * Default directory below Cargo's target directory for binaries.json, results.jsonl, and raw logs.
 */
export function defaultDataDir(targetDirectory) {
  return path.join(targetDirectory, 'tracing-measure');
}

/**
 * Compute SHA-256 hex digest of a file.
 */
export function sha256File(filePath) {
  const hash = crypto.createHash('sha256');
  const fd = fs.openSync(filePath, 'r');
  try {
    const buf = Buffer.allocUnsafe(1024 * 1024);
    while (true) {
      const n = fs.readSync(fd, buf, 0, buf.length, null);
      if (n === 0) break;
      hash.update(buf.subarray(0, n));
    }
  } finally {
    fs.closeSync(fd);
  }
  return hash.digest('hex');
}

function isValidMeasurementRecord(rec) {
  return (
    rec !== null &&
    typeof rec === 'object' &&
    typeof rec.id === 'string' &&
    typeof rec.round === 'string' &&
    typeof rec.binaryHash === 'string'
  );
}

/**
 * Read a JSONL results file. Ignores a torn last line; if `repairTornLastLine` is true,
 * truncates the torn last line (or ensures a trailing newline) before future appends.
 */
export function readResultsJsonl(filePath, { repairTornLastLine = false } = {}) {
  if (!fs.existsSync(filePath)) {
    return { records: [], hadTornLastLine: false };
  }
  const buf = fs.readFileSync(filePath);
  if (buf.length === 0) {
    return { records: [], hadTornLastLine: false };
  }

  const endsWithNewline = buf[buf.length - 1] === 0x0a;
  const records = [];
  let hadTornLastLine = false;
  let offset = 0;
  let lastValidEndOffset = 0;

  while (offset < buf.length) {
    const nl = buf.indexOf(0x0a, offset);
    const hasNewline = nl !== -1;
    const lineEnd = hasNewline ? nl : buf.length;
    const isLastLine = !hasNewline || nl === buf.length - 1;
    const lineStr = buf.subarray(offset, lineEnd).toString('utf8').trim();
    const nextOffset = hasNewline ? nl + 1 : buf.length;

    if (lineStr.length === 0) {
      lastValidEndOffset = nextOffset;
      offset = nextOffset;
      continue;
    }

    let parsed;
    let valid = false;
    try {
      parsed = JSON.parse(lineStr);
      valid = isValidMeasurementRecord(parsed);
    } catch {
      valid = false;
    }

    if (valid && hasNewline) {
      records.push(parsed);
      lastValidEndOffset = nextOffset;
    } else if (valid && isLastLine && !hasNewline) {
      // Valid JSON object without trailing newline (e.g. truncated after '}' before '\n').
      records.push(parsed);
      lastValidEndOffset = nextOffset;
      if (repairTornLastLine && !endsWithNewline) {
        fs.appendFileSync(filePath, '\n');
      }
    } else if (isLastLine) {
      hadTornLastLine = true;
      if (repairTornLastLine) {
        fs.truncateSync(filePath, lastValidEndOffset);
      }
    } else {
      throw new Error(`Corrupt non-final JSONL line in ${filePath} at byte offset ${offset}`);
    }
    offset = nextOffset;
  }

  return { records, hadTornLastLine };
}

/**
 * Parse `/proc/<pid>/stat` safely even when `comm` contains spaces or ')'.
 */
function readProcStat(pid) {
  try {
    const raw = fs.readFileSync(`/proc/${pid}/stat`, 'utf8');
    const closeParen = raw.lastIndexOf(')');
    if (closeParen === -1) return null;
    const rest = raw.slice(closeParen + 2).trim().split(/\s+/);
    if (rest.length < 3) return null;
    const state = rest[0];
    const ppid = Number(rest[1]);
    const pgid = Number(rest[2]);
    if (!Number.isInteger(ppid) || !Number.isInteger(pgid)) return null;
    return { state, ppid, pgid };
  } catch {
    return null;
  }
}

function readProcEnvironHasRunId(pid, runId) {
  try {
    const buf = fs.readFileSync(`/proc/${pid}/environ`);
    const target = `FGOS_MEASURE_RUN_ID=${runId}`;
    const entries = buf.toString('utf8').split('\0');
    return entries.includes(target);
  } catch {
    return false;
  }
}

function readProcCmdlineHasLogDir(pid, logDir) {
  if (!logDir) return false;
  try {
    const buf = fs.readFileSync(`/proc/${pid}/cmdline`);
    const prefix = `${logDir}/`;
    const entries = buf.toString('utf8').split('\0');
    return entries.some((arg) => arg.startsWith(prefix) || arg === logDir);
  } catch {
    return false;
  }
}

/**
 * Find all live (non-zombie) PIDs provably belonging to this measurement run:
 * - rootPid itself
 * - processes in the run's process group (pgid === rootPgid)
 * - processes carrying FGOS_MEASURE_RUN_ID=<runId> in /proc/<pid>/environ
 * - tracer processes whose /proc/<pid>/cmdline references this run's unique logDir
 * - any transitive child (via ppid) of any matched process
 */
export function discoverRunPids({ rootPid, pgid, runId, logDir }) {
  let entries;
  try {
    entries = fs.readdirSync('/proc', { withFileTypes: true });
  } catch {
    return new Set();
  }

  const procs = new Map();
  const matched = new Set();
  const myPid = process.pid;

  for (const ent of entries) {
    if (!/^\d+$/.test(ent.name)) continue;
    const pid = Number(ent.name);
    if (pid <= 1 || pid === myPid) continue;
    const st = readProcStat(pid);
    if (!st || st.state === 'Z' || st.state === 'X') continue;
    procs.set(pid, st);

    if (
      pid === rootPid ||
      (pgid > 0 && st.pgid === pgid) ||
      readProcEnvironHasRunId(pid, runId) ||
      readProcCmdlineHasLogDir(pid, logDir)
    ) {
      matched.add(pid);
    }
  }

  // Transitive closure over parent-child ancestry so processes that called both
  // setsid() and env_clear() remain provably owned by this run.
  let grew = true;
  while (grew) {
    grew = false;
    for (const [pid, st] of procs) {
      if (!matched.has(pid) && matched.has(st.ppid)) {
        matched.add(pid);
        grew = true;
      }
    }
  }
  return matched;
}

function tryKill(pidOrNegPgid, sig) {
  try {
    process.kill(pidOrNegPgid, sig);
    return true;
  } catch {
    return false;
  }
}

function sleepMs(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/**
 * Spawn a single measurement command in its own process group (`detached: true`)
 * with an async wall-time limit. On timeout:
 * 1) Send SIGTERM to the entire process group and every provably owned process (including those that left the group).
 * 2) Wait up to `graceMs` for clean exit.
 * 3) Send SIGKILL to the process group and all provably owned processes until none remain.
 */
export async function runWithTimeout({
  cmd,
  args,
  cwd,
  env,
  timeoutMs,
  graceMs = 500,
  runId,
  logDir = null,
  maxBufferBytes = 64 * 1024 * 1024,
}) {
  return new Promise((resolve) => {
    const t0 = process.hrtime.bigint();
    let stdout = '';
    let stderr = '';
    let stdoutBytes = 0;
    let stderrBytes = 0;
    let timedOut = false;
    let settled = false;
    let childExited = false;
    let exitCode = null;
    let exitSignal = null;
    let spawnError = null;
    let closeDrainTimer = null;
    let timeoutTimer = null;

    const child = spawn(cmd, args, {
      cwd,
      env,
      detached: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });

    const childPid = child.pid ?? 0;

    const finish = () => {
      if (settled) return;
      settled = true;
      if (timeoutTimer) clearTimeout(timeoutTimer);
      if (closeDrainTimer) clearTimeout(closeDrainTimer);
      try {
        child.stdout?.destroy();
        child.stderr?.destroy();
      } catch {
        // ignore
      }
      const wallMs = Number(process.hrtime.bigint() - t0) / 1e6;
      resolve({
        timedOut,
        wallMs,
        exitCode,
        signal: exitSignal,
        stdout,
        stderr,
        spawnError,
      });
    };

    child.stdout?.on('data', (chunk) => {
      if (stdoutBytes < maxBufferBytes) {
        const str = chunk.toString('utf8');
        stdout += str;
        stdoutBytes += chunk.length;
      }
    });

    child.stderr?.on('data', (chunk) => {
      if (stderrBytes < maxBufferBytes) {
        const str = chunk.toString('utf8');
        stderr += str;
        stderrBytes += chunk.length;
      }
    });

    child.on('error', (err) => {
      spawnError = err;
      childExited = true;
      finish();
    });

    child.on('exit', (code, signal) => {
      childExited = true;
      exitCode = code;
      exitSignal = signal;
      if (!timedOut) {
        // Give stdio a brief drain window; do not hang if a non-timed-out background child inherited a pipe.
        closeDrainTimer = setTimeout(finish, 50);
      }
    });

    child.on('close', () => {
      if (!timedOut) {
        finish();
      }
    });

    const enforceTimeout = async () => {
      timedOut = true;
      if (childPid > 0) {
        const initialPids = discoverRunPids({
          rootPid: childPid,
          pgid: childPid,
          runId,
          logDir,
        });
        tryKill(-childPid, 'SIGTERM');
        for (const pid of initialPids) {
          tryKill(pid, 'SIGTERM');
        }

        const graceDeadline = Date.now() + graceMs;
        while (Date.now() < graceDeadline) {
          const alive = discoverRunPids({
            rootPid: childPid,
            pgid: childPid,
            runId,
            logDir,
          });
          if (childExited && alive.size === 0) {
            break;
          }
          await sleepMs(25);
        }

        // SIGKILL loop: re-scan in case a process forked during grace.
        const killDeadline = Date.now() + 1000;
        while (Date.now() < killDeadline) {
          const remaining = discoverRunPids({
            rootPid: childPid,
            pgid: childPid,
            runId,
            logDir,
          });
          if (childExited && remaining.size === 0) {
            break;
          }
          tryKill(-childPid, 'SIGKILL');
          for (const pid of remaining) {
            tryKill(pid, 'SIGKILL');
          }
          await sleepMs(20);
        }
      }
      finish();
    };

    timeoutTimer = setTimeout(() => {
      enforceTimeout().catch(() => finish());
    }, Math.max(1, Math.ceil(timeoutMs)));
  });
}

/**
 * Resolve the actual cargo toolchain executable path that `cargo test` sets as `CARGO`.
 */
export function resolveCargoExe(cwd) {
  const ru = spawnSync('rustup', ['which', 'cargo'], { cwd, encoding: 'utf8' });
  if (ru.status === 0 && ru.stdout.trim()) {
    return ru.stdout.trim();
  }
  if (process.env.CARGO) return process.env.CARGO;
  const wh = spawnSync('which', ['cargo'], { cwd, encoding: 'utf8' });
  if (wh.status === 0 && wh.stdout.trim()) {
    return wh.stdout.trim();
  }
  return 'cargo';
}

function parseSemverParts(version) {
  const m = String(version || '0.0.0').match(/^(\d+)\.(\d+)\.(\d+)(?:-([^+]+))?/);
  if (!m) {
    return { major: '0', minor: '0', patch: '0', pre: '' };
  }
  return {
    major: m[1],
    minor: m[2],
    patch: m[3],
    pre: m[4] ?? '',
  };
}

/**
 * Build an environment matching what `cargo test` sets for test binaries.
 */
export function buildCargoTestEnv(baseEnv, bin, targetDir, workspaceRoot, cargoExe) {
  const manifestDir = path.join(workspaceRoot, bin.manifestRelDir);
  const pkgEnv = bin.pkgEnv ?? {};
  const sv = parseSemverParts(bin.version);
  const depsDir = path.join(targetDir, 'debug', 'deps');
  const debugDir = path.join(targetDir, 'debug');

  const env = { ...baseEnv };
  env.CARGO = cargoExe;
  env.CARGO_MANIFEST_DIR = manifestDir;
  env.CARGO_MANIFEST_PATH = pkgEnv.manifestPath ?? path.join(manifestDir, 'Cargo.toml');
  env.CARGO_PKG_AUTHORS = pkgEnv.authors ?? '';
  env.CARGO_PKG_DESCRIPTION = pkgEnv.description ?? '';
  env.CARGO_PKG_HOMEPAGE = pkgEnv.homepage ?? '';
  env.CARGO_PKG_LICENSE = pkgEnv.license ?? '';
  env.CARGO_PKG_LICENSE_FILE = pkgEnv.licenseFile ?? '';
  env.CARGO_PKG_NAME = bin.package;
  env.CARGO_PKG_README = pkgEnv.readme ?? '';
  env.CARGO_PKG_REPOSITORY = pkgEnv.repository ?? '';
  env.CARGO_PKG_RUST_VERSION = pkgEnv.rustVersion ?? '';
  env.CARGO_PKG_VERSION = bin.version;
  env.CARGO_PKG_VERSION_MAJOR = sv.major;
  env.CARGO_PKG_VERSION_MINOR = sv.minor;
  env.CARGO_PKG_VERSION_PATCH = sv.patch;
  env.CARGO_PKG_VERSION_PRE = sv.pre;

  if (bin.targetKind === 'test' && pkgEnv.binExes && typeof pkgEnv.binExes === 'object') {
    for (const [binName, exeInfo] of Object.entries(pkgEnv.binExes)) {
      let resolved = exeInfo.executable;
      if (!fs.existsSync(resolved) && exeInfo.relToTarget && targetDir) {
        resolved = path.join(targetDir, exeInfo.relToTarget);
      }
      env[`CARGO_BIN_EXE_${binName}`] = resolved;
    }
  }

  env.LD_LIBRARY_PATH = [depsDir, debugDir, env.LD_LIBRARY_PATH].filter(Boolean).join(':');
  env.PATH = [debugDir, env.PATH].filter(Boolean).join(':');
  // Never inherit Cargo runner env into inner cargo calls inside tests
  delete env.CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER;
  return env;
}

export function parseLibtestOutput(stdout, stderr) {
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

export function dirStats(dir) {
  if (!dir || !fs.existsSync(dir)) return { logFiles: 0, logBytes: 0 };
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
