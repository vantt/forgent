# Impact analysis of the four symbols phases 1 to 3 change

Run by the lead on the main checkout at b6f4055a11. `fgos dispatch decide --for impact-analysis --json` answers `in-process` (`mcp__gitnexus__impact`, `tool.present`) outside a worker seat. Worker seats have no such tool, and a producer seat saw `tool.unprobeable`.

**Posture: degraded, graph proof weak.** `gitnexus status` says the index is stale: it was built at commit e877495 on 2026-11-30. The graph answers below are therefore hints; the `rg` lists are the evidence.

## repository_identity

```
{
  "status": "ambiguous",
  "message": "Found 2 symbols matching 'repository_identity'. Blast radius differs per candidate (max 118 impacted at risk UNKNOWN; HIGH among the candidates that resolved, and at least one could not be walked). Disambiguate with target_uid (or file_path/kind) for a single authoritative result.",
  "target": {
    "name": "repository_identity"
  },
  "direction": "upstream",
  "totalCandidates": 2,
  "impactedCount": null,
  "risk": "UNKNOWN",
  "maxImpactedCount": 118,
  "maxRisk": "UNKNOWN",
  "knownMaxRisk": "HIGH",
  "candidates": [
    {
      "uid": "Function:packages/git/rust/src/wal.rs:Wal.repository_identity#0",
      "name": "repository_identity",
      "kind": "Function",
      "filePath": "packages/git/rust/src/wal.rs",
      "line": 2180,
      "score": 0.56,
      "impactedCount": 118,
      "risk": "HIGH",
      "riskSharedAxes": "HIGH",
      "riskScale": {
        "comparableAcrossKinds": false,
        "unusedAxes": [
          {
            "axis": "processes",
            "reason": "enrichment-skipped"
          },
          {
            "axis": "modules",
            "reason": "enrichment-skipped"
          }
        ]
      },
      "direct": 9
    },
    {
      "uid": "Function:packages/git/rust/src/wal.rs:repository_identity",
      "name": "repository_identity",
      "kind": "Function",
      "filePath": "packages/git/rust/src/wal.rs",
      "line": 2577,
      "score": 0.56,
      "impactedCount": 0,
      "risk": "UNKNOWN",
      "riskSharedAxes": "UNKNOWN",
      "riskScale": {
        "comparableAcrossKinds": false,
        "unusedAxes": [
          {
            "axis": "processes",
            "reason": "enrichment-skipped"
          },
          {
            "axis": "modules",
            "reason": "enrichme
```

