#![cfg(feature = "store")]
//! The store: reading the three roots, the index of the search space `rules` over them, the set in force, the graph
//! findings of that index, the check and compile of a whole repository, and the near-duplicate search over the open
//! backlog rows (search space `rows`).

use std::fs;
use std::path::{Path, PathBuf};

use fgos_agent_context_engine::check::{NearestHit, OwnerList, ADVISORY_MIN};
use fgos_agent_context_engine::outside::{hold, set_label, HoldInput, Writer};
use fgos_agent_context_engine::refusal::RefusalCode;
use fgos_agent_context_engine::set::EffectiveSet;
use fgos_agent_context_engine::store::{
    check_repository, compile_repository, nearest_done, nearest_rows, read_corpus, DoneMatches,
    EmbedderChoice, Nearest, RowFile, RowMatches, RuleIndex, StoreHome, ROW_ADVISE_MIN,
};
use fgos_agent_context_engine::when_keys::NoLiveValues;
use tempfile::TempDir;

struct Repo {
    dir: TempDir,
    /// An empty model folder: the real embedder finds no model there.
    models: TempDir,
}

fn owners() -> OwnerList {
    OwnerList(
        ["coding", "packaging-distribution"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
    )
}

fn unit_text(id: &str, owner: &str, scope: &str, extra: &str) -> String {
    format!(
        "---\nid: {id}\nowner: {owner}\nkind: procedure\nmode: append\nscope: {scope}\nspecificity: 10\ntitle: Title of {id}\nlifecycle: live\nvalid_from: 2026-01-01\n{extra}---\n\nBody of {id}.\n"
    )
}

impl Repo {
    fn new() -> Repo {
        Repo {
            dir: TempDir::new().unwrap(),
            models: TempDir::new().unwrap(),
        }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.root().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn core(&self, id: &str, extra: &str) {
        self.write(
            &format!("core/instructions/{id}.md"),
            &unit_text(id, "core", "repo", extra),
        );
    }

    fn domain(&self, domain: &str, id: &str, extra: &str) {
        self.write(
            &format!("domains/{domain}/instructions/{id}.md"),
            &unit_text(id, domain, "domain", extra),
        );
    }

    fn home(&self) -> StoreHome {
        StoreHome {
            project_root: self.root().to_path_buf(),
            outside_root: None,
            model_dir: self.models.path().to_path_buf(),
            embedder: EmbedderChoice::Model,
        }
    }

    /// Every file of the project outside its `.fgos`, where the index views are kept.
    fn tree(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            let mut entries: Vec<_> = fs::read_dir(dir).unwrap().filter_map(Result::ok).collect();
            entries.sort_by_key(|e| e.path());
            for e in entries {
                let p = e.path();
                if e.file_name() == ".fgos" {
                    continue;
                }
                if p.is_dir() {
                    walk(&p, out);
                } else {
                    out.push((p.clone(), fs::read(&p).unwrap()));
                }
            }
        }
        let mut out = Vec::new();
        walk(self.root(), &mut out);
        out
    }
}

fn codes(refusals: &[fgos_agent_context_engine::refusal::Refusal]) -> Vec<RefusalCode> {
    refusals.iter().map(|r| r.code).collect()
}

// --- reading the three roots

#[test]
fn reads_units_from_core_components_and_domains_with_their_sources() {
    let repo = Repo::new();
    repo.core("core-rule", "");
    repo.write(
        "components/packaging-distribution/instructions/verification.md",
        &unit_text("verification", "packaging-distribution", "component", ""),
    );
    repo.domain("coding", "worktree-safety", "when:\n  role: [producer]\n");
    repo.write(
        "core/instructions/nested/deeper-rule.md",
        &unit_text("deeper-rule", "core", "repo", ""),
    );
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    let sources: Vec<&str> = corpus.iter().map(|f| f.source.as_str()).collect();
    assert_eq!(
        sources,
        [
            "core/instructions/core-rule.md",
            "core/instructions/nested/deeper-rule.md",
            "components/packaging-distribution/instructions/verification.md",
            "domains/coding/instructions/worktree-safety.md"
        ]
    );
    assert_eq!(corpus[3].unit.when["role"], ["producer"]);
    assert_eq!(corpus[0].body, "Body of core-rule.");
    assert_eq!(corpus[0].unit.valid_from, "2026-01-01");
}

#[test]
fn missing_or_empty_roots_read_as_no_rules() {
    let repo = Repo::new();
    assert!(read_corpus(repo.root(), &owners()).unwrap().is_empty());
    fs::create_dir_all(repo.root().join("core/instructions")).unwrap();
    fs::create_dir_all(repo.root().join("domains/coding")).unwrap();
    assert!(read_corpus(repo.root(), &owners()).unwrap().is_empty());
}

#[test]
fn a_file_without_readable_frontmatter_is_refused_and_every_bad_file_is_reported_together() {
    let repo = Repo::new();
    repo.write("core/instructions/no-frontmatter.md", "# just text\n");
    repo.write(
        "core/instructions/unterminated.md",
        "---\nid: unterminated\n",
    );
    repo.write(
        "core/instructions/bad-yaml.md",
        "---\nid: [unclosed\n---\nbody\n",
    );
    repo.write(
        "core/instructions/not-a-mapping.md",
        "---\n- a\n- b\n---\nbody\n",
    );
    repo.core("fine-rule", "");
    let refusals = read_corpus(repo.root(), &owners()).unwrap_err();
    assert_eq!(refusals.len(), 4);
    assert!(refusals.iter().all(|r| r.code == RefusalCode::UnitInvalid));
    let mut sources: Vec<&str> = refusals
        .iter()
        .filter_map(|r| r.source.as_deref())
        .collect();
    sources.sort_unstable();
    assert_eq!(
        sources,
        [
            "core/instructions/bad-yaml.md",
            "core/instructions/no-frontmatter.md",
            "core/instructions/not-a-mapping.md",
            "core/instructions/unterminated.md"
        ]
    );
}

#[test]
fn a_component_or_domain_directory_outside_the_authority_model_is_refused() {
    let repo = Repo::new();
    repo.write(
        "components/ghost/instructions/x-rule.md",
        &unit_text("x-rule", "ghost", "component", ""),
    );
    repo.write(
        "domains/phantom/instructions/y-rule.md",
        &unit_text("y-rule", "phantom", "domain", ""),
    );
    let refusals = read_corpus(repo.root(), &owners()).unwrap_err();
    assert_eq!(
        codes(&refusals),
        [RefusalCode::OwnerUnknown, RefusalCode::OwnerUnknown]
    );
    let none = OwnerList(Default::default());
    repo.domain("coding", "z-rule", "");
    assert_eq!(read_corpus(repo.root(), &none).unwrap_err().len(), 3);
}

#[cfg(unix)]
#[test]
fn a_symlink_that_leaves_the_repository_is_refused() {
    let repo = Repo::new();
    let outside = TempDir::new().unwrap();
    fs::write(
        outside.path().join("escaped-rule.md"),
        unit_text("escaped-rule", "core", "repo", ""),
    )
    .unwrap();
    fs::create_dir_all(repo.root().join("core/instructions")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("escaped-rule.md"),
        repo.root().join("core/instructions/escaped-rule.md"),
    )
    .unwrap();
    let refusals = read_corpus(repo.root(), &owners()).unwrap_err();
    assert_eq!(refusals.len(), 1);
    assert!(refusals[0].message.contains("outside the repository"));
}

#[test]
fn only_lower_case_md_files_outside_dot_names_are_read() {
    let repo = Repo::new();
    repo.core("real-rule", "");
    repo.write("core/instructions/notes.txt", "not a rule");
    repo.write("core/instructions/Upper.MD", "not a rule");
    repo.write("core/instructions/.hidden.md", "not a rule");
    repo.write("core/instructions/.git/config.md", "not a rule");
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    assert_eq!(corpus.len(), 1);
}

// --- the index of the space `rules`

fn open(repo: &Repo) -> RuleIndex {
    RuleIndex::open(&repo.home(), false).expect("the index opens")
}

#[test]
fn the_index_is_a_view_under_the_projects_fgos_and_no_note_is_written_into_the_repository() {
    let repo = Repo::new();
    repo.core("core-rule", "");
    repo.domain("coding", "domain-rule", "");
    let before = repo.tree();
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    let index = open(&repo);
    let in_force = index.in_force("2026-11-26", &corpus).unwrap();
    assert_eq!(in_force.ids.len(), 2);
    assert_eq!(repo.tree(), before);
    assert!(repo.root().join(".fgos/runtime").is_dir());
}

#[test]
fn in_force_follows_lifecycle_and_dates_and_accounts_for_every_file() {
    let repo = Repo::new();
    repo.core("live-rule", "");
    repo.write(
        "core/instructions/draft-rule.md",
        &unit_text("draft-rule", "core", "repo", "").replace("lifecycle: live", "lifecycle: draft"),
    );
    repo.write(
        "core/instructions/retracted-rule.md",
        &unit_text("retracted-rule", "core", "repo", "")
            .replace("lifecycle: live", "lifecycle: retracted"),
    );
    repo.write(
        "core/instructions/deprecated-rule.md",
        &unit_text("deprecated-rule", "core", "repo", "")
            .replace("lifecycle: live", "lifecycle: deprecated"),
    );
    repo.write(
        "core/instructions/ending-rule.md",
        &unit_text(
            "ending-rule",
            "core",
            "repo",
            "superseded_by: \"[[live-rule]]\"\nvalid_to: 2027-06-01\n",
        )
        .replace("lifecycle: live", "lifecycle: replaced"),
    );
    repo.write(
        "core/instructions/ended-rule.md",
        &unit_text(
            "ended-rule",
            "core",
            "repo",
            "superseded_by: \"[[live-rule]]\"\nvalid_to: 2026-06-01\n",
        )
        .replace("lifecycle: live", "lifecycle: replaced"),
    );
    repo.write(
        "core/instructions/future-rule.md",
        &unit_text("future-rule", "core", "repo", "")
            .replace("valid_from: 2026-01-01", "valid_from: 2030-01-01"),
    );
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    let in_force = open(&repo).in_force("2026-11-26", &corpus).unwrap();
    let ids: Vec<&str> = in_force.ids.iter().map(String::as_str).collect();
    assert_eq!(ids, ["deprecated-rule", "ending-rule", "live-rule"]);
    assert_eq!(in_force.accounted, corpus.len());
}

#[test]
fn the_index_is_rebuilt_when_a_unit_changes() {
    let repo = Repo::new();
    repo.core("one-rule", "");
    let index = open(&repo);
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    assert_eq!(index.in_force("2026-11-26", &corpus).unwrap().ids.len(), 1);
    repo.write(
        "core/instructions/one-rule.md",
        &unit_text("one-rule", "core", "repo", "")
            .replace("lifecycle: live", "lifecycle: retracted"),
    );
    repo.core("two-rule", "");
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    let ids = index.in_force("2026-11-26", &corpus).unwrap().ids;
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), ["two-rule"]);
}

