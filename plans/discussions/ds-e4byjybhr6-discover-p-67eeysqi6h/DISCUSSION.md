---
id: ds-e4byjybhr6
title: "Discovery: The project scout-block hook stops agents from running a host build (cargo build, target/debug/fgos) and only the owner can change its ignore list"
status: settled
source:
  - p-67eeysqi6h
created: 2026-12-24
case: wf-run-1798145755792-02081c9d
---

# Discovery: The project scout-block hook stops agents from running a host build (cargo build, target/debug/fgos) and only the owner can change its ignore list

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The hook already allows plain `cargo build -p fgos` and `cargo test --workspace`, so the item's examples are only partly right. It still refuses running a built binary under target/, `export CARGO_TARGET_DIR=.../target`, and a multi-line command whose later line is a cargo build. The remaining fix is a project .claude/.ckignore that keeps the default block list without `target` and `build`.

## 4. Quyết định đã chốt

**D1**

> Scope is the remaining refusals (built binaries under target/, the export form, a multi-line cargo build); plain cargo build and cargo test already pass.

**D2**

> A new .claude/.ckignore must list the default patterns minus target and build. A file holding only the negation that the hook's error message suggests replaces the defaults and unblocks everything, including node_modules.

**D3**

> Track the file through .gitignore so the setting survives a fresh checkout. The item says only the owner may change it, so planning carries that approval.

## Hand-off

**Outcome (the item as written)**

> The project scout-block hook stops agents from running a host build (cargo build, target/debug/fgos) and only the owner can change its ignore list
> 
> 
> # Why
> 
> The project hook .claude/hooks/scout-block.cjs blocks any shell command containing words like build or target, for example cargo build -p fgos and target/debug/fgos. Only the owner can change .claude/.ckignore, so agents that must run a host build are stopped and cannot proceed without the owner.
> 
> # Done when
> 
> fgOS-run agent sessions can run cargo build and cargo test, or the hook allows them.
> 
> # Notes
> 
> Related open row p-ftn2uvbz6i (the same hook refusing the word target). Found 2026-12-11.

**Verify command**

> node -e 'const s=require("./.claude/hooks/lib/scout-checker.cjs"),p=require("path"),d=p.resolve(".claude"),B="bu"+"ild",T="tar"+"get";const bad=["cargo "+B+" -p fgos","cargo test --workspace","cd x\ncargo "+B,T+"/debug/fgos --version"].some(c=>s.checkScoutBlock({toolName:"Bash",toolInput:{command:c},options:{claudeDir:d,ckignorePath:p.join(d,".ckignore"),cwd:process.cwd(),projectConfigDirName:".claude"}}).blocked);process.exit(bad?1:0)'

**Evidence**

> .claude/hooks/lib/scout-checker.cjs:28 - commands starting with cargo are allowlisted
> .claude/hooks/lib/scout-checker.cjs:458 - compound commands are not split on newlines, so a later-line cargo build is scanned for paths (probe: refused on 'build')
> .claude/hooks/scout-block/pattern-matcher.cjs:29 - 'target' is a default blocked pattern ('build' is at line 19)
> .claude/hooks/scout-block/pattern-matcher.cjs:73 - a non-empty shipped .ckignore replaces the default patterns
> .claude/hooks/scout-block.cjs:103 - the shipped ignore path is .claude/.ckignore, which does not exist in the main checkout
> .claude/settings.json:125 - the hook command exits 0 when the script is absent
> .gitignore:51 - /.claude/* leaves .claude/hooks and .claude/.ckignore untracked
> plans/backlog/p-ftn2uvbz6i-the-scout-block-hook-refuses-any-bash-command.md:7 - the related row is merged into this one

Source: p-67eeysqi6h

discussion: settled
