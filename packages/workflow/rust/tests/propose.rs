//! `workflow propose` gives again every answer and refusal the Node propose gave
//! (`packages/workflow/contracts/propose/propose.v1.json`, recorded while the Node propose tests ran, with each read
//! the proposal made and the answer it got), and the reads over a real checkout (links, tests by import, crates by
//! manifest, the domain's own slice table, the closed cases a proposal may continue) are proved on disk.

use std::collections::BTreeMap;
use std::path::Path;

use fgos_workflow::inherit::{find_inherit, inherit_candidates};
use fgos_workflow::propose::classify::{classify_slice, slice_table_for, SliceTable};
use fgos_workflow::propose::frame::{propose_frame, PatternCatalog};
use fgos_workflow::propose::validate::{validate_proposal, CrateRef, FsRepo, RepoReads, Stat};
use fgos_workflow::propose::{
    plan_case_slug, propose_from_request, propose_from_slices, read_pass_rigor,
    render_proposal_text, routed_domain, routed_guide, PlanContract, ProposePorts, Refused,
    SliceProposal,
};
use serde_json::{json, Value};

fn vectors() -> Value {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/propose/propose.v1.json");
    serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
}

fn inflate(value: &mut Value, shared: &[Value]) {
    match value {
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(n) = map.get("$shared").and_then(Value::as_u64) {
                    *value = shared[n as usize].clone();
                    return;
                }
            }
            map.values_mut().for_each(|v| inflate(v, shared));
        }
        Value::Array(items) => items.iter_mut().for_each(|v| inflate(v, shared)),
        _ => {}
    }
}

/// The reads one recorded call made, answered as they were; a read the recording does not hold is a divergence.
struct Recorded<'a>(&'a Value);

impl Recorded<'_> {
    fn answer(&self, kind: &str, key: &str) -> &Value {
        self.0["ports"][kind]
            .get(key)
            .unwrap_or_else(|| panic!("the Node proposal never read {kind}({key})"))
    }
}

impl RepoReads for Recorded<'_> {
    fn stat(&self, rel: &str) -> Option<Stat> {
        match self.answer("stat", rel).as_str() {
            Some("file") => Some(Stat::File),
            Some("dir") => Some(Stat::Dir),
            Some("link") => Some(Stat::Link),
            _ => None,
        }
    }
    fn list_files(&self, scope: &str) -> Vec<String> {
        serde_json::from_value(self.answer("listFiles", scope).clone()).unwrap()
    }
    fn find_tests(&self, terms: &[String]) -> Vec<String> {
        serde_json::from_value(
            self.answer("findTests", &serde_json::to_string(terms).unwrap())
                .clone(),
        )
        .unwrap()
    }
    fn crate_of(&self, file: &str) -> Option<CrateRef> {
        let found = self.answer("crateOf", file);
        found.as_object().map(|c| CrateRef {
            dir: c["dir"].as_str().unwrap().into(),
            name: c["name"].as_str().unwrap().into(),
        })
    }
}

impl ProposePorts for Recorded<'_> {
    fn repo(&self) -> &dyn RepoReads {
        self
    }
    fn head_commit(&self) -> Option<String> {
        self.0["headCommit"].as_str().map(str::to_string)
    }
    fn find_inherit(&self, _guide: &Value, request: &str, base: Option<&str>) -> Option<Value> {
        let asked = self.0["findInherit"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["request"] == json!(request) && a["baseCommit"] == json!(base))
            .unwrap_or_else(|| {
                panic!("the Node proposal never asked to continue a case for {request:?}")
            });
        Some(asked["out"].clone()).filter(|v| !v.is_null())
    }
    fn slice_table(&self, domain: &str) -> Result<SliceTable, Refused> {
        let answer = &self.0["sliceTable"];
        assert_eq!(answer["domain"], json!(domain));
        match answer.get("err") {
            Some(err) => Err(Refused::new(
                err["code"].as_str().unwrap(),
                err["message"].as_str().unwrap(),
            )),
            None => Ok(SliceTable::from_json(&answer["table"])),
        }
    }
    fn unserved(&self, capability: &str) -> bool {
        self.0["unserved"].get(capability).is_some()
    }
    /// The Node propose checked no plan contract.
    fn plan_contract(&self, _plan: &str) -> PlanContract {
        PlanContract::Unchecked
    }
}

fn same<T: std::fmt::Debug>(got: Result<Value, Refused>, vector: &Value, what: T) {
    match vector.get("err") {
        Some(err) => {
            let refused = got.expect_err(&format!("{what:?} must be refused"));
            assert_eq!(
                (refused.code.as_str(), refused.message.as_str()),
                (
                    err["code"].as_str().unwrap(),
                    err["message"].as_str().unwrap()
                ),
                "{what:?}"
            );
        }
        None => assert_eq!(got.unwrap(), vector["out"], "{what:?}"),
    }
}

fn strings(v: &Value) -> Vec<String> {
    serde_json::from_value(v.clone()).unwrap_or_default()
}