#[test]
fn graph_findings_of_the_index_become_refusals_with_the_rule_id_of_the_node() {
    let repo = Repo::new();
    repo.core("dangling-rule", "depends_on: [\"[[no-such-rule]]\"]\n");
    repo.core("twin-rule", "");
    repo.domain("coding", "twin-rule", "");
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    let found = open(&repo).validate(&corpus).unwrap();
    let dangling: Vec<_> = found
        .iter()
        .filter(|r| r.code == RefusalCode::DependencyNotInForce)
        .collect();
    assert_eq!(dangling.len(), 1);
    assert_eq!(dangling[0].ids, ["dangling-rule"]);
    assert!(found
        .iter()
        .any(|r| r.code == RefusalCode::IdDuplicate && r.ids == ["twin-rule"]));
}

#[test]
fn a_clean_corpus_gives_the_index_no_finding_and_links_resolve_across_roots_by_file_stem() {
    let repo = Repo::new();
    repo.core("core-law", "");
    repo.domain(
        "coding",
        "domain-rule",
        "depends_on: [\"[[core-law]]\"]\nrelated: [\"[[core-law]]\"]\n",
    );
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    assert_eq!(open(&repo).validate(&corpus).unwrap(), []);
}

// --- the repository check and compile

#[test]
fn a_clean_repository_checks_clean_and_compiles_to_a_set_a_reader_accepts() {
    let repo = Repo::new();
    repo.core("core-rule", "");
    repo.domain(
        "coding",
        "domain-rule",
        "depends_on: [\"[[core-rule]]\"]\nwhen:\n  role: [producer]\n",
    );
    let checked = check_repository(
        &repo.home(),
        "2026-11-26",
        &owners(),
        &NoLiveValues,
        Nearest::Skip,
    )
    .unwrap();
    assert_eq!(checked.refusals, []);
    assert_eq!(checked.in_force.len(), 2);
    let set = compile_repository(&repo.home(), "2026-11-26", &owners(), &NoLiveValues).unwrap();
    let ordered: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ordered, ["core-rule", "domain-rule"]);
    assert_eq!(EffectiveSet::read(&set.to_bytes()).unwrap(), set);
}

