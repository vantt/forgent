#!/usr/bin/env node
/**
 * Comprehensive verification of Phase 3 measurement scripts:
 * - Point 6: Cargo env parity (`cargo test` vs `run-batch.mjs`)
 * - Point 1 (F1): SIGTERM -> grace -> SIGKILL on test + child + setsid grandchild ignoring SIGTERM (plain & traced),
 *   without killing unrelated processes
 * - Point 2 & 3: files under Cargo target dir, stop at limit (exit 0 + counts), resume after SIGKILL,
 *   torn last line ignored & repaired, rebuilt binary re-measured, raw logs deleted, loadAvg recorded
 * - Point 4 & 5: summarize.mjs refusal on missing measurement, all untraced/flaky/timeout rules, `--check`
 */
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const COMPILE_JS = path.join(__dirname, 'compile.mjs');
const BATCH_JS = path.join(__dirname, 'run-batch.mjs');
const SUMMARIZE_JS = path.join(__dirname, 'summarize.mjs');

function makeTempDir() {
  const base = path.join(process.env.TMPDIR || os.tmpdir(), 'fgos-work');
  fs.mkdirSync(base, { recursive: true });
  return fs.mkdtempSync(path.join(base, 'tracing-check-'));
}

function runNode(script, args, { cwd, env } = {}) {
  return spawnSync(process.execPath, [script, ...args], {
    cwd,
    env: env ?? process.env,
    encoding: 'utf8',
  });
}

function isPidAlive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

function readJsonl(filePath) {
  return fs
    .readFileSync(filePath, 'utf8')
    .trim()
    .split('\n')
    .filter(Boolean)
    .map((l) => JSON.parse(l));
}