#[test]
fn every_recorded_classification_frame_validation_proposal_and_text_is_given_again() {
    let mut all = vectors();
    let shared = all["shared"].as_array().unwrap().clone();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut failed: Vec<usize> = Vec::new();
    for (n, vector) in all["vectors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        inflate(vector, &shared);
        let fn_name = vector["fn"].as_str().unwrap().to_string();
        *counts.entry(fn_name.clone()).or_default() += 1;
        let what = (n, fn_name.as_str());
        let vector = &*vector;
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match fn_name.as_str() {
                "loadSliceTable" => {
                    let got =
                        SliceTable::parse(vector["yaml"].as_str().unwrap(), "slice-kinds.yaml")
                            .map(|t| t.to_json());
                    same(got, vector, what);
                }
                "classifySlice" => {
                    let table = SliceTable::from_json(&vector["table"]);
                    let files = vector.get("listFiles").cloned().unwrap_or(json!({}));
                    let list = |scope: &str| {
                        strings(files.get(scope).unwrap_or_else(|| {
                            panic!("{what:?}: listFiles({scope}) was never read")
                        }))
                    };
                    let given = vector["listFilesGiven"] == json!(true);
                    let raise = vector.get("raise").filter(|r| !r.is_null());
                    let got = classify_slice(
                        &strings(&vector["writes"]),
                        raise,
                        given.then_some(&list as &dyn Fn(&str) -> Vec<String>),
                        &table,
                    );
                    same(got, vector, what);
                }
                "proposeFrame" => {
                    let null = Value::Null;
                    let catalog = PatternCatalog {
                        runner_config: vector.get("runnerConfig").unwrap_or(&null),
                        shipped: vector.get("shipped").unwrap_or(&null),
                    };
                    let slices = vector["slices"].as_array().cloned().unwrap_or_default();
                    let passes = vector["readPasses"].as_array().cloned().unwrap_or_default();
                    let got = propose_frame(
                        &slices,
                        &catalog,
                        &vector["frameDefaults"],
                        vector["inherit"] == json!(true),
                        &passes,
                    );
                    same(got, vector, what);
                }
                "validateProposal" => {
                    let slices = vector["slices"].as_array().cloned().unwrap_or_default();
                    let ports = Recorded(vector);
                    let got =
                        validate_proposal(&slices, vector["rigorFloor"].as_str(), &ports, &|c| {
                            ports.unserved(c)
                        });
                    same(got, vector, what);
                }
                "proposeFromSlices" => {
                    let table = vector.get("table").map(SliceTable::from_json);
                    let ask = SliceProposal {
                        manifest: &vector["manifest"],
                        plan: vector["plan"].as_str(),
                        guide: &vector["guide"],
                        steps: &Value::Null,
                        worktree: vector["worktree"].as_str(),
                        branch: vector["branch"].as_str(),
                        table: table.as_ref(),
                    };
                    let catalog = PatternCatalog {
                        runner_config: &vector["runnerConfig"],
                        shipped: &vector["shipped"],
                    };
                    same(
                        propose_from_slices(&ask, &catalog, &Recorded(vector)),
                        vector,
                        what,
                    );
                }
                "proposeFromRequest" => {
                    let table = SliceTable::from_json(&vector["table"]);
                    let got = propose_from_request(
                        vector["request"].as_str().unwrap(),
                        &strings(&vector["writes"]),
                        vector["verify"].as_str(),
                        None,
                        vector["worktree"].as_str(),
                        &table,
                        &Recorded(vector),
                    );
                    same(got, vector, what);
                }
                "renderProposalText" => assert_eq!(
                    json!(render_proposal_text(&vector["proposal"])),
                    vector["out"],
                    "{what:?}"
                ),
                "planCaseSlug" => assert_eq!(
                    json!(plan_case_slug(vector["in"].as_str().unwrap())),
                    vector["out"],
                    "{what:?}"
                ),
                "readPassRigor" => assert_eq!(
                    json!(read_pass_rigor(vector["in"].as_str().unwrap())),
                    vector["out"],
                    "{what:?}"
                ),
                other => panic!("no replay for {other}"),
            }));
        if outcome.is_err() {
            failed.push(n);
        }
    }
    assert!(
        failed.is_empty(),
        "{} vectors differ: {:?}",
        failed.len(),
        &failed[..failed.len().min(40)]
    );
    for name in [
        "loadSliceTable",
        "classifySlice",
        "proposeFrame",
        "validateProposal",
        "proposeFromSlices",
        "proposeFromRequest",
        "renderProposalText",
        "planCaseSlug",
    ] {
        assert!(
            counts.get(name).copied().unwrap_or(0) > 0,
            "no recorded {name}"
        );
    }
}

/// A recorded proposal of a plan's slices that ends in the frame question.
fn a_recorded_frame_proposal() -> Value {
    let mut all = vectors();
    let shared = all["shared"].as_array().unwrap().clone();
    all["vectors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .map(|v| {
            inflate(v, &shared);
            v.clone()
        })
        .find(|v| {
            v["fn"] == "proposeFromSlices"
                && v["plan"].is_string()
                && v["out"]["ok"] == true
                && v["out"]["questions"]
                    .as_array()
                    .is_some_and(|q| q.iter().any(|q| q["id"] == "frame"))
        })
        .expect("a recorded proposal of a plan with a frame question")
}

/// A recorded call whose plan check answers `contract`.
struct Judged<'a>(Recorded<'a>, PlanContract);