#[test]
fn held_outside_units_follow_the_fgos_rules_in_the_compiled_set_and_a_label_naming_no_rule_in_force_refuses_it(
) {
    let repo = Repo::new();
    repo.core("core-rule", "");
    let digest = "a".repeat(64);
    hold(
        repo.root(),
        &HoldInput {
            tool: "exampletool",
            unit: "exampletool",
            text: "# Example\n\nRun it.\n",
            digest: &digest,
            version: None,
            sources: &["AGENTS.md".to_string()],
        },
    )
    .unwrap();
    let clash = serde_json::json!({
        "forDigest": digest, "job": "Opposes core-rule.", "kind": "clash",
        "clashesWith": "core-rule", "when": {}, "load": "off"
    });
    let in_force: std::collections::BTreeSet<String> = ["core-rule".to_string()].into();
    set_label(
        repo.root(),
        "exampletool/exampletool",
        &clash,
        Writer::Agent,
        &in_force,
        &NoLiveValues,
    )
    .unwrap();

    let set = compile_repository(&repo.home(), "2026-11-26", &owners(), &NoLiveValues).unwrap();
    let ordered: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ordered, ["core-rule", "outside:exampletool/exampletool"]);
    assert_eq!(EffectiveSet::read(&set.to_bytes()).unwrap(), set);

    // The clash target leaves the rules in force: the label is refused and nothing compiles.
    repo.write(
        "core/instructions/core-rule.md",
        &unit_text("core-rule", "core", "repo", "")
            .replace("lifecycle: live", "lifecycle: retracted"),
    );
    let err = compile_repository(&repo.home(), "2026-11-26", &owners(), &NoLiveValues).unwrap_err();
    assert_eq!(codes(&err), [RefusalCode::OutsideLabelClashTargetUnknown]);
}

