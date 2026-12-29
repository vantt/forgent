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
 * Resolve a compiled binary path if it exists on disk, or return null.
 */
export function resolveExecutableIfExists(bin, targetDir) {
  if (bin.executable && fs.existsSync(bin.executable)) {
    return bin.executable;
  }
  if (bin.executableRelToTarget && targetDir) {
    const candidate = path.join(targetDir, bin.executableRelToTarget);
    if (fs.existsSync(candidate)) return candidate;
  }
  return null;
}

/**
 * Resolve a compiled binary path or throw if missing.
 */
export function resolveExecutable(bin, targetDir) {
  const found = resolveExecutableIfExists(bin, targetDir);
  if (found) return found;
  throw new Error(`Compiled binary missing for ${bin.id}: ${bin.executable} (run compile.mjs first)`);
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
    if (rest.length < 20) return null;
    const state = rest[0];
    const ppid = Number(rest[1]);
    const pgid = Number(rest[2]);
    const startTime = rest[19];
    if (!Number.isInteger(ppid) || !Number.isInteger(pgid) || !startTime) return null;
    return { state, ppid, pgid, startTime };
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
 * - any direct child of the per-run PR_SET_CHILD_SUBREAPER process (`subreaperPid`)
 * - rootPid itself
 * - processes in the run's process group (pgid === pgid)
 * - processes carrying FGOS_MEASURE_RUN_ID=<runId> in /proc/<pid>/environ
 * - tracer processes whose /proc/<pid>/cmdline references this run's unique logDir
 * - processes previously proven in `seenPids` with matching kernel startTime
 * - any transitive child (via ppid) of any matched process
 */
export function discoverRunPids({
  subreaperPid = 0,
  rootPid = 0,
  pgid = 0,
  runId,
  logDir,
  seenPids = null,
}) {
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
    if (pid <= 1 || pid === myPid || (subreaperPid > 0 && pid === subreaperPid)) continue;
    const st = readProcStat(pid);
    if (!st || st.state === 'Z' || st.state === 'X') continue;
    procs.set(pid, st);

    if (
      (subreaperPid > 0 && st.ppid === subreaperPid) ||
      (rootPid > 0 && pid === rootPid) ||
      (pgid > 0 && st.pgid === pgid) ||
      (runId && readProcEnvironHasRunId(pid, runId)) ||
      readProcCmdlineHasLogDir(pid, logDir) ||
      (seenPids && seenPids.get(pid) === st.startTime)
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

  if (seenPids) {
    for (const pid of matched) {
      const st = procs.get(pid);
      if (st) {
        seenPids.set(pid, st.startTime);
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

function resolvePython3Exe() {
  const res = spawnSync('which', ['python3'], { encoding: 'utf8' });
  if (res.status === 0 && res.stdout.trim()) {
    return res.stdout.trim().split('\n')[0];
  }
  if (fs.existsSync('/usr/bin/python3')) {
    return '/usr/bin/python3';
  }
  throw new Error('python3 is required for PR_SET_CHILD_SUBREAPER timeout cleanup');
}

const PYTHON3_EXE = resolvePython3Exe();

// Per-run subreaper: enables PR_SET_CHILD_SUBREAPER so even double-forked, setsid(),
// env_clear() descendants reparent to this process instead of PID 1, and stays alive
// until Node closes stdin after confirming all descendants are dead.
const SUBREAPER_PY = `
import ctypes, json, os, signal, sys, time
libc = ctypes.CDLL("libc.so.6", use_errno=True)
if libc.prctl(36, 1, 0, 0, 0) != 0:
    os._exit(126)
cmd = sys.argv[1]
args = sys.argv[1:]
err_r, err_w = os.pipe()
os.set_inheritable(err_w, False)
t0 = time.monotonic_ns()
pid = os.fork()
if pid == 0:
    os.close(err_r)
    try:
        os.setpgid(0, 0)
        devnull = os.open(os.devnull, os.O_RDONLY)
        os.dup2(devnull, 0)
        if devnull > 2:
            os.close(devnull)
        try:
            os.close(3)
        except OSError:
            pass
        os.execvp(cmd, args)
    except OSError as e:
        msg = f"{e.strerror or str(e)}".encode("utf-8", "replace")
        os.write(err_w, msg)
        os._exit(127)
os.close(err_w)
try:
    os.setpgid(pid, pid)
except OSError:
    pass
err_data = b""
while True:
    chunk = os.read(err_r, 4096)
    if not chunk:
        break
    err_data += chunk
os.close(err_r)
def send(obj):
    os.write(3, (json.dumps(obj) + "\\n").encode("utf-8"))
if err_data:
    try:
        os.waitpid(pid, 0)
    except OSError:
        pass
    send({"spawnError": err_data.decode("utf-8", "replace")})
    os.close(3)
    os._exit(0)
send({"pid": pid})
exit_code = None
sig_name = None
try:
    _, status = os.waitpid(pid, 0)
    t1 = time.monotonic_ns()
    if os.WIFEXITED(status):
        exit_code = os.WEXITSTATUS(status)
    elif os.WIFSIGNALED(status):
        sig_num = os.WTERMSIG(status)
        try:
            sig_name = signal.Signals(sig_num).name
        except ValueError:
            sig_name = f"SIG{sig_num}"
except OSError:
    t1 = time.monotonic_ns()
send({"exitCode": exit_code, "signal": sig_name, "wallMs": (t1 - t0) / 1e6})
os.close(3)
while True:
    try:
        if not os.read(0, 1):
            break
    except InterruptedError:
        continue
    except OSError:
        break
while True:
    try:
        p, _ = os.waitpid(-1, os.WNOHANG)
        if p <= 0:
            break
    except OSError:
        break
`;

/**
 * Spawn a single measurement command inside a per-run PR_SET_CHILD_SUBREAPER
 * supervisor and its own process group with an async wall-time limit. On timeout:
 * 1) Send SIGTERM to the target process group and every provably owned descendant
 *    (including orphaned, setsid(), env_clear() processes reparented to the subreaper).
 * 2) Wait up to `graceMs` for clean exit.
 * 3) Send SIGKILL to the process group and all remaining owned processes until none remain.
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
    let targetExited = false;
    let targetPid = 0;
    let targetWallMs = null;
    let exitCode = null;
    let exitSignal = null;
    let spawnError = null;
    let closeDrainTimer = null;
    let timeoutTimer = null;
    let ctrlBuf = '';

    const child = spawn(PYTHON3_EXE, ['-E', '-s', '-c', SUBREAPER_PY, cmd, ...args], {
      cwd,
      env,
      detached: true,
      stdio: ['pipe', 'pipe', 'pipe', 'pipe'],
    });

    const subreaperPid = child.pid ?? 0;

    const closeSubreaperStdin = () => {
      try {
        if (child.stdin && !child.stdin.destroyed) {
          child.stdin.end();
        }
      } catch {
        // ignore
      }
    };

    child.stdin?.on('error', () => {
      // ignore EPIPE if subreaper exited early
    });

    const finish = () => {
      if (settled) return;
      settled = true;
      if (timeoutTimer) clearTimeout(timeoutTimer);
      if (closeDrainTimer) clearTimeout(closeDrainTimer);
      closeSubreaperStdin();
      try {
        child.stdout?.destroy();
        child.stderr?.destroy();
        child.stdio?.[3]?.destroy();
      } catch {
        // ignore
      }
      const wallMs =
        !timedOut && typeof targetWallMs === 'number'
          ? targetWallMs
          : Number(process.hrtime.bigint() - t0) / 1e6;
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

    child.stdio?.[3]?.on('data', (chunk) => {
      ctrlBuf += chunk.toString('utf8');
      let nl;
      while ((nl = ctrlBuf.indexOf('\n')) !== -1) {
        const line = ctrlBuf.slice(0, nl).trim();
        ctrlBuf = ctrlBuf.slice(nl + 1);
        if (!line) continue;
        let msg;
        try {
          msg = JSON.parse(line);
        } catch {
          continue;
        }
        if (typeof msg.pid === 'number') {
          targetPid = msg.pid;
        } else if (typeof msg.spawnError === 'string') {
          spawnError = new Error(msg.spawnError);
          targetExited = true;
          closeSubreaperStdin();
          if (!timedOut) finish();
        } else if ('exitCode' in msg) {
          targetExited = true;
          exitCode = msg.exitCode;
          exitSignal = msg.signal ?? null;
          targetWallMs = typeof msg.wallMs === 'number' ? msg.wallMs : null;
          if (!timedOut) {
            closeSubreaperStdin();
            // Give stdio a brief drain window; do not hang if a non-timed-out background child inherited a pipe.
            closeDrainTimer = setTimeout(finish, 50);
          }
        }
      }
    });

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
      if (!targetExited && !spawnError && !timedOut) {
        exitCode = code;
        exitSignal = signal;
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
      if (subreaperPid > 0) {
        const seenPids = new Map();
        const scan = () =>
          discoverRunPids({
            subreaperPid,
            rootPid: targetPid,
            pgid: targetPid,
            runId,
            logDir,
            seenPids,
          });

        const initialPids = scan();
        if (targetPid > 0) tryKill(-targetPid, 'SIGTERM');
        for (const pid of initialPids) {
          tryKill(pid, 'SIGTERM');
        }

        const graceDeadline = Date.now() + graceMs;
        while (Date.now() < graceDeadline) {
          const alive = scan();
          if (alive.size === 0 && (targetExited || targetPid === 0)) {
            break;
          }
          await sleepMs(25);
        }

        // SIGKILL loop: re-scan in case a process forked during grace.
        const killDeadline = Date.now() + 2000;
        while (Date.now() < killDeadline) {
          const remaining = scan();
          if (remaining.size === 0 && (targetExited || targetPid === 0)) {
            break;
          }
          if (targetPid > 0) tryKill(-targetPid, 'SIGKILL');
          for (const pid of remaining) {
            tryKill(pid, 'SIGKILL');
          }
          await sleepMs(20);
        }

        closeSubreaperStdin();
        const reapDeadline = Date.now() + 200;
        while (!childExited && Date.now() < reapDeadline) {
          await sleepMs(10);
        }
        if (!childExited) {
          tryKill(subreaperPid, 'SIGKILL');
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
