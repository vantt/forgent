#!/usr/bin/env node
/**
 * Compile all Rust workspace test binaries (`cargo test --workspace --no-run --message-format=json`),
 * partition them into balanced parts for Step 2 of Phase 3, and run the source scan
 * marking binaries that start programs, read files, or open sockets.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

function parseArgs(argv) {
  const opts = { parts: 16, out: path.join(__dirname, 'binaries.json') };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--parts') {
      opts.parts = Number(argv[++i]);
    } else if (a === '--out') {
      opts.out = path.resolve(argv[++i]);
    } else if (a === '--help' || a === '-h') {
      console.log('Usage: compile.mjs [--parts 16] [--out path/to/binaries.json]');
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${a}`);
    }
  }
  if (!Number.isInteger(opts.parts) || opts.parts < 1) {
    throw new Error(`Invalid --parts: ${opts.parts}`);
  }
  return opts;
}

function repoRootFromCwd() {
  const res = spawnSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' });
  if (res.status === 0 && res.stdout.trim()) {
    return res.stdout.trim();
  }
  return process.cwd();
}

const SCAN_RULES = {
  process: [
    /\bCommand::new\b/,
    /\bstd::process::Command\b/,
    /\btokio::process::Command\b/,
    /\b(?:libc::)?(?:fork|vfork|execve|execvp|posix_spawn|ptrace)\s*\(/,
  ],
  fs: [
    /\bstd::fs::/,
    /\bfs::(?:read|read_to_string|write|open|create|read_dir|metadata|symlink_metadata|copy|rename|remove_file|remove_dir|create_dir|canonicalize)\b/,
    /\bFile::(?:open|create)\b/,
    /\bOpenOptions::new\b/,
    /\b(?:read_dir|ReadDir)\b/,
    /\binclude_(?:bytes|str)!\s*\(/,
    /\bstd::env::current_dir\b/,
    /\b\.exists\(\)/,
  ],
  net: [
    /\b(?:std|tokio)::net::/,
    /\b(?:TcpListener|TcpStream|UdpSocket|UnixListener|UnixStream)::/,
    /\breqwest::/,
    /\bhyper::/,
  ],
};

function walkRsFiles(dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'target' || entry.name === '.git' || entry.name === 'node_modules') continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walkRsFiles(full, out);
    } else if (entry.isFile() && entry.name.endsWith('.rs')) {
      out.push(full);
    }
  }
  return out;
}

function scanText(text) {
  const hits = { process: false, fs: false, net: false };
  for (const [cat, patterns] of Object.entries(SCAN_RULES)) {
    if (patterns.some((re) => re.test(text))) {
      hits[cat] = true;
    }
  }
  return hits;
}

function scanFileOrDir(targetPath) {
  const files = fs.existsSync(targetPath)
    ? fs.statSync(targetPath).isDirectory()
      ? walkRsFiles(targetPath)
      : [targetPath]
    : [];
  const hits = { process: false, fs: false, net: false };
  for (const f of files) {
    const text = fs.readFileSync(f, 'utf8');
    const r = scanText(text);
    hits.process ||= r.process;
    hits.fs ||= r.fs;
    hits.net ||= r.net;
  }
  return hits;
}

function mergeHits(a, b) {
  return {
    process: a.process || b.process,
    fs: a.fs || b.fs,
    net: a.net || b.net,
  };
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  const repoRoot = repoRootFromCwd();

  if (!process.env.CARGO_TARGET_DIR) {
    console.warn('warning: CARGO_TARGET_DIR is unset; Cargo will use .cargo/config.toml target-dir');
  } else {
    console.log(`CARGO_TARGET_DIR=${process.env.CARGO_TARGET_DIR}`);
  }

  const metaRes = spawnSync(
    'cargo',
    ['metadata', '--no-deps', '--format-version', '1', '--offline'],
    { cwd: repoRoot, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }
  );
  if (metaRes.status !== 0) {
    console.error(metaRes.stderr);
    process.exit(metaRes.status ?? 1);
  }
  const metadata = JSON.parse(metaRes.stdout);
  const wsMembers = new Set(metadata.workspace_members);
  const packagesById = new Map();
  const packagesByName = new Map();
  for (const pkg of metadata.packages) {
    if (!wsMembers.has(pkg.id)) continue;
    const manifestDir = path.dirname(pkg.manifest_path);
    const info = {
      id: pkg.id,
      name: pkg.name,
      version: pkg.version,
      manifestPath: pkg.manifest_path,
      manifestDir,
      relDir: path.relative(repoRoot, manifestDir).split(path.sep).join('/'),
      deps: [],
      devDeps: [],
      targets: pkg.targets,
    };
    packagesById.set(pkg.id, info);
    packagesByName.set(pkg.name, info);
  }
  for (const pkg of metadata.packages) {
    const info = packagesById.get(pkg.id);
    if (!info) continue;
    for (const dep of pkg.dependencies) {
      if (!packagesByName.has(dep.name)) continue;
      if (dep.kind === 'dev') {
        if (!info.devDeps.includes(dep.name)) info.devDeps.push(dep.name);
      } else {
        if (!info.deps.includes(dep.name)) info.deps.push(dep.name);
      }
    }
  }

  // Precompute source scan per crate's src/ directory.
  const crateSrcScan = new Map();
  for (const info of packagesByName.values()) {
    crateSrcScan.set(info.name, scanFileOrDir(path.join(info.manifestDir, 'src')));
  }

  function transitiveDeps(pkgName, includeDev) {
    const visited = new Set();
    const queue = [];
    const rootPkg = packagesByName.get(pkgName);
    if (!rootPkg) return visited;
    for (const d of rootPkg.deps) queue.push(d);
    if (includeDev) {
      for (const d of rootPkg.devDeps) queue.push(d);
    }
    while (queue.length > 0) {
      const cur = queue.shift();
      if (visited.has(cur)) continue;
      visited.add(cur);
      const p = packagesByName.get(cur);
      if (p) {
        for (const d of p.deps) {
          if (!visited.has(d)) queue.push(d);
        }
      }
    }
    return visited;
  }

  console.log('Compiling all workspace test binaries...');
  const startedAt = Date.now();
  const buildRes = spawnSync(
    'cargo',
    ['test', '--workspace', '--no-run', '--message-format=json'],
    {
      cwd: repoRoot,
      encoding: 'utf8',
      maxBuffer: 256 * 1024 * 1024,
      stdio: ['ignore', 'pipe', 'inherit'],
    }
  );
  const compileMs = Date.now() - startedAt;
  if (buildRes.status !== 0) {
    console.error(`cargo test --workspace --no-run failed with status ${buildRes.status}`);
    process.exit(buildRes.status ?? 1);
  }

  const seen = new Set();
  const binaries = [];
  for (const line of buildRes.stdout.split('\n')) {
    if (!line.startsWith('{')) continue;
    let msg;
    try {
      msg = JSON.parse(line);
    } catch {
      continue;
    }
    if (msg.reason !== 'compiler-artifact') continue;
    if (!msg.profile || msg.profile.test !== true) continue;
    if (!msg.executable) continue;

    const pkg = packagesById.get(msg.package_id);
    if (!pkg) continue;

    const targetKind = Array.isArray(msg.target?.kind) ? msg.target.kind.join(',') : 'unknown';
    const targetName = msg.target?.name ?? path.basename(msg.executable);
    const id = `${pkg.name}::${targetKind}::${targetName}`;
    if (seen.has(id)) continue;
    seen.add(id);

    const srcPath = msg.target?.src_path ?? '';
    let ownScan = { process: false, fs: false, net: false };
    if (targetKind === 'test' && srcPath) {
      // Integration test: scan its entry file and support/ if present, plus crate src/
      ownScan = mergeHits(scanFileOrDir(srcPath), crateSrcScan.get(pkg.name) ?? ownScan);
      const supportDir = path.join(path.dirname(srcPath), 'support');
      if (fs.existsSync(supportDir)) {
        ownScan = mergeHits(ownScan, scanFileOrDir(supportDir));
      }
    } else {
      // Unit tests inside lib/bin: scan crate src/
      ownScan = crateSrcScan.get(pkg.name) ?? ownScan;
    }

    let linkedScan = { ...ownScan };
    const linkedCrates = [...transitiveDeps(pkg.name, true)];
    for (const depName of linkedCrates) {
      const depScan = crateSrcScan.get(depName);
      if (depScan) linkedScan = mergeHits(linkedScan, depScan);
    }

    binaries.push({
      id,
      package: pkg.name,
      version: pkg.version,
      manifestRelDir: pkg.relDir,
      targetName,
      targetKind,
      srcRelPath: srcPath ? path.relative(repoRoot, srcPath).split(path.sep).join('/') : null,
      executable: msg.executable,
      executableRelToTarget: process.env.CARGO_TARGET_DIR
        ? path.relative(process.env.CARGO_TARGET_DIR, msg.executable).split(path.sep).join('/')
        : null,
      sourceScan: {
        own: ownScan,
        withLinked: linkedScan,
        markedOwn: ownScan.process || ownScan.fs || ownScan.net,
        markedWithLinked: linkedScan.process || linkedScan.fs || linkedScan.net,
      },
      part: 0,
    });
  }

  binaries.sort((a, b) => a.id.localeCompare(b.id));
  for (let i = 0; i < binaries.length; i += 1) {
    binaries[i].part = (i % opts.parts) + 1;
  }

  const out = {
    generatedAt: new Date().toISOString(),
    repoRoot,
    targetDir: process.env.CARGO_TARGET_DIR ?? metadata.target_directory,
    compileMs,
    totalParts: opts.parts,
    totalBinaries: binaries.length,
    binaries,
  };

  fs.mkdirSync(path.dirname(opts.out), { recursive: true });
  fs.writeFileSync(opts.out, JSON.stringify(out, null, 2) + '\n');
  console.log(
    `Compiled ${binaries.length} test binaries in ${(compileMs / 1000).toFixed(1)}s; wrote ${opts.out}`
  );
}

main();