```
apps/fgctl/tests/git_wal_activation_gate.rs:249:            repo_identity: journal.repository_identity().into(),
apps/fgctl/tests/git_wal_activation_gate.rs:419:        repo_identity: journal.repository_identity().into(),
apps/fgos/tests/git_recover_confirm_dead.rs:50:        repo_identity: wal.repository_identity().into(),
packages/git/rust/src/recovery.rs:75:                json!({"repoIdentity":wal.repository_identity(),"operationId":id,"k
packages/git/rust/src/recovery.rs:85:            json!({"repoIdentity":wal.repository_identity(),"operationId":id,"kind"
packages/git/rust/src/repository_config.rs:179:                wal.repository_identity(),
packages/git/rust/src/repository_config.rs:330:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/remote.rs:461:            wal::canonical_digest(&(wal.repository_identity(), "remote", &grant.name
packages/git/rust/src/remote.rs:479:                repo_identity: wal.repository_identity().into(),
packages/git/rust/src/remote.rs:966:            || chain.intent().repo_identity != wal.repository_identity()
packages/git/rust/src/wal.rs:1109:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/wal.rs:2055:        let identity = repository_identity(&common)?;
packages/git/rust/src/wal.rs:2074:        let identity = repository_identity(&common)?;
packages/git/rust/src/wal.rs:2252:    pub fn repository_identity(&self) -> &str {
packages/git/rust/src/wal.rs:2678:fn repository_identity(dir: &Directory) -> WalResult<String> {
packages/git/rust/src/publication.rs:108:            wal.repository_identity(),
packages/git/rust/src/publication.rs:118:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/publication.rs:129:            || Wal::open_existing(&self.common, wal::OsFileSystem)?.repository_
packages/git/rust/src/publication.rs:167:        if Wal::open_existing(&self.common, wal::OsFileSystem)?.repository_iden
packages/git/rust/src/publication.rs:1370:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/refs.rs:983:            wal::canonical_digest(&(wal.repository_identity(), "refs", repo.trusted_ma
packages/git/rust/src/refs.rs:991:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/refs.rs:1506:            == crate::land::catch_up_binding(wal.repository_identity(), repo)?
packages/git/rust/src/refs.rs:1531:            || i.repo_identity != wal.repository_identity()
packages/git/rust/src/refs.rs:1534:                    wal.repository_identity(),
packages/git/rust/src/land.rs:727:            wal::canonical_digest(&(wal.repository_identity(), "land", &req.destinatio
packages/git/rust/src/land.rs:838:                wal::canonical_digest(&(wal.repository_identity(), "land", &req.destin
packages/git/rust/src/land.rs:1623:        let binding = catch_up_binding(wal.repository_identity(), repo)?;
packages/git/rust/src/land.rs:1634:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/land.rs:1903:        let binding = catch_up_binding(wal.repository_identity(), repo)?;
packages/git/rust/src/land.rs:1914:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/land.rs:2156:            || i.repo_identity != wal.repository_identity()
packages/git/rust/src/land.rs:2157:            || i.authority_binding != catch_up_binding(wal.repository_identity(), rep
packages/git/rust/src/land.rs:2407:    let binding = wal::canonical_digest(&(wal.repository_identity(), "land", &destina
packages/git/rust/src/land.rs:2591:            wal::canonical_digest(&(wal.repository_identity(), "land", &req.destinati
packages/git/rust/src/land.rs:2599:            || intent.repo_identity != wal.repository_identity()
packages/git/rust/src/land.rs:2949:                wal.repository_identity(),
packages/git/rust/tests/incidents.rs:676:        repo_identity: wal.repository_identity().into(),
packages/git/rust/tests/incidents.rs:872:        repo_identity: wal.repository_identity().into(),
packages/git/rust/tests/incidents.rs:1297:        repo_identity: wal.repository_identity().into(),
packages/git/rust/src/worktree.rs:723:        let binding = wal::canonical_digest(&(wal.repository_identity(), "worktree
packages/git/rust/src/worktree.rs:727:            repo_identity: wal.repository_identity().into(),
packages/git/rust/src/worktree.rs:1380:                wal.repository_identity().to_owned(),
packages/git/rust/tests/scoped_commit_sync.rs:661:        repo_identity: wal.repository_identity().into(),
packages/git/rust/tests/scoped_commit_sync.rs:1464:                        repo_identity: wal.repository_identity().into
packages/git/rust/tests/land_crash_matrix.rs:1038:                store.repository_identity(),
packages/git/rust/tests/worktree.rs:162:                repo_identity: wal.repository_identity().into(),
packages/git/rust/tests/worktree.rs:1145:                repo_identity: wal.repository_identity().into(),
packages/distribution/rust/src/git_gate.rs:589:            repo_identity: wal.repository_identity().into(),
packages/execution/node-addon/examples/e3_fixture.rs:49:        .repository_identity()
```

## admin_identity