impl ProposePorts for Judged<'_> {
    fn repo(&self) -> &dyn RepoReads {
        &self.0
    }
    fn head_commit(&self) -> Option<String> {
        self.0.head_commit()
    }
    fn find_inherit(&self, guide: &Value, request: &str, base: Option<&str>) -> Option<Value> {
        self.0.find_inherit(guide, request, base)
    }
    fn slice_table(&self, domain: &str) -> Result<SliceTable, Refused> {
        self.0.slice_table(domain)
    }
    fn unserved(&self, capability: &str) -> bool {
        self.0.unserved(capability)
    }
    fn plan_contract(&self, _plan: &str) -> PlanContract {
        self.1.clone()
    }
}

/// No recorded vector checks a plan's contract: the Node propose never did (OS-D21, phase 13 of plan
/// 261125-1125-orchestration-skeleton-players).
#[test]
fn a_plan_that_breaks_its_contract_is_refused_naming_each_rule_and_a_kept_plans_intent_reaches_the_proposal_and_question(
) {
    let vector = a_recorded_frame_proposal();
    let table = vector.get("table").map(SliceTable::from_json);
    let ask = SliceProposal {
        manifest: &vector["manifest"],
        plan: vector["plan"].as_str(),
        guide: &vector["guide"],
        steps: &Value::Null,
        worktree: vector["worktree"].as_str(),
        branch: vector["branch"].as_str(),
        table: table.as_ref(),
    };
    let catalog = PatternCatalog {
        runner_config: &vector["runnerConfig"],
        shipped: &vector["shipped"],
    };
    let broken = PlanContract::Broken(vec![
        "missing section: non-goals".into(),
        "missing section: phases".into(),
    ]);
    let refused = propose_from_slices(&ask, &catalog, &Judged(Recorded(&vector), broken)).unwrap();
    assert_eq!(refused["ok"], json!(false));
    assert_eq!(codes(&refused), vec!["plan-contract-broken"]);
    let detail = refused["refusals"][0]["detail"].as_str().unwrap();
    assert!(
        detail.contains("missing section: non-goals; missing section: phases"),
        "{detail}"
    );
    assert!(refused.get("intent").is_none(), "{refused}");
    assert_eq!(refused["commands"], json!([]));

    let intent = json!({ "outcome": "Every player runs through the keeper.", "nonGoals": "- No webhook adapter." });
    let kept = PlanContract::Kept(intent.clone());
    let proposal = propose_from_slices(&ask, &catalog, &Judged(Recorded(&vector), kept)).unwrap();
    assert_eq!(proposal["intent"], intent);
    let mut without = proposal.clone();
    without.as_object_mut().unwrap().remove("intent");
    without["questions"] = vector["out"]["questions"].clone();
    assert_eq!(without, vector["out"], "the intent changes nothing else");
    let frame = proposal["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["id"] == "frame")
        .unwrap();
    let what = frame["what"].as_str().unwrap();
    assert!(
        what.contains("Kết quả dự định: Every player runs through the keeper.")
            && what.contains("Ngoài phạm vi: - No webhook adapter."),
        "{what}"
    );
}

// ---- the guide a proposal with no --guide runs ---------------------------------------------------------------------

#[test]
fn with_no_guide_the_route_table_of_the_rows_domain_or_of_the_only_domain_names_it() {
    let table =
        |guides: Value| json!({ "*": { "plan:ready": { "should": guides, "reason": "r" } } });
    let one = vec![
        ("docs".to_string(), json!({})),
        ("alpha".to_string(), table(json!(["alpha/deliver"]))),
    ];
    assert_eq!(routed_domain(&one, &[]).unwrap(), "alpha");
    assert_eq!(routed_guide(&one, "alpha", "bug").unwrap(), "alpha/deliver");

    let mut two = one.clone();
    two.push((
        "beta".to_string(),
        json!({ "*": { "plan:ready": { "should": ["beta/deliver"], "reason": "r" } },
            "bug": { "plan:ready": { "should": ["beta/mend"], "reason": "r" } } }),
    ));
    assert_eq!(routed_domain(&two, &["beta", "beta"]).unwrap(), "beta");
    assert_eq!(routed_guide(&two, "beta", "bug").unwrap(), "beta/mend");

    let refusals = [
        routed_domain(&two, &[]).unwrap_err(),
        routed_domain(&two, &["alpha", "beta"]).unwrap_err(),
        routed_domain(&one[..1], &[]).unwrap_err(),
        routed_guide(&one, "docs", "*").unwrap_err(),
        routed_guide(
            &[(
                "alpha".to_string(),
                table(json!(["alpha/deliver", "alpha/other"])),
            )],
            "alpha",
            "*",
        )
        .unwrap_err(),
    ];
    for refused in refusals {
        assert_eq!(refused.code, "guide-not-named");
        assert!(refused.message.contains("--guide"), "{}", refused.message);
    }
}

/// A recorded call whose closed case reached `reached`.
struct Closed<'a>(Recorded<'a>, Vec<&'a str>);

impl ProposePorts for Closed<'_> {
    fn repo(&self) -> &dyn RepoReads {
        &self.0
    }
    fn head_commit(&self) -> Option<String> {
        self.0.head_commit()
    }
    fn find_inherit(&self, _guide: &Value, _request: &str, _base: Option<&str>) -> Option<Value> {
        let milestones: Vec<Value> = self.1.iter().map(|m| json!({ "milestone": m })).collect();
        Some(json!({ "fromCase": "wf-closed", "milestones": milestones }))
    }
    fn slice_table(&self, domain: &str) -> Result<SliceTable, Refused> {
        self.0.slice_table(domain)
    }
    fn unserved(&self, capability: &str) -> bool {
        self.0.unserved(capability)
    }
    fn plan_contract(&self, _plan: &str) -> PlanContract {
        PlanContract::Unchecked
    }
}

