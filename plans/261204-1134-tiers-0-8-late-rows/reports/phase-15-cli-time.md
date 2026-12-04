# Phase 15: CLI time for move and settle

**Verdict: stop.** Both paths append to the Work store frozen by D-ADR0082 §6. Neither is a step of the current lead/supervisor protocol. Legacy callers remain, but that does not establish a live-head requirement for a Rust port. The supplemental trace also does not establish that Node start/load dominates.

## Scope and evidence

Read-only investigation against checkout `7dccba08e1f7cfe13646dce66728046e53ed0a3f`, 2026-12-04. Only this report changes in the workspace; no workspace staging or commit. Scratch fixture initialization did create empty Git commits (no project source or project store was committed). This was a process error against the assignment's blanket no-commit instruction; it affected only disposable fixture repositories, not the workspace branch. No Work lifecycle verb was called against the project. All measured mutations used disposable stores.

The specified benchmark exists: `/var/tmp/r/cli-bench-3.json`, SHA-256 `df211d95b742afeba277bf16d7252d7a919519aff227e8b8ac9dad7e24997c18`. It identifies main `17a347fef9b848e39b3d49644f6c80c61cbfc0eb`, ext4 `/dev/nvme0n1p2`, Node v24.22.0, i7-13700/24 logical CPUs, 40 calls per row, release `sha256:65635474ffcb0af1deae6e0b149d7e6451cec35f35e243e9c498410c21bf391d`. Its release and payload still exist. No replacement baseline was manufactured.

### Original ext4 bench (first, authoritative end-to-end evidence)

Milliseconds; all six rows have zero errors. These are observations, not sums of inferred components.

| Verb | Sessions | Samples | p50 | p95 | Budget p95 | Fits |
|---|---:|---:|---:|---:|---:|---|
| move | 1 | 40 | 266.4 | 339.3 | 125 | no |
| move | 10 | 40 | 473.1 | 693.1 | 290 | no |
| move | 20 | 40 | 743.0 | 1187.5 | 480 | no |
| settle (`return --to blocked`) | 1 | 40 | 406.2 | 440.7 | 776 | yes |
| settle | 10 | 40 | 1088.7 | 1374.8 | 873 | no |
| settle | 20 | 40 | 1817.6 | 2575.8 | 1556 | no |

The JSON records wall times and exit codes, not stage timings. It cannot retrospectively yield an exact additive split of its p95s. Source: `scripts/event-store/v-spawn-bench.mjs:88-117`; the measured settle path prepares with `take`, then calls `return <id> --to blocked --reason benchmark`, not successful-return verification/merge. The table agrees with `docs/platform/event-store/spec.md:752` and `plans/261203-1922-tiers-0-3-late-rows/reports/phase-07-event-store-gate-measurements.md`.

## Supplemental per-call split

Used the **same benchmark release**, not a newly built checkout. Ran one simultaneous batch at each requested concurrency, for each verb (62 successful calls total). Timings below are arithmetic means of *per-call additive decompositions*, in ms. They are not p95 decompositions or replacements for the original ext4 numbers.

| Verb | Sessions/calls | Caller total | Node start + static load | Host resolution | State lock acquisition/wait | Append including fsync | fsync within append (subset) | Rest |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| move | 1 | 443.974 | 81.482 | 5.294 | 0.479 | 10.349 | 0.016 | 346.371 |
| move | 10 | 892.477 | 152.902 | 7.264 | 72.501 | 9.499 | 0.015 | 650.312 |
| move | 20 | 1055.033 | 205.889 | 8.786 | 49.974 | 12.482 | 0.018 | 777.901 |
| settle | 1 | 630.126 | 113.978 | 6.141 | 0.584 | 10.410 | 0.033 | 499.014 |
| settle | 10 | 976.306 | 138.829 | 7.437 | 107.682 | 10.370 | 0.024 | 711.988 |
| settle | 20 | 1217.623 | 179.662 | 12.880 | 165.294 | 13.103 | 0.040 | 846.683 |

### Definitions and limits (material to the decision)

