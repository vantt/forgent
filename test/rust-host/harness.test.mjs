import '../helpers/process-tmp-root.mjs';
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";

import {
  REPO_ROOT,
  ROUTES_PATH,
  parseEntry,
  parityBaseEntrySpec,
  loadParityTable,
  PARITY_CASES_DIR,
  resolveEntries,
  snapshotDirectory,
  diffDirectorySnapshots,
  isIsoTimestamp,
  compareSemanticJson,
  compareResults,
  runCaseOnEntry,
  runDifferentialCase,
  writeTimingReport,
  generateCoverageFloorCases,
  runParitySuite,
} from "./harness.mjs";
import { cliEntryFor, run as cliRun } from "../cli/helpers/fgos-cli-harness.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const FIXTURES_DIR = path.join(__dirname, "fixtures");

test("R1: Entry specification parsing and environment resolution", () => {
  // node:<path>
  const nodeEntry = parseEntry("node:bin/fgos.mjs", REPO_ROOT);
  assert.equal(nodeEntry.type, "node");
  assert.equal(nodeEntry.executable, process.execPath);
  assert.equal(nodeEntry.target, path.join(REPO_ROOT, "bin/fgos.mjs"));
  assert.equal(nodeEntry.spec, "node:bin/fgos.mjs");

  // bin:<path>
  const binEntry = parseEntry("bin:target/debug/fgos", REPO_ROOT);
  assert.equal(binEntry.type, "bin");
  assert.equal(binEntry.executable, path.join(REPO_ROOT, "target/debug/fgos"));
  assert.equal(binEntry.target, path.join(REPO_ROOT, "target/debug/fgos"));
  assert.equal(binEntry.spec, "bin:target/debug/fgos");

  // Invalid spec
  assert.throws(() => parseEntry("invalid:path"), /Unknown entry prefix/);
  assert.throws(() => parseEntry(""), /Invalid entry specification/);

  // resolveEntries default fallback and explicit override
  const resolved = resolveEntries({
    entryA: "node:bin/fgos.mjs",
    entryB: "node:bin/fgos.mjs",
    repoRoot: REPO_ROOT,
  });
  assert.equal(resolved.entryA.spec, "node:bin/fgos.mjs");
  assert.equal(resolved.entryB.spec, "node:bin/fgos.mjs");
});

