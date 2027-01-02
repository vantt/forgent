#!/usr/bin/env node
/**
 * Compile all Rust workspace test binaries (`cargo test --workspace --no-run --message-format=json`),
 * compute each binary's SHA-256 content hash, collect Cargo package environment metadata,
 * and run the source scan marking binaries that start programs, read files, or open sockets.
 * Writes `binaries.json` inside `<cargo_target_directory>/tracing-measure/` (outside git).
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { defaultDataDir, readCargoMetadata, sha256File } from './common.mjs';

function parseArgs(argv) {
  const opts = {
    cwd: process.cwd(),
    dataDir: null,
    out: null,
    offline: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === '--cwd') {
      opts.cwd = path.resolve(argv[++i]);
    } else if (a === '--data-dir') {
      opts.dataDir = path.resolve(argv[++i]);
    } else if (a === '--out') {
      opts.out = path.resolve(argv[++i]);
    } else if (a === '--offline') {
      opts.offline = true;
    } else if (a === '--help' || a === '-h') {
      console.log('Usage: compile.mjs [--cwd dir] [--data-dir dir] [--out path/to/binaries.json] [--offline]');
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${a}`);
    }
  }
  return opts;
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
  const metadata = readCargoMetadata(opts.cwd);
  const workspaceRoot = metadata.workspace_root;
  const targetDir = metadata.target_directory;
  const dataDir = opts.dataDir ?? defaultDataDir(targetDir);
  const outPath = opts.out ?? path.join(dataDir, 'binaries.json');

  console.log(`Tracing data dir: ${dataDir}`);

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
      relDir: path.relative(workspaceRoot, manifestDir).split(path.sep).join('/'),
      authors: Array.isArray(pkg.authors) ? pkg.authors.join(':') : '',
      description: pkg.description ?? '',
      homepage: pkg.homepage ?? '',
      license: pkg.license ?? '',
      licenseFile: pkg.license_file ?? '',
      readme: pkg.readme ?? '',
      repository: pkg.repository ?? '',
      rustVersion: pkg.rust_version ?? '',
      deps: [],
      devDeps: [],
      targets: pkg.targets,
      binExes: {},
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
  const cargoArgs = ['test', '--workspace', '--no-run', '--message-format=json'];
  if (opts.offline) cargoArgs.push('--offline');
  const buildRes = spawnSync('cargo', cargoArgs, {
    cwd: workspaceRoot,
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const compileMs = Date.now() - startedAt;
  if (buildRes.status !== 0) {
    console.error(`cargo ${cargoArgs.join(' ')} failed with status ${buildRes.status}`);
    process.exit(buildRes.status ?? 1);
  }

  const seen = new Set();
  const rawBinaries = [];
  for (const line of buildRes.stdout.split('\n')) {
    if (!line.startsWith('{')) continue;
    let msg;
    try {
      msg = JSON.parse(line);
    } catch {
      continue;
    }
    if (msg.reason !== 'compiler-artifact') continue;
    const pkg = packagesById.get(msg.package_id);
    if (!pkg) continue;

    // Record compiled non-test bin executables for CARGO_BIN_EXE_<name>
    if ((!msg.profile || msg.profile.test !== true) && Array.isArray(msg.target?.kind) && msg.target.kind.includes('bin') && msg.executable) {
      const binName = msg.target?.name;
      if (binName) {
        pkg.binExes[binName] = {
          executable: msg.executable,
          relToTarget: path.relative(targetDir, msg.executable).split(path.sep).join('/'),
        };
      }
      continue;
    }

    if (!msg.profile || msg.profile.test !== true) continue;
    if (!msg.executable) continue;

    const targetKind = Array.isArray(msg.target?.kind) ? msg.target.kind.join(',') : 'unknown';
    const targetName = msg.target?.name ?? path.basename(msg.executable);
    const id = `${pkg.name}::${targetKind}::${targetName}`;
    if (seen.has(id)) continue;
    seen.add(id);

    const srcPath = msg.target?.src_path ?? '';
    let ownScan = { process: false, fs: false, net: false };
    if (targetKind === 'test' && srcPath) {
      ownScan = mergeHits(scanFileOrDir(srcPath), crateSrcScan.get(pkg.name) ?? ownScan);
      const supportDir = path.join(path.dirname(srcPath), 'support');
      if (fs.existsSync(supportDir)) {
        ownScan = mergeHits(ownScan, scanFileOrDir(supportDir));
      }
    } else {
      ownScan = crateSrcScan.get(pkg.name) ?? ownScan;
    }

    let linkedScan = { ...ownScan };
    const linkedCrates = [...transitiveDeps(pkg.name, true)];
    for (const depName of linkedCrates) {
      const depScan = crateSrcScan.get(depName);
      if (depScan) linkedScan = mergeHits(linkedScan, depScan);
    }

    rawBinaries.push({
      id,
      pkg,
      targetName,
      targetKind,
      srcRelPath: srcPath ? path.relative(workspaceRoot, srcPath).split(path.sep).join('/') : null,
      executable: msg.executable,
      executableRelToTarget: path.relative(targetDir, msg.executable).split(path.sep).join('/'),
      ownScan,
      linkedScan,
    });
  }

  const binaries = rawBinaries.map((entry) => {
    const { pkg } = entry;
    return {
      id: entry.id,
      package: pkg.name,
      version: pkg.version,
      manifestRelDir: pkg.relDir,
      targetName: entry.targetName,
      targetKind: entry.targetKind,
      srcRelPath: entry.srcRelPath,
      executable: entry.executable,
      executableRelToTarget: entry.executableRelToTarget,
      contentHash: sha256File(entry.executable),
      pkgEnv: {
        manifestPath: pkg.manifestPath,
        authors: pkg.authors,
        description: pkg.description,
        homepage: pkg.homepage,
        license: pkg.license,
        licenseFile: pkg.licenseFile,
        readme: pkg.readme,
        repository: pkg.repository,
        rustVersion: pkg.rustVersion,
        binExes: pkg.binExes,
      },
      sourceScan: {
        own: entry.ownScan,
        withLinked: entry.linkedScan,
        markedOwn: entry.ownScan.process || entry.ownScan.fs || entry.ownScan.net,
        markedWithLinked: entry.linkedScan.process || entry.linkedScan.fs || entry.linkedScan.net,
      },
    };
  });

  binaries.sort((a, b) => a.id.localeCompare(b.id));

  const out = {
    generatedAt: new Date().toISOString(),
    workspaceRoot,
    targetDir,
    dataDir,
    compileMs,
    totalBinaries: binaries.length,
    binaries,
  };

  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, JSON.stringify(out, null, 2) + '\n');
  console.log(
    `Compiled ${binaries.length} test binaries in ${(compileMs / 1000).toFixed(1)}s; wrote ${outPath}`
  );
}

main();