- Caller total: first successful shim `execve` to foreground Node's exit marker. Does not count seal children after caller exit. Small process-exit/reaping overhead is outside this boundary.
- Node start/load: successful foreground Node `execve` to immediately before `main()` in the payload. Includes loader-hook overhead, scheduling and static module evaluation, not merely CPU time. Dynamic imports after `main()` stay in rest. Thus this is **not** an exhaustive measurement of all module-loading cost.
- Host resolution: shim start to its successful activated-host `execve`, plus time inside Node's `resolveActiveHostBin`. It does **not** mislabel all host work as binary lookup.
- State lock: synchronous `acquireRecord`, including successful acquisition overhead and retries. This is an upper bound on pure lock wait, not time holding the state gate. Any native event-append lock acquisition remains inside append; other host locks are not separately identified.
- Append: existing `withConsumerState` timing stage around `store.append`, summed for the foreground process. Its native lock, serialization, write and fsync are included. Fsync is a subset, never added again. Foreground syscalls overlapping append show 3 fsyncs per move, 6 per settle (across its append stages).
- Rest is the exact residual: total minus startup/load, host resolution, state acquisition and append. It includes host dispatch before Node, Git admission/read children, config/addon work, catch-up, claims, folding, cache writes, dynamic loads and lifecycle work. Pre-Node host dispatch alone averaged **249.128/462.397/549.383 ms** for move and **310.370/483.656/506.519 ms** for settle at 1/10/20. These intervals are not proven to be intrinsic host CPU cost; tracing/confinement can affect them.
- **Filesystem limitation:** `findmnt -T /tmp/fgos-work/phase15-UfAXBp -n -o SOURCE,FSTYPE` returned `tmpfs tmpfs` (twice, for overlaid mounts). `/var/tmp/r` remains ext4, but `TMPDIR=/var/tmp node .../run.mjs` failed `ENOENT ... mkdir '/var/tmp/fgos-work'` under confinement. No grant or mount was changed. Consequently the supplemental append/fsync timings are **tmpfs only**, and cannot explain the original ext4 fsync cost quantitatively. The original bench remains the ext4 evidence.
- One batch per row is a diagnostic, not a statistically stable benchmark. The reversal between move-10 and move-20 lock means is not evidence of better scaling. No subtraction of percentiles or extrapolation of a one-session profile into concurrent rows was used.

**Conclusion on time:** measured static startup/load is about 14–20% of the traced caller interval, while the opaque host/remaining interval dominates. This does not prove what fraction of the original ext4 p95 was Node loading. A Rust speedup is not demonstrated by these measurements. Even a later unconstrained profile showing more Node cost would not by itself resolve the frozen-store/live-use question below.

### Historical hand-off

The named historical report `plans/reports/phase-lead-261023-2250-work-cli-move-overhead.md` actually measured 1114 → 944 ms median and 49 → 37 Git children, with 69 fsyncs unchanged; about 530 ms was seal work. It is not a present-day Node-startup percentage. `docs/platform/event-store/spec.md:523-525` records the subsequent 2026-10-24 change: append/fsync stays foreground, seal is handed to a detached short child. Do not carry the old synchronous seal cost into today's caller total.

## Frozen-store and live-caller answer

**Yes, both append to the Work store that D-ADR0082 §6 freezes as history.** The freeze is an architectural decision, not a mechanical refusal of every legacy write.

| Claim | File and line |
|---|---|
| Files hold authored portfolio; Work store frozen as history | `docs/platform/runner/decisions/h-36d872fbb0e5.md:2032` (decision heading), `docs/platform/runner/decisions/h-36d872fbb0e5.md:2044` (point 6) |
| move remains a legacy Node CLI store mutation | `packages/host-runtime/contracts/command-routes.json:1263-1272`; `bin/fgos.mjs:1080-1099` |
| move delegates to Work, not portfolio files | `src/verbs/state/move.mjs:54`; `src/state/store.mjs:523`, `:827` (`tx.append(rawEvent)`) |
| Bench's settle is CLI return's blocked branch | `bin/fgos.mjs:2745`, `:2783-2798`, calling `settleClaim` at `:2786`; route `packages/host-runtime/contracts/command-routes.json:1517-1526` |
| settle records durable Work status and attempt | `src/state/store.mjs:992`, `:1100-1120`, `:1159-1188` (`work.attempt` append), `:1201` (status append); no separate portfolio settlement is meant here |
| Both use the shared Work event policy | `src/state/work-event-store.mjs:101-110`: stream `project`, resource `state`; `src/state/consumer-event-gate.mjs:69-74`: native append |