test("a release entry runs its own host with its own release variables and never leaks them into the other entry", { skip: process.platform === "win32" }, async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "fgos-release-entry-"));
  try {
    const host = path.join(dir, "host.sh");
    fs.writeFileSync(host, '#!/bin/sh\nprintf "%s|%s|%s" "$FGOS_HOST_BIN" "$FGOS_ACTIVE_RELEASE_PATH" "$FGOS_ACTIVE_MANIFEST_PATH"\n', { mode: 0o755 });
    const description = path.join(dir, "base.json");
    const release = { hostBin: host, releasePath: path.join(dir, "release"), manifestPath: path.join(dir, "release/manifest.json") };
    fs.writeFileSync(description, JSON.stringify(release));

    const base = parseEntry(`release:${description}`);
    assert.equal(base.type, "bin");
    assert.equal(base.executable, host);
    assert.equal(base.spec, `release:${description}`);
    // The case's own environment cannot repoint the entry; the entry's variables win.
    const own = await runCaseOnEntry(base, { id: "release-env", args: [], env: { FGOS_ACTIVE_RELEASE_PATH: "/elsewhere" } });
    assert.equal(own.launchError, null);
    assert.equal(own.stdoutText, `${host}|${release.releasePath}|${release.manifestPath}`);

    // A bin: entry of the same script sees the caller's variables, not the base's.
    const other = await runCaseOnEntry(parseEntry(`bin:${host}`), { id: "plain-env", args: [], env: { FGOS_HOST_BIN: "plain", FGOS_ACTIVE_RELEASE_PATH: "plain-release", FGOS_ACTIVE_MANIFEST_PATH: "plain-manifest" } });
    assert.equal(other.stdoutText, "plain|plain-release|plain-manifest");

    assert.equal(parityBaseEntrySpec({ FGOS_TEST_PARITY_BASE: description }), `release:${description}`);
    assert.throws(() => parityBaseEntrySpec({}), /FGOS_TEST_PARITY_BASE is not set/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("a release description that is missing, malformed or incomplete is refused naming the file and the field", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "fgos-release-entry-bad-"));
  try {
    assert.throws(() => parseEntry(`release:${path.join(dir, "absent.json")}`), /absent\.json cannot be read/);
    assert.throws(() => parseEntry("release:"), /names no description file/);
    const garbled = path.join(dir, "garbled.json");
    fs.writeFileSync(garbled, "{not json");
    assert.throws(() => parseEntry(`release:${garbled}`), /garbled\.json is not valid JSON/);
    const partial = path.join(dir, "partial.json");
    fs.writeFileSync(partial, JSON.stringify({ hostBin: "/h", releasePath: "/r" }));
    assert.throws(() => parseEntry(`release:${partial}`), /partial\.json needs an absolute path in "manifestPath"/);
    const relative = path.join(dir, "relative.json");
    fs.writeFileSync(relative, JSON.stringify({ hostBin: "host", releasePath: "/r", manifestPath: "/m" }));
    assert.throws(() => parseEntry(`release:${relative}`), /needs an absolute path in "hostBin"/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test("R2: Semantic JSON comparison honors timestamp predicate without exact equality", () => {
  const jsonA = {
    contract: "fgos.v1",
    generated_at: "2026-09-10T12:00:00.000Z",
    data: { count: 42, name: "demo" },
  };
  const jsonB = {
    contract: "fgos.v1",
    generated_at: "2026-09-10T12:05:30.123Z", // Different timestamp
    data: { count: 42, name: "demo" },
  };

  const diffs = compareSemanticJson(jsonA, jsonB);
  assert.deepEqual(diffs, [], "Timestamps differing in value must pass when predicate is satisfied");

  const jsonC = {
    contract: "fgos.v1",
    generated_at: "not-a-timestamp",
    data: { count: 42, name: "demo" },
  };
  const diffsInvalid = compareSemanticJson(jsonA, jsonC);
  assert.ok(diffsInvalid.length > 0, "Invalid timestamp string must fail comparison");

  const jsonD = {
    contract: "fgos.v1",
    generated_at: "2026-09-10T12:00:00.000Z",
    data: { count: 999, name: "demo" },
  };
  const diffsDataMismatch = compareSemanticJson(jsonA, jsonD);
  assert.ok(diffsDataMismatch.length > 0, "Mismatched data payload must fail comparison");
});

test("R2: Semantic JSON or exact bytes mode accepts timestamped JSON and deterministic text", () => {
  const jsonA = {
    contract: "fgos.v1",
    generated_at: "2026-09-10T12:00:00.000Z",
    data: { level: "off" },
  };
  const jsonB = {
    contract: "fgos.v1",
    generated_at: "2026-09-10T12:00:00.123Z",
    data: { level: "off" },
  };
  const jsonResult = compareResults(
    { id: "json-or-bytes-json", modes: ["semantic-json-or-exact-bytes"] },
    {
      exitCode: 0,
      signal: null,
      launchError: null,
      stdout: Buffer.from(`${JSON.stringify(jsonA)}\n`),
      stderr: Buffer.from(""),
      stdoutText: `${JSON.stringify(jsonA)}\n`,
      stderrText: "",
      spawnedChildren: [],
    },
    {
      exitCode: 0,
      signal: null,
      launchError: null,
      stdout: Buffer.from(`${JSON.stringify(jsonB)}\n`),
      stderr: Buffer.from(""),
      stdoutText: `${JSON.stringify(jsonB)}\n`,
      stderrText: "",
      spawnedChildren: [],
    }
  );
  assert.equal(jsonResult.passed, true, jsonResult.differences.join("; "));

  const textResult = compareResults(
    { id: "json-or-bytes-text", modes: ["semantic-json-or-exact-bytes"] },
    {
      exitCode: 0,
      signal: null,
      launchError: null,
      stdout: Buffer.from("usage text\n"),
      stderr: Buffer.from(""),
      stdoutText: "usage text\n",
      stderrText: "",
      spawnedChildren: [],
    },
    {
      exitCode: 0,
      signal: null,
      launchError: null,
      stdout: Buffer.from("usage text\n"),
      stderr: Buffer.from(""),
      stdoutText: "usage text\n",
      stderrText: "",
      spawnedChildren: [],
    }
  );
  assert.equal(textResult.passed, true, textResult.differences.join("; "));
});

test("R3: Filesystem snapshot and delta capture", () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "harness-fs-test-"));
  try {
    fs.writeFileSync(path.join(tmpDir, "file1.txt"), "hello");
    fs.writeFileSync(path.join(tmpDir, "file2.txt"), "world");

    const snap1 = snapshotDirectory(tmpDir);
    assert.equal(snap1.size, 2);

    fs.writeFileSync(path.join(tmpDir, "file2.txt"), "world-modified");
    fs.writeFileSync(path.join(tmpDir, "file3.txt"), "new-file");
    fs.unlinkSync(path.join(tmpDir, "file1.txt"));

    const snap2 = snapshotDirectory(tmpDir);
    const delta = diffDirectorySnapshots(snap1, snap2);

    // created/modified carry {path, hash} (MEDIUM-3/red-team-HIGH fix), not a
    // bare path -- content hash is what lets compareResults's fs-delta mode
    // catch two entries writing the same filename with different bytes.
    assert.equal(delta.created.length, 1);
    assert.equal(delta.created[0].path, "file3.txt");
    assert.equal(
      delta.created[0].hash,
      crypto.createHash("sha256").update("new-file").digest("hex")
    );
    assert.equal(delta.modified.length, 1);
    assert.equal(delta.modified[0].path, "file2.txt");
    assert.equal(
      delta.modified[0].hash,
      crypto.createHash("sha256").update("world-modified").digest("hex")
    );
    assert.deepEqual(delta.deleted, ["file1.txt"]);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test("R3 & R5: Stdin passthrough and child process evidence", async () => {
  const stdinFixture = parseEntry(`node:${path.join(FIXTURES_DIR, "stdin-echo.mjs")}`);
  const stdinRes = await runCaseOnEntry(stdinFixture, {
    id: "stdin-test",
    stdin: "ping-payload-42",
    modes: ["exact-bytes"],
  });
  assert.equal(stdinRes.stdoutText, "stdin:ping-payload-42");
  assert.equal(stdinRes.exitCode, 0);

  // Child process evidence check
  const childFixture = parseEntry(`node:${path.join(FIXTURES_DIR, "divergent-child-process.mjs")}`);
  const childRes = await runCaseOnEntry(childFixture, {
    id: "child-spy-test",
    args: ["test-arg"],
    modes: ["exact-bytes"],
  });
  assert.equal(childRes.spawnedChildren.length, 1);
  assert.equal(childRes.spawnedChildren[0].cmd, "node");
  assert.equal(childRes.spawnedChildren[0].args[1], "process.exit(0)");
});

test("R4: Wall-clock timing report written to scratch JSON path (never committed)", () => {
  const scratchReportPath = path.join(os.tmpdir(), `test-report-${Date.now()}-${process.pid}.json`);

  const mockResults = [
    {
      caseId: "mock-case-1",
      modes: ["exact-bytes"],
      passed: true,
      resultA: {
        entrySpec: "node:bin/fgos.mjs",
        exitCode: 0,
        wallClock: {
          startTime: "2026-09-10T12:00:00.000Z",
          endTime: "2026-09-10T12:00:00.050Z",
          durationMs: 50.2,
        },
      },
      resultB: {
        entrySpec: "node:bin/fgos.mjs",
        exitCode: 0,
        wallClock: {
          startTime: "2026-09-10T12:00:00.000Z",
          endTime: "2026-09-10T12:00:00.052Z",
          durationMs: 52.1,
        },
      },
    },
  ];

  const writtenPath = writeTimingReport(mockResults, scratchReportPath);
  assert.equal(writtenPath, scratchReportPath);
  assert.ok(fs.existsSync(scratchReportPath));

  const parsed = JSON.parse(fs.readFileSync(scratchReportPath, "utf8"));
  assert.equal(parsed.length, 1);
  assert.equal(parsed[0].caseId, "mock-case-1");
  assert.equal(parsed[0].durationMs, 50.2);
  assert.equal(parsed[0].passed, true);

  fs.unlinkSync(scratchReportPath);
});

test("R5: Coverage floor covers every exit category and input channel, and leaves help for every selector to help-routes", () => {
  const cases = generateCoverageFloorCases();
  assert.deepEqual(cases.filter((c) => c.id.startsWith("coverage-help-")), [], "help is owned by help.rs and help-routes.test.mjs");

  // Check presence of required special cases
  assert.ok(cases.some((c) => c.id === "coverage-exit-category-stdout-zero"));
  assert.ok(cases.some((c) => c.id === "coverage-exit-category-stderr-status"));
  assert.ok(cases.some((c) => c.id === "coverage-read-version"));
  assert.ok(cases.some((c) => c.id === "coverage-read-ready"));
  assert.ok(cases.some((c) => c.id === "coverage-validation-failure"));
  assert.ok(cases.some((c) => c.id === "coverage-unknown-verb"));
  assert.ok(cases.some((c) => c.id === "coverage-isolated-write-init-then-rebuild"));
  assert.ok(cases.some((c) => c.id === "coverage-dir-flag-override"));
  assert.ok(cases.some((c) => c.id === "coverage-distinct-caller-cwd"));
  assert.ok(cases.some((c) => c.id === "coverage-stdin-consuming-case"));
  assert.ok(cases.some((c) => c.id === "coverage-signal-process-tree-case"));
});

test("R5: jsonIgnorePaths drops only the named paths from both sides and still fails any other difference", () => {
  const result = (data) => ({
    exitCode: 0,
    signal: null,
    spawnedChildren: [],
    stderrText: "",
    stdoutText: JSON.stringify({ data_hash: JSON.stringify(data), data }),
  });
  const base = { id: "ignore-paths", modes: ["semantic-json"], ignoreChildren: true };
  const ignore = ["data.gitCommit", "data_hash"];

  const moved = compareResults(
    { ...base, jsonIgnorePaths: ignore },
    result({ gitCommit: "aaaaaaa", verbs: ["add"] }),
    result({ gitCommit: "bbbbbbb", verbs: ["add"] })
  );
  assert.equal(moved.passed, true, moved.differences.join("; "));

  const notIgnored = compareResults(
    base,
    result({ gitCommit: "aaaaaaa", verbs: ["add"] }),
    result({ gitCommit: "bbbbbbb", verbs: ["add"] })
  );
  assert.equal(notIgnored.passed, false, "without the ignore list a moved commit is a real difference");

  const otherField = compareResults(
    { ...base, jsonIgnorePaths: ignore },
    result({ gitCommit: "aaaaaaa", verbs: ["add"] }),
    result({ gitCommit: "aaaaaaa", verbs: ["add", "ask"] })
  );
  assert.equal(otherField.passed, false, "a difference outside the ignored paths must still fail");
});

test("R5: Node-against-Node passes all coverage-floor cases", async () => {
  const { entryA, entryB } = resolveEntries();
  // Both entries are the same source tree, and `version` asks git for HEAD on each invocation, so
  // a commit made while the suite runs lands between the two. `data_hash` is a digest of `data`,
  // which is still compared field by field, so ignoring it hides nothing beyond the commit itself.
  const cases = generateCoverageFloorCases().map((c) => ({
    ...c,
    jsonIgnorePaths: ["data.gitCommit", "data_hash"],
  }));

  const scratchReportPath = path.join(os.tmpdir(), `coverage-floor-report-${Date.now()}.json`);
  const suiteResult = await runParitySuite(cases, {
    entryA: entryA.spec,
    entryB: entryB.spec,
    reportPath: scratchReportPath,
    concurrency: 8,
  });

  assert.equal(
    suiteResult.failedCount,
    0,
    `Node-against-Node had ${suiteResult.failedCount} failures: ${JSON.stringify(suiteResult.failedResults)}`
  );
  assert.equal(suiteResult.total, cases.length);
  assert.equal(suiteResult.passed, true);

  // Assert wall-clock timing report exists and is valid
  assert.ok(fs.existsSync(scratchReportPath));
  const reportRows = JSON.parse(fs.readFileSync(scratchReportPath, "utf8"));
  assert.ok(reportRows.length >= cases.length);
  fs.unlinkSync(scratchReportPath);
});

test("R6: Injected divergence: stdout byte flip fails comparison", async () => {
  const entryA = parseEntry(`node:${path.join(FIXTURES_DIR, "baseline.mjs")}`);
  const entryB = parseEntry(`node:${path.join(FIXTURES_DIR, "divergent-stdout.mjs")}`);

  const res = await runDifferentialCase(entryA, entryB, {
    id: "injected-diff-stdout",
    args: ["arg1", "arg2"],
    modes: ["exact-bytes"],
  });

  assert.equal(res.passed, false, "Harness MUST fail when stdout has byte difference");
  assert.ok(
    res.differences.some((d) => d.includes("stdout byte mismatch")),
    `Expected stdout mismatch error, got: ${res.differences.join("; ")}`
  );
});

test("R6: Injected divergence: exit-code change fails comparison", async () => {
  const entryA = parseEntry(`node:${path.join(FIXTURES_DIR, "baseline.mjs")}`);
  const entryB = parseEntry(`node:${path.join(FIXTURES_DIR, "divergent-exit-code.mjs")}`);

  const res = await runDifferentialCase(entryA, entryB, {
    id: "injected-diff-exit-code",
    args: ["arg1", "arg2"],
    modes: ["exact-bytes"],
  });

  assert.equal(res.passed, false, "Harness MUST fail when exit codes differ");
  assert.ok(
    res.differences.some((d) => d.includes("Exit code mismatch")),
    `Expected exit code mismatch error, got: ${res.differences.join("; ")}`
  );
});

test("R6: Injected divergence: silently dropped/altered argv token fails comparison", async () => {
  const entryA = parseEntry(`node:${path.join(FIXTURES_DIR, "baseline.mjs")}`);
  const entryB = parseEntry(`node:${path.join(FIXTURES_DIR, "divergent-argv.mjs")}`);

  const res = await runDifferentialCase(entryA, entryB, {
    id: "injected-diff-argv",
    args: ["--mode", "active", "--verbose"],
    modes: ["semantic-json"],
  });

  assert.equal(res.passed, false, "Harness MUST fail when argv token is dropped or altered");
  assert.ok(
    res.differences.some((d) => d.includes("receivedArgs")),
    `Expected argv difference in output, got: ${res.differences.join("; ")}`
  );
});

test("R6: Injected divergence: unexpected child process fails comparison", async () => {
  const entryA = parseEntry(`node:${path.join(FIXTURES_DIR, "baseline.mjs")}`);
  const entryB = parseEntry(`node:${path.join(FIXTURES_DIR, "divergent-child-process.mjs")}`);

  const res = await runDifferentialCase(entryA, entryB, {
    id: "injected-diff-child",
    args: ["arg1", "arg2"],
    modes: ["exact-bytes"],
    ignoreChildren: false,
  });

  assert.equal(res.passed, false, "Harness MUST fail when unexpected child process is spawned");
  assert.ok(
    res.differences.some((d) => d.includes("Spawned children count mismatch")),
    `Expected child process mismatch error, got: ${res.differences.join("; ")}`
  );
});

test("R2/R5: Signal comparison mode is exercised end to end (MEDIUM-2)", async () => {
  // signal-trapping.mjs was committed for R5's "target-specific signal ...
  // case" but nothing ran it (MEDIUM-2). SIGKILL, not SIGTERM: SIGTERM is
  // trapped by the fixture (self-exits 143, no OS-level signal termination,
  // so `.signal` would just be null -- not a real signal-mode exercise).
  // SIGKILL cannot be trapped, so both entries are genuinely terminated BY
  // the OS with `.signal === "SIGKILL"`, which is what mode "signal" (and
  // the unconditional signal-equality check every case already gets) exists
  // to compare.
  const entryA = parseEntry(`node:${path.join(FIXTURES_DIR, "signal-trapping.mjs")}`);
  const entryB = parseEntry(`node:${path.join(FIXTURES_DIR, "signal-trapping.mjs")}`);

  const res = await runDifferentialCase(entryA, entryB, {
    id: "signal-mode-exercise",
    args: [],
    modes: ["signal"],
    killSignal: "SIGKILL",
    killSignalAfterMs: 200,
    expectedSignal: "SIGKILL",
    ignoreChildren: true,
    timeoutMs: 5000,
  });

  assert.equal(res.passed, true, `Expected signal-mode case to pass, got: ${res.differences.join("; ")}`);
  assert.equal(res.resultA.signal, "SIGKILL");
  assert.equal(res.resultB.signal, "SIGKILL");
});

test("HIGH-1 regression: a launch failure is an unconditional hard difference, never a match", () => {
  // Unit-level (synthetic results, no real spawn) so this stays fast and
  // exercises compareResults' own early-return directly, matching the
  // reviewer's original reproduction shape: two ENOENT-style failures with
  // every other field left at its default/empty value.
  const testCase = { id: "launch-error-regression", modes: ["exact-bytes"] };
  const baseResult = {
    exitCode: null,
    signal: null,
    launchError: null,
    stdout: Buffer.alloc(0),
    stderr: Buffer.alloc(0),
    stdoutText: "",
    stderrText: "",
    spawnedChildren: [],
    fsDelta: null,
  };

  const bothFailed = compareResults(testCase, { ...baseResult, launchError: { message: "spawn ENOENT", code: "ENOENT" } }, { ...baseResult, launchError: { message: "spawn ENOENT", code: "ENOENT" } });
  assert.equal(bothFailed.passed, false, "Two identically-broken launches must never compare equal");
  assert.ok(bothFailed.differences.some((d) => d.includes("Launch failure")));

  const oneFailed = compareResults(testCase, { ...baseResult, launchError: { message: "spawn ENOENT", code: "ENOENT" } }, { ...baseResult });
  assert.equal(oneFailed.passed, false, "One launch failure alone must fail too");
  assert.ok(oneFailed.differences.some((d) => d.includes("Launch failure")));
});

test("a bin: entry gets child-process evidence via the PATH shim and a node: entry's git call is recorded once", { skip: process.platform === 'win32' }, async () => {
  const binEntry = parseEntry(`bin:${path.join(FIXTURES_DIR, "bin-git-caller.sh")}`);
  const binResult = await runCaseOnEntry(binEntry, { id: "bin-shim-regression", args: [] });
  assert.equal(binResult.launchError, null, `bin: fixture must launch cleanly, got: ${JSON.stringify(binResult.launchError)}`);
  assert.ok(
    binResult.spawnedChildren.some((c) => path.basename(c.cmd) === "git"),
    `Expected the PATH shim to record a git call for the bin: entry, got: ${JSON.stringify(binResult.spawnedChildren)}`
  );

  // The fixture starts git once; the shim is the only recorder, so it is counted once.
  const nodeEntry = parseEntry(`node:${path.join(FIXTURES_DIR, "node-git-caller.mjs")}`);
  const nodeResult = await runCaseOnEntry(nodeEntry, { id: "node-single-count-regression", args: [] });
  const gitCallsRecorded = nodeResult.spawnedChildren.filter((c) => path.basename(c.cmd) === "git").length;
  assert.equal(
    gitCallsRecorded,
    1,
    `Expected exactly one recorded git call for a node: entry, got ${gitCallsRecorded}: ${JSON.stringify(nodeResult.spawnedChildren)}`
  );
});

test("a grandchild git started through a Node child is recorded the same way for a node: and a bin: entry", { skip: process.platform === 'win32' }, async () => {
  const evidence = async (spec) => {
    const result = await runCaseOnEntry(parseEntry(spec), { id: "grandchild-evidence", args: [] });
    assert.equal(result.launchError, null, `fixture must launch cleanly, got: ${JSON.stringify(result.launchError)}`);
    assert.equal(result.exitCode, 0);
    return result.spawnedChildren.map((c) => ({ cmd: path.basename(c.cmd), args: c.args }));
  };
  const viaNode = await evidence(`node:${path.join(FIXTURES_DIR, "node-grandchild-caller.mjs")}`);
  const viaBin = await evidence(`bin:${path.join(FIXTURES_DIR, "bin-grandchild-caller.sh")}`);
  assert.deepEqual(viaNode.map((c) => c.cmd), ["node", "git"], `grandchild chain seen by the node: entry: ${JSON.stringify(viaNode)}`);
  assert.deepEqual(viaNode, viaBin, "both entry kinds must record the same child chain");
});

test("a parity table loads by name from its directory and an unknown or path-shaped name fails naming it", async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "fgos-parity-tables-"));
  try {
    fs.writeFileSync(
      path.join(dir, "sample.cases.mjs"),
      'export const cases = [{ id: "sample-one", args: ["a"] }, { id: "sample-two", args: ["b", "--json"] }];\n',
    );
    fs.writeFileSync(path.join(dir, "empty.cases.mjs"), "export const cases = [];\n");
    const table = await loadParityTable("sample", dir);
    assert.deepEqual(table.map((c) => c.id), ["sample-one", "sample-two"]);
    for (const testCase of table) assert.ok(Array.isArray(testCase.args), `${testCase.id} names its args`);
    await assert.rejects(() => loadParityTable("empty", dir), /empty/);
    await assert.rejects(() => loadParityTable("no-such-table", dir), /no-such-table/);
    await assert.rejects(() => loadParityTable("../harness", dir), /\.\.\/harness/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
  assert.equal(path.basename(PARITY_CASES_DIR), "parity-cases", "the default table directory");
});

test("a CLI test call goes to the host for a help token, a native verb or a native sub-verb, and to Node otherwise", () => {
  const routes = JSON.parse(fs.readFileSync(ROUTES_PATH, "utf8"));
  const native = Object.keys(routes).find((selector) => routes[selector].route_kind === "native");
  const legacy = Object.keys(routes).find((selector) => routes[selector].route_kind === "legacy-cli" && !selector.startsWith("-"));
  assert.ok(native && legacy, "the route file has both a native and a legacy verb");

  assert.equal(cliEntryFor([legacy, "--help"]), "host");
  assert.equal(cliEntryFor(["-h", legacy, "--json"]), "host");
  assert.equal(cliEntryFor(["--help"]), "host");
  assert.equal(cliEntryFor([native, "rebuild"]), "host");
  assert.equal(cliEntryFor([legacy, "rebuild"]), "node");
  assert.equal(cliEntryFor([]), "node");

  const partlyNative = { ...routes, [legacy]: { ...routes[legacy], native_subcommands: ["fast"] } };
  assert.equal(cliEntryFor([legacy, "fast", "--json"], partlyNative), "host");
  assert.equal(cliEntryFor([legacy, "slow"], partlyNative), "node");
  assert.equal(cliEntryFor(["--json", legacy], partlyNative), "node");
});

test("a host-bound CLI test call without FGOS_HOST_BIN throws and says to use run-tests", () => {
  assert.throws(
    () => cliRun(os.tmpdir(), ["--help"], { FGOS_HOST_BIN: undefined }),
    /FGOS_HOST_BIN[\s\S]*node scripts\/run-tests\.mjs <file>/,
  );
});