#[test]
fn a_repository_with_conflicting_rules_in_force_is_refused_and_compiles_nothing() {
    let repo = Repo::new();
    repo.core("rule-a", "conflicts_with: [\"[[rule-b]]\"]\n");
    repo.core("rule-b", "");
    let refusals = check_repository(
        &repo.home(),
        "2026-11-26",
        &owners(),
        &NoLiveValues,
        Nearest::Skip,
    )
    .unwrap()
    .refusals;
    assert_eq!(codes(&refusals), [RefusalCode::ConflictInForce]);
    let err = compile_repository(&repo.home(), "2026-11-26", &owners(), &NoLiveValues).unwrap_err();
    assert_eq!(codes(&err), [RefusalCode::ConflictInForce]);
}

#[test]
fn a_dangling_link_is_one_refusal_even_though_the_unit_check_and_the_index_both_see_it() {
    let repo = Repo::new();
    repo.core("dangling-rule", "depends_on: [\"[[no-such-rule]]\"]\n");
    let refusals = check_repository(
        &repo.home(),
        "2026-11-26",
        &owners(),
        &NoLiveValues,
        Nearest::Skip,
    )
    .unwrap()
    .refusals;
    assert_eq!(codes(&refusals), [RefusalCode::DependencyNotInForce]);
}

#[test]
fn an_unreadable_unit_stops_the_check_before_the_index() {
    let repo = Repo::new();
    repo.write("core/instructions/broken.md", "no frontmatter");
    let refusals = check_repository(
        &repo.home(),
        "2026-11-26",
        &owners(),
        &NoLiveValues,
        Nearest::Skip,
    )
    .unwrap_err();
    assert_eq!(codes(&refusals), [RefusalCode::UnitInvalid]);
    assert!(!repo.root().join(".fgos").exists());
}

#[test]
fn a_replaced_rule_inside_its_window_stays_in_the_set_and_one_outside_it_leaves() {
    let repo = Repo::new();
    repo.core("new-rule", "");
    repo.write(
        "core/instructions/old-rule.md",
        &unit_text(
            "old-rule",
            "core",
            "repo",
            "superseded_by: \"[[new-rule]]\"\nvalid_to: 2027-06-01\n",
        )
        .replace("lifecycle: live", "lifecycle: replaced"),
    );
    let inside = compile_repository(&repo.home(), "2026-11-26", &owners(), &NoLiveValues).unwrap();
    assert_eq!(inside.rules.len(), 2);
    let outside = compile_repository(&repo.home(), "2028-01-01", &owners(), &NoLiveValues).unwrap();
    assert_eq!(
        outside
            .rules
            .iter()
            .map(|r| r.id.as_str())
            .collect::<Vec<_>>(),
        ["new-rule"]
    );
}

#[test]
fn a_long_list_of_rules_in_force_is_never_cut() {
    let repo = Repo::new();
    for n in 0..45 {
        repo.core(&format!("bulk-rule-{n}"), "");
    }
    let corpus = read_corpus(repo.root(), &owners()).unwrap();
    let in_force = open(&repo).in_force("2026-11-26", &corpus).unwrap();
    assert_eq!(in_force.ids.len(), 45);
    assert_eq!(in_force.accounted, 45);
}