**Current heads/leads: no move/return step in their protocol. Legacy paths: still present and callable.** This is a source/procedure answer, not a claim to have observed every live process or every invocation log.

- Search `rg -n 'fgos (move|return)\b' core/skills/fgos-{lead,supervisor,secretary}/ core/agents` returned **no matches**. `core/skills/fgos-lead/SKILL.md:28-34` takes a plan through its frontmatter; `:39-81` dispatches units, reviews and lands, then updates its phase table. `core/skills/fgos-supervisor/SKILL.md:14-18` uses event queue and plan files; `:57-68` uses portfolio admission. No Work claim/settle is a prerequisite for this assignment (`Work: none`).
- Do not report a complete retirement: `core/skills/fgos-routing/SKILL.md:107,237` still prescribes `fgos return` for legacy Work-item sessions. `core/skills/_shared/catchup-self-recovery.md:52` still prescribes `fgos move` for legacy approval recovery. These are residual instructions, not proof that today's portfolio lead calls them.
- `core/skills/_shared/coding-worker-contract.md:110-119` explicitly forbids a unit worker from invoking state-writing verbs, including `return`.
- The Work runner still imports and calls both APIs: `src/runner/loop.mjs:58-59`, `:363,400` (`settleClaim`), `:422,459` (`moveWork`), with additional execution/anti-loop calls at `:894-1136,1611`. These are direct in-process calls, not a fresh CLI startup per mutation. `src/runner/claim-port.mjs:181` also calls `moveWork` for legacy recovery. Existence of those callers is not evidence that porting the CLI would speed the live head/lead workflow.

Thus the brief's **both verbs stay live** condition is not established for the current head/lead path. The frozen-store reason independently supports stop; it is not necessary to invent an exact split of unavailable ext4 stage data to reach that verdict.

## Commands, output and reproduction

The baseline's original invocation (from the prior phase-7 report) is:

```sh
node scripts/event-store/v-spawn-bench.mjs --cli-append --root /var/tmp/r/cli-bench-3 --out /var/tmp/r/cli-bench-3.json
```

Do not rerun with those occupied paths. If its artifacts are missing, use fresh `--root`/`--out` under `${TMPDIR:-/tmp}/fgos-work/` on an ext4-capable host with the release prerequisites documented by the script. Do not mutate the actual project store.

This run's instrumentation, runner, parser and raw per-call logs are retained under `/tmp/fgos-work/phase15-UfAXBp/`; final scratch store is `/tmp/fgos-work/phase15-project-OptlsX`. Retained artifacts are local, not durable inputs. The complete measurement recipe is included below so their disappearance does not strand a stranger. It requires the baseline JSON and its staged release; rebuilding another release changes the measured input.

Commands executed:

```sh
node /tmp/fgos-work/phase15-UfAXBp/run.mjs
python3 /tmp/fgos-work/phase15-UfAXBp/summarize.py
sha256sum /var/tmp/r/cli-bench-3.json /tmp/fgos-work/phase15-UfAXBp/{probe.mjs,run.mjs,summarize.py,details.json}
```

Successful runner output (each of two tmpfs diagnostic passes; only the final pass feeds the table):

```text
{"verb":"move","n":1,"ok":1}
{"verb":"move","n":10,"ok":10}
{"verb":"move","n":20,"ok":20}
{"verb":"settle","n":1,"ok":1}
{"verb":"settle","n":10,"ok":10}
{"verb":"settle","n":20,"ok":20}
```

Parser output:

```text
move 1 total=443.974 node=81.482 host=5.294 lock=0.479 append=10.349 fsync=0.016 rest=346.371 preNodeDispatch=249.128 fsync-count=[3]
move 10 total=892.477 node=152.902 host=7.264 lock=72.501 append=9.499 fsync=0.015 rest=650.312 preNodeDispatch=462.397 fsync-count=[3]
move 20 total=1055.033 node=205.889 host=8.786 lock=49.974 append=12.482 fsync=0.018 rest=777.901 preNodeDispatch=549.383 fsync-count=[3]
settle 1 total=630.126 node=113.978 host=6.141 lock=0.584 append=10.410 fsync=0.033 rest=499.014 preNodeDispatch=310.370 fsync-count=[6]
settle 10 total=976.306 node=138.829 host=7.437 lock=107.682 append=10.370 fsync=0.024 rest=711.988 preNodeDispatch=483.656 fsync-count=[6]
settle 20 total=1217.623 node=179.662 host=12.880 lock=165.294 append=13.103 fsync=0.040 rest=846.683 preNodeDispatch=506.519 fsync-count=[6]
PASS: 62 successful calls; complete marks; additive decomposition; detached children excluded
```