```
{
  "target": {
    "id": "Function:packages/git/rust/src/worktree.rs:admin_identity",
    "name": "admin_identity",
    "type": "Function",
    "filePath": "packages/git/rust/src/worktree.rs"
  },
  "direction": "upstream",
  "impactedCount": 12,
  "risk": "HIGH",
  "riskSharedAxes": "MEDIUM",
  "riskScale": {
    "comparableAcrossKinds": true,
    "unusedAxes": []
  },
  "epistemic": "exact",
  "summary": {
    "direct": 7,
    "processes_affected": 3,
    "modules_affected": 1
  },
  "byDepthCounts": {
    "1": 7,
    "2": 3,
    "3": 2
  },
  "affected_processes": [
    {
      "name": "prune_missing_worktree",
      "type": "Function",
      "filePath": "packages/git/rust/src/worktree.rs",
      "affected_process_count": 8,
      "total_hits": 8,
      "earliest_broken_step": 1
    },
    {
      "name": "remove_land_candidate",
      "type": "Function",
      "filePath": "packages/git/rust/src/worktree.rs",
      "affected_process_count": 8,
      "total_hits": 8,
      "earliest_broken_step": 1
    },
    {
      "name": "relocate_worktree",
      "type": "Function",
      "filePath": "packages/git/rust/src/worktree.rs",
      "affected_process_count": 7,
      "total_hits": 7,
      "earliest_broken_step": 1
    }
  ],
  "affected_modules": [
    {
      "name": "Cluster_1275",
      "hits": 10,
      "impact": "direct"
    }
  ],
  "byDepth": {
    "1": [
      {
        "depth": 1,
        "id": "Function:packages/git/rust/src/worktree.rs:GitDriver.inspect_worktree_orphans#1",
        "name": "inspect_worktree_orphans",
        "filePath": "packages/git/rust/src/worktree.rs",
        "relationType": "CALLS",
        "confidence": 0.85,
        "processes": []
      },
      {
        "depth": 1,
        "id": "Function:packages/git/rust/src/worktree.rs:GitDriv
```

```
packages/git/rust/src/worktree.rs:386:            admin_identity(path)?,
packages/git/rust/src/worktree.rs:387:            admin_identity(target.git_dir())?
packages/git/rust/src/worktree.rs:1320:                registration_identity: admin_identity(&handle.git_dir)?.into_boxe
packages/git/rust/src/worktree.rs:1760:                registration_identity: admin_identity(&handle.git_dir)?.into_boxe
packages/git/rust/src/worktree.rs:1811:        admin_identity(&directory)?;
packages/git/rust/src/worktree.rs:1898:        let identity = admin_identity(&admin)?;
packages/git/rust/src/worktree.rs:2031:        if admin_identity(admin)? != identity {
packages/git/rust/src/worktree.rs:2077:        if admin_identity(admin)? != identity || !missing(Path::new(removed_path)
packages/git/rust/src/worktree.rs:2114:        if admin_identity(admin)? != identity {
packages/git/rust/src/worktree.rs:2182:                        || (admin_identity(Path::new(&**path)).is_ok()
packages/git/rust/src/worktree.rs:2233:                if admin_identity(&admin)? != registration_identity.as_ref() {
packages/git/rust/src/worktree.rs:2322:fn admin_identity(path: &Path) -> Result<String> {
```

## dev_ino

```
{
  "target": {
    "id": "Function:packages/event-store/rust/src/identity.rs:dev_ino",
    "name": "dev_ino",
    "type": "Function",
    "filePath": "packages/event-store/rust/src/identity.rs"
  },
  "direction": "upstream",
  "impactedCount": 6,
  "risk": "LOW",
  "riskSharedAxes": "LOW",
  "riskScale": {
    "comparableAcrossKinds": true,
    "unusedAxes": []
  },
  "epistemic": "exact",
  "summary": {
    "direct": 2,
    "processes_affected": 2,
    "modules_affected": 2
  },
  "byDepthCounts": {
    "1": 2,
    "2": 2,
    "3": 2
  },
  "affected_processes": [
    {
      "name": "append_with_fs",
      "type": "Function",
      "filePath": "packages/event-store/rust/src/append.rs",
      "affected_process_count": 5,
      "total_hits": 5,
      "earliest_broken_step": 1
    },
    {
      "name": "initialize_under_append_lock",
      "type": "Function",
      "filePath": "packages/event-store/rust/src/identity.rs",
      "affected_process_count": 2,
      "total_hits": 4,
      "earliest_broken_step": 1
    }
  ],
  "affected_modules": [
    {
      "name": "Cluster_785",
      "hits": 3,
      "impact": "direct"
    },
    {
      "name": "Tests",
      "hits": 3,
      "impact": "indirect"
    }
  ],
  "byDepth": {
    "1": [
      {
        "depth": 1,
        "id": "Function:packages/event-store/rust/src/identity.rs:StoreIdentity.initialize_under_append_lock#3",
        "name": "initialize_under_append_lock",
        "filePath": "packages/event-store/rust/src/identity.rs",
        "relationType": "CALLS",
        "confidence": 0.85,
        "processes": [
          {
            "id": "proc_313_initialize_under_app",
            "label": "Initialize_under_append_lock → Store",
            "processType": "intra_community",
            "step": 1
          },
```