// --- the nearest-rule search

fn fake(repo: &Repo) -> StoreHome {
    StoreHome {
        embedder: EmbedderChoice::Fake,
        ..repo.home()
    }
}

fn unit_with_body(id: &str, body: &str, extra: &str) -> String {
    unit_text(id, "core", "repo", extra).replace(&format!("Body of {id}."), body)
}

const PIN: &str = "Never pin a provider, model, executor, or tier in a plan; dispatch resolves them when the unit runs.";
/// The same sentence under another id: the deterministic embedder scores it as a restatement.
const PIN_RESTATED: &str = PIN;
/// Two words changed: the deterministic embedder scores it between the advisory floor and the threshold.
const PIN_CLOSE: &str = "Never pin a provider, model, executor, or tier in a plan; dispatch resolves them when each unit runs.";
const UNRELATED: &str =
    "Write the changelog line before you open the pull request and keep it short.";

fn pin_repo(second_body: &str, second_extra: &str) -> Repo {
    let repo = Repo::new();
    repo.write(
        "core/instructions/pin-rule.md",
        &unit_with_body("pin-rule", PIN, ""),
    );
    repo.write(
        "core/instructions/new-rule.md",
        &unit_with_body("new-rule", second_body, second_extra),
    );
    repo
}

fn nearest_check(repo: &Repo, scope: Nearest) -> fgos_agent_context_engine::store::Checked {
    check_repository(&fake(repo), "2026-11-26", &owners(), &NoLiveValues, scope).unwrap()
}

fn new_unit() -> Vec<String> {
    vec!["core/instructions/new-rule.md".to_string()]
}

#[test]
fn a_restated_rule_is_refused_naming_the_rule_the_nearest_rule_and_its_score() {
    let repo = pin_repo(PIN_RESTATED, "");
    let checked = nearest_check(&repo, Nearest::Units(&new_unit()));
    assert_eq!(codes(&checked.refusals), [RefusalCode::NearDuplicate]);
    let r = &checked.refusals[0];
    assert_eq!(r.ids, ["new-rule", "pin-rule"]);
    assert!(r.message.contains("0.9"), "{}", r.message);
    assert!(r.message.contains("related"), "{}", r.message);
}

#[test]
fn a_declared_relation_to_the_nearest_rule_lets_the_restatement_through() {
    let repo = pin_repo(PIN_RESTATED, "related: [\"[[pin-rule]]\"]\n");
    let checked = nearest_check(&repo, Nearest::Units(&new_unit()));
    assert_eq!(checked.refusals, []);
}

#[test]
fn a_distinct_rule_passes_with_no_candidate() {
    let repo = pin_repo(UNRELATED, "");
    let checked = nearest_check(&repo, Nearest::Units(&new_unit()));
    assert_eq!(checked.refusals, []);
    assert_eq!(checked.advisories, []);
}

#[test]
fn a_rule_close_but_under_the_threshold_is_a_printed_candidate_and_not_a_refusal() {
    let repo = pin_repo(PIN_CLOSE, "");
    let checked = nearest_check(&repo, Nearest::Units(&new_unit()));
    assert_eq!(checked.refusals, []);
    assert_eq!(checked.advisories.len(), 1, "{:?}", checked.advisories);
    let a = &checked.advisories[0];
    assert_eq!(
        (a.id.as_str(), a.nearest.as_str()),
        ("new-rule", "pin-rule")
    );
    assert!((0.84..0.93).contains(&a.score), "{}", a.score);
}

#[test]
fn the_named_units_are_searched_and_the_build_searches_them_all() {
    let repo = pin_repo(PIN_RESTATED, "");
    let named = nearest_check(
        &repo,
        Nearest::Units(&["core/instructions/pin-rule.md".to_string()]),
    );
    // pin-rule is the original of the pair, yet it is near new-rule too: the check is symmetric in what it finds,
    // and only the named unit is judged.
    assert_eq!(
        named
            .refusals
            .iter()
            .flat_map(|r| r.source.clone())
            .collect::<Vec<_>>(),
        ["core/instructions/pin-rule.md"]
    );
    let all = nearest_check(&repo, Nearest::All);
    assert_eq!(all.refusals.len(), 2, "{:?}", all.refusals);
    let skipped = nearest_check(&repo, Nearest::Skip);
    assert_eq!(skipped.refusals, []);
}

#[test]
fn a_path_that_is_not_a_unit_of_the_roots_is_refused() {
    let repo = pin_repo(UNRELATED, "");
    let checked = nearest_check(&repo, Nearest::Units(&["README.md".to_string()]));
    assert_eq!(codes(&checked.refusals), [RefusalCode::UnitInvalid]);
    assert_eq!(checked.refusals[0].source.as_deref(), Some("README.md"));
}