Hashes of final local artifacts:

```text
probe.mjs    b6e5aa8147dc86302651e7ef546aac2283de9847e25b1b60e4a8b3c6a245d6f7
run.mjs      f0bdb68b3a4cf353305afa84a48c3c020e646f8b334ac64676b9a49b6c9fe834
summarize.py efb77831bc5d300a0843d01eecb1ffd980580d590c7582b8b12c7900aefb39da
details.json 6793abfe9ab8f3a81cdcc0aa49753a115ba0dd6f1e05f4c78ac1a379de0f2d73
```

Setup failures before the successful diagnostic: private state directory initially inherited mode 0775 (`untrusted-driver-directory`); the next fresh fixture lacked a machine id (`event-store-machine-id`); the next lacked an existing 0700 event lock directory (`event-store-lock-dir-invalid`). Corrected only fresh scratch setup with umask 077, scratch Git `fgos.machineId`, and `mkdir(.../.git/fgos/events/locks,0700)`. No check was disabled. Three incomplete scratch fixtures were retained, not deleted. The ext4 attempt was refused as described above. No processes started by this diagnostic remained (`ps -eo pid,args | grep 'phase15-UfAXBp' | grep -v grep`: no matches).

### Self-contained trace recipe

Save the following three snippets as `probe.mjs`, `run.mjs`, and `summarize.py` in one fresh scratch directory under `${TMPDIR:-/tmp}/fgos-work/`. Run `node <scratch>/run.mjs`, then `python3 <scratch>/summarize.py`. The loader only transforms source in memory; it does not edit the staged payload or repository. It forwards to the original implementations and uses the existing gate timing callback. Strace command per call is `strace -f -ttt -T -y -e trace=execve,fsync,fdatasync -o <trace> fgos <args>` with `NODE_OPTIONS=--import=<scratch>/probe.mjs`.

`probe.mjs`:

```js
import { registerHooks } from 'node:module';
import fs from 'node:fs';
const mark = (name,ms) => fs.writeSync(2,`P15 ${process.pid} ${name} ${ms} ${performance.timeOrigin+performance.now()}\n`);
globalThis.__p15mark=mark;
process.on('exit',()=>mark('exit',performance.now()));
registerHooks({load(url,ctx,next){
 const r=next(url,ctx); if(!url.endsWith('.mjs')||!r.source)return r;
 let s=String(r.source);
 if(url.endsWith('/bin/fgos.mjs'))s=s.replace('\nmain();','\nglobalThis.__p15mark("loaded",performance.now());\nmain();');
 for(const [file,name,exported] of [['/src/util/host-bin-path.mjs','resolveActiveHostBin',true],['/src/state/hot-lock.mjs','acquireRecord',false]]){
  if(url.endsWith(file)){
   const old=`${exported?'export ':''}function ${name}(`;
   if(!s.includes(old))throw Error('probe target missing '+name);
   s=s.replace(old,`function __p15original_${name}(`);
   s+=`\n${exported?'export ':''}function ${name}(...args){const t=performance.now();try{return __p15original_${name}(...args)}finally{globalThis.__p15mark('${name}',performance.now()-t)}}\n`;
  }
 }
 if(url.endsWith('/src/state/consumer-event-gate.mjs'))s=s.replace('  const measure = (stage, run) => {',`  onTiming ??= (stage,ms)=>globalThis.__p15mark(stage,ms);\n  const measure = (stage, run) => {`);
 return {...r,source:s};
}});
```

`run.mjs`:

```js
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import {execFileSync,spawn} from 'node:child_process';
const base=path.dirname(new URL(import.meta.url).pathname);
const b=JSON.parse(fs.readFileSync('/var/tmp/r/cli-bench-3.json'));
process.umask(0o077);
const scratch=process.env.TMPDIR ?? '/tmp';fs.mkdirSync(path.join(scratch,'fgos-work'),{recursive:true});
const root=fs.mkdtempSync(path.join(scratch,'fgos-work/phase15-project-'));
const env={...process.env,FGOS_STATE_ROOT:root+'.machine-state',FGOS_HOST_BIN:b.hostBin};
for(const k of Object.keys(env))if(k.startsWith('GIT_')||['CLAUDE_CODE_SESSION_ID','CODEX_THREAD_ID','PI_SESSION_ID','FGOS_SESSION_ID','INIT_CWD','NODE_OPTIONS'].includes(k))delete env[k];
fs.mkdirSync(env.FGOS_STATE_ROOT);fs.symlinkSync(path.dirname(path.dirname(path.dirname(b.hostBin))),path.join(env.FGOS_STATE_ROOT,'releases'));
execFileSync('git',['init','-q',root],{env});execFileSync('git',['-C',root,'-c','user.name=Benchmark','-c','user.email=benchmark@fgos.invalid','commit','--allow-empty','-qm','benchmark fixture'],{env});
execFileSync('git',['-C',root,'config','fgos.machineId','phase15-scratch'],{env});
fs.mkdirSync(path.join(root,'.fgos/installation'),{recursive:true});fs.copyFileSync('/var/tmp/r/cli-bench-3/.fgos/installation/activation.json',path.join(root,'.fgos/installation/activation.json'));
fs.mkdirSync(path.join(root,'.git/fgos/events/locks'),{recursive:true,mode:0o700});
const ids=[];for(const verb of ['move','settle'])for(const n of [1,10,20])for(let i=0;i<n;i++)ids.push(`probe-${verb}-${n}-${i}`);
const seed=`import {initStore,addWork} from ${JSON.stringify(pathToFileURL(path.join(b.payloadRoot,'src/state/store.mjs')).href)};const dir=process.argv[1];initStore(dir);for(const id of JSON.parse(process.argv[2]))addWork(dir,{id,title:id,kind:'task',status:'todo',workflowStep:'executing',deps:[],risk:'light',refs:[],verify:'true'});`;
execFileSync(process.execPath,['--input-type=module','-e',seed,path.join(root,'.fgos'),JSON.stringify(ids)],{cwd:root,env:{...env,FGOS_SESSION_ID:'probe-seed'}});
async function call(args,writer,trace){
 return await new Promise((resolve,reject)=>{
 const argv=trace?['-f','-ttt','-T','-y','-e','trace=execve,fsync,fdatasync','-o',path.join(base,trace+'.strace'),'fgos',...args]:args;
 const start=Date.now();const child=spawn(trace?'strace':'fgos',argv,{cwd:root,env:{...env,FGOS_SESSION_ID:writer,...(trace?{NODE_OPTIONS:`--import=${base}/probe.mjs`}:{})},stdio:['ignore','pipe','pipe']});let stdout='',stderr='';child.stdout.on('data',d=>stdout+=d);child.stderr.on('data',d=>stderr+=d);child.on('error',reject);child.on('close',code=>{if(code!==0)return reject(Error(JSON.stringify({args,code,stdout,stderr})));if(trace){fs.writeFileSync(path.join(base,trace+'.stderr'),stderr);fs.writeFileSync(path.join(base,trace+'.stdout'),stdout);}resolve({start,code,stdout,stderr});});
 });
}
const rows=[];
for(const verb of ['move','settle'])for(const n of [1,10,20]){
 const batch=Array.from({length:n},(_,i)=>({id:`probe-${verb}-${n}-${i}`,writer:`probe-${verb}-${n}-session-${i}`}));
 if(verb==='settle')await Promise.all(batch.map(({id,writer})=>call(['take','--id',id],writer)));
 const results=await Promise.all(batch.map(async({id,writer},i)=>{
 const trace=`${verb}-${n}-${i}`;const r=await call(verb==='move'?['move',id,'--to','blocked','--expect','todo']:['return',id,'--to','blocked','--reason','benchmark'],writer,trace);
 return {trace,start:r.start,code:r.code};
 }));rows.push({verb,n,results});console.log(JSON.stringify({verb,n,ok:results.length}));
}
fs.writeFileSync(path.join(base,'runs.json'),JSON.stringify({base,root,env:{FGOS_HOST_BIN:env.FGOS_HOST_BIN,FGOS_STATE_ROOT:env.FGOS_STATE_ROOT},rows},null,2));
```

`summarize.py`:

```python
import json,re,pathlib,statistics
base=pathlib.Path(__file__).parent
j=json.loads((base/'runs.json').read_text()); details=[]
for row in j['rows']:
 for r in row['results']:
  text=(base/(r['trace']+'.stderr')).read_text()
  marks=[(int(p),k,float(v),float(t)) for p,k,v,t in re.findall(r'^P15 (\d+) (\w+) ([\d.e+-]+) ([\d.e+-]+)$',text,re.M)]
  pid=next(p for p,k,v,t in marks if k=='loaded'); marks=[(p,k,v,t) for p,k,v,t in marks if p==pid]
  tr=(base/(r['trace']+'.strace')).read_text().splitlines()
  execs=[(int(p),float(t)*1000,exe) for l in tr if (m:=re.match(r'(\d+)\s+([\d.]+) execve\("([^"]+)".*= 0 <',l)) for p,t,exe in [m.groups()]]
  start=execs[0][1]; host=next(t for p,t,e in execs if '/releases/' in e and e.endswith('/bin/fgos')); node=next(t for p,t,e in execs if p==pid and e.endswith('/node'))
  loaded=next(t for p,k,v,t in marks if k=='loaded'); end=next(t for p,k,v,t in marks if k=='exit')
  total=end-start; load=loaded-node; host_resolve=host-start+sum(v for p,k,v,t in marks if k=='resolveActiveHostBin'); lock=sum(v for p,k,v,t in marks if k=='acquireRecord'); append=sum(v for p,k,v,t in marks if k=='append')
  fsyncs=[]
  for l in tr:
   m=re.match(r'(\d+)\s+([\d.]+) (?:fsync|fdatasync)\(.*<([\d.]+)>$',l)
   if m and int(m[1])==pid:
    t=float(m[2])*1000
    if any(t>=mt-mv-0.02 and t<=mt+0.02 for _,mk,mv,mt in marks if mk=='append'):fsyncs.append(float(m[3])*1000)
  details.append(dict(verb=row['verb'],n=row['n'],trace=r['trace'],pid=pid,total=total,node=load,host=host_resolve,lock=lock,append=append,fsync=sum(fsyncs),fsyncCount=len(fsyncs),rest=total-load-host_resolve-lock-append,preNodeDispatch=node-host))
json.dump(details,open(base/'details.json','w'),indent=2)
for row in j['rows']:
 ds=[d for d in details if d['verb']==row['verb'] and d['n']==row['n']]
 print(row['verb'],row['n'],' '.join(f'{k}={statistics.mean(d[k] for d in ds):.3f}' for k in ['total','node','host','lock','append','fsync','rest','preNodeDispatch']), 'fsync-count='+str(sorted(set(d['fsyncCount'] for d in ds))))
assert len(details)==62
assert all(abs(d['total']-sum(d[k] for k in ['node','host','lock','append','rest']))<1e-6 for d in details)
print('PASS: 62 successful calls; complete marks; additive decomposition; detached children excluded')
```

## Verify and hand-back

- Six requested rows, both verbs, original benchmark p50/p95 and a separately labelled additive trace split: present.
- Store identity, frozen-store decision and live-vs-legacy caller references with file/line: present.
- Repeatable scripts, exact command/output, method boundaries and filesystem/profiling limitations: present.
- One-line verdict: **stop**.
- Embedded recipe was compared byte-for-byte with all three executed scratch scripts: PASS. Report-check assertions initially overcounted a separate evidence-table row beginning `settle`, then expected a full path where a continuation citation used only the line number; the final check confines counts to measurement sections and verifies the full decision citation.
- Preview attempted with `mdview open <absolute-report-path>`: refused `database error: attempt to write a readonly database` (SQLite code 8). No preview URL was produced; no service configuration was changed.
- No production code changed; no tests were needed for production behavior. The trace runner and decomposition checks above are the phase's verification, not a full-suite claim.

Per the brief, the **lead**, not this producer, should record stop in p-4cwsrjwf5f Notes at close and ask the secretary to put the owner question: whether to retain a performance budget for the frozen Work CLI at all, or scope a later performance investigation to verbs current heads actually use. This report does not add a Rust phase or change that row. If the owner still wants an exact original-host ext4 stage profile, run the recipe outside this confinement on fresh ext4 scratch storage before attributing the missing p95 budget to Node loading.