#[test]
fn a_closed_case_is_continued_only_when_it_reached_what_the_guides_two_read_passes_produce() {
    let vector = a_recorded_frame_proposal();
    let guide: Value = serde_json::from_str(
        &vector["guide"]
            .to_string()
            .replace("decisions-locked", "cause-shown")
            .replace("plan-validated", "frame-agreed"),
    )
    .unwrap();
    let table = vector.get("table").map(SliceTable::from_json);
    let ask = SliceProposal {
        manifest: &vector["manifest"],
        plan: vector["plan"].as_str(),
        guide: &guide,
        steps: &Value::Null,
        worktree: vector["worktree"].as_str(),
        branch: vector["branch"].as_str(),
        table: table.as_ref(),
    };
    let catalog = PatternCatalog {
        runner_config: &vector["runnerConfig"],
        shipped: &vector["shipped"],
    };
    let inherit = |reached: Vec<&str>| {
        propose_from_slices(&ask, &catalog, &Closed(Recorded(&vector), reached)).unwrap()["inherit"]
            .clone()
    };
    assert_eq!(
        inherit(vec!["cause-shown", "frame-agreed"])["fromCase"],
        json!("wf-closed")
    );
    assert_eq!(inherit(vec!["cause-shown"]), Value::Null);
}

// ---- on disk ------------------------------------------------------------------------------------------------------

fn put(root: &Path, rel: &str, text: &str) {
    let file = root.join(rel);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

fn codes(verdict: &Value) -> Vec<String> {
    verdict["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["code"].as_str().unwrap().to_string())
        .collect()
}

fn writing(id: &str, writes: &[&str]) -> Value {
    json!({ "id": id, "writes": writes, "rigor": "standard", "capability": "code:implement", "followUp": null, "askOwnerFirst": false, "unresolvedScopes": [] })
}

#[cfg(unix)]
#[test]
fn on_disk_links_are_not_followed_tests_are_found_next_to_the_code_and_by_relative_import_and_crates_by_manifest(
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "src/a/hub.mjs", "");
    put(
        root,
        "src/a/hub.test.mjs",
        "import { x } from './hub.mjs';\n",
    );
    put(
        root,
        "test/deep/uses.test.mjs",
        "const hub = await import('../../src/a/hub.mjs');\n",
    );
    put(
        root,
        "test/other.test.mjs",
        "import '../src/b/a/hub.mjs';\n",
    );
    put(root, "app/client.ts", "");
    put(root, "app/client.test.ts", "import './client.ts';\n");
    put(
        root,
        "crates/core/Cargo.toml",
        "[package]\nname = \"fgos-core\"\n",
    );
    put(root, "crates/core/src/lib.rs", "");
    put(root, "outside/note.md", "outside\n");
    put(root, "node_modules/pkg/index.js", "");
    put(
        root,
        ".claude/worktrees/agent-1/src/a/hub.test.mjs",
        "import '../a/hub.mjs';\n",
    );
    std::os::unix::fs::symlink(root.join("outside"), root.join("src/escape")).unwrap();
    let repo = FsRepo::new(root);

    assert_eq!(repo.stat("src/escape"), Some(Stat::Link));
    assert_eq!(repo.stat("src/escape/note.md"), Some(Stat::Link));
    assert!(repo.list_files("src/escape").is_empty());
    assert_eq!(repo.stat("src/a/hub.mjs"), Some(Stat::File));
    assert_eq!(repo.stat("src/a/missing.mjs"), None);
    assert!(!repo
        .list_files(".")
        .iter()
        .any(|f| f.starts_with("node_modules/")));
    assert!(!repo
        .find_tests(&["a/hub.mjs".into(), "src/a/hub.mjs".into()])
        .iter()
        .any(|f| f.starts_with(".claude/worktrees/")));
    assert_eq!(
        repo.find_tests(&["src/a/hub.mjs".into()]),
        ["src/a/hub.test.mjs", "test/deep/uses.test.mjs"]
    );
    assert_eq!(
        repo.find_tests(&["app/client.ts".into()]),
        ["app/client.test.ts"]
    );
    assert_eq!(
        repo.crate_of("crates/core/src/lib.rs"),
        Some(CrateRef {
            dir: "crates/core".into(),
            name: "fgos-core".into()
        })
    );
    assert_eq!(repo.crate_of("outside/note.md"), None);

    let served = |_: &str| false;
    let mut escaped = writing("e", &["src/escape/new.md"]);
    escaped["capability"] = json!("docs:write");
    assert_eq!(
        codes(&validate_proposal(&[escaped], None, &repo, &served).unwrap()),
        ["write-path-forbidden"]
    );
    let colocated =
        validate_proposal(&[writing("c", &["src/a/hub.mjs"])], None, &repo, &served).unwrap();
    assert_eq!(
        colocated["expansions"][0]["add"],
        json!(["src/a/hub.test.mjs", "test/deep/uses.test.mjs"])
    );
    let typed =
        validate_proposal(&[writing("t", &["app/client.ts"])], None, &repo, &served).unwrap();
    assert_eq!(typed["expansions"][0]["add"], json!(["app/client.test.ts"]));
}

#[test]
fn a_scan_of_more_than_thirty_tests_is_a_count_and_its_trees_and_joins_no_write_scope() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "src/wide/hub.mjs", "");
    for n in 0..30 {
        put(
            root,
            &format!("src/wide/hub-{n:02}.test.mjs"),
            "import './hub.mjs';\n",
        );
    }
    let served = |_: &str| false;
    let narrow = validate_proposal(
        &[writing("w", &["src/wide/hub.mjs"])],
        None,
        &FsRepo::new(root),
        &served,
    )
    .unwrap();
    assert_eq!(narrow["expansions"][0]["add"].as_array().unwrap().len(), 30);
    assert!(narrow["expansions"][0].get("wide").is_none(), "{narrow}");

    put(
        root,
        "crates/x/tests/deep/hub.test.mjs",
        "import '../../../../src/wide/hub.mjs';\n",
    );
    put(root, "crates/x/Cargo.toml", "[package]\nname = \"x\"\n");
    // The second slice writes a new test beside the first one's: a wide scan adds nothing, so only declared writes
    // can meet.
    let slices = [
        writing("w", &["src/wide/hub.mjs"]),
        writing("o", &["src/wide/new.test.mjs"]),
    ];
    let wide = validate_proposal(&slices, None, &FsRepo::new(root), &served).unwrap();
    assert!(wide["refusals"].as_array().unwrap().is_empty(), "{wide}");
    assert_eq!(
        wide["expansions"],
        json!([{
            "slice": "w",
            "wide": true,
            "count": 31,
            "trees": [{ "path": "crates/x", "count": 1 }, { "path": "src/wide", "count": 30 }],
            "terms": ["src/wide/hub.mjs"],
        }])
    );
}