```
packages/event-store/rust/src/identity.rs:47:fn dev_ino(path: &Path) -> Result<String, Error> {
packages/event-store/rust/src/identity.rs:53:fn dev_ino(path: &Path) -> Result<String, Error> {
packages/event-store/rust/src/identity.rs:155:fn dev_ino(path: &Path) -> Result<String, Error> {
packages/event-store/rust/src/identity.rs:200:fn dev_ino(_: &Path) -> Result<String, Error> {
packages/event-store/rust/src/identity.rs:263:        if identity.common_dir_dev_ino != dev_ino(&layout.common_dir)? {
packages/event-store/rust/src/identity.rs:297:            common_dir_dev_ino: dev_ino(&layout.common_dir)?,
```

## install_fetch_mapping

```
{
  "target": {
    "id": "Function:apps/fgos/src/wiring/doctor/git.rs:install_fetch_mapping",
    "name": "install_fetch_mapping",
    "type": "Function",
    "filePath": "apps/fgos/src/wiring/doctor/git.rs"
  },
  "direction": "upstream",
  "impactedCount": 13,
  "risk": "LOW",
  "riskSharedAxes": "LOW",
  "riskScale": {
    "comparableAcrossKinds": true,
    "unusedAxes": []
  },
  "epistemic": "exact",
  "summary": {
    "direct": 1,
    "processes_affected": 0,
    "modules_affected": 1
  },
  "byDepthCounts": {
    "1": 1,
    "2": 3,
    "3": 9
  },
  "affected_processes": [],
  "affected_modules": [
    {
      "name": "Doctor",
      "hits": 8,
      "impact": "direct"
    }
  ],
  "byDepth": {
    "1": [
      {
        "depth": 1,
        "id": "Function:apps/fgos/src/wiring/doctor/git.rs:fix",
        "name": "fix",
        "filePath": "apps/fgos/src/wiring/doctor/git.rs",
        "relationType": "CALLS",
        "confidence": 0.85,
        "processes": []
      }
    ],
    "2": [
      {
        "depth": 2,
        "id": "Function:apps/fgos/src/wiring/doctor/git.rs:run_fixes",
        "name": "run_fixes",
        "filePath": "apps/fgos/src/wiring/doctor/git.rs",
        "relationType": "CALLS",
        "confidence": 0.85,
        "processes": []
      },
      {
        "depth": 2,
        "id": "Function:apps/fgos/src/wiring/doctor/git.rs:tests.a_group_writable_driver_directory_fails_the_compatibility_row_naming_the_fix_and_the_fix_repairs_it",
        "name": "a_group_writable_driver_directory_fails_the_compatibility_row_naming_the_fix_and_the_fix_repairs_it",
        "filePath": "apps/fgos/src/wiring/doctor/git.rs",
        "relationType": "CALLS",
        "confidence": 0.85,
        "processes": []
      },
      {
        "depth": 2,
        "id": "Fu
```

```
apps/fgos/src/wiring/doctor/git.rs:717:fn install_fetch_mapping(run: &Run) -> Result<(bool, String), String> {
apps/fgos/src/wiring/doctor/git.rs:804:        install_fetch_mapping(run)
```