#[test]
fn without_the_embedding_model_the_search_is_refused_by_name_never_skipped() {
    let repo = pin_repo(UNRELATED, "");
    // The real embedder over an empty model folder: the model is missing.
    let paths = repo.home();
    let refusals = check_repository(
        &paths,
        "2026-11-26",
        &owners(),
        &NoLiveValues,
        Nearest::Units(&new_unit()),
    )
    .unwrap()
    .refusals;
    assert_eq!(codes(&refusals), [RefusalCode::SearchUnavailable]);
    assert!(
        refusals[0].message.contains("semantic-search-model-fetch"),
        "{}",
        refusals[0].message
    );
    // The structural check and the compile need no model.
    let skipped = check_repository(
        &paths,
        "2026-11-26",
        &owners(),
        &NoLiveValues,
        Nearest::Skip,
    )
    .unwrap();
    assert_eq!(skipped.refusals, []);
}

// --- the backlog-row near-duplicate search

fn row_text(id: &str, status: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: Row {id}\nstatus: {status}\npriority: P2\narea: platform\ncreated: 2026-11-30\n---\n\n{body}\n"
    )
}

/// The open rows among `rows` as the search reads them; no row file is written into the project tree.
fn row_repo(rows: &[(&str, &str, &str)]) -> (Repo, Vec<RowFile>) {
    let repo = Repo::new();
    let open = rows
        .iter()
        .filter(|(_, status, _)| !matches!(*status, "done" | "dropped"))
        .map(|(id, status, body)| RowFile {
            id: id.to_string(),
            path: format!("plans/backlog/{id}.md"),
            text: row_text(id, status, body).into_bytes(),
        })
        .collect();
    (repo, open)
}

fn row_home(repo: &Repo, embedder: EmbedderChoice) -> StoreHome {
    StoreHome {
        embedder,
        ..repo.home()
    }
}

/// The threshold a search space declares, read from the declaration file itself.
fn declared_threshold(space: &str) -> f32 {
    fgos_semantic_search::SpaceId::parse(space)
        .unwrap()
        .space()
        .threshold
        .as_ref()
        .unwrap()
        .value
}

#[test]
fn a_near_open_row_is_returned_first_and_a_closed_row_never() {
    // A longer shared body keeps the id and title from pulling the deterministic embedder below 0.956.
    let shared = format!("{PIN}\n\n{PIN}\n\n{PIN}");
    let (repo, open) = row_repo(&[
        ("P1", "proposed", &shared),
        ("P2", "proposed", UNRELATED),
        ("P3", "done", &shared),
        ("P4", "dropped", &shared),
        ("P5", "proposed", &shared),
    ]);
    let paths = row_home(&repo, EmbedderChoice::Fake);
    let others: Vec<RowFile> = open.into_iter().filter(|r| r.id != "P5").collect();
    let candidate = row_text("P5", "proposed", &shared);
    let near = nearest_rows(&paths, "plans/backlog/P5.md", candidate.as_bytes(), &others).unwrap();
    assert!(
        !repo.root().join("plans").exists(),
        "the search writes nothing into the project tree"
    );
    assert_eq!((near.refuse_min, ROW_ADVISE_MIN), (0.956, 0.91));
    let hits = &near.hits;
    assert_eq!(hits[0].id, "P1");
    assert!(hits[0].score >= near.refuse_min, "{}", hits[0].score);
    assert_eq!(near.duplicate().map(|hit| hit.id.as_str()), Some("P1"));
    assert!(hits
        .iter()
        .all(|h| h.id != "P3" && h.id != "P4" && h.id != "P5"));
}

#[test]
fn a_row_given_only_as_text_is_found_and_a_row_dropped_from_the_list_is_not() {
    let (repo, open) = row_repo(&[("OPEN", "proposed", PIN_CLOSE), ("GONE", "proposed", PIN)]);
    let paths = row_home(&repo, EmbedderChoice::Fake);
    let candidate = row_text("CAND", "proposed", PIN);
    let both = nearest_rows(&paths, "plans/backlog/CAND.md", candidate.as_bytes(), &open)
        .unwrap()
        .hits;
    assert!(both.iter().any(|h| h.id == "GONE"), "{both:?}");
    let only_open: Vec<RowFile> = open.into_iter().filter(|r| r.id == "OPEN").collect();
    let hits = nearest_rows(
        &paths,
        "plans/backlog/CAND.md",
        candidate.as_bytes(),
        &only_open,
    )
    .unwrap()
    .hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].id, "OPEN");
    assert!(hits[0].score >= ADVISORY_MIN, "{}", hits[0].score);
}

