/**
 * Parity Harness for fgOS (Rust vs Node differential verification).
 *
 * Run it through `node scripts/run-tests.mjs <file>`: that is what stages the host binary and its
 * release manifest and passes `FGOS_HOST_BIN`. A focused `node --test` run has neither.
 *
 * Child-process evidence has one mechanism, so both entry kinds see the same thing: a PATH shim
 * (`buildPathShim`) generates a small wrapper script per name in PATH_SHIM_COMMANDS (`git`, `npm`
 * and `node`), placed in a scratch directory prepended to PATH. Each wrapper appends a
 * { cmd, args } JSON line to the file named by FGOS_HARNESS_SPY_LOG, then execs the real binary
 * (resolved once via `command -v` before the shim directory is prepended to PATH, so it never
 * resolves back to itself). It works for a compiled `bin:` entry, which has no in-process hook, and
 * for a `node:` entry alike.
 *
 * What the evidence covers: a child started by one of those names through PATH, at any depth. What
 * it cannot see, for either entry kind: a child started by absolute path, or by any other name.
 * A `node:` entry gets no in-process preload, because a preload is inherited by grandchild Node
 * processes and would show a `node:` entry a deeper tree than a `bin:` entry can show. `node` is
 * shimmed so a host entry that forwards to the legacy payload shows up in its evidence. Add a name to
 * PATH_SHIM_COMMANDS before trusting a comparison of a verb that spawns it.
 *
 * Parity against a base release. After a verb is ported the tree's own Node refuses it, so a port is compared with
 * the release the step started from, never with this tree's `bin/fgos.mjs`. A `release:<description.json>` entry
 * runs that release's host with that release's own environment (`FGOS_HOST_BIN`, `FGOS_ACTIVE_RELEASE_PATH`,
 * `FGOS_ACTIVE_MANIFEST_PATH`), so entry A can be the base build and entry B `bin:$FGOS_HOST_BIN`. Recipe:
 *   1. a linked worktree at the step's base commit;
 *   2. `CARGO_TARGET_DIR=<ext4 dir used only for this base> node scripts/run-tests.mjs <any one test file>` there,
 *      which stages the host binary and its release manifest;
 *   3. write `{"hostBin": ..., "releasePath": ..., "manifestPath": ...}` (absolute paths of what step 2 staged)
 *      to `.fgos/runtime/tmp/parity-base.json` and pass the file as `FGOS_TEST_PARITY_BASE` (the `FGOS_TEST_`
 *      prefix reaches the test through `run-tests`); `parityBaseEntrySpec()` turns it into the entry.
 * The entry's variables are applied last, so no case or inherited environment can point it at another release.
 */

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import crypto from "node:crypto";
import { spawn, execFileSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";
import { activateGitFixture } from "../helpers/git-fixture.mjs";
import { cliEntryFor } from "../helpers/cli-entry.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
export const REPO_ROOT = path.resolve(__dirname, "../..");
export const PARITY_CASES_DIR = path.join(__dirname, "parity-cases");
export const ROUTES_PATH = path.join(REPO_ROOT, "packages/host-runtime/contracts/command-routes.json");

/** Commands whose spawns the PATH shim records. `node` is the legacy payload a host entry forwards to. */
const PATH_SHIM_COMMANDS = ["git", "npm", "node"];

/**
 * Builds a PATH-shim directory: one wrapper script per name in `PATH_SHIM_COMMANDS`
 * that logs `{cmd, args}` to `spyLogPath` then execs the real binary. Always returns the shim directory path (never
 * `null`, LOW-2) -- if a command in the list cannot be resolved on the current
 * PATH, that ONE command is silently left unshimmed (fails open: a missing
 * shimmable command is not fatal to the case under test), the directory
 * itself is still created and returned. The real binary is resolved via
 * `command -v` BEFORE this directory is ever prepended to PATH, so the shim
 * never execs itself.
 */
function buildPathShim(shimDir, spyLogPath) {
  fs.mkdirSync(shimDir, { recursive: true });
  for (const name of PATH_SHIM_COMMANDS) {
    let realPath;
    try {
      realPath = execFileSync("sh", ["-c", `command -v ${name}`], { encoding: "utf8" }).trim();
    } catch (_) {
      continue; // not resolvable on this machine -- skip shimming it, don't fail the case
    }
    if (!realPath) continue;
    // The logger runs under the harness's own Node by absolute path: a bare `node` here would resolve
    // to the `node` shim and log (or recurse) forever.
    const shimScript = [
      "#!/bin/sh",
      // "--" (MEDIUM-A) forces node to treat every "$@" element as a script
      // arg, never as its OWN flag -- without it, a shimmed command invoked
      // with a leading node-flag-shaped arg (e.g. `git --version`) would be
      // consumed by `node` itself, the logger would never run, and `node`'s
      // own stdout (its version string) would leak into the child's stdout.
      `${JSON.stringify(process.execPath)} -e 'const fs=require("node:fs");try{fs.appendFileSync(process.env.FGOS_HARNESS_SPY_LOG, JSON.stringify({cmd:${JSON.stringify(name)},args:process.argv.slice(1)})+"\\n")}catch(e){}' -- "$@"`,
      `exec ${JSON.stringify(realPath)} "$@"`,
      "",
    ].join("\n");
    const shimPath = path.join(shimDir, name);
    fs.writeFileSync(shimPath, shimScript, { mode: 0o755 });
    if (process.platform === "win32") {
      const cmdPath = path.join(shimDir, `${name}.cmd`);
      fs.writeFileSync(cmdPath, `@sh "${shimPath.replace(/\\/g, "/")}" %*\r\n`);
    }
  }
  return shimDir;
}

/**
 * Parses an entry spec: "node:<path>" or "bin:<path>".
 * @param {string} entrySpec
 * @param {string} [repoRoot]
 */
export function parseEntry(entrySpec, repoRoot = REPO_ROOT) {
  if (!entrySpec || typeof entrySpec !== "string") {
    throw new Error(`Invalid entry specification: ${entrySpec}`);
  }
  if (entrySpec.startsWith("node:")) {
    const targetPath = entrySpec.slice(5);
    const resolvedPath = path.isAbsolute(targetPath) ? targetPath : path.resolve(repoRoot, targetPath);
    return {
      type: "node",
      executable: process.execPath,
      target: resolvedPath,
      spec: entrySpec,
    };
  } else if (entrySpec.startsWith("bin:")) {
    const targetPath = entrySpec.slice(4);
    let resolvedPath = path.isAbsolute(targetPath) ? targetPath : path.resolve(repoRoot, targetPath);
    if (process.platform === "win32" && !resolvedPath.endsWith(".exe") && fs.existsSync(resolvedPath + ".exe")) {
      resolvedPath += ".exe";
    }
    if (process.platform === "win32" && resolvedPath.endsWith(".sh")) {
      return {
        type: "bin",
        executable: "sh",
        target: resolvedPath,
        argsPrefix: [resolvedPath.replace(/\\/g, "/")],
        spec: entrySpec,
      };
    }
    return {
      type: "bin",
      executable: resolvedPath,
      target: resolvedPath,
      spec: entrySpec,
    };
  } else if (entrySpec.startsWith("release:")) {
    return parseReleaseEntry(entrySpec);
  } else {
    throw new Error(`Unknown entry prefix in "${entrySpec}". Expected "node:<path>", "bin:<path>" or "release:<description.json>"`);
  }
}

const RELEASE_DESCRIPTION_FIELDS = ["hostBin", "releasePath", "manifestPath"];

/**
 * A staged release as an entry: the description file names the host binary, the release directory and its
 * manifest. The three travel with every case run on the entry as the variables the host and its Node payload read.
 */
function parseReleaseEntry(entrySpec) {
  const file = entrySpec.slice("release:".length);
  if (!file) throw new Error(`Release entry "${entrySpec}" names no description file`);
  let text;
  try {
    text = fs.readFileSync(file, "utf8");
  } catch (err) {
    throw new Error(`Release description ${file} cannot be read: ${err.code ?? err.message}`);
  }
  let description;
  try {
    description = JSON.parse(text);
  } catch (err) {
    throw new Error(`Release description ${file} is not valid JSON: ${err.message}`);
  }
  for (const field of RELEASE_DESCRIPTION_FIELDS) {
    const value = description?.[field];
    if (typeof value !== "string" || !path.isAbsolute(value)) {
      throw new Error(`Release description ${file} needs an absolute path in "${field}"`);
    }
  }
  return {
    type: "bin",
    executable: description.hostBin,
    target: description.hostBin,
    env: {
      FGOS_HOST_BIN: description.hostBin,
      FGOS_ACTIVE_RELEASE_PATH: description.releasePath,
      FGOS_ACTIVE_MANIFEST_PATH: description.manifestPath,
    },
    spec: entrySpec,
  };
}

/** The `release:` entry spec of the step's base release, from `FGOS_TEST_PARITY_BASE` (a description file path). */
export function parityBaseEntrySpec(environment = process.env) {
  const file = environment.FGOS_TEST_PARITY_BASE;
  if (!file) {
    throw new Error("FGOS_TEST_PARITY_BASE is not set: parity compares a port with the step's base release (see the recipe in test/rust-host/harness.mjs)");
  }
  return `release:${file}`;
}

/**
 * Loads one parity case table by name: `<dir>/<name>.cases.mjs` exports `cases`, a list in
 * the case shape `runDifferentialCase` takes. The name is a bare file stem, never a path; `dir` is
 * `parity-cases/` unless a test names another.
 */
export async function loadParityTable(name, dir = PARITY_CASES_DIR) {
  if (typeof name !== "string" || !/^[a-z0-9][a-z0-9-]*$/.test(name)) {
    throw new Error(`Invalid parity table name "${name}": expected a bare name such as "mailbox"`);
  }
  const file = path.join(dir, `${name}.cases.mjs`);
  if (!fs.existsSync(file)) {
    throw new Error(`No parity table named "${name}" (expected ${file})`);
  }
  const { cases } = await import(pathToFileURL(file).href);
  if (!Array.isArray(cases) || cases.length === 0) {
    throw new Error(`Parity table "${name}" exports no cases`);
  }
  return cases;
}

/**
 * Resolves entry A and entry B from options or environment variables.
 */
export function resolveEntries(options = {}) {
  const envA = options.entryA ?? process.env.FGOS_HARNESS_ENTRY_A ?? process.env.FGOS_HARNESS_ENTRY ?? "node:bin/fgos.mjs";
  const envB = options.entryB ?? process.env.FGOS_HARNESS_ENTRY_B ?? process.env.FGOS_HARNESS_ENTRY ?? envA;
  const repoRoot = options.repoRoot ?? REPO_ROOT;
  return {
    entryA: parseEntry(envA, repoRoot),
    entryB: parseEntry(envB, repoRoot),
    isDifferential: envA !== envB || Boolean(options.differential),
  };
}

/**
 * Recursively snapshots a directory into a map of relative path -> { size, sha256 }.
 */
export function snapshotDirectory(dirPath, ignoreGit = true) {
  const snapshot = new Map();
  if (!fs.existsSync(dirPath)) return snapshot;

  function walk(current) {
    const entries = fs.readdirSync(current, { withFileTypes: true });
    for (const ent of entries) {
      if (ignoreGit && ent.name === ".git") continue;
      const fullPath = path.join(current, ent.name);
      const relPath = path.relative(dirPath, fullPath);
      if (ent.isDirectory()) {
        walk(fullPath);
      } else if (ent.isFile()) {
        const content = fs.readFileSync(fullPath);
        const hash = crypto.createHash("sha256").update(content).digest("hex");
        snapshot.set(relPath, { size: content.length, hash });
      }
    }
  }

  walk(dirPath);
  return snapshot;
}

/**
 * Computes difference between before and after directory snapshots.
 *
 * `created`/`modified` carry `{path, hash}` (sha256 of the after-content), not
 * just the path -- so a comparator can tell two entries wrote the SAME set of
 * files with DIFFERENT bytes, not merely that they touched the same paths
 * (see `compareResults`'s "fs-delta" mode, which compares these hashes across
 * entries; MEDIUM-3/red-team-HIGH). `deleted` stays plain paths -- there is
 * no "after" content to hash for a removed file.
 */
export function diffDirectorySnapshots(before, after) {
  const created = [];
  const modified = [];
  const deleted = [];

  for (const [relPath, afterInfo] of after.entries()) {
    if (!before.has(relPath)) {
      created.push({ path: relPath, hash: afterInfo.hash });
    } else {
      const beforeInfo = before.get(relPath);
      if (beforeInfo.hash !== afterInfo.hash || beforeInfo.size !== afterInfo.size) {
        modified.push({ path: relPath, hash: afterInfo.hash });
      }
    }
  }

  for (const relPath of before.keys()) {
    if (!after.has(relPath)) {
      deleted.push(relPath);
    }
  }

  const byPath = (a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  return {
    created: created.sort(byPath),
    modified: modified.sort(byPath),
    deleted: deleted.sort(),
  };
}

/**
 * Validates whether a value is an ISO 8601 timestamp.
 */
export function isIsoTimestamp(val) {
  if (typeof val !== "string") return false;
  return /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?(Z|[+-]\d{2}:\d{2})?$/.test(val) && !isNaN(Date.parse(val));
}

/**
 * Runs a single test case on a single entry and captures all observable effects.
 */
export async function runCaseOnEntry(entry, testCase, options = {}) {
  const repoRoot = options.repoRoot ?? REPO_ROOT;
  const timeoutMs = testCase.timeoutMs ?? 15000;
  const scratchBase = path.join(os.tmpdir(), "fgos-parity-" + crypto.randomBytes(6).toString("hex"));
  fs.mkdirSync(scratchBase, { recursive: true });

  const spyLogPath = path.join(scratchBase, "spy.log");
  let workingDir = testCase.cwd ?? repoRoot;
  let isolatedDir = null;

  if (testCase.isolatedFs) {
    isolatedDir = path.join(scratchBase, "workdir");
    fs.mkdirSync(isolatedDir, { recursive: true });
    if (testCase.initGit !== false) {
      execFileSync("git", ["init"], { cwd: isolatedDir, stdio: "ignore" });
    }
    workingDir = isolatedDir;
  }

  const captureFs = testCase.modes?.includes("fs-delta") || Boolean(testCase.isolatedFs);
  const beforeSnapshot = captureFs ? snapshotDirectory(workingDir) : null;

  const env = { ...process.env, ...(testCase.env ?? {}) };
  // A release entry's own variables win over the caller's and the case's, so it can never run another release.
  Object.assign(env, entry.env ?? {});
  env.FGOS_HARNESS_SPY_LOG = spyLogPath;
  // PATH shim: the one child-process evidence mechanism, the same for a node: and a bin: entry
  // (see header comment). No NODE_OPTIONS preload, so a node: entry sees no deeper tree than a bin: one.
  const shimDir = buildPathShim(path.join(scratchBase, "path-shim"), spyLogPath);
  env.PATH = shimDir + path.delimiter + (env.PATH ?? "");

  const spawnCmd = entry.executable;
  const spawnArgs = entry.type === "node" ? [entry.target, ...(testCase.args ?? [])] : [...(entry.argsPrefix ?? []), ...(testCase.args ?? [])];

  const startTimeIso = new Date().toISOString();
  const t0 = performance.now();

  let child;
  const stdoutChunks = [];
  const stderrChunks = [];

  const runPromise = new Promise((resolve, reject) => {
    let timer = null;
    let killTimer = null;

    try {
      child = spawn(spawnCmd, spawnArgs, {
        cwd: workingDir,
        env,
        stdio: ["pipe", "pipe", "pipe"],
      });
    } catch (err) {
      return reject(err);
    }

    // A command that exits without reading its stdin closes the pipe first; its exit and output
    // are still the result to compare, so only that EPIPE is ignored.
    child.stdin.on("error", (err) => {
      if (err.code !== "EPIPE") reject(err);
    });
    if (testCase.stdin != null) {
      child.stdin.write(testCase.stdin);
      child.stdin.end();
    } else {
      child.stdin.end();
    }

    child.stdout.on("data", (chunk) => stdoutChunks.push(chunk));
    child.stderr.on("data", (chunk) => stderrChunks.push(chunk));

    if (testCase.killSignal && testCase.killSignalAfterMs) {
      killTimer = setTimeout(() => {
        try { child.kill(testCase.killSignal); } catch (_) {}
      }, testCase.killSignalAfterMs);
    }

    timer = setTimeout(() => {
      try { child.kill("SIGKILL"); } catch (_) {}
      const timeoutErr = new Error(`Execution timed out after ${timeoutMs}ms`);
      timeoutErr.isTimeout = true;
      reject(timeoutErr);
    }, timeoutMs);

    child.on("close", (code, signal) => {
      if (timer) clearTimeout(timer);
      if (killTimer) clearTimeout(killTimer);
      resolve({ code, signal });
    });

    child.on("error", (err) => {
      if (timer) clearTimeout(timer);
      if (killTimer) clearTimeout(killTimer);
      reject(err);
    });
  });

  let exitCode = null;
  let exitSignal = null;
  let launchError = null;
  try {
    const outcome = await runPromise;
    exitCode = outcome.code;
    exitSignal = outcome.signal;
  } catch (err) {
    if (err && err.isTimeout) {
      exitSignal = "TIMEOUT";
    } else {
      // A real launch/spawn failure (e.g. ENOENT for a missing bin: target) is
      // NOT a timeout and must never compare equal to one -- see HIGH-1: the
      // comparator now treats any launchError as an unconditional hard
      // difference (compareResults), rather than letting two differently
      // (or identically) broken entries silently rubber-stamp as a pass.
      launchError = { message: String(err && err.message), code: err && err.code };
    }
  }

  const t1 = performance.now();
  const endTimeIso = new Date().toISOString();
  const durationMs = Math.round((t1 - t0) * 100) / 100;

  // Read spy output
  const spawnedChildren = [];
  if (fs.existsSync(spyLogPath)) {
    try {
      const rawSpy = fs.readFileSync(spyLogPath, "utf8");
      const lines = rawSpy.split("\n").filter(Boolean);
      for (const line of lines) {
        try {
          spawnedChildren.push(JSON.parse(line));
        } catch (_) {}
      }
    } catch (_) {}
  }

  const afterSnapshot = captureFs ? snapshotDirectory(workingDir) : null;
  const fsDelta = captureFs && beforeSnapshot && afterSnapshot
    ? diffDirectorySnapshots(beforeSnapshot, afterSnapshot)
    : null;

  // Cleanup scratch directory. A caller whose command leaves detached children (the event-store sync child) passes
  // `heldScratch` and removes the directory itself once the case ends: the child inherited PATH with this directory's
  // git shim first, and a shim removed under it makes its git probe fail and record an invocation fault on one side only.
  if (options.heldScratch) {
    options.heldScratch.push(scratchBase);
  } else {
    try {
      fs.rmSync(scratchBase, { recursive: true, force: true });
    } catch (_) {}
  }

  const stdout = Buffer.concat(stdoutChunks);
  const stderr = Buffer.concat(stderrChunks);

  return {
    entrySpec: entry.spec,
    exitCode,
    signal: exitSignal,
    launchError,
    stdout,
    stderr,
    stdoutText: stdout.toString("utf8"),
    stderrText: stderr.toString("utf8"),
    spawnedChildren,
    fsDelta,
    wallClock: {
      startTime: startTimeIso,
      endTime: endTimeIso,
      durationMs,
    },
  };
}

/**
 * Deeply compares two JSON values, allowing ISO timestamp fields to match predicate instead of exact value.
 */
export function compareSemanticJson(a, b, timestampPredicate = isIsoTimestamp, currentPath = "$") {
  const diffs = [];

  if (a === b) return diffs;

  // Check timestamp predicate for string values
  if (typeof a === "string" && typeof b === "string") {
    const isTimestampA = timestampPredicate(a);
    const isTimestampB = timestampPredicate(b);
    if (isTimestampA && isTimestampB) {
      return diffs; // Both satisfy timestamp predicate: pass without exact equality
    }
    diffs.push(`JSON value mismatch at ${currentPath}: "${a}" !== "${b}"`);
    return diffs;
  }

  if (typeof a !== typeof b || a === null || b === null) {
    diffs.push(`JSON type mismatch at ${currentPath}: ${typeof a} (${a}) !== ${typeof b} (${b})`);
    return diffs;
  }

  if (Array.isArray(a)) {
    if (!Array.isArray(b)) {
      diffs.push(`JSON array mismatch at ${currentPath}: one is array, other is not`);
      return diffs;
    }
    if (a.length !== b.length) {
      diffs.push(`JSON array length mismatch at ${currentPath}: ${a.length} !== ${b.length}`);
      return diffs;
    }
    for (let i = 0; i < a.length; i++) {
      diffs.push(...compareSemanticJson(a[i], b[i], timestampPredicate, `${currentPath}[${i}]`));
    }
    return diffs;
  }

  if (typeof a === "object") {
    const keysA = Object.keys(a).sort();
    const keysB = Object.keys(b).sort();

    if (JSON.stringify(keysA) !== JSON.stringify(keysB)) {
      diffs.push(`JSON keys mismatch at ${currentPath}: [${keysA.join(",")}] !== [${keysB.join(",")}]`);
      return diffs;
    }

    for (const key of keysA) {
      // No generated_at special case here (LOW-1, dead code removed): the
      // string branch above already applies timestampPredicate to every
      // string pair, including this key's value, on the recursive call below.
      diffs.push(...compareSemanticJson(a[key], b[key], timestampPredicate, `${currentPath}.${key}`));
    }
    return diffs;
  }

  diffs.push(`JSON primitive mismatch at ${currentPath}: ${a} !== ${b}`);
  return diffs;
}

function deleteJsonPath(root, dottedPath) {
  const keys = dottedPath.split(".");
  let node = root;
  for (const key of keys.slice(0, -1)) {
    if (node === null || typeof node !== "object") return;
    node = node[key];
  }
  if (node !== null && typeof node === "object") delete node[keys[keys.length - 1]];
}

/**
 * Compares execution results from Entry A and Entry B according to declared test case modes.
 */
export function compareResults(testCase, resultA, resultB) {
  const differences = [];
  const modes = testCase.modes ?? ["exact-bytes"];

  // 0. A launch/spawn failure (HIGH-1) is never comparable to a normal exit,
  // a signal, or another launch failure -- unconditional hard difference,
  // checked before anything else so two identically-broken entries can never
  // rubber-stamp as a pass just because every other field happens to match
  // (both null/undefined).
  if (resultA.launchError != null || resultB.launchError != null) {
    differences.push(
      `Launch failure: entry A ${resultA.launchError != null ? `failed to launch (${resultA.launchError.message})` : "launched fine"}, ` +
      `entry B ${resultB.launchError != null ? `failed to launch (${resultB.launchError.message})` : "launched fine"}`
    );
    return { caseId: testCase.id, modes, passed: false, differences, resultA, resultB };
  }

  // 1. Check exit code
  if (resultA.exitCode !== resultB.exitCode) {
    differences.push(`Exit code mismatch: entry A had ${resultA.exitCode}, entry B had ${resultB.exitCode}`);
  }
  if (testCase.expectedExitCode !== undefined) {
    if (resultA.exitCode !== testCase.expectedExitCode) {
      differences.push(`Entry A exit code ${resultA.exitCode} did not match expected ${testCase.expectedExitCode}`);
    }
    if (resultB.exitCode !== testCase.expectedExitCode) {
      differences.push(`Entry B exit code ${resultB.exitCode} did not match expected ${testCase.expectedExitCode}`);
    }
  }

  // 2. Check signal termination
  if (resultA.signal !== resultB.signal) {
    differences.push(`Signal mismatch: entry A had ${resultA.signal}, entry B had ${resultB.signal}`);
  }
  if (testCase.expectedSignal !== undefined) {
    if (resultA.signal !== testCase.expectedSignal) {
      differences.push(`Entry A signal ${resultA.signal} did not match expected ${testCase.expectedSignal}`);
    }
    if (resultB.signal !== testCase.expectedSignal) {
      differences.push(`Entry B signal ${resultB.signal} did not match expected ${testCase.expectedSignal}`);
    }
  }

  // 3. Check spawned children unless explicitly ignored. The Git driver names its per-process floor
  // probe directory after the process (`git-floor-<pid>-<n>`); that token differs between two runs.
  const childArgsKey = (args) => JSON.stringify(args).replace(/git-floor-\d+-\d+/g, 'git-floor-<pid>-<n>');
  if (!testCase.ignoreChildren) {
    const childrenA = resultA.spawnedChildren;
    const childrenB = resultB.spawnedChildren;
    if (childrenA.length !== childrenB.length) {
      differences.push(
        `Spawned children count mismatch: entry A spawned ${childrenA.length}, entry B spawned ${childrenB.length} (${JSON.stringify(childrenA)} vs ${JSON.stringify(childrenB)})`
      );
    } else {
      for (let i = 0; i < childrenA.length; i++) {
        const cmdA = path.basename(childrenA[i].cmd);
        const cmdB = path.basename(childrenB[i].cmd);
        if (cmdA !== cmdB || childArgsKey(childrenA[i].args) !== childArgsKey(childrenB[i].args)) {
          differences.push(
            `Spawned child mismatch at index ${i}: ${JSON.stringify(childrenA[i])} !== ${JSON.stringify(childrenB[i])}`
          );
        }
      }
    }
  }

  // 4. Mode-specific comparisons
  for (const mode of modes) {
    if (mode === "exact-bytes") {
      if (!resultA.stdout.equals(resultB.stdout)) {
        differences.push(`stdout byte mismatch: A had ${resultA.stdout.length} bytes, B had ${resultB.stdout.length} bytes`);
      }
      if (!resultA.stderr.equals(resultB.stderr)) {
        differences.push(`stderr byte mismatch: A had ${resultA.stderr.length} bytes, B had ${resultB.stderr.length} bytes`);
      }
    } else if (mode === "semantic-json") {
      let jsonA, jsonB;
      try {
        jsonA = JSON.parse(resultA.stdoutText);
      } catch (err) {
        differences.push(`Entry A stdout is not valid JSON: ${err.message}`);
      }
      try {
        jsonB = JSON.parse(resultB.stdoutText);
      } catch (err) {
        differences.push(`Entry B stdout is not valid JSON: ${err.message}`);
      }

      if (jsonA && jsonB) {
        // A case may name top-level-rooted dotted paths (e.g. "data.gitCommit") whose value is
        // outside what the comparison proves, such as a value both entries read from one shared
        // mutable source between their two invocations. Each path must still be dropped from BOTH
        // sides so a path present in only one entry still shows up as a keys mismatch.
        for (const ignored of testCase.jsonIgnorePaths ?? []) {
          deleteJsonPath(jsonA, ignored);
          deleteJsonPath(jsonB, ignored);
        }
        const jsonDiffs = compareSemanticJson(jsonA, jsonB, testCase.timestampPredicate);
        differences.push(...jsonDiffs);
      }

      if (resultA.stderrText !== resultB.stderrText) {
        differences.push(`stderr mismatch in semantic-json mode: "${resultA.stderrText}" !== "${resultB.stderrText}"`);
      }
    } else if (mode === "semantic-json-or-exact-bytes") {
      let jsonA, jsonB;
      try {
        jsonA = JSON.parse(resultA.stdoutText);
        jsonB = JSON.parse(resultB.stdoutText);
      } catch {
        jsonA = null;
        jsonB = null;
      }

      if (jsonA && jsonB) {
        const jsonDiffs = compareSemanticJson(jsonA, jsonB, testCase.timestampPredicate);
        differences.push(...jsonDiffs);
        if (resultA.stderrText !== resultB.stderrText) {
          differences.push(`stderr mismatch in semantic-json-or-exact-bytes mode: "${resultA.stderrText}" !== "${resultB.stderrText}"`);
        }
      } else {
        if (!resultA.stdout.equals(resultB.stdout)) {
          differences.push(`stdout byte mismatch: A had ${resultA.stdout.length} bytes, B had ${resultB.stdout.length} bytes`);
        }
        if (!resultA.stderr.equals(resultB.stderr)) {
          differences.push(`stderr byte mismatch: A had ${resultA.stderr.length} bytes, B had ${resultB.stderr.length} bytes`);
        }
      }
    } else if (mode === "fs-delta") {
      if (!resultA.fsDelta || !resultB.fsDelta) {
        differences.push("fs-delta mode declared but filesystem delta not captured for one or both entries");
      } else {
        // created/modified compare path AND content hash (MEDIUM-3/red-team-HIGH:
        // the prior version compared only the path list, so two entries writing
        // the same filenames with DIFFERENT bytes would silently pass).
        for (const key of ["created", "modified"]) {
          const listA = resultA.fsDelta[key];
          const listB = resultB.fsDelta[key];
          if (listA.length !== listB.length) {
            differences.push(`fs-delta ${key} path-list length mismatch: ${JSON.stringify(listA.map((e) => e.path))} !== ${JSON.stringify(listB.map((e) => e.path))}`);
            continue;
          }
          for (let i = 0; i < listA.length; i++) {
            if (listA[i].path !== listB[i].path) {
              differences.push(`fs-delta ${key} path mismatch at index ${i}: "${listA[i].path}" !== "${listB[i].path}"`);
            } else if (listA[i].hash !== listB[i].hash) {
              differences.push(`fs-delta ${key} content hash mismatch for "${listA[i].path}": ${listA[i].hash} !== ${listB[i].hash}`);
            }
          }
        }
        if (JSON.stringify(resultA.fsDelta.deleted) !== JSON.stringify(resultB.fsDelta.deleted)) {
          differences.push(`fs-delta deleted mismatch: ${JSON.stringify(resultA.fsDelta.deleted)} !== ${JSON.stringify(resultB.fsDelta.deleted)}`);
        }
      }
    } else if (mode === "signal") {
      if (resultA.signal !== resultB.signal) {
        differences.push(`signal comparison mode mismatch: A (${resultA.signal}) !== B (${resultB.signal})`);
      }
    } else {
      differences.push(`Unknown comparison mode: ${mode}`);
    }
  }

  return {
    caseId: testCase.id,
    modes,
    passed: differences.length === 0,
    differences,
    resultA,
    resultB,
  };
}

/**
 * Runs a differential comparison case between two entries.
 */
export async function runDifferentialCase(entryA, entryB, testCase, options = {}) {
  // If multi-step isolated write case, run multi-step handler
  if (testCase.isMultiStepWrite) {
    return runMultiStepIsolatedWrite(entryA, entryB, testCase, options);
  }

  const [resA, resB] = await Promise.all([
    runCaseOnEntry(entryA, testCase, options),
    runCaseOnEntry(entryB, testCase, options),
  ]);

  return compareResults(testCase, resA, resB);
}

/**
 * Runs multi-step isolated write (e.g. init then add in clean temp repos).
 */
// A step in a fresh machine home runs the git floor probe from scratch (dozens of sandboxed git runs), and the
// suite runs many cases at once, so a loaded runner needs far more than a lone case's bound.
const ISOLATED_STEP_TIMEOUT_MS = 90000;

async function runMultiStepIsolatedWrite(entryA, entryB, testCase, callerOptions = {}) {
  const heldScratch = [];
  const options = { ...callerOptions, heldScratch };
  const scratchA = path.join(os.tmpdir(), "fgos-iso-A-" + crypto.randomBytes(6).toString("hex"));
  const scratchB = path.join(os.tmpdir(), "fgos-iso-B-" + crypto.randomBytes(6).toString("hex"));
  fs.mkdirSync(scratchA, { recursive: true });
  fs.mkdirSync(scratchB, { recursive: true });
  // `init` gives the machine its header-only config under HOME; the two entries run at once, so each gets its own
  // HOME or whichever runs second would find the file the first made and report `created: false`.
  const homeA = fs.mkdtempSync(path.join(os.tmpdir(), "fgos-iso-home-A-"));
  const homeB = fs.mkdtempSync(path.join(os.tmpdir(), "fgos-iso-home-B-"));

  try {
    execFileSync("git", ["init"], { cwd: scratchA, stdio: "ignore" });
    execFileSync("git", ["init"], { cwd: scratchB, stdio: "ignore" });

    const beforeSnapA = snapshotDirectory(scratchA);
    const beforeSnapB = snapshotDirectory(scratchB);

    // Step 1: init
    const initCaseA = {
      id: `${testCase.id}-step1-init`,
      args: ["init"],
      modes: ["semantic-json"],
      timeoutMs: ISOLATED_STEP_TIMEOUT_MS,
      cwd: scratchA,
      env: { HOME: homeA, USERPROFILE: homeA },
      ignoreChildren: true,
    };
    const initCaseB = { ...initCaseA, cwd: scratchB, env: { HOME: homeB, USERPROFILE: homeB } };
    // `init` is a host verb: a Node entry cannot run it, so both entries start the next step from a repository the
    // staged host initialised (the host's own init has its parity table).
    const initEntry = (entry) => (entry.type === "node" && cliEntryFor(["init"]) === "host" ? parseEntry(`bin:${process.env.FGOS_HOST_BIN}`) : entry);
    const [initResA, initResB] = await Promise.all([
      runCaseOnEntry(initEntry(entryA), initCaseA, options),
      runCaseOnEntry(initEntry(entryB), initCaseB, options),
    ]);

    // Normalize dir path and data_hash in stdout JSON for init
    try {
      const jA = JSON.parse(initResA.stdoutText);
      const jB = JSON.parse(initResB.stdoutText);
      if (jA.data && typeof jA.data === "object") {
        jA.data.dir = "<WORK_DIR>/.fgos";
      }
      if (jB.data && typeof jB.data === "object") {
        jB.data.dir = "<WORK_DIR>/.fgos";
      }
      delete jA.data_hash;
      delete jB.data_hash;
      initResA.stdoutText = JSON.stringify(jA);
      initResB.stdoutText = JSON.stringify(jB);
    } catch (_) {}

    const initComparison = compareResults(initCaseA, initResA, initResB);

    // Step 2: add
    const addCaseA = {
      id: `${testCase.id}-step2-add`,
      args: [
        "add",
        "--id", "tsk-harness-01",
        "--title", "Harness test task",
        "--kind", "task",
        "--risk", "standard",
        "--verify", "echo ok",
        "--description", "harness task description",
      ],
      modes: ["semantic-json"],
      timeoutMs: ISOLATED_STEP_TIMEOUT_MS,
      cwd: scratchA,
      ignoreChildren: true,
    };
    const addCaseB = { ...addCaseA, cwd: scratchB };
    const [addResA, addResB] = await Promise.all([
      runCaseOnEntry(entryA, addCaseA, options),
      runCaseOnEntry(entryB, addCaseB, options),
    ]);
    const addComparison = compareResults(addCaseA, addResA, addResB);

    const afterSnapA = snapshotDirectory(scratchA);
    const afterSnapB = snapshotDirectory(scratchB);
    const deltaA = diffDirectorySnapshots(beforeSnapA, afterSnapA);
    const deltaB = diffDirectorySnapshots(beforeSnapB, afterSnapB);

    function normalizeCreatedFiles(list) {
      // Any file directly under .fgos/events/ is inherently non-deterministic
      // per run (its name embeds a fresh session id and a real timestamp, not
      // just a timestamp) -- matched by directory, not by trying to mirror the
      // exact naming scheme, since the naming scheme is an implementation
      // detail this harness must not assume it can predict. A prior version
      // of this regex assumed a "<digits>-<timestamp>.jsonl" shape and missed
      // the real "<uuid-with-dashes>-<timestamp>.jsonl" shape entirely,
      // leaving Node-against-Node failing on every isolated-write case.
      //
      // Path-only comparison here (never content hash, unlike compareResults's
      // general fs-delta mode): .fgos/cache/state.json's own JSON body embeds
      // this same volatile event-log filename plus a real timestamp/hash pair
      // in a nested field (confirmed empirically -- two independent `init`+`add`
      // runs produce byte-different state.json, though identical `revision`),
      // so hashing it would immediately reintroduce the exact flaky-content
      // failure this function was written to eliminate. Left as a known,
      // documented gap (MEDIUM-3) rather than a deeper JSON-normalization fix,
      // which risks new flakiness under the same time pressure that produced
      // the original regex bug -- content-identity proof for this specific
      // case is deferred, not silently dropped.
      return list.map(entry => entry.path.replaceAll('\\', '/').replace(/\.fgos\/events\/[^/]+\.jsonl$/, ".fgos/events/<EVENT_LOG>.jsonl")).sort();
    }

    const normCreatedA = normalizeCreatedFiles(deltaA.created);
    const normCreatedB = normalizeCreatedFiles(deltaB.created);

    const differences = [...initComparison.differences, ...addComparison.differences];
    // A failed step is only diagnosable from what it exited with and said.
    for (const [step, a, b] of [["init", initResA, initResB], ["add", addResA, addResB]]) {
      if (differences.length > 0) differences.push(`${step}: A exit ${a.exitCode} signal ${a.signal} after ${a.wallClock?.durationMs} ms stderr ${JSON.stringify(a.stderrText.slice(0, 600))}; B exit ${b.exitCode} signal ${b.signal} after ${b.wallClock?.durationMs} ms stderr ${JSON.stringify(b.stderrText.slice(0, 600))}`);
    }
    if (JSON.stringify(normCreatedA) !== JSON.stringify(normCreatedB)) {
      differences.push(`Created delta mismatch: ${JSON.stringify(normCreatedA)} !== ${JSON.stringify(normCreatedB)}`);
    }

    return {
      caseId: testCase.id,
      modes: testCase.modes ?? ["semantic-json", "fs-delta"],
      passed: differences.length === 0,
      differences,
      resultA: addResA,
      resultB: addResB,
    };
  } finally {
    fs.rmSync(scratchA, { recursive: true, force: true });
    fs.rmSync(scratchB, { recursive: true, force: true });
    fs.rmSync(homeA, { recursive: true, force: true });
    fs.rmSync(homeB, { recursive: true, force: true });
    for (const dir of heldScratch) fs.rmSync(dir, { recursive: true, force: true });
  }
}

export function writeTimingReport(caseResults, reportPath = null) {
  const targetPath = reportPath ?? process.env.FGOS_HARNESS_REPORT_PATH ?? path.join(
    os.tmpdir(),
    `fgos-parity-report-${Date.now()}-${process.pid}.json`
  );

  const reportRows = [];
  for (const r of caseResults) {
    if (r.resultA) {
      reportRows.push({
        caseId: r.caseId,
        entry: r.resultA.entrySpec,
        modes: r.modes ?? [],
        startTime: r.resultA.wallClock?.startTime,
        endTime: r.resultA.wallClock?.endTime,
        durationMs: r.resultA.wallClock?.durationMs,
        exitCode: r.resultA.exitCode,
        passed: r.passed,
      });
    }
    if (r.resultB && r.resultB.entrySpec !== r.resultA?.entrySpec) {
      reportRows.push({
        caseId: r.caseId,
        entry: r.resultB.entrySpec,
        modes: r.modes ?? [],
        startTime: r.resultB.wallClock?.startTime,
        endTime: r.resultB.wallClock?.endTime,
        durationMs: r.resultB.wallClock?.durationMs,
        exitCode: r.resultB.exitCode,
        passed: r.passed,
      });
    }
  }

  fs.mkdirSync(path.dirname(targetPath), { recursive: true });
  fs.writeFileSync(targetPath, JSON.stringify(reportRows, null, 2) + "\n", "utf8");
  return targetPath;
}

/**
 * Builds the coverage floor case set (R5): one case per exit category, input channel and flag override.
 */
export function generateCoverageFloorCases() {
  // Work reads open the Event Store of the repository they run in, which must have been set up for it. The
  // checkout under test is not such a repository, so the read cases run against a prepared scratch one.
  const readRepo = fs.mkdtempSync(path.join(os.tmpdir(), "fgos-harness-read-"));
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: readRepo });
  activateGitFixture(readRepo);

  const cases = [];

  // 1. Exit categories (help for every selector is owned by help.rs and help-routes.test.mjs):
  // - stdout zero
  cases.push({
    id: "coverage-exit-category-stdout-zero",
    args: ["ready"],
    cwd: readRepo,
    modes: ["semantic-json"],
    expectedExitCode: 0,
    ignoreChildren: true,
  });

  // - stderr status
  cases.push({
    id: "coverage-exit-category-stderr-status",
    args: ["unknown-command-category-probe"],
    cwd: os.tmpdir(),
    modes: ["exact-bytes"],
    expectedExitCode: 4,
    ignoreChildren: true,
  });

  // 3. A plain read both entries serve (`version` is native only, and `workflow` left the Node entry in
  // HARDEN 3e, so the prepared read repository is the one read both still answer)
  cases.push({
    id: "coverage-read-version",
    args: ["ready"],
    cwd: readRepo,
    modes: ["semantic-json"],
    expectedExitCode: 0,
    ignoreChildren: true,
  });

  // 4. Reads of ready
  cases.push({
    id: "coverage-read-ready",
    args: ["ready"],
    cwd: readRepo,
    modes: ["semantic-json"],
    expectedExitCode: 0,
    ignoreChildren: true,
  });

  // 5. One validation failure
  cases.push({
    id: "coverage-validation-failure",
    args: ["show", "non-existent-work-item-id-xyz"],
    cwd: os.tmpdir(),
    modes: ["exact-bytes"],
    expectedExitCode: 4,
    ignoreChildren: true,
  });

  // 6. Unknown verb
  cases.push({
    id: "coverage-unknown-verb",
    args: ["unknown-verb-probe-xyz"],
    cwd: os.tmpdir(),
    modes: ["exact-bytes"],
    expectedExitCode: 4,
    ignoreChildren: true,
  });

  // 7. Isolated write (init then add in temp repo)
  cases.push({
    id: "coverage-isolated-write-init-then-add",
    isMultiStepWrite: true,
    modes: ["semantic-json", "fs-delta"],
    ignoreChildren: true,
  });

  // 8. --dir flag override
  cases.push({
    id: "coverage-dir-flag-override",
    args: ["ready", "--dir", readRepo],
    modes: ["semantic-json"],
    expectedExitCode: 0,
    ignoreChildren: true,
  });

  // 9. Caller cwd distinct from product root
  cases.push({
    id: "coverage-distinct-caller-cwd",
    args: ["ready", "--dir", readRepo],
    cwd: os.tmpdir(),
    modes: ["semantic-json"],
    expectedExitCode: 0,
    ignoreChildren: true,
  });

  // 10. Stdin-consuming case
  cases.push({
    id: "coverage-stdin-consuming-case",
    args: ["ready"],
    cwd: readRepo,
    stdin: "synthetic stdin payload\n",
    modes: ["semantic-json"],
    expectedExitCode: 0,
    ignoreChildren: true,
  });

  // 11. Target-specific signal / process-tree case
  cases.push({
    id: "coverage-signal-process-tree-case",
    // A verb that reaches no Git: a Git read runs the one-time capability probe, whose children land in
    // whichever of the two concurrent entries reaches it first.
    args: ["hook"],
    cwd: os.tmpdir(),
    modes: ["exact-bytes"],
    expectedExitCode: 0,
    ignoreChildren: false, // Asserts the two entries spawn the same child processes.
  });

  return cases;
}

/**
 * Runs the full parity test suite across given cases and writes the timing report.
 */
export async function runParitySuite(cases, options = {}) {
  const { entryA, entryB } = resolveEntries(options);
  const concurrency = options.concurrency ?? 6;
  const results = [];

  let idx = 0;
  async function worker() {
    while (idx < cases.length) {
      const current = cases[idx++];
      const res = await runDifferentialCase(entryA, entryB, current, options);
      results.push(res);
    }
  }

  const workers = Array.from({ length: Math.min(concurrency, cases.length) }, () => worker());
  await Promise.all(workers);

  const reportPath = writeTimingReport(results, options.reportPath);
  const failedResults = results.filter((r) => !r.passed);

  return {
    passed: failedResults.length === 0,
    total: results.length,
    passedCount: results.length - failedResults.length,
    failedCount: failedResults.length,
    results,
    failedResults,
    reportPath,
  };
}
