#!/usr/bin/env node
/**
 * Small-case proof for strace-runner.sh through Cargo's target runner mechanism.
 * Proves all four cases on a temporary zero-dependency Cargo crate in TMPDIR:
 *   1. reads a file (open/read recorded in strace log)
 *   2. lists a directory (directory path + getdents64 recorded in strace log)
 *   3. itself traces via fork + PTRACE_TRACEME (passes plain, fails traced),
 *      plus nested-tracer check (strace -f strace-runner.sh <normal_test> runs plain via TracerPid)
 *   4. leaves a background process behind (detaches instead of waiting 20s)
 */
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WRAPPER = path.join(__dirname, 'strace-runner.sh');

function makeTempDir() {
  const base = path.join(process.env.TMPDIR || os.tmpdir(), 'fgos-work');
  fs.mkdirSync(base, { recursive: true });
  return fs.mkdtempSync(path.join(base, 'strace-proof-'));
}

function collectLogs(dir) {
  const files = [];
  for (const name of fs.readdirSync(dir)) {
    const full = path.join(dir, name);
    if (fs.statSync(full).isFile()) {
      files.push({ name, content: fs.readFileSync(full, 'utf8') });
    }
  }
  return files;
}

function main() {
  const tmp = makeTempDir();
  const leftoverPidFile = path.join(tmp, 'leftover.pid');
  try {
    const crateDir = path.join(tmp, 'probe-crate');
    const testsDir = path.join(crateDir, 'tests');
    const fixtureDir = path.join(crateDir, 'fixture-dir');
    const targetDir = path.join(tmp, 'target');
    fs.mkdirSync(testsDir, { recursive: true });
    fs.mkdirSync(fixtureDir, { recursive: true });
    fs.writeFileSync(path.join(crateDir, 'fixture-input.txt'), 'hello-strace-probe\n');
    fs.writeFileSync(path.join(fixtureDir, 'entry-a.txt'), 'a\n');
    fs.writeFileSync(path.join(fixtureDir, 'entry-b.txt'), 'b\n');

    fs.writeFileSync(
      path.join(crateDir, 'Cargo.toml'),
      `[package]\nname = "strace-probe"\nversion = "0.1.0"\nedition = "2021"\n`
    );

    fs.writeFileSync(
      path.join(testsDir, 'read_file.rs'),
      `use std::path::Path;\n#[test]\nfn reads_a_file() {\n    let data = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixture-input.txt")).unwrap();\n    assert!(data.contains("hello-strace-probe"));\n}\n`
    );

    fs.writeFileSync(
      path.join(testsDir, 'list_dir.rs'),
      `use std::path::Path;\n#[test]\nfn lists_a_directory() {\n    let mut names: Vec<_> = std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixture-dir"))\n        .unwrap()\n        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())\n        .collect();\n    names.sort();\n    assert_eq!(names, ["entry-a.txt", "entry-b.txt"]);\n}\n`
    );

    fs.writeFileSync(
      path.join(testsDir, 'self_trace.rs'),
      `use std::ffi::{c_int, c_long, c_void};\nconst PTRACE_TRACEME: c_long = 0;\nextern "C" {\n    fn fork() -> c_int;\n    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;\n    fn ptrace(request: c_long, pid: c_int, addr: *mut c_void, data: *mut c_void) -> c_long;\n    fn _exit(status: c_int) -> !;\n}\n#[test]\nfn itself_traces() {\n    unsafe {\n        let pid = fork();\n        assert!(pid >= 0, "fork failed");\n        if pid == 0 {\n            let r = ptrace(PTRACE_TRACEME, 0, std::ptr::null_mut(), std::ptr::null_mut());\n            _exit(if r == 0 { 0 } else { 1 });\n        }\n        let mut status: c_int = 0;\n        let waited = waitpid(pid, &mut status, 0);\n        assert_eq!(waited, pid);\n        assert_eq!(status, 0, "PTRACE_TRACEME child failed with status {status}");\n    }\n}\n`
    );

    fs.writeFileSync(
      path.join(testsDir, 'leftover_proc.rs'),
      `use std::process::{Command, Stdio};\n#[test]\nfn leaves_a_process_behind() {\n    let child = Command::new("sleep")\n        .arg("20")\n        .stdin(Stdio::null())\n        .stdout(Stdio::null())\n        .stderr(Stdio::null())\n        .spawn()\n        .unwrap();\n    let pid_path = std::env::var("PROOF_LEFTOVER_PID_FILE").unwrap();\n    std::fs::write(pid_path, child.id().to_string()).unwrap();\n    std::mem::forget(child);\n}\n`
    );

    // Pre-compile the small fixture crate offline
    const build = spawnSync('cargo', ['test', '--offline', '--no-run'], {
      cwd: crateDir,
      env: { ...process.env, CARGO_TARGET_DIR: targetDir },
      encoding: 'utf8',
    });
    assert.equal(build.status, 0, `compile failed:\n${build.stdout}\n${build.stderr}`);

    const runnerEnv = (logDir) => ({
      ...process.env,
      CARGO_TARGET_DIR: targetDir,
      CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER: WRAPPER,
      FGOS_STRACE_LOG_DIR: logDir,
      PROOF_LEFTOVER_PID_FILE: leftoverPidFile,
    });

    // Case 1: test that reads a file
    const log1 = path.join(tmp, 'logs-read');
    const r1 = spawnSync('cargo', ['test', '--offline', '--test', 'read_file'], {
      cwd: crateDir,
      env: runnerEnv(log1),
      encoding: 'utf8',
    });
    assert.equal(r1.status, 0, `case 1 (read_file) failed:\n${r1.stdout}\n${r1.stderr}`);
    const logs1 = collectLogs(log1);
    assert.ok(logs1.length >= 1, 'expected at least 1 log file for read_file');
    assert.ok(
      logs1.some((l) => l.name.startsWith('read_file-') && l.content.includes('fixture-input.txt')),
      'expected strace log named by binary and pid containing fixture-input.txt'
    );
    console.log(`PASS case 1 (reads a file): ${logs1.length} log(s), matched fixture-input.txt`);

    // Case 2: test that lists a directory
    const log2 = path.join(tmp, 'logs-dir');
    const r2 = spawnSync('cargo', ['test', '--offline', '--test', 'list_dir'], {
      cwd: crateDir,
      env: runnerEnv(log2),
      encoding: 'utf8',
    });
    assert.equal(r2.status, 0, `case 2 (list_dir) failed:\n${r2.stdout}\n${r2.stderr}`);
    const logs2 = collectLogs(log2);
    assert.ok(logs2.length >= 1, 'expected at least 1 log file for list_dir');
    assert.ok(
      logs2.some(
        (l) =>
          l.name.startsWith('list_dir-') &&
          l.content.includes('fixture-dir') &&
          l.content.includes('getdents64')
      ),
      'expected strace log containing fixture-dir and getdents64'
    );
    console.log(`PASS case 2 (lists a directory): ${logs2.length} log(s), matched fixture-dir + getdents64`);

    // Case 3a: test that itself traces -> passes plain, fails under strace wrapper
    const r3Plain = spawnSync('cargo', ['test', '--offline', '--test', 'self_trace'], {
      cwd: crateDir,
      env: { ...process.env, CARGO_TARGET_DIR: targetDir },
      encoding: 'utf8',
    });
    assert.equal(r3Plain.status, 0, `case 3a plain should pass:\n${r3Plain.stdout}\n${r3Plain.stderr}`);

    const log3 = path.join(tmp, 'logs-self-trace');
    const r3Traced = spawnSync('cargo', ['test', '--offline', '--test', 'self_trace'], {
      cwd: crateDir,
      env: runnerEnv(log3),
      encoding: 'utf8',
    });
    assert.notEqual(r3Traced.status, 0, 'case 3a traced (PTRACE_TRACEME) must fail under strace');

    // Case 3b: wrapper invoked while already traced (TracerPid != 0) runs binary plain and succeeds
    const readFileExe = fs
      .readdirSync(path.join(targetDir, 'debug', 'deps'))
      .map((n) => path.join(targetDir, 'debug', 'deps', n))
      .find((p) => path.basename(p).startsWith('read_file-') && !p.endsWith('.d') && (fs.statSync(p).mode & 0o111));
    assert.ok(readFileExe, 'could not locate compiled read_file binary');
    const log3Nested = path.join(tmp, 'logs-nested');
    fs.mkdirSync(log3Nested, { recursive: true });
    const outerLog = path.join(tmp, 'outer-strace.log');
    const r3Nested = spawnSync('strace', ['-f', '-e', 'trace=execve', '-o', outerLog, WRAPPER, readFileExe], {
      cwd: crateDir,
      env: { ...process.env, FGOS_STRACE_LOG_DIR: log3Nested },
      encoding: 'utf8',
    });
    assert.equal(r3Nested.status, 0, `case 3b nested wrapper failed:\n${r3Nested.stdout}\n${r3Nested.stderr}`);
    assert.equal(fs.readdirSync(log3Nested).length, 0, 'wrapper must run plain without spawning inner strace when TracerPid != 0');
    console.log('PASS case 3 (itself traces): PTRACE_TRACEME fails traced/passes plain; TracerPid!=0 runs plain');

    // Case 4: test that leaves a process behind -> detaches promptly instead of waiting 20s
    const log4 = path.join(tmp, 'logs-leftover');
    const t0 = Date.now();
    const r4 = spawnSync('cargo', ['test', '--offline', '--test', 'leftover_proc'], {
      cwd: crateDir,
      env: runnerEnv(log4),
      encoding: 'utf8',
    });
    const elapsedMs = Date.now() - t0;
    assert.equal(r4.status, 0, `case 4 (leftover_proc) failed:\n${r4.stdout}\n${r4.stderr}`);
    assert.ok(elapsedMs < 5000, `expected wrapper to detach instead of waiting 20s; took ${elapsedMs}ms`);
    const logs4 = collectLogs(log4);
    assert.ok(logs4.length >= 2, `expected logs for test process and child sleep; got ${logs4.length}`);
    console.log(`PASS case 4 (leaves process behind): exited in ${elapsedMs}ms (< 5000ms vs 20s sleep), ${logs4.length} log(s)`);
  } finally {
    if (fs.existsSync(leftoverPidFile)) {
      const pid = Number(fs.readFileSync(leftoverPidFile, 'utf8').trim());
      if (pid > 0) {
        try {
          process.kill(pid, 'SIGKILL');
        } catch {
          // already gone
        }
      }
    }
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

main();