/// The reads of a single-run request over a real checkout.
struct OnDisk(FsRepo);

impl ProposePorts for OnDisk {
    fn repo(&self) -> &dyn RepoReads {
        &self.0
    }
    fn head_commit(&self) -> Option<String> {
        None
    }
    fn find_inherit(&self, _: &Value, _: &str, _: Option<&str>) -> Option<Value> {
        None
    }
    fn slice_table(&self, _: &str) -> Result<SliceTable, Refused> {
        unreachable!("a request is given its table")
    }
    fn unserved(&self, _: &str) -> bool {
        false
    }
    fn plan_contract(&self, _: &str) -> PlanContract {
        PlanContract::Unchecked
    }
}

/// The single-run size question is built apart from the frame question, so it needs its own statement of a wide scan.
#[test]
fn a_single_run_request_with_a_wide_scan_states_the_count_and_writes_only_what_was_declared() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "src/wide/hub.mjs", "");
    for n in 0..31 {
        put(
            root,
            &format!("src/wide/hub-{n:02}.test.mjs"),
            "import './hub.mjs';\n",
        );
    }
    let table = SliceTable::parse(
        &std::fs::read_to_string(repo_root().join("domains/coding/slice-kinds.yaml")).unwrap(),
        "slice-kinds.yaml",
    )
    .unwrap();
    let proposal = propose_from_request(
        "change the hub",
        &["src/wide/hub.mjs".to_string()],
        Some("true"),
        None,
        None,
        &table,
        &OnDisk(FsRepo::new(root)),
    )
    .unwrap();
    assert_eq!(proposal["kind"], "single-run", "{proposal}");
    let shown = proposal["questions"].to_string();
    assert!(shown.contains("31 file test"), "{shown}");
    assert!(shown.contains("được chạy, không được sửa"), "{shown}");
    assert_eq!(
        proposal["slices"][0]["finalWrites"],
        json!(["src/wide/hub.mjs"])
    );
}