/// The owning proof that the row search judges with the threshold of the space `rows`, never with the one of the
/// space `rules`. The declaration file is compiled in, so the rule is proven in two halves at the seam this crate
/// owns: the real search hands back the threshold of the `rows` declaration (today 0.956 against `rules`'s 0.93),
/// and the decision reads that field alone, shown with a real score that lies between a lower rows value and the
/// rules value as well as a score above `rules` that a higher rows threshold lets pass.
#[test]
fn rows_apply_their_own_threshold_not_the_rules_one() {
    let (repo, open) = row_repo(&[("OPEN", "proposed", PIN_CLOSE)]);
    let candidate = row_text("CAND", "proposed", PIN);
    let near = nearest_rows(
        &row_home(&repo, EmbedderChoice::Fake),
        "plans/backlog/CAND.md",
        candidate.as_bytes(),
        &open,
    )
    .unwrap();
    // The threshold handed back is the one of the rows declaration, and no rule profile exists in this project
    // to borrow another from.
    assert_eq!(near.refuse_min, declared_threshold("rows"));
    assert!(!repo.root().join("packages").exists());

    let rules_min = declared_threshold("rules");
    let score = near.hits[0].score;
    assert!((ADVISORY_MIN..rules_min).contains(&score), "{score}");
    let judged_at = |refuse_min: f32| RowMatches {
        hits: near.hits.clone(),
        refuse_min,
    };
    // A rows threshold under the score refuses the row although the rules threshold would let it pass ...
    let rows_lower = judged_at(ADVISORY_MIN);
    assert_eq!(rows_lower.duplicate().map(|h| h.id.as_str()), Some("OPEN"));
    assert_eq!(judged_at(rules_min).duplicate(), None);
    // ... and a rows threshold above a score the rules threshold would refuse lets that row pass.
    let restated = RowMatches {
        hits: vec![NearestHit {
            id: "OPEN".into(),
            score: rules_min + 0.01,
        }],
        refuse_min: rules_min + 0.02,
    };
    assert_eq!(restated.duplicate(), None);
}

#[test]
fn row_advice_takes_at_most_three_best_hits_from_floor_up_to_but_excluding_refuse_min() {
    let refuse_min = 0.956;
    let matches = RowMatches {
        hits: vec![
            NearestHit {
                id: "AT-REFUSE".into(),
                score: refuse_min,
            },
            NearestHit {
                id: "BAND-2".into(),
                score: 0.940,
            },
            NearestHit {
                id: "BAND-1".into(),
                score: 0.955,
            },
            NearestHit {
                id: "BAND-4".into(),
                score: 0.915,
            },
            NearestHit {
                id: "BAND-3".into(),
                score: 0.925,
            },
            NearestHit {
                id: "AT-FLOOR".into(),
                score: ROW_ADVISE_MIN,
            },
            NearestHit {
                id: "BELOW-FLOOR".into(),
                score: ROW_ADVISE_MIN - 0.001,
            },
        ],
        refuse_min,
    };
    assert_eq!(
        matches.duplicate().map(|hit| hit.id.as_str()),
        Some("AT-REFUSE")
    );
    let ids: Vec<&str> = matches
        .advice()
        .into_iter()
        .map(|hit| hit.id.as_str())
        .collect();
    assert_eq!(ids, ["BAND-1", "BAND-2", "BAND-3"]);

    // With fewer than three hits above it, the hit exactly at the floor is kept and the one below it is dropped.
    let boundary = RowMatches {
        hits: vec![
            NearestHit {
                id: "AT-REFUSE".into(),
                score: refuse_min,
            },
            NearestHit {
                id: "AT-FLOOR".into(),
                score: ROW_ADVISE_MIN,
            },
            NearestHit {
                id: "BELOW-FLOOR".into(),
                score: ROW_ADVISE_MIN - 0.001,
            },
        ],
        refuse_min,
    };
    let boundary_ids: Vec<&str> = boundary
        .advice()
        .into_iter()
        .map(|hit| hit.id.as_str())
        .collect();
    assert_eq!(boundary_ids, ["AT-FLOOR"]);
}