function writeFixtureCrate(crateDir) {
  const srcDir = path.join(crateDir, 'src');
  const testsDir = path.join(crateDir, 'tests');
  fs.mkdirSync(srcDir, { recursive: true });
  fs.mkdirSync(testsDir, { recursive: true });
  fs.writeFileSync(path.join(crateDir, 'README.md'), 'fixture readme\n');
  fs.writeFileSync(path.join(crateDir, 'LICENSE'), 'MIT\n');
  fs.writeFileSync(
    path.join(crateDir, 'Cargo.toml'),
    `[package]
name = "tracing-fixture"
version = "0.2.3-rc.1"
edition = "2021"
description = "fixture crate for tracing checks"
authors = ["Alice <a@example.com>", "Bob <b@example.com>"]
homepage = "https://example.com"
license-file = "LICENSE"
readme = "README.md"
repository = "https://example.com/repo"
rust-version = "1.70"
`
  );
  fs.writeFileSync(path.join(srcDir, 'main.rs'), 'fn main() {}\n');

  // 1. Cargo env parity test
  fs.writeFileSync(
    path.join(testsDir, 'env_check.rs'),
    `use std::collections::BTreeMap;
#[test]
fn captures_cargo_env() {
    let out = std::env::var("FIXTURE_ENV_OUT").unwrap();
    let mut map = BTreeMap::new();
    for (k, v) in std::env::vars() {
        if k == "CARGO" || k.starts_with("CARGO_PKG_") || k.starts_with("CARGO_MANIFEST_") || k.starts_with("CARGO_BIN_EXE_") {
            map.insert(k, v);
        }
    }
    let lines: Vec<String> = map.into_iter().map(|(k, v)| format!("{k}={v}")).collect();
    std::fs::write(out, lines.join("\\n") + "\\n").unwrap();
}
`
  );

  // 2. Fast tests A and B (support optional FIXTURE_SLEEP_MS and FIXTURE_STARTED_LOG)
  const fastSrc = (label) => `use std::io::Write;
#[test]
fn fast_${label}() {
    if let Ok(p) = std::env::var("FIXTURE_STARTED_LOG") {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
        let _ = writeln!(f, "${label}");
    }
    if let Ok(ms) = std::env::var("FIXTURE_SLEEP_MS") {
        if let Ok(n) = ms.parse::<u64>() {
            if n > 0 {
                std::thread::sleep(std::time::Duration::from_millis(n));
            }
        }
    }
    assert_eq!(1 + 1, 2);
}
`;
  fs.writeFileSync(path.join(testsDir, 'fast_a.rs'), fastSrc('a'));
  fs.writeFileSync(path.join(testsDir, 'fast_b.rs'), fastSrc('b'));

  // 3. SIGTERM-ignoring test with SIGTERM-ignoring child, setsid grandchild, and
  //    an already-orphaned, env_clear(), setsid(), SIGTERM-ignoring descendant
  fs.writeFileSync(
    path.join(testsDir, 'term_ignorer.rs'),
    `use std::ffi::c_int;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
const SIGTERM: c_int = 15;
const SIG_IGN: usize = 1;
extern "C" {
    fn signal(sig: c_int, handler: usize) -> usize;
    fn fork() -> c_int;
    fn setsid() -> c_int;
    fn getpid() -> c_int;
    fn sleep(secs: u32) -> u32;
    fn _exit(status: c_int) -> !;
}
fn record_pid(label: &str, pid: u32) {
    let p = std::env::var("FIXTURE_IGN_PIDS").unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    let _ = writeln!(f, "{label}:{pid}");
}
#[test]
fn ignores_sigterm_with_children() {
    unsafe {
        signal(SIGTERM, SIG_IGN);
        let pid1 = fork();
        assert!(pid1 >= 0);
        if pid1 == 0 {
            signal(SIGTERM, SIG_IGN);
            let pid2 = fork();
            if pid2 == 0 {
                setsid();
                signal(SIGTERM, SIG_IGN);
                record_pid("grandchild", getpid() as u32);
                sleep(30);
                _exit(0);
            }
            // Intermediate child spawns an env_clear + setsid + SIG_IGN descendant and exits immediately
            let mid = fork();
            if mid == 0 {
                let mut cmd = Command::new("sleep");
                cmd.arg("30")
                    .env_clear()
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .pre_exec(|| {
                        setsid();
                        signal(SIGTERM, SIG_IGN);
                        Ok(())
                    });
                let orphan = cmd.spawn().unwrap();
                record_pid("orphaned_env_cleared", orphan.id());
                std::mem::forget(orphan);
                _exit(0);
            }
            record_pid("child", getpid() as u32);
            sleep(30);
            _exit(0);
        }
        record_pid("test", getpid() as u32);
        sleep(30);
    }
}
`
  );

  // 4. Parent test dies on SIGTERM while its env_clear + setsid + SIG_IGN child survives grace
  fs.writeFileSync(
    path.join(testsDir, 'parent_dies_orphan.rs'),
    `use std::ffi::c_int;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
const SIGTERM: c_int = 15;
const SIG_IGN: usize = 1;
extern "C" {
    fn signal(sig: c_int, handler: usize) -> usize;
    fn setsid() -> c_int;
    fn sleep(secs: u32) -> u32;
}
#[test]
fn parent_dies_leaving_env_cleared_child() {
    let mut cmd = Command::new("sleep");
    cmd.arg("30")
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    unsafe {
        cmd.pre_exec(|| {
            setsid();
            signal(SIGTERM, SIG_IGN);
            Ok(())
        });
    }
    let child = cmd.spawn().unwrap();
    let p = std::env::var("FIXTURE_IGN_PIDS").unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    let _ = writeln!(f, "env_cleared_child:{}", child.id());
    std::mem::forget(child);
    unsafe { sleep(30); }
}
`
  );
}