#[test]
fn over_this_repository_the_coding_table_classifies_validates_and_sizes_the_same_slices() {
    let root = repo_root();
    let repo = FsRepo::new(&root);
    assert_eq!(
        repo.stat("packages/workflow/rust/src/propose/frame.rs"),
        Some(Stat::File)
    );
    assert_eq!(
        repo.stat("packages/workflow/rust/src/propose"),
        Some(Stat::Dir)
    );
    assert!(repo
        .list_files("packages/workflow/rust/src/propose/*.rs")
        .contains(&"packages/workflow/rust/src/propose/validate.rs".to_string()));
    assert!(repo
        .find_tests(&["fgos_workflow".into()])
        .contains(&"packages/workflow/rust/tests/propose.rs".to_string()));
    assert_eq!(
        repo.crate_of("packages/git/rust/src/lib.rs")
            .map(|c| c.name),
        Some("fgos-git".to_string())
    );

    let table = slice_table_for(&root, "coding").unwrap();
    let list = |scope: &str| repo.list_files(scope);
    let mut mine = classify_slice(
        &["packages/workflow/rust/src/propose/frame.rs".into()],
        None,
        Some(&list),
        &table,
    )
    .unwrap();
    mine["id"] = json!("frame");
    mine["writes"] = json!(["packages/workflow/rust/src/propose/frame.rs"]);
    let mut docs = classify_slice(
        &["docs/brand-new-note.md".into()],
        None,
        Some(&list),
        &table,
    )
    .unwrap();
    docs["id"] = json!("notes");
    docs["writes"] = json!(["docs/brand-new-note.md"]);
    let verdict = validate_proposal(&[mine.clone(), docs.clone()], Some("low"), &repo, &|_| {
        false
    })
    .unwrap();
    assert_eq!(verdict["refusals"], json!([]));
    let frame_tests = verdict["expansions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["slice"] == "frame")
        .unwrap();
    assert!(frame_tests["add"]
        .as_array()
        .unwrap()
        .contains(&json!("packages/workflow/rust/tests/propose.rs")));

    let mut lost =
        classify_slice(&["src/no-such-dir/x.mjs".into()], None, Some(&list), &table).unwrap();
    lost["id"] = json!("lost");
    lost["writes"] = json!(["src/no-such-dir/x.mjs"]);
    assert_eq!(
        codes(&validate_proposal(&[lost], None, &repo, &|_| false).unwrap()),
        ["write-path-missing"]
    );

    let shipped = fgos_config::standard::shipped_runner_catalog();
    let empty = json!({});
    let catalog = PatternCatalog {
        runner_config: &empty,
        shipped: &shipped,
    };
    let frame_slice = |s: &Value| json!({ "id": s["id"], "writes": s["writes"], "pattern": s["pattern"], "rigor": s["rigor"], "kind": s["kind"], "followUp": s["followUp"] });
    let sized = propose_frame(
        &[frame_slice(&mine), frame_slice(&docs)],
        &catalog,
        &json!({ "fallbackPerSeat": 2, "deviationsBeforeAsk": 2 }),
        false,
        &[],
    )
    .unwrap();
    assert_eq!(sized["breakdown"]["reads"]["followUps"], json!(1));
}

#[test]
fn every_capability_and_pattern_the_coding_table_names_exists_in_the_standard_and_no_rule_sits_below_its_kind_floor(
) {
    let table = slice_table_for(&repo_root(), "coding").unwrap();
    let (schemas, _) = fgos_config::schema::Schemas::bundled().unwrap();
    let runner = fgos_config::standard::Standard::bundled(&schemas)
        .unwrap()
        .value()["runner"]
        .clone();
    for rule in &table.rules {
        if rule.ask_owner_first {
            assert_eq!(rule.rigor, "critical", "{}", rule.id);
            continue;
        }
        let (capability, pattern) = (
            rule.capability.as_deref().unwrap(),
            rule.pattern.as_deref().unwrap(),
        );
        assert!(
            runner["capabilities"].get(capability).is_some(),
            "{}: capability {capability}",
            rule.id
        );
        assert!(
            runner["patterns"].get(pattern).is_some(),
            "{}: pattern {pattern}",
            rule.id
        );
        if let Some(follow_up) = &rule.follow_up {
            assert!(
                runner["capabilities"]
                    .get(follow_up["capability"].as_str().unwrap())
                    .is_some(),
                "{}: follow-up capability",
                rule.id
            );
            assert!(
                runner["patterns"]
                    .get(follow_up["pattern"].as_str().unwrap())
                    .is_some(),
                "{}: follow-up pattern",
                rule.id
            );
        }
    }
    let rigor = |id: &str| {
        table
            .rules
            .iter()
            .find(|r| r.id == id)
            .unwrap()
            .rigor
            .clone()
    };
    assert!(["high", "critical"].contains(&rigor("contract").as_str()));
    assert!(["high", "critical"].contains(&rigor("platform").as_str()));
}

#[test]
fn a_domain_uses_its_own_slice_table_and_a_domain_that_keeps_none_is_refused_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    // A Windows checkout may carry CRLF line ends; the rule edit below matches LF text.
    let coding = std::fs::read_to_string(repo_root().join("domains/coding/slice-kinds.yaml"))
        .unwrap()
        .replace("\r\n", "\n");
    put(
        root,
        "domains/ops/slice-kinds.yaml",
        &coding.replacen(
            "match:\n      - \"**/migrations/**\"",
            "match:\n      - \"ops-only/**\"",
            1,
        ),
    );
    std::fs::create_dir_all(root.join("domains/bare")).unwrap();
    let ops = slice_table_for(root, "ops").unwrap();
    let coding = slice_table_for(&repo_root(), "coding").unwrap();
    let kind = |table: &SliceTable| {
        classify_slice(&["ops-only/x.txt".into()], None, None, table).unwrap()["kind"].clone()
    };
    assert_eq!(
        kind(&ops),
        json!("irreversible"),
        "the domain's own rule applies"
    );
    assert_ne!(
        kind(&coding),
        json!("irreversible"),
        "coding does not carry that rule"
    );
    for missing in ["bare", "nowhere"] {
        assert_eq!(
            slice_table_for(root, missing).unwrap_err().code,
            "slice-table-missing"
        );
    }
}

