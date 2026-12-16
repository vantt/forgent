import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { ensureGitAddon, root } from '../../scripts/git-addon.mjs';
import { takeLockHere } from '../helpers/hold-lock-in-child.mjs';
import { loadNativeAddon } from '../../scripts/lib/native-door.mjs';
import { readStagedManifest } from '../../scripts/lib/dev-host-manifest.mjs';
const built=ensureGitAddon();const loader={descriptor:{manifest:readStagedManifest(built.manifest),releaseRoot:root}};
const native=loadNativeAddon(loader);
// The one Git loan capability of this process; no Git port of scripts/lib/git-ports.mjs lends in this file.
const handover=native.takeGitHandover();
const loanOf=h=>native.mintGitLoan(handover,h.fd,h.name,h.path,h.killWaitMs,h.lock,[]);
test('one-shot capability refuses a second take, a raw fd and a forged capability; a loan is consumed once', {skip:process.platform==='win32'},()=>{
 const temp=fs.mkdtempSync(path.join(os.tmpdir(),'fgos-handover-')); const fgosDir=path.join(temp,'.fgos');
 const h=takeLockHere('worktree-admin',{fgosDir});
 try {
  assert.throws(()=>native.takeGitHandover(),/already-registered/);
  assert.throws(()=>native.mintGitLoan({},3,'worktree-admin',h.path,5000,h.lock,[]));
  const saved=loanOf(h);
  // Scope disposal is immediate, independent of External garbage collection.
  assert.doesNotThrow(()=>native.closeGitLoan(saved));
  const repoPath=path.join(temp,'repo');fs.mkdirSync(repoPath);execFileSync('git',['init','-q',repoPath]);
  const port=new native.GitRefs(temp,repoPath,repoPath,'fixture');
  const args={name:'refs/heads/topic',expected:'1'.repeat(40),operationId:'invalid-loan'};
  assert.throws(()=>port.call('deleteRef',args,[3]));
  assert.throws(()=>port.call('deleteRef',args,[saved]),/already-consumed/);
 } finally {h.release();fs.rmSync(temp,{recursive:true,force:true});}
});
test('native description copy does not leak into ordinary child processes', {skip:process.platform!=='linux'},()=>{
 const temp=fs.mkdtempSync(path.join(os.tmpdir(),'fgos-handover-cloexec-'));const h=takeLockHere('worktree-admin',{fgosDir:path.join(temp,'.fgos')});
 const loan=loanOf(h);
 try {
  const inode=fs.statSync(h.path).ino;
  const output=execFileSync(process.execPath,['-e',`const fs=require('fs'); console.log(JSON.stringify(fs.readdirSync('/proc/self/fd').flatMap(fd=>{try{return [fs.statSync('/proc/self/fd/'+fd).ino]}catch{return []}})))`],{encoding:'utf8'});
  assert.ok(!JSON.parse(output).includes(inode));
 } finally{native.closeGitLoan(loan);h.release();fs.rmSync(temp,{recursive:true,force:true});}
});
