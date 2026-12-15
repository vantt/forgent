import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

// The crates whose test targets are declared by hand: `autotests = false` turns cargo's discovery off, so a new
// file under `tests/` is built only when something names it.
function declaresTargets(manifest) {
  return /^autotests\s*=\s*false$/m.test(manifest);
}

function declarers(metadata) {
  return metadata.packages.filter((pkg) => declaresTargets(fs.readFileSync(pkg.manifest_path, 'utf8')));
}

// The files an aggregate test target loads, in the order it declares them.
function aggregateFiles(srcPath) {
  const text = fs.readFileSync(srcPath, 'utf8');
  return [...text.matchAll(/^#\[path = "([^"]+)"\]\s*\n\s*mod\s+([A-Za-z0-9_]+);/gm)].map((m) => ({
    module: m[2],
    file: path.resolve(path.dirname(srcPath), m[1]),
  }));
}

// Every top-level `tests/*.rs` and nested `tests/<dir>/main.rs` a target builds: the target's own source,
// or a file an aggregate loads.
function builtFiles(pkg) {
  const built = new Set();
  for (const target of pkg.targets) {
    if (!target.kind.includes('test')) continue;
    built.add(path.resolve(target.src_path));
    if (/[\\/]tests[\\/][^\\/]+\.rs$/.test(target.src_path)) {
      for (const { file } of aggregateFiles(target.src_path)) built.add(file);
    }
  }
  return built;
}

function undeclared(pkg) {
  const testsDir = path.join(path.dirname(pkg.manifest_path), 'tests');
  if (!fs.existsSync(testsDir)) return [];
  const built = builtFiles(pkg);
  const files = [];
  for (const entry of fs.readdirSync(testsDir, { withFileTypes: true })) {
    if (entry.isFile() && entry.name.endsWith('.rs')) {
      files.push(entry.name);
    } else if (entry.isDirectory() && fs.existsSync(path.join(testsDir, entry.name, 'main.rs'))) {
      // Cargo's default test discovery also builds `tests/<dir>/main.rs` as suite `<dir>`.
      files.push(`${entry.name}/main.rs`);
    }
  }
  return files.sort().filter((name) => !built.has(path.resolve(testsDir, name)));
}

function fixFor(name) {
  const module = name.replace(/(?:\/main)?\.rs$/, '');
  return (
    `either add to tests/all.rs:\n    #[path = "${name}"]\n    mod ${module};\n` +
    `  or declare it in Cargo.toml when it changes process-global state or re-executes itself:\n    [[test]]\n    name = "${module}"`
  );
}

function problemsFor(baseDir, pkg) {
  return undeclared(pkg).map(
    (file) => `${path.relative(baseDir, pkg.manifest_path)} builds no target for tests/${file}: ${fixFor(file)}`,
  );
}

test('every top-level crate test file is built by some test target', (t) => {
  // The proof that the check bites: a crate that declares its targets by hand and leaves a top-level file
  // or a nested `tests/<dir>/main.rs` suite unnamed.
  const fixture = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-test-targets-'));
  t.after(() => fs.rmSync(fixture, { recursive: true, force: true }));
  fs.mkdirSync(path.join(fixture, 'tests', 'common'), { recursive: true });
  fs.mkdirSync(path.join(fixture, 'tests', 'suite'), { recursive: true });
  fs.mkdirSync(path.join(fixture, 'tests', 'declared_suite'), { recursive: true });
  fs.mkdirSync(path.join(fixture, 'tests', 'orphan_suite'), { recursive: true });
  fs.writeFileSync(
    path.join(fixture, 'Cargo.toml'),
    '[package]\nname = "fixture"\nversion = "0.0.0"\nedition = "2021"\nautotests = false\n',
  );
  fs.writeFileSync(
    path.join(fixture, 'tests', 'all.rs'),
    '#[path = "joined.rs"]\nmod joined;\n\n#[path = "suite/main.rs"]\nmod suite;\n',
  );
  fs.writeFileSync(path.join(fixture, 'tests', 'common', 'mod.rs'), '');
  fs.writeFileSync(path.join(fixture, 'tests', 'joined.rs'), '');
  fs.writeFileSync(path.join(fixture, 'tests', 'orphan.rs'), '');
  fs.writeFileSync(path.join(fixture, 'tests', 'suite', 'main.rs'), '');
  fs.writeFileSync(path.join(fixture, 'tests', 'declared_suite', 'main.rs'), '');
  fs.writeFileSync(path.join(fixture, 'tests', 'orphan_suite', 'main.rs'), '');
  const fixturePackage = {
    manifest_path: path.join(fixture, 'Cargo.toml'),
    targets: [
      { kind: ['test'], src_path: path.join(fixture, 'tests', 'all.rs') },
      { kind: ['test'], src_path: path.join(fixture, 'tests', 'declared_suite', 'main.rs') },
    ],
  };
  assert.deepEqual(undeclared(fixturePackage), ['orphan.rs', 'orphan_suite/main.rs']);
  assert.equal(
    fixFor('orphan.rs'),
    'either add to tests/all.rs:\n    #[path = "orphan.rs"]\n    mod orphan;\n' +
      '  or declare it in Cargo.toml when it changes process-global state or re-executes itself:\n    [[test]]\n    name = "orphan"',
  );
  assert.equal(
    fixFor('orphan_suite/main.rs'),
    'either add to tests/all.rs:\n    #[path = "orphan_suite/main.rs"]\n    mod orphan_suite;\n' +
      '  or declare it in Cargo.toml when it changes process-global state or re-executes itself:\n    [[test]]\n    name = "orphan_suite"',
  );
  assert.deepEqual(problemsFor(fixture, fixturePackage), [
    `Cargo.toml builds no target for tests/orphan.rs: ${fixFor('orphan.rs')}`,
    `Cargo.toml builds no target for tests/orphan_suite/main.rs: ${fixFor('orphan_suite/main.rs')}`,
  ]);

  // The check reads `autotests = false` off the manifest itself, and an `all.rs` is skipped only when it is a
  // declared target: here `all` is declared, so it is skipped, while an `all.rs` no target declares is a file
  // like any other.
  const fixtureManifest = fs.readFileSync(path.join(fixture, 'Cargo.toml'), 'utf8');
  assert.equal(declaresTargets(fixtureManifest), true);
  assert.equal(declaresTargets(fixtureManifest.replace('autotests = false\n', '')), false);
  const strayAggregate = {
    ...fixturePackage,
    targets: [{ kind: ['test'], src_path: path.join(fixture, 'tests', 'joined.rs') }],
  };
  assert.deepEqual(undeclared(strayAggregate), [
    'all.rs',
    'declared_suite/main.rs',
    'orphan.rs',
    'orphan_suite/main.rs',
    'suite/main.rs',
  ]);

  // The workspace itself: every file under a hand-declared crate's `tests/` is reachable from `cargo metadata`.
  const metadata = spawnSync('cargo', ['metadata', '--no-deps', '--offline', '--format-version', '1'], {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  });
  assert.equal(metadata.status, 0, `cargo metadata failed: ${metadata.stderr}`);
  const packages = declarers(JSON.parse(metadata.stdout));
  assert.ok(packages.length > 0, 'no crate declares autotests = false');
  assert.ok(packages.some((pkg) => pkg.name === 'fgos-work-item'), 'expected nested-suite crate fgos-work-item');
  const problems = packages.flatMap((source) => problemsFor(root, source));
  assert.deepEqual(problems, []);
});