function testCargoEnvParity(crateDir, targetDir, tmp) {
  const cargoEnvPath = path.join(tmp, 'env-cargo.txt');
  const batchEnvPath = path.join(tmp, 'env-batch.txt');

  const rCargo = spawnSync('cargo', ['test', '--offline', '--test', 'env_check'], {
    cwd: crateDir,
    env: { ...process.env, CARGO_TARGET_DIR: targetDir, FIXTURE_ENV_OUT: cargoEnvPath },
    encoding: 'utf8',
  });
  assert.equal(rCargo.status, 0, `cargo test env_check failed:\n${rCargo.stdout}\n${rCargo.stderr}`);

  const cRes = runNode(COMPILE_JS, ['--cwd', crateDir, '--offline'], {
    cwd: crateDir,
    env: { ...process.env, CARGO_TARGET_DIR: targetDir },
  });
  assert.equal(cRes.status, 0, `compile.mjs failed:\n${cRes.stdout}\n${cRes.stderr}`);

  const expectedDataDir = path.join(targetDir, 'tracing-measure');
  const binariesPath = path.join(expectedDataDir, 'binaries.json');
  assert.ok(fs.existsSync(binariesPath), `expected binaries.json at ${binariesPath}`);
  assert.ok(cRes.stdout.includes(expectedDataDir), 'compile.mjs must print data dir path');

  const fullManifest = JSON.parse(fs.readFileSync(binariesPath, 'utf8'));
  assert.equal(fullManifest.binaries.length, 6);

  // Run batch on just env_check using a temporary binaries file inside tmp
  const envManifestPath = path.join(tmp, 'env-binaries.json');
  const envResultsPath = path.join(tmp, 'env-results.jsonl');
  const envBin = fullManifest.binaries.find((b) => b.targetName === 'env_check');
  assert.ok(envBin, 'env_check missing from binaries.json');
  fs.writeFileSync(
    envManifestPath,
    JSON.stringify({ ...fullManifest, totalBinaries: 1, binaries: [envBin] }, null, 2)
  );

  const bRes = runNode(
    BATCH_JS,
    ['--cwd', crateDir, '--binaries', envManifestPath, '--results', envResultsPath],
    {
      cwd: crateDir,
      env: { ...process.env, CARGO_TARGET_DIR: targetDir, FIXTURE_ENV_OUT: batchEnvPath },
    }
  );
  assert.equal(bRes.status, 0, `run-batch.mjs env_check failed:\n${bRes.stdout}\n${bRes.stderr}`);

  const cargoVars = fs.readFileSync(cargoEnvPath, 'utf8').trim();
  const batchVars = fs.readFileSync(batchEnvPath, 'utf8').trim();
  assert.equal(batchVars, cargoVars, `CARGO env mismatch!\ncargo:\n${cargoVars}\n\nbatch:\n${batchVars}`);
  console.log('PASS env parity: CARGO, CARGO_MANIFEST_*, CARGO_PKG_*, CARGO_BIN_EXE_* match cargo test');
  return { fullManifest, expectedDataDir };
}

function testF1Timeout(crateDir, targetDir, fullManifest, tmp) {
  const ignBin = fullManifest.binaries.find((b) => b.targetName === 'term_ignorer');
  const orphanBin = fullManifest.binaries.find((b) => b.targetName === 'parent_dies_orphan');
  assert.ok(ignBin, 'term_ignorer missing from binaries.json');
  assert.ok(orphanBin, 'parent_dies_orphan missing from binaries.json');

  const f1Dir = path.join(tmp, 'f1-test');
  fs.mkdirSync(f1Dir, { recursive: true });
  const ignManifestPath = path.join(f1Dir, 'binaries.json');
  const ignResultsPath = path.join(f1Dir, 'results.jsonl');
  const ignLogDir = path.join(f1Dir, 'logs');
  const pidsFile = path.join(f1Dir, 'pids.txt');

  fs.writeFileSync(
    ignManifestPath,
    JSON.stringify({ ...fullManifest, totalBinaries: 2, binaries: [ignBin, orphanBin] }, null, 2)
  );

  // Start an unrelated process that must NOT be killed by F1 cleanup
  const unrelated = spawn('sleep', ['30'], { detached: true, stdio: 'ignore' });
  unrelated.unref();

  try {
    const runLimitMs = 1200;
    const graceMs = 300;
    // Pre-populate plain-2 and traced-2 so run-batch runs plain-1 and traced-1 for both binaries
    fs.writeFileSync(
      ignResultsPath,
      [ignBin, orphanBin]
        .flatMap((bin) =>
          ['plain-2', 'traced-2'].map((round) =>
            JSON.stringify({
              id: bin.id,
              round,
              binaryHash: bin.contentHash,
              timedOut: false,
              wallMs: 1,
              red: false,
              failedTests: [],
            })
          )
        )
        .join('\n') + '\n'
    );

    const t0 = Date.now();
    const res = runNode(
      BATCH_JS,
      [
        '--cwd',
        crateDir,
        '--binaries',
        ignManifestPath,
        '--results',
        ignResultsPath,
        '--log-dir',
        ignLogDir,
        '--run-timeout-ms',
        String(runLimitMs),
        '--grace-ms',
        String(graceMs),
      ],
      {
        cwd: crateDir,
        env: { ...process.env, CARGO_TARGET_DIR: targetDir, FIXTURE_IGN_PIDS: pidsFile },
      }
    );
    const elapsedMs = Date.now() - t0;
    assert.equal(res.status, 0, `F1 batch run failed:\n${res.stdout}\n${res.stderr}`);
    // 4 runs (2 binaries x plain-1 + traced-1), each <= limit + grace + overhead; must be way below 30s
    const maxExpectedMs = 4 * (runLimitMs + graceMs) + 4000;
    assert.ok(
      elapsedMs <= maxExpectedMs,
      `F1 plain+traced took ${elapsedMs}ms (> ${maxExpectedMs}ms); SIGTERM-ignorer held past budget`
    );

    const records = readJsonl(ignResultsPath).filter((r) => r.round === 'plain-1' || r.round === 'traced-1');
    assert.equal(records.length, 4, 'expected plain-1 and traced-1 records for both F1 binaries');
    for (const rec of records) {
      assert.equal(rec.timedOut, true, `${rec.id} ${rec.round} must record timedOut: true`);
      assert.equal(rec.red, false, `${rec.id} ${rec.round} timed-out run must not be recorded as red`);
      assert.equal(rec.wallMs, null, `${rec.id} ${rec.round} timed-out run must not be recorded as a time`);
      assert.ok(Array.isArray(rec.loadAvg) && rec.loadAvg.length === 3, `${rec.id} ${rec.round} must record loadAvg`);
    }

    // Verify all test/child/setsid/orphaned-env-cleared PIDs are dead
    const pidLines = fs.readFileSync(pidsFile, 'utf8').trim().split('\n').filter(Boolean);
    assert.ok(pidLines.length >= 10, `expected >=10 pids across both F1 tests (plain+traced), got: ${pidLines}`);
    assert.ok(
      pidLines.some((l) => l.startsWith('orphaned_env_cleared:')),
      'missing orphaned_env_cleared PID record'
    );
    assert.ok(
      pidLines.some((l) => l.startsWith('env_cleared_child:')),
      'missing env_cleared_child PID record'
    );
    for (const line of pidLines) {
      const pid = Number(line.split(':')[1]);
      assert.ok(!isPidAlive(pid), `F1 left process alive: ${line}`);
    }

    // Verify raw logs were deleted even after timeout
    assert.ok(!fs.existsSync(ignLogDir) || fs.readdirSync(ignLogDir).length === 0, 'raw strace logs were not deleted');

    // Verify unrelated process was NOT touched
    assert.ok(isPidAlive(unrelated.pid), 'F1 cleanup killed an unrelated process!');

    console.log(
      `PASS F1 (plain + traced, incl. orphaned env-cleared descendants): returned in ${elapsedMs}ms, ${pidLines.length} PIDs dead, unrelated PID ${unrelated.pid} alive`
    );
  } finally {
    try {
      process.kill(unrelated.pid, 'SIGKILL');
    } catch {
      // ignore
    }
  }
}