#[test]
fn every_tracked_rust_source_manifest_lock_file_and_locked_contract_classifies_high_or_above_and_data_asks_first(
) {
    let root = repo_root();
    let out = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(&root)
        .output()
        .unwrap();
    let tracked: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|f| !f.is_empty())
        .map(str::to_string)
        .collect();
    assert!(!tracked.is_empty());
    let table = slice_table_for(&root, "coding").unwrap();
    let outside = [
        "archive/",
        "plans/",
        "docs/",
        ".claude/",
        ".agents/",
        "engineer/",
        "plugins/",
        "examples/",
        "dogfood-fixture/",
    ];
    let inside = |f: &String| !outside.iter().any(|o| f.starts_with(o));
    let classify =
        |f: &String| classify_slice(std::slice::from_ref(f), None, None, &table).unwrap();
    let name = |f: &String| f.rsplit('/').next().unwrap_or_default().to_string();
    let protected = |f: &String| {
        ["Cargo.toml", "Cargo.lock", "package-lock.json"].contains(&name(f).as_str())
            || f.ends_with(".rs")
            || (f.starts_with("packages/")
                && f.splitn(3, '/')
                    .nth(2)
                    .is_some_and(|rest| rest.starts_with("contracts/")))
    };
    let low: Vec<&String> = tracked
        .iter()
        .filter(|f| {
            inside(f)
                && protected(f)
                && !["high", "critical"].contains(&classify(f)["rigor"].as_str().unwrap())
        })
        .collect();
    assert!(low.is_empty(), "{low:?}");
    let data: Vec<&String> = tracked
        .iter()
        .filter(|f| {
            inside(f)
                && (f.ends_with(".sql")
                    || f.starts_with("migrations/")
                    || f.contains("/migrations/"))
                && classify(f)["askOwnerFirst"] != json!(true)
        })
        .collect();
    assert!(data.is_empty(), "{data:?}");
}

fn ledger(root: &Path, id: &str, events: &[Value]) {
    let dir = root.join(".fgos/workflow-runs").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    let text: String = events
        .iter()
        .enumerate()
        .map(|(i, e)| format!("{}\n", json!({ "seq": i + 1, "ts": "2026-01-01T00:00:00.000Z", "type": e["type"], "payload": e["payload"] })))
        .collect();
    std::fs::write(dir.join("events.jsonl"), text).unwrap();
}