/// The owning proof of the space `rows-closed`: a closed row or a plan file the caller hands in under `done/` is found
/// for a new row with the threshold of its own declaration, never the one of `rows`, from an index that is not the
/// index of the open rows, and the advice takes at most three best hits from the floor up.
#[test]
fn the_closed_row_search_advises_from_its_own_floor_over_its_own_index() {
    let shared = format!("{PIN}\n\n{PIN}\n\n{PIN}");
    let (repo, open) = row_repo(&[("OPEN", "proposed", UNRELATED)]);
    let done = |id: &str, body: &str| RowFile {
        id: id.to_string(),
        path: format!("done/{id}.md"),
        text: row_text(id, "done", body).into_bytes(),
    };
    let closed = vec![
        done("DONE-NEAR", &shared),
        done("PLAN-NEAR", &shared),
        done("DONE-FAR", UNRELATED),
    ];
    let home = row_home(&repo, EmbedderChoice::Fake);
    let candidate = row_text("CAND", "proposed", &shared);
    // The open-row index comes first, so a second index of the same project would show as a second folder.
    nearest_rows(&home, "plans/backlog/CAND.md", candidate.as_bytes(), &open).unwrap();
    let found = nearest_done(
        &home,
        "plans/backlog/CAND.md",
        candidate.as_bytes(),
        &closed,
    )
    .unwrap();
    assert_eq!(found.advice_min, declared_threshold("rows-closed"));
    assert_ne!(found.advice_min, declared_threshold("rows"));
    let ids: Vec<&str> = found.advice().iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids.len(), 2, "{:?}", found.hits);
    assert!(
        ids.contains(&"DONE-NEAR") && ids.contains(&"PLAN-NEAR"),
        "{ids:?}"
    );
    assert!(found.hits.iter().all(|h| h.id != "OPEN" && h.id != "CAND"));
    // The two corpora do not leak into each other: asked again, the open-row search still never names a closed row.
    let again = nearest_rows(&home, "plans/backlog/CAND.md", candidate.as_bytes(), &open).unwrap();
    assert!(
        again.hits.iter().all(|h| h.id == "OPEN"),
        "{:?}",
        again.hits
    );

    let at = |id: &str, score: f32| NearestHit {
        id: id.into(),
        score,
    };
    let matches = DoneMatches {
        hits: vec![
            at("B2", 0.94),
            at("BELOW", 0.929),
            at("B4", 0.931),
            at("B1", 0.97),
            at("B3", 0.935),
            at("AT-FLOOR", 0.93),
        ],
        advice_min: 0.93,
    };
    let top: Vec<&str> = matches.advice().iter().map(|h| h.id.as_str()).collect();
    assert_eq!(top, ["B1", "B2", "B3"]);
    let few = DoneMatches {
        hits: vec![at("AT-FLOOR", 0.93), at("BELOW", 0.929)],
        advice_min: 0.93,
    };
    let kept: Vec<&str> = few.advice().iter().map(|h| h.id.as_str()).collect();
    assert_eq!(kept, ["AT-FLOOR"]);
}

#[test]
fn without_the_embedding_model_the_row_search_is_unavailable_with_its_reason() {
    let (repo, open) = row_repo(&[("P1", "proposed", PIN), ("P2", "proposed", PIN)]);
    let paths = row_home(&repo, EmbedderChoice::Model);
    let candidate = row_text("P2", "proposed", PIN);
    let err = nearest_rows(
        &paths,
        "plans/backlog/P2.md",
        candidate.as_bytes(),
        &open[..1],
    )
    .unwrap_err();
    assert!(err.0.contains("embedding model"), "{}", err.0);
}

/// A verbatim copy of an open row is the plainest duplicate there is, and no other test hands the search the very
/// bytes of an open row under a new path (on 2026-12-15 such a copy of a real row was recorded). Each call goes
/// through the search's own wait: the first builds the index from nothing, the second finds it built for other
/// files and must not answer before the new copy is indexed.
#[test]
fn a_verbatim_copy_of_an_open_row_is_refused_on_a_new_index_and_on_one_built_before() {
    let (repo, open) = row_repo(&[
        ("P1", "proposed", PIN),
        ("P2", "proposed", UNRELATED),
        (
            "P3",
            "proposed",
            "Render the board log with local wall-clock stamps.",
        ),
    ]);
    let home = row_home(&repo, EmbedderChoice::Fake);
    for (copy_path, original) in [
        ("plans/backlog/COPY-A.md", &open[0]),
        ("plans/backlog/COPY-B.md", &open[2]),
    ] {
        let near = nearest_rows(&home, copy_path, &original.text, &open).unwrap();
        let refused = near.duplicate().expect("a verbatim copy is a duplicate");
        assert_eq!(refused.id, original.id, "{:?}", near.hits);
        assert!(refused.score > 0.99, "{}", refused.score);
    }
}