async function testResumeTornLimitAndRebuild(crateDir, targetDir, fullManifest, tmp) {
  const fastBins = fullManifest.binaries.filter(
    (b) => b.targetName === 'fast_a' || b.targetName === 'fast_b'
  );
  assert.equal(fastBins.length, 2);

  const batchDir = path.join(tmp, 'batch-flow');
  fs.mkdirSync(batchDir, { recursive: true });
  const manifestPath = path.join(batchDir, 'binaries.json');
  const resultsPath = path.join(batchDir, 'results.jsonl');
  const logDir = path.join(batchDir, 'logs');
  const startedLog = path.join(batchDir, 'started.log');

  fs.writeFileSync(
    manifestPath,
    JSON.stringify({ ...fullManifest, totalBinaries: 2, binaries: fastBins }, null, 2)
  );

  // 1. Stop at limit with work left (stop-after-ms = 120ms while SLEEP_MS = 180ms)
  const stopRes = runNode(
    BATCH_JS,
    [
      '--cwd',
      crateDir,
      '--binaries',
      manifestPath,
      '--results',
      resultsPath,
      '--log-dir',
      logDir,
      '--stop-after-ms',
      '120',
    ],
    {
      cwd: crateDir,
      env: { ...process.env, CARGO_TARGET_DIR: targetDir, FIXTURE_SLEEP_MS: '180' },
    }
  );
  assert.equal(stopRes.status, 0, `stop-at-limit must exit 0:\n${stopRes.stdout}\n${stopRes.stderr}`);
  assert.match(stopRes.stdout, /\d+ measurements done, \d+ remain/, 'must print done and remaining counts');
  const afterStop = readJsonl(resultsPath);
  assert.ok(afterStop.length >= 1 && afterStop.length < 8, `expected partial completion, got ${afterStop.length}`);
  console.log(`PASS stop at limit with work left: exited 0 with ${afterStop.length}/8 done`);

  // 2. Kill mid-batch with SIGKILL after at least 1 more measurement is appended
  const initialCount = afterStop.length;
  await new Promise((resolve, reject) => {
    const child = spawn(
      process.execPath,
      [
        BATCH_JS,
        '--cwd',
        crateDir,
        '--binaries',
        manifestPath,
        '--results',
        resultsPath,
        '--log-dir',
        logDir,
      ],
      {
        cwd: crateDir,
        env: {
          ...process.env,
          CARGO_TARGET_DIR: targetDir,
          FIXTURE_SLEEP_MS: '250',
          FIXTURE_STARTED_LOG: startedLog,
        },
        stdio: ['ignore', 'pipe', 'pipe'],
      }
    );
    const poll = setInterval(() => {
      if (fs.existsSync(resultsPath)) {
        const recs = readJsonl(resultsPath);
        if (recs.length >= initialCount + 2) {
          clearInterval(poll);
          child.kill('SIGKILL');
        }
      }
    }, 30);
    child.on('exit', () => {
      clearInterval(poll);
      resolve();
    });
    child.on('error', reject);
  });

  const afterKill = readJsonl(resultsPath);
  assert.ok(
    afterKill.length >= initialCount + 2 && afterKill.length < 8,
    `expected mid-batch progress before SIGKILL (${afterKill.length})`
  );

  // 3. Append a torn last line (no newline, invalid JSON) and resume
  fs.appendFileSync(resultsPath, '{"id":"torn-entry","round":"traced-1","binaryHash":"abc');
  const resumeRes = runNode(
    BATCH_JS,
    ['--cwd', crateDir, '--binaries', manifestPath, '--results', resultsPath, '--log-dir', logDir],
    {
      cwd: crateDir,
      env: { ...process.env, CARGO_TARGET_DIR: targetDir, FIXTURE_SLEEP_MS: '0' },
    }
  );
  assert.equal(resumeRes.status, 0, `resume after kill+torn failed:\n${resumeRes.stdout}\n${resumeRes.stderr}`);
  assert.match(resumeRes.stdout, /Ignored and repaired torn last line/);

  const completed = readJsonl(resultsPath);
  assert.equal(completed.length, 8, `expected 8 measurements after resume, got ${completed.length}`);
  // Verify exact order: fast_a (plain-1, traced-1, plain-2, traced-2), then fast_b (...)
  const expectedOrder = [
    `${fastBins[0].id}:plain-1`,
    `${fastBins[0].id}:traced-1`,
    `${fastBins[0].id}:plain-2`,
    `${fastBins[0].id}:traced-2`,
    `${fastBins[1].id}:plain-1`,
    `${fastBins[1].id}:traced-1`,
    `${fastBins[1].id}:plain-2`,
    `${fastBins[1].id}:traced-2`,
  ];
  assert.deepEqual(
    completed.map((r) => `${r.id}:${r.round}`),
    expectedOrder,
    'measurement order mismatch'
  );
  assert.ok(!fs.existsSync(logDir) || fs.readdirSync(logDir).length === 0, 'raw log dir must be deleted');
  console.log('PASS resume after SIGKILL + torn last line + measurement order + raw log deletion');

  // 4. Rebuilt binary (changed content hash) is re-measured while unchanged binary is skipped
  fs.appendFileSync(path.join(crateDir, 'tests', 'fast_a.rs'), '\n#[test]\nfn extra_rebuilt_test() { assert_eq!(2 + 2, 4); }\n');
  const rebuildCargo = spawnSync('cargo', ['test', '--offline', '--no-run', '--test', 'fast_a'], {
    cwd: crateDir,
    env: { ...process.env, CARGO_TARGET_DIR: targetDir },
    encoding: 'utf8',
  });
  assert.equal(rebuildCargo.status, 0, `rebuild fast_a failed:\n${rebuildCargo.stderr}`);

  // Run batch WITHOUT updating manifestPath (binaries.json still holds fast_a's stale contentHash!)
  const rerunRes = runNode(
    BATCH_JS,
    ['--cwd', crateDir, '--binaries', manifestPath, '--results', resultsPath, '--log-dir', logDir],
    {
      cwd: crateDir,
      env: { ...process.env, CARGO_TARGET_DIR: targetDir, FIXTURE_SLEEP_MS: '120' },
    }
  );
  assert.equal(rerunRes.status, 0, `rebuild rerun failed:\n${rerunRes.stdout}\n${rerunRes.stderr}`);
  const afterRebuild = readJsonl(resultsPath);
  assert.equal(afterRebuild.length, 12, `expected 8 old + 4 rebuilt fast_a = 12 lines, got ${afterRebuild.length}`);
  assert.match(rerunRes.stdout, /4\/8 measurements already done, 4 remaining/);
  console.log('PASS rebuilt binary re-measured (4/8 skipped, 4 re-measured)');

  // 5. Verify summarize.mjs uses the remeasured new-hash records even when binaries.json still has stale contentHash,
  //    and refuses if the new-hash measurements are incomplete (never silently falling back to stale-hash records).
  const rebuildOutMd = path.join(batchDir, 'rebuild-result.md');
  const rebuildOutJson = path.join(batchDir, 'rebuild-result.json');
  const partialResultsPath = path.join(batchDir, 'partial-results.jsonl');
  fs.writeFileSync(
    partialResultsPath,
    afterRebuild
      .slice(0, -1)
      .map((r) => JSON.stringify(r))
      .join('\n') + '\n'
  );
  const partialSumRes = runNode(SUMMARIZE_JS, [
    '--binaries',
    manifestPath,
    '--results',
    partialResultsPath,
    '--out-md',
    rebuildOutMd,
    '--out-json',
    rebuildOutJson,
  ]);
  assert.notEqual(
    partialSumRes.status,
    0,
    'summarize.mjs must refuse when rebuilt binary only has partial new-hash measurements (not fall back to stale hash)'
  );
  assert.match(partialSumRes.stderr, /fast_a \(traced-2\)/);

  const rebuildSumRes = runNode(SUMMARIZE_JS, [
    '--binaries',
    manifestPath,
    '--results',
    resultsPath,
    '--out-md',
    rebuildOutMd,
    '--out-json',
    rebuildOutJson,
  ]);
  assert.equal(
    rebuildSumRes.status,
    0,
    `summarize.mjs after rebuild failed:\n${rebuildSumRes.stdout}\n${rebuildSumRes.stderr}`
  );
  const rebuildSummary = JSON.parse(fs.readFileSync(rebuildOutJson, 'utf8'));
  const fastARow = rebuildSummary.rows.find((r) => r.id === fastBins[0].id);
  const newFastARecords = afterRebuild.slice(8);
  assert.equal(
    fastARow.plain1Ms,
    newFastARecords.find((r) => r.round === 'plain-1').wallMs,
    'summarize.mjs used stale-hash plain-1 instead of remeasured fast_a'
  );
  assert.equal(
    fastARow.traced2Ms,
    newFastARecords.find((r) => r.round === 'traced-2').wallMs,
    'summarize.mjs used stale-hash traced-2 instead of remeasured fast_a'
  );
  console.log('PASS summarize uses remeasured hash (and refuses partial) even with stale binaries.json');
}