#[test]
fn continuing_a_closed_case_reads_only_closed_ledgers_and_finds_the_one_of_the_same_guide_request_and_commit(
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let guide = json!({
        "id": "case-fixture", "kind": "guide",
        "milestones": [{ "id": "request-received" }, { "id": "plan-ready" }],
        "activities": [{ "id": "plan", "entry": ["request-received"], "produces": ["plan-ready"], "effects": "none", "unit": { "pattern": "solo" } }],
        "decisions": [], "must": [], "closure": []
    });
    let sha = fgos_workflow::definition::json_sha256(&guide);
    let digest = |text: &str| {
        use sha2::Digest;
        format!(
            "sha256:{}",
            sha2::Sha256::digest(text.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        )
    };
    let case = |id: &str, request: &str, closed: bool| {
        let mut events = vec![
            json!({ "type": "workflow.start", "payload": { "workflowRunId": id, "workflowId": "case-fixture", "workflow": { "id": "case-fixture", "steps": [], "guide": guide } } }),
            json!({ "type": "case.opened", "payload": { "caseId": id, "kind": "guide", "guide": { "id": "case-fixture", "sha256": sha }, "frame": { "dispatches": 8 }, "requestDigest": digest(request), "baseCommit": "c0ffee" } }),
            json!({ "type": "reservation", "payload": { "reservationId": "r-plan", "activity": "plan", "writes": [], "counters": { "dispatches": 1, "mutatingDispatches": 0 } } }),
            json!({ "type": "settle", "payload": { "reservationId": "r-plan", "outcome": "pass", "receipts": [], "achieved": [{ "milestone": "plan-ready", "subjectDigest": "sha256:plan" }], "seatLaunchesUsed": 1, "activity": "plan", "blind": false } }),
        ];
        if closed {
            events.push(json!({ "type": "case.closed", "payload": { "closedAt": "2026-01-01T00:00:00.000Z" } }));
        }
        ledger(root, id, &events);
    };
    std::fs::create_dir_all(root.join(".fgos/workflow-runs/.bindings")).unwrap();
    std::fs::create_dir_all(root.join(".fgos/workflow-runs/stray-directory")).unwrap();
    case("wf-open", "Ship the change", false);
    case("wf-other", "Another request", true);
    assert_eq!(
        inherit_candidates(root),
        ["wf-other"],
        "only a ledger with both marks of a closed case is a candidate"
    );
    assert_eq!(
        find_inherit(root, &guide, "Ship the change", Some("c0ffee")),
        None,
        "no closed case served this request"
    );

    case("wf-served", "Ship the change", true);
    let found = find_inherit(root, &guide, "Ship the change", Some("c0ffee")).unwrap();
    assert_eq!(found["fromCase"], json!("wf-served"));
    assert_eq!(found["milestones"][0]["milestone"], json!("plan-ready"));
    assert_eq!(
        find_inherit(root, &guide, "Ship the change", Some("beef")),
        None,
        "another base commit is not continued"
    );
}

#[test]
fn a_guide_whose_one_read_pass_is_a_plan_check_gets_that_command_and_no_validation() {
    let vector = a_recorded_frame_proposal();
    let mut guide = vector["guide"].clone();
    let activities = guide["activities"].as_array_mut().unwrap();
    activities.retain(|a| a["effects"] == "writes" || a["proof"] == "review-verdict");
    activities.push(json!({
        "id": "check-plan", "operation": "s/check-plan", "proof": "plan-check", "effects": "none",
        "entry": ["request-received"], "produces": ["plan-validated"],
        "unit": { "pattern": "solo", "capability": "advise" }
    }));
    let steps = json!([{ "id": "s", "operations": [
        { "id": "check-plan", "taskSpec": "check-plan", "role": "reviewer" }
    ] }]);
    let table = vector.get("table").map(SliceTable::from_json);
    let ask = SliceProposal {
        manifest: &vector["manifest"],
        plan: vector["plan"].as_str(),
        guide: &guide,
        steps: &steps,
        worktree: vector["worktree"].as_str(),
        branch: vector["branch"].as_str(),
        table: table.as_ref(),
    };
    let catalog = PatternCatalog {
        runner_config: &vector["runnerConfig"],
        shipped: &vector["shipped"],
    };
    let proposal = propose_from_slices(&ask, &catalog, &Recorded(&vector)).unwrap();
    assert_eq!(proposal["ok"], true, "{}", proposal["refusals"]);
    let commands = proposal["commands"].as_array().unwrap();
    let named = |id: &str| commands.iter().find(|c| c["id"] == id);
    assert!(named("validate").is_none(), "{commands:?}");
    let argv: Vec<&str> = named("judge").unwrap()["argv"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let flag = |name: &str| argv[argv.iter().position(|a| *a == name).unwrap() + 1];
    assert!(argv[1].contains("task-spec check-plan"), "{argv:?}");
    assert_eq!(
        (flag("--activity"), flag("--capability"), flag("--pattern")),
        ("check-plan", "advise", "solo")
    );
}

#[test]
fn a_guide_run_by_a_head_role_needs_no_slice_verify_and_prints_none() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/door.mjs"), "").unwrap();
    let table = SliceTable::parse(
        &std::fs::read_to_string(repo_root().join("domains/coding/slice-kinds.yaml")).unwrap(),
        "slice-kinds.yaml",
    )
    .unwrap();
    let ports = OnDisk(FsRepo::new(root));
    let guide = json!({
        "id": "t/deliver", "runner": { "kind": "role", "ref": "lead" },
        "frameDefaults": { "fallbackPerSeat": 1, "deviationsBeforeAsk": 1 },
        "activities": [
            { "id": "build", "effects": "writes", "unit": { "pattern": "reviewed" }, "produces": ["built"] },
            { "id": "read", "effects": "none", "proof": "review-verdict", "unit": { "capability": "review" } }
        ],
        "must": [{ "guard": "verify-receipt", "subject": "built" }]
    });
    let manifest = json!({ "slices": [{ "id": "door", "objective": "Change the door.", "writes": ["src/door.mjs"] }] });
    // The pattern catalog and runner config of the first recorded proposal that was accepted.
    let mut all = vectors();
    let shared = all["shared"].as_array().unwrap().clone();
    let mut recorded = all["vectors"]
        .as_array_mut()
        .unwrap()
        .iter()
        .find(|v| v["fn"] == "proposeFromSlices" && v.to_string().contains("\"ok\":true"))
        .unwrap()
        .clone();
    inflate(&mut recorded, &shared);
    let (runner, shipped) = (
        recorded["runnerConfig"].clone(),
        recorded["shipped"].clone(),
    );
    let propose = |guide: &Value, manifest: &Value| {
        propose_from_slices(
            &SliceProposal {
                manifest,
                plan: None,
                guide,
                steps: &Value::Null,
                worktree: None,
                branch: None,
                table: Some(&table),
            },
            &PatternCatalog {
                runner_config: &runner,
                shipped: &shipped,
            },
            &ports,
        )
        .unwrap()
    };

    let mut with_verify = manifest.clone();
    with_verify["slices"][0]["verify"] = json!("true");
    for manifest in [&manifest, &with_verify] {
        let proposal = propose(&guide, manifest);
        assert_eq!(proposal["ok"], json!(true), "{proposal}");
        assert!(
            !proposal["commands"].to_string().contains("--verify"),
            "{proposal}"
        );
    }
    let mut by_case = guide.clone();
    by_case["runner"] = json!({ "kind": "case", "ref": "t:deliver" });
    let refused = propose(&by_case, &manifest);
    assert_eq!(
        refused["refusals"][0]["code"], "slice-verify-missing",
        "{refused}"
    );

    let mut unnamed = guide.clone();
    unnamed["activities"][1]["unit"] = json!({});
    let refused = propose(&unnamed, &manifest);
    assert_eq!(
        refused["refusals"][0]["code"], "guide-capability-missing",
        "{refused}"
    );

    let single = propose_from_request(
        "change the door",
        &["src/door.mjs".to_string()],
        None,
        Some(&guide),
        None,
        &table,
        &ports,
    )
    .unwrap();
    assert_eq!(single["kind"], "single-run", "{single}");
    assert!(
        !single["commands"].to_string().contains("--verify"),
        "{single}"
    );
}
