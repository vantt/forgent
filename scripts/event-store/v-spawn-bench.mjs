#!/usr/bin/env node
// Wall-clock CLI benchmark. Source checkout is read-only; only --root/--out are written.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { performance } from 'node:perf_hooks';
import { resolveActiveHostBin } from '../../src/native/host-bin-path.mjs';
import { inspectRepo } from '../lib/git-ports.mjs';
import { sandboxGit } from '../lib/sandbox-git.mjs';

export function percentile(values, fraction) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.max(0, Math.ceil(sorted.length * fraction) - 1)];
}
// The environment every spawned child runs with. The state root and the user-unit folder (XDG_CONFIG_HOME) are
// private and sit beside the fixture project: a unit that a step installs lands there, never in the real
// ~/.config/systemd/user, where a unit that cannot see this private state root would fail on every tick.
export function benchmarkChildEnv({ baseEnv, hostBin, root }) {
  const env = { ...baseEnv, ...(hostBin ? { FGOS_HOST_BIN: hostBin } : {}) };
  for (const key of Object.keys(env)) if (key.startsWith('GIT_') || ['CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID', 'PI_SESSION_ID', 'FGOS_SESSION_ID', 'INIT_CWD'].includes(key)) delete env[key];
  // A private native state root prevents fixture locks/config from sharing the checkout's state.
  // It sits beside the fixture project, never inside it: the host refuses an active release inside the project.
  env.FGOS_STATE_ROOT = `${root}.machine-state`;
  env.XDG_CONFIG_HOME = `${root}.machine-config`;
  return env;
}
// Spec section 17 budget (b): the V-SPAWN-01 p95 baseline (ms) a CLI append must not exceed, per mutation and session count.
export const CLI_APPEND_BASELINE_P95_MS = {
  claim: { 1: 2174, 10: 19521, 20: 37430 },
  move: { 1: 125, 10: 290, 20: 480 },
  settle: { 1: 776, 10: 873, 20: 1556 },
};
export async function benchmark({ root, out, samples = 40, sessions, cliAppend = false, hostBin, entry = 'host', storeIncrement = false, workGate = false, strace = false, seedItems = 1000, seedHistory } = {}) {
  sessions ??= cliAppend ? [1, 10, 20] : [1, 10, 15, 20];
  if (!['host', 'node-payload'].includes(entry)) throw new Error('entry must be host or node-payload');
  if (!root || !out) throw new Error('--root and --out required');
  if (!Number.isInteger(samples) || samples < 1 || sessions.some(n => !Number.isInteger(n) || n < 1)) throw new Error('invalid samples/sessions');
  root = path.resolve(root); out = path.resolve(out);
  if (fs.existsSync(root)) throw new Error('root must be fresh (will not reuse or delete an existing project)');
  const stateRoot = `${root}.machine-state`;
  const configHome = `${root}.machine-config`;
  if (fs.existsSync(stateRoot)) throw new Error('state root must be fresh (will not reuse or delete an existing state root)');
  if (fs.existsSync(configHome)) throw new Error('config home must be fresh (will not reuse or delete an existing config home)');
  const checkout = fs.realpathSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..'));
  // Resolve existing ancestors so a symlink cannot disguise a source-tree fixture.
  const realDestination = value => {
    let ancestor = value; const tail = [];
    while (!fs.existsSync(ancestor)) { tail.unshift(path.basename(ancestor)); ancestor = path.dirname(ancestor); }
    return path.join(fs.realpathSync(ancestor), ...tail);
  };
  for (const destination of [root, out, stateRoot, configHome]) {
    const relative = path.relative(checkout, realDestination(destination));
    if (!relative.startsWith(`..${path.sep}`) && relative !== '..' && !path.isAbsolute(relative)
        && !relative.startsWith(`.fgos${path.sep}runtime${path.sep}`)) throw new Error('checkout writes must be under .fgos/runtime/');
  }
  const parent = path.dirname(root);
  const filesystem = execFileSync('findmnt', ['-T', parent, '-n', '-o', 'FSTYPE'], { encoding: 'utf8' }).trim();
  if (filesystem !== 'ext4') throw new Error(`ext4 required; got ${filesystem}`);
  if (storeIncrement || workGate) return storeIncrementBenchmark({root,out,sessions,filesystem,checkout,strace,seedItems,seedHistory,work:workGate});
  // --cli-append stages its own release from this checkout into the fixture below, so it names no host yet.
  if (!cliAppend) {
    hostBin ??= resolveActiveHostBin({ cwd: checkout }).bin;
    if (!hostBin) throw new Error('pass --host-bin (real activated Rust host required)');
    hostBin = fs.realpathSync(hostBin);
  }
  const env = benchmarkChildEnv({ baseEnv: process.env, hostBin, root });
  fs.mkdirSync(root);
  const git = sandboxGit(root, { env });
  git(['init', '-q'], { cwd: root }); git(['-c', 'user.name=Benchmark', '-c', 'user.email=benchmark@fgos.invalid', 'commit', '--allow-empty', '-qm', 'benchmark fixture'], { cwd: root });
  let payloadRoot;
  if (cliAppend) { ({ hostBin, payloadRoot } = await stageActivatedRelease({ checkout, root, env })); env.FGOS_HOST_BIN = hostBin; }
  // The addon loads only for the release's own JavaScript payload, so --cli-append inspects the checkout from the staged payload.
  let head; let containsReadClaimsFix;
  if (cliAppend) {
    const inspectScript = `import {inspectRepo} from ${JSON.stringify(pathToFileURL(path.join(payloadRoot, 'scripts/lib/git-ports.mjs')).href)};
const inspect=inspectRepo(process.argv[1]); const head=inspect.resolveCommit({name:'HEAD'}); const fix=inspect.resolveCommit({name:'a4b1278ae'});
console.log(JSON.stringify({head,containsReadClaimsFix:fix!==null&&inspect.ancestry({ancestor:fix,descendant:head}).answer==='yes'}));`;
    ({ head, containsReadClaimsFix } = JSON.parse(execFileSync(process.execPath, ['--input-type=module', '-e', inspectScript, checkout], { cwd: root, env, encoding: 'utf8' })));
  } else {
    const inspect = inspectRepo(checkout, env);
    head = inspect.resolveCommit({ name: 'HEAD' });
    const fix = inspect.resolveCommit({ name: 'a4b1278ae' });
    containsReadClaimsFix = fix !== null && inspect.ancestry({ ancestor: fix, descendant: head }).answer === 'yes';
  }
  let active = 0; let peak = 0;
  const call = (args, writer) => new Promise(resolve => {
    const start = performance.now();
    const child = spawn(entry === 'host' ? 'fgos' : process.execPath, entry === 'host' ? args : [path.join(checkout, 'bin/fgos.mjs'), ...args], { cwd: root, env: { ...env, FGOS_SESSION_ID: writer }, stdio: ['ignore', 'pipe', 'pipe'] });
    active++; peak = Math.max(peak, active);
    let stdout = ''; let stderr = '';
    child.stdout.on('data', d => stdout += d); child.stderr.on('data', d => stderr += d);
    child.on('error', error => { stderr += String(error); });
    child.on('close', code => { active--; resolve({ ms: performance.now() - start, code, ...(code !== 0 ? { stdout, stderr } : {}) }); });
  });
  // Seed through the actual consumer API in a separate process with the same host/identity context.
  const seed = `import {initStore,addWork} from ${JSON.stringify(pathToFileURL(path.join(payloadRoot ?? checkout, 'src/state/store.mjs')).href)};
const dir=process.argv[1]; initStore(dir); for(const id of JSON.parse(process.argv[2])) addWork(dir,{id,title:id,kind:'task',status:'todo',workflowStep:'executing',deps:[],risk:'light',refs:[],verify:'true'});`;
  const rows = [];
  const result = { contract: 'v-spawn-benchmark.v1', entry, command: entry === 'host' ? 'fgos (PATH shim, activated release)' : 'node bin/fgos.mjs (working-tree payload)', generatedAt: new Date().toISOString(), checkout, commit: head, containsReadClaimsFix, filesystem, mount: execFileSync('findmnt', ['-T', parent, '-n', '-o', 'SOURCE,FSTYPE'], {encoding:'utf8'}).trim(), root, hostBin, ...(payloadRoot ? { payloadRoot } : {}), node: process.version, cpu: os.cpus()[0].model, logicalCpus: os.cpus().length, samples, sessions, rows };
  for (const mutation of ['claim', 'move', 'settle']) for (const concurrency of sessions) {
    const ids = Array.from({length: samples}, (_, i) => `bench-${mutation}-${concurrency}-${i}`);
    execFileSync(process.execPath, ['--input-type=module', '-e', seed, path.join(root, '.fgos'), JSON.stringify(ids)], {cwd: root, env: {...env, FGOS_SESSION_ID:'bench-seed'}, stdio:'pipe'});
    const observations = []; peak = 0;
    for (let offset = 0; offset < samples; offset += concurrency) {
      const batch = ids.slice(offset, offset + concurrency).map((id, i) => ({id, writer:`bench-${mutation}-${concurrency}-session-${i}`}));
      if (mutation === 'settle') {
        const prep = await Promise.all(batch.map(({id,writer}) => call(['take','--id',id],writer)));
        if (prep.some(r => r.code !== 0)) throw new Error(`settle preparation failed: ${JSON.stringify(prep.filter(r=>r.code!==0))}`);
      }
      observations.push(...await Promise.all(batch.map(({id,writer}) => call(mutation === 'claim' ? ['take','--id',id] : mutation === 'move' ? ['move',id,'--to','blocked','--expect','todo'] : ['return',id,'--to','blocked','--reason','benchmark'],writer))));
    }
    const successful = observations.filter(r => r.code === 0).map(r => r.ms);
    const row = { mutation, sessions: concurrency, n: observations.length, errors: observations.filter(r=>r.code!==0), p50: percentile(successful,.5), p95: percentile(successful,.95), p99: percentile(successful,.99), max: Math.max(...successful), peakDirectChildren:peak, observations };
    if (cliAppend) { const baseline = CLI_APPEND_BASELINE_P95_MS[mutation]?.[concurrency]; if (baseline !== undefined) Object.assign(row, { baselineP95: baseline, withinBudget: row.p95 <= baseline }); }
    rows.push(row);
    fs.mkdirSync(path.dirname(out), {recursive:true}); fs.writeFileSync(out, JSON.stringify(result,null,2)+'\n');
    console.log(JSON.stringify({...row, observations:undefined}));
  }
  if (rows.some(r=>r.errors.length)) throw new Error('benchmark has failed mutations; inspect output');
  return result;
}
// The CLI needs the native addon, which only an activated release carries. Build the release tree from this
// checkout (target/release must already hold fgos, fgctl and the addon: cargo build --release --locked -p fgos
// -p fgctl -p fgos-node-addon), stage it into the fixture's private state root and activate it in the fixture
// project with `fgctl init`, the project's own door. Nothing outside `root` is written: FGOS_STATE_ROOT is private.
async function stageActivatedRelease({ checkout, root, env }) {
  const { buildRustDistribution, releaseOutputDir } = await import('../build-rust-distribution.mjs');
  const { activationHostBin, installationDir } = await import('../../src/native/host-bin-path.mjs');
  // The release tree builder refuses an output inside the checkout, so the tree lives in a temp dir that is
  // removed once `fgctl init` has copied it into the fixture's store.
  const releaseDir = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-bench-release-')), 'release');
  const saved = process.env.FGOS_STATE_ROOT; process.env.FGOS_STATE_ROOT = env.FGOS_STATE_ROOT;
  try {
    buildRustDistribution({ outDir: releaseDir, repoRoot: checkout });
    const init = spawnSync(path.join(releaseOutputDir(checkout), 'fgctl'), ['init', '--from', releaseDir], { cwd: root, env, encoding: 'utf8' });
    // Exit 2 with a list of checks that need the user still means the release is activated.
    if (init.status !== 0 && init.status !== 2) throw new Error(`fgctl init failed (${init.status}): ${(init.stderr || init.stdout || '').trim().split('\n').slice(-3).join(' | ')}`);
    const { bin, reason } = activationHostBin(installationDir(root));
    if (!bin) throw new Error(`activated release has no host: ${reason}`);
    const hostReal = fs.realpathSync(bin);
    const releaseRoot = path.dirname(path.dirname(hostReal));
    const rel = JSON.parse(fs.readFileSync(path.join(releaseRoot, 'manifest.json'), 'utf8')).components?.legacyNode?.root;
    if (typeof rel !== 'string' || !rel || path.isAbsolute(rel) || rel.split(/[\\/]/).some(seg => seg === '..' || seg === '')) throw new Error(`activated release has no safe legacy-node payload root: ${JSON.stringify(rel)}`);
    return { hostBin: hostReal, payloadRoot: fs.realpathSync(path.join(releaseRoot, rel)) };
  } finally { fs.rmSync(path.dirname(releaseDir), { recursive: true, force: true }); if (saved === undefined) delete process.env.FGOS_STATE_ROOT; else process.env.FGOS_STATE_ROOT = saved; }
}
async function storeIncrementBenchmark({root,out,sessions,filesystem,checkout,strace,seedItems,seedHistory,work}) {
  if (!strace) throw Error('--store-increment and --work-gate require --strace for the zero-spawn verdict');
  if (JSON.stringify(sessions)!==JSON.stringify([1,10,15,20])) throw Error('store acceptance requires --sessions 1,10,15,20');
  execFileSync('strace',['-V'],{stdio:'pipe'}); // Missing tool is a hard failure.
  // Build/load the working-tree combined addon, never the activated payload.
  const {ensureGitAddon}=await import('../git-addon.mjs');
  const built=ensureGitAddon();
  fs.mkdirSync(root);
  const stateRoot=path.join(root,'state');fs.mkdirSync(stateRoot,{mode:0o700});
  const result={contract:work?'v-spawn-work-gate.v1':'v-spawn-store-increment.v1',filesystem,checkout,
    commit:inspectRepo(checkout).resolveCommit({name:'HEAD'}),
    node:process.version,cpu:os.cpus()[0].model,rows:[],verdict:'FAIL'};
  const env={...process.env};for(const k of Object.keys(env))if(k.startsWith('GIT_'))delete env[k];
  const git=sandboxGit(root,{env});
  for(const concurrency of sessions){
    const repo=path.join(root,`sessions-${concurrency}`);fs.mkdirSync(repo);
    git(['-C',repo,'init','-q'],{stdio:'pipe'});git(['-C',repo,'config','fgos.machineId','spawn-benchmark'],{stdio:'pipe'});
    fs.mkdirSync(path.join(repo,'.git/fgos/events/locks'),{recursive:true,mode:0o700});
    const hot=path.join(repo,'.fgos');fs.mkdirSync(hot);
    const fence=path.join(hot,'locks/activation.lock');fs.mkdirSync(fence,{recursive:true});
    fs.writeFileSync(path.join(fence,'TOMBSTONE'),JSON.stringify({lock:'activation',by:'fgos git',at:'benchmark'}));
    const {benchmarkStore,seedStore}=await import('./store-increment-worker.mjs');
    const seed=seedStore(benchmarkStore(repo,stateRoot,built.manifest,checkout,work),{items:seedItems,history:seedHistory,work});
    const barrier=path.join(repo,'barrier');fs.mkdirSync(barrier);
    const children=[];const pending=[];
    let failure;
    try {
      for(let i=0;i<concurrency;i++){
        const log=path.join(repo,`trace-${i}`);
        const count=Math.floor(200/concurrency)+(i<200%concurrency?1:0);
        const child=spawn('strace',['-f','-e','trace=process,write,fsync,fdatasync','-s','256','-o',log,
          process.execPath,path.join(checkout,'scripts/event-store/store-increment-worker.mjs'),
          repo,stateRoot,built.manifest,checkout,String(i),String(count),barrier,'yes',work?'work':'store'],{env});
        children.push(child);
        let stdout='',stderr='';child.stdout.on('data',b=>stdout+=b);child.stderr.on('data',b=>stderr+=b);
        const done=new Promise((resolve,reject)=>{child.on('error',reject);child.on('close',code=>{
          if(code!==0)return reject(Error(`worker ${i}: ${code}: ${stderr}`));
          try{resolve({measurements:JSON.parse(stdout),log});}catch(e){reject(e);}
        });});
        done.catch(e=>{failure=e;});pending.push(done);
      }
      const readyDeadline=Date.now()+60000;
      while(!children.every((_,i)=>fs.existsSync(path.join(barrier,`${i}.ready`)))){
        if(failure)throw failure;
        if(Date.now()>readyDeadline)throw Error('workers did not reach ready barrier');
        await new Promise(r=>setTimeout(r,10));
      }
      const start=performance.now();fs.writeFileSync(path.join(barrier,'go'),'go');
      // Spec 17(a): the 60 s exhaustion bound applies at 20 sessions; other levels only measure, under a safety bound.
      const limitMs=concurrency===20?60000:900000;
      const timer=setTimeout(()=>{failure=Error(`200 mutations exceeded ${limitMs/1000} s`);for(const c of children)c.kill('SIGKILL');},limitMs);
      let completed;try{completed=await Promise.all(pending);}finally{clearTimeout(timer);}
      const elapsedMs=performance.now()-start;
      const observations=completed.flatMap(c=>c.measurements.observations);
      let spawns=0,windows=0,gitExecsBetweenGates=0;
      const appendFsyncs=[];
      for(const c of completed){
        const lines=fs.readFileSync(c.log,'utf8').split('\n');let inside=false,appending=false,fsyncs=0,seenGate=false;
        for(const line of lines){
          if(line.includes('ES_APPEND_BEGIN:')){if(appending)throw Error('nested append marker');appending=true;fsyncs=0;continue;}
          if(line.includes('ES_APPEND_END:')){if(!appending)throw Error('unmatched append end');appending=false;appendFsyncs.push(fsyncs);continue;}
          if(appending && /\b(?:fsync|fdatasync)\(/.test(line))fsyncs++;
          if(!inside && seenGate && /\bexecve\("[^"]*\/git",/.test(line) && /= 0$/.test(line))gitExecsBetweenGates++;
          if(line.includes('ES_GATE_BEGIN:')){if(inside)throw Error('nested trace marker');inside=true;seenGate=true;windows++;continue;}
          if(line.includes('ES_GATE_END:')){if(!inside)throw Error('unmatched trace end');inside=false;continue;}
          if(inside && /\b(?:clone|clone3|fork|vfork|execve|execveat)\(/.test(line))spawns++;
        }
        if(inside || appending)throw Error('incomplete gate/append trace');
      }
      const increments=observations.map(o=>o.storeIncrementMs), upperBounds=observations.map(o=>o.incrementUpperBoundMs), waits=observations.map(o=>o.waitMs);
      const row={seed,sessions:concurrency,mutations:observations.length,elapsedMs,windows,spawns,
        ...(work?{}:{outsideRead:{p50Ms:percentile(observations.map(o=>o.outsideReadMs),.5),p95Ms:percentile(observations.map(o=>o.outsideReadMs),.95)}}),
        incrementUpperBoundP95Ms:percentile(upperBounds,.95),
        storeIncrementP50Ms:percentile(increments,.5),storeIncrementP95Ms:percentile(increments,.95),
        stages:Object.fromEntries(['readInGate','append','fold','prepareEvents','cacheWrite'].map(stage=>[stage,{
          p50Ms:percentile(observations.map(o=>o.stages[stage]),.5),p95Ms:percentile(observations.map(o=>o.stages[stage]),.95),
        }])),
        appendFsyncs:{min:Math.min(...appendFsyncs),max:Math.max(...appendFsyncs),observations:appendFsyncs},
        gitExecsBetweenGates,gitExecsPerSteadyMutation:gitExecsBetweenGates/Math.max(1,windows-concurrency),
        convoy:{waitP50Ms:percentile(waits,.5),waitP95Ms:percentile(waits,.95),waitMaxMs:Math.max(...waits),observations},
        verdict:observations.length===200&&windows===200&&appendFsyncs.length===200&&spawns===0&&(concurrency!==20||(elapsedMs<=60000&&percentile(increments,.95)<=50))?'PASS':'FAIL'};
      result.rows.push(row);console.log(JSON.stringify({...row,convoy:{...row.convoy,observations:undefined}}));
    } finally {for(const c of children)if(c.exitCode===null)c.kill('SIGKILL');}
  }
  result.verdict=result.rows.every(r=>r.verdict==='PASS')?'PASS':'FAIL';
  fs.mkdirSync(path.dirname(out),{recursive:true});fs.writeFileSync(out,JSON.stringify(result,null,2)+'\n');
  console.log(JSON.stringify({contract:result.contract,verdict:result.verdict,out}));
  if(result.verdict!=='PASS')throw Error('store increment acceptance failed');
  return result;
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2); const options = {};
  for(let i=0;i<args.length;i+=2) {
    if(['--store-increment','--work-gate','--strace','--cli-append'].includes(args[i])){options[{'--cli-append':'cliAppend','--strace':'strace','--work-gate':'workGate','--store-increment':'storeIncrement'}[args[i]]]=true;i--;continue;}
    const key = {'--root':'root','--out':'out','--samples':'samples','--sessions':'sessions','--host-bin':'hostBin','--entry':'entry','--seed-items':'seedItems','--seed-history':'seedHistory'}[args[i]];
    if (!key || args[i+1] === undefined) throw new Error(`unknown/missing argument ${args[i]}`);
    options[key] = ['samples','seedItems'].includes(key) ? Number(args[i+1]) : key==='sessions' ? args[i+1].split(',').map(Number) : args[i+1];
  }
  try { await benchmark(options); }
  catch(error) {
    console.log(JSON.stringify({contract:options.workGate?'v-spawn-work-gate.v1':options.storeIncrement?'v-spawn-store-increment.v1':'v-spawn-benchmark.v1',verdict:'FAIL',error:error.message}));
    process.exitCode=1;
  }
}