function testSummarizeRules(tmp) {
  const sumDir = path.join(tmp, 'summarize-test');
  fs.mkdirSync(sumDir, { recursive: true });
  const binariesPath = path.join(sumDir, 'binaries.json');
  const resultsPath = path.join(sumDir, 'results.jsonl');
  const outMd = path.join(sumDir, 'result.md');
  const outJson = path.join(sumDir, 'result.json');

  const specs = [
    'ok_traced',
    'slow_untraced',
    'fast_high_pct_under_5s',
    'slow_over_5s_under_20pct',
    'red_only_traced',
    'red_plain_same_traced',
    'red_plain_new_traced',
    'timeout_only_traced',
    'timeout_both',
    'flaky_plain',
  ];
  const binaries = specs.map((name) => ({
    id: `pkg::test::${name}`,
    package: 'pkg',
    version: '0.1.0',
    targetName: name,
    targetKind: 'test',
    contentHash: `hash-${name}`,
    sourceScan: {
      own: { process: false, fs: false, net: false },
      withLinked: { process: false, fs: false, net: false },
      markedOwn: false,
      markedWithLinked: false,
    },
  }));
  fs.writeFileSync(binariesPath, JSON.stringify({ totalBinaries: binaries.length, binaries }, null, 2));

  const rec = (name, round, opts = {}) => ({
    id: `pkg::test::${name}`,
    round,
    traced: round.startsWith('traced'),
    binaryHash: `hash-${name}`,
    timedOut: opts.timedOut ?? false,
    wallMs: opts.timedOut ? null : (opts.wallMs ?? 1000),
    red: opts.timedOut ? false : (opts.red ?? false),
    failedTests: opts.failedTests ?? [],
    logFiles: round.startsWith('traced') ? 1 : 0,
    logBytes: round.startsWith('traced') ? 512 : 0,
  });

  const allRecords = [
    // 1. ok_traced
    rec('ok_traced', 'plain-1', { wallMs: 1000 }),
    rec('ok_traced', 'traced-1', { wallMs: 1100 }),
    rec('ok_traced', 'plain-2', { wallMs: 1000 }),
    rec('ok_traced', 'traced-2', { wallMs: 1100 }),
    // 2. slow_untraced (>20% and >5s)
    rec('slow_untraced', 'plain-1', { wallMs: 10000 }),
    rec('slow_untraced', 'traced-1', { wallMs: 16000 }),
    rec('slow_untraced', 'plain-2', { wallMs: 10000 }),
    rec('slow_untraced', 'traced-2', { wallMs: 16000 }),
    // 3. fast_high_pct_under_5s (+200% but +2s <= 5s -> traced)
    rec('fast_high_pct_under_5s', 'plain-1', { wallMs: 1000 }),
    rec('fast_high_pct_under_5s', 'traced-1', { wallMs: 3000 }),
    rec('fast_high_pct_under_5s', 'plain-2', { wallMs: 1000 }),
    rec('fast_high_pct_under_5s', 'traced-2', { wallMs: 3000 }),
    // 4. slow_over_5s_under_20pct (+6s > 5s but +15% <= 20% -> traced)
    rec('slow_over_5s_under_20pct', 'plain-1', { wallMs: 40000 }),
    rec('slow_over_5s_under_20pct', 'traced-1', { wallMs: 46000 }),
    rec('slow_over_5s_under_20pct', 'plain-2', { wallMs: 40000 }),
    rec('slow_over_5s_under_20pct', 'traced-2', { wallMs: 46000 }),
    // 5. red_only_traced
    rec('red_only_traced', 'plain-1', { red: false }),
    rec('red_only_traced', 'traced-1', { red: true, failedTests: ['t1'] }),
    rec('red_only_traced', 'plain-2', { red: false }),
    rec('red_only_traced', 'traced-2', { red: true, failedTests: ['t1'] }),
    // 6. red_plain_same_traced (trunk red)
    rec('red_plain_same_traced', 'plain-1', { red: true, failedTests: ['test_a'] }),
    rec('red_plain_same_traced', 'traced-1', { red: true, failedTests: ['test_a'] }),
    rec('red_plain_same_traced', 'plain-2', { red: true, failedTests: ['test_a'] }),
    rec('red_plain_same_traced', 'traced-2', { red: true, failedTests: ['test_a'] }),
    // 7. red_plain_new_traced (plain already red on test_a, traced also fails test_b -> untraced)
    rec('red_plain_new_traced', 'plain-1', { red: true, failedTests: ['test_a'] }),
    rec('red_plain_new_traced', 'traced-1', { red: true, failedTests: ['test_a', 'test_b'] }),
    rec('red_plain_new_traced', 'plain-2', { red: true, failedTests: ['test_a'] }),
    rec('red_plain_new_traced', 'traced-2', { red: true, failedTests: ['test_a'] }),
    // 8. timeout_only_traced (untraced)
    rec('timeout_only_traced', 'plain-1', { wallMs: 1000 }),
    rec('timeout_only_traced', 'traced-1', { wallMs: 1200 }),
    rec('timeout_only_traced', 'plain-2', { wallMs: 1000 }),
    rec('timeout_only_traced', 'traced-2', { timedOut: true }),
    // 9. timeout_both (consistent timeout in both plain and traced; not red-only-when-traced)
    rec('timeout_both', 'plain-1', { timedOut: true }),
    rec('timeout_both', 'traced-1', { timedOut: true }),
    rec('timeout_both', 'plain-2', { timedOut: true }),
    rec('timeout_both', 'traced-2', { timedOut: true }),
    // 10. flaky_plain (plain-1 green, plain-2 red -> plainDisagreements)
    rec('flaky_plain', 'plain-1', { red: false }),
    rec('flaky_plain', 'traced-1', { red: true, failedTests: ['flaky_test'] }),
    rec('flaky_plain', 'plain-2', { red: true, failedTests: ['flaky_test'] }),
    rec('flaky_plain', 'traced-2', { red: false }),
  ];

  // Also append superseded stale-hash records for ok_traced before its current hash,
  // plus a rebuilt_no_exe binary whose binaries.json still has stale contentHash
  // while results.jsonl has old-hash then new-hash records (with no executable on disk).
  const okCurrent = allRecords.splice(0, 4);
  const okStale = [
    { ...rec('ok_traced', 'plain-1', { wallMs: 9999 }), binaryHash: 'hash-ok_traced-stale' },
    { ...rec('ok_traced', 'traced-1', { wallMs: 9999 }), binaryHash: 'hash-ok_traced-stale' },
    { ...rec('ok_traced', 'plain-2', { wallMs: 9999 }), binaryHash: 'hash-ok_traced-stale' },
    { ...rec('ok_traced', 'traced-2', { wallMs: 9999 }), binaryHash: 'hash-ok_traced-stale' },
  ];
  allRecords.unshift(...okStale, ...okCurrent);
  // Simulate binaries.json having stale hash for ok_traced when exe is absent on disk
  binaries[0].contentHash = 'hash-ok_traced-stale';
  fs.writeFileSync(binariesPath, JSON.stringify({ totalBinaries: binaries.length, binaries }, null, 2));

  // Missing measurement refusal test (omit last record)
  fs.writeFileSync(
    resultsPath,
    allRecords
      .slice(0, -1)
      .map((r) => JSON.stringify(r))
      .join('\n') + '\n'
  );
  const failSum = runNode(SUMMARIZE_JS, [
    '--binaries',
    binariesPath,
    '--results',
    resultsPath,
    '--out-md',
    outMd,
    '--out-json',
    outJson,
  ]);
  assert.notEqual(failSum.status, 0, 'summarize.mjs must refuse when a measurement is missing');
  assert.match(failSum.stderr, /pkg::test::flaky_plain \(traced-2\)/, 'refusal must name missing measurement');

  // Full records summarize + check
  fs.writeFileSync(resultsPath, allRecords.map((r) => JSON.stringify(r)).join('\n') + '\n');
  const okSum = runNode(SUMMARIZE_JS, [
    '--binaries',
    binariesPath,
    '--results',
    resultsPath,
    '--out-md',
    outMd,
    '--out-json',
    outJson,
  ]);
  assert.equal(okSum.status, 0, `summarize.mjs failed:\n${okSum.stdout}\n${okSum.stderr}`);

  const summary = JSON.parse(fs.readFileSync(outJson, 'utf8'));
  assert.equal(summary.totalBinaries, 10);
  assert.equal(
    summary.rows.find((r) => r.id === 'pkg::test::ok_traced').plainMeanMs,
    1000,
    'synthetic summarize must use newer hash instead of stale contentHash'
  );
  assert.deepEqual(
    summary.untraced.map((u) => u.targetName),
    ['slow_untraced', 'red_only_traced', 'red_plain_new_traced', 'timeout_only_traced']
  );
  assert.deepEqual(
    summary.plainDisagreements.map((d) => d.id),
    ['pkg::test::flaky_plain']
  );

  const checkOk = runNode(SUMMARIZE_JS, [
    '--check',
    '--binaries',
    binariesPath,
    '--out-md',
    outMd,
    '--out-json',
    outJson,
  ]);
  assert.equal(checkOk.status, 0, `summarize --check failed:\n${checkOk.stdout}\n${checkOk.stderr}`);

  // Corrupt result.md by dropping one binary row and confirm --check refuses
  const mdText = fs.readFileSync(outMd, 'utf8');
  fs.writeFileSync(outMd, mdText.replace(/^\| `pkg::test::ok_traced` .*$/m, ''));
  const checkBad = runNode(SUMMARIZE_JS, [
    '--check',
    '--binaries',
    binariesPath,
    '--out-md',
    outMd,
    '--out-json',
    outJson,
  ]);
  assert.notEqual(checkBad.status, 0, 'summarize --check must fail when a binary is missing from result.md');
  console.log('PASS summarize rules (refusal, slow/red/new-failure/timeout/flaky, --check)');
}

async function main() {
  const tmp = makeTempDir();
  try {
    const crateDir = path.join(tmp, 'fixture-crate');
    const targetDir = path.join(tmp, 'cargo-target');
    writeFixtureCrate(crateDir);

    const { fullManifest } = testCargoEnvParity(crateDir, targetDir, tmp);
    testF1Timeout(crateDir, targetDir, fullManifest, tmp);
    await testResumeTornLimitAndRebuild(crateDir, targetDir, fullManifest, tmp);
    testSummarizeRules(tmp);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error(err?.stack || err?.message || String(err));
  process.exit(1);
});
