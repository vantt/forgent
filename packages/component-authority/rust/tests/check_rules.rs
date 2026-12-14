//! The layering rules and the three runs of the check, over small models and trees held in memory: what each
//! rule kind flags and lets through, how a file reads as a value, model coverage, exceptions that change
//! nothing, and how `--all`, `--diff` and `--plan` report. The wiring over git and the binary is proven in
//! `apps/fgos/tests/authority_check.rs`.

use fgos_component_authority::check::{
    check_all, check_diff, check_model_coverage, check_plan, exceptions_changing_nothing,
    layering_value_for_file, order_downward, owner_of, BacklogRows, Basis, Change, DiffInput,
    MemTree, Owner, PlanRow, RuleError, Side, Status,
};
use fgos_component_authority::{Component, Contract, Layering, Model};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn layering(id: &str, values: &[&str], rules: &[&str], source: &str) -> Layering {
    serde_json::from_value(json!({
        "id": id,
        "aliases": [],
        "questions": [],
        "meaning": "m",
        "granularity": "g",
        "distinctFrom": "d",
        "values": values.iter().map(|v| json!({"name": v, "meaning": "m"})).collect::<Vec<_>>(),
        "rules": rules,
        "source": source,
    }))
    .unwrap()
}

fn component(id: &str, paths: &[&str], values: Value, exceptions: Value) -> Component {
    let mut row = json!({
        "id": id,
        "canonical": id,
        "aliases": [],
        "meaning": "m",
        "summary": "s",
        "paths": paths,
        "exceptions": exceptions,
        "owns": [],
        "mustNotOwn": [],
        "spec": "docs/spec.md",
        "status": "live",
    });
    for (key, value) in values.as_object().unwrap() {
        row[key] = value.clone();
    }
    serde_json::from_value(row).unwrap()
}

fn port(id: &str, provider: &str, path: &str, implementers: &[&str]) -> Contract {
    serde_json::from_value(json!({
        "id": id,
        "canonical": id,
        "aliases": [],
        "meaning": "m",
        "provider": provider,
        "consumers": [],
        "port": {"kind": "driven", "implementers": implementers},
        "path": path,
        "evidence": [],
        "status": "live",
    }))
    .unwrap()
}

fn model(layerings: Vec<Layering>, components: Vec<Component>, contracts: Vec<Contract>) -> Model {
    let layers = serde_json::from_value(json!({
        "layerings": layerings,
        "domains": ["coding", "marketing"],
        "coverage": {"roots": ["src/", "domains/"], "ignore": []},
    }))
    .unwrap();
    Model {
        layers,
        components,
        contracts,
        doors: Vec::new(),
    }
}

fn edge(from: &str, to: &str) -> fgos_component_authority::check::Edge {
    fgos_component_authority::check::Edge::new(from, to)
}

fn edges(pairs: &[(&str, &str)]) -> Vec<fgos_component_authority::check::Edge> {
    pairs.iter().map(|(f, t)| edge(f, t)).collect()
}

fn messages(violations: &[fgos_component_authority::check::Violation]) -> Vec<String> {
    violations.iter().map(ToString::to_string).collect()
}

fn hexagon() -> Layering {
    layering(
        "hexagon",
        &["entry", "infra", "use-case", "domain", "kernel"],
        &["order-downward", "port-wiring"],
        "declared",
    )
}

fn stack() -> Layering {
    layering(
        "stack",
        &["T3-event", "T2-workspace", "T1-identity", "T0-native"],
        &["order-downward"],
        "declared",
    )
}

fn domain_scope() -> Layering {
    layering(
        "domain-scope",
        &["core", "domain"],
        &["isolation"],
        "fromPaths",
    )
}

/// The rules judged through the basis a model gives: value from the layering of the file's owner, the owner's
/// id for ports.
fn judged(
    m: &Model,
    layering: &Layering,
    pairs: &[(&str, &str)],
) -> Result<Vec<fgos_component_authority::check::Violation>, RuleError> {
    fgos_component_authority::check::Judge::new(m).violations(layering, &edges(pairs))
}

#[test]
fn order_downward_catches_an_upward_edge_and_accepts_same_value_and_downward_edges() {
    let l = stack();
    let values = [
        ("a.mjs", "T1-identity"),
        ("b.mjs", "T2-workspace"),
        ("c.mjs", "T0-native"),
        ("d.mjs", "T1-identity"),
    ];
    let value_of = |f: &str| {
        values
            .iter()
            .find(|(file, _)| *file == f)
            .map(|(_, v)| (*v).to_owned())
    };
    let component_of = |_: &str| None;
    let basis = Basis {
        value_of: &value_of,
        component_of: &component_of,
        ports: &[],
    };
    assert_eq!(
        messages(&order_downward(&l, &edges(&[("a.mjs", "b.mjs")]), &basis).unwrap()),
        ["[stack/order-downward] a.mjs (T1-identity) -> b.mjs (T2-workspace)"]
    );
    assert!(order_downward(
        &l,
        &edges(&[("b.mjs", "a.mjs"), ("a.mjs", "c.mjs"), ("a.mjs", "d.mjs")]),
        &basis
    )
    .unwrap()
    .is_empty());
}

#[test]
fn order_downward_lets_an_inner_implementer_of_a_port_call_back_up_to_the_file_that_declares_it() {
    let m = model(
        vec![hexagon()],
        vec![
            component(
                "core",
                &["src/core/"],
                json!({"hexagon": "use-case"}),
                json!([]),
            ),
            component(
                "adapter",
                &["src/adapter/"],
                json!({"hexagon": "domain"}),
                json!([]),
            ),
        ],
        vec![port("p", "core", "src/core/port.mjs", &["adapter"])],
    );
    let order = |pairs: &[(&str, &str)]| {
        let l = &m.layers.layerings[0];
        let judge = fgos_component_authority::check::Judge::new(&m);
        let value_of = |f: &str| judge.value(l, f);
        let component_of = |f: &str| judge.component(f).map(|c| c.id.clone());
        let basis = Basis {
            value_of: &value_of,
            component_of: &component_of,
            ports: &m.contracts,
        };
        order_downward(l, &edges(pairs), &basis).unwrap()
    };
    assert!(order(&[("src/adapter/impl.mjs", "src/core/port.mjs")]).is_empty());
    assert_eq!(
        messages(&order(&[("src/adapter/impl.mjs", "src/core/other.mjs")])),
        ["[hexagon/order-downward] src/adapter/impl.mjs (domain) -> src/core/other.mjs (use-case)"]
    );
}

#[test]
fn a_port_path_with_a_glob_covers_the_files_it_matches_and_a_directory_path_its_prefix() {
    let m = model(
        vec![hexagon()],
        vec![
            component(
                "core",
                &["src/core/"],
                json!({"hexagon": "use-case"}),
                json!([]),
            ),
            component(
                "adapter",
                &["src/adapter/"],
                json!({"hexagon": "infra"}),
                json!([]),
            ),
        ],
        vec![
            port("glob", "core", "src/core/ports/*.mjs", &["adapter"]),
            port("deep", "core", "src/core/**/contract.mjs", &["adapter"]),
            port("dir", "core", "src/core/shared/", &["adapter"]),
        ],
    );
    let l = &m.layers.layerings[0];
    let infra_to = |to: &str| {
        judged(&m, l, &[("src/adapter/x.mjs", to)])
            .unwrap()
            .iter()
            .filter(|v| v.rule == "port-wiring")
            .count()
    };
    assert_eq!(infra_to("src/core/ports/a.mjs"), 0);
    assert_eq!(
        infra_to("src/core/ports/nested/a.mjs"),
        1,
        "`*` stays in one segment"
    );
    assert_eq!(
        infra_to("src/core/x/y/contract.mjs"),
        0,
        "`**` crosses segments"
    );
    assert_eq!(infra_to("src/core/shared/deep/a.mjs"), 0);
    assert_eq!(infra_to("src/core/other.mjs"), 1);
}

#[test]
fn a_file_with_no_value_is_transparent_so_an_edge_through_it_reaches_the_valued_files_behind_it() {
    let m = model(
        vec![stack()],
        vec![
            component(
                "low",
                &["src/low/"],
                json!({"stack": "T0-native"}),
                json!([]),
            ),
            component(
                "high",
                &["src/high/"],
                json!({"stack": "T3-event"}),
                json!([]),
            ),
        ],
        vec![],
    );
    let l = &m.layers.layerings[0];
    let found = judged(
        &m,
        l,
        &[
            ("src/low/a.mjs", "scripts/relay.mjs"),
            ("scripts/relay.mjs", "src/high/b.mjs"),
            ("scripts/untracked.mjs", "src/high/b.mjs"),
        ],
    )
    .unwrap();
    assert_eq!(
        messages(&found),
        ["[stack/order-downward] src/low/a.mjs (T0-native) -> src/high/b.mjs (T3-event)"]
    );
}

#[test]
fn a_value_the_layering_does_not_list_cannot_be_judged_and_is_named() {
    let m = model(
        vec![stack()],
        vec![
            component(
                "low",
                &["src/low/"],
                json!({"stack": "T0-native"}),
                json!([]),
            ),
            component(
                "odd",
                &["src/odd/"],
                json!({"stack": "T9-unlisted"}),
                json!([]),
            ),
        ],
        vec![],
    );
    let error = judged(
        &m,
        &m.layers.layerings[0],
        &[("src/low/a.mjs", "src/odd/b.mjs")],
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "src/odd/b.mjs: stack value \"T9-unlisted\" is not in the model"
    );
}

#[test]
fn isolation_catches_core_to_domain_and_cross_domain_edges_and_accepts_same_domain_and_domain_to_core(
) {
    let m = model(vec![domain_scope()], vec![], vec![]);
    let found = judged(
        &m,
        &m.layers.layerings[0],
        &[
            ("src/runner/loop.mjs", "domains/coding/workflow.yaml"),
            ("domains/marketing/a.mjs", "domains/coding/b.mjs"),
            ("domains/coding/a.mjs", "domains/coding/b.mjs"),
            ("domains/coding/a.mjs", "src/state/store.mjs"),
            ("src/runner/loop.mjs", "src/state/store.mjs"),
        ],
    )
    .unwrap();
    assert_eq!(
        messages(&found),
        [
            "[domain-scope/isolation] src/runner/loop.mjs (core) -> domains/coding/workflow.yaml (domain:coding)",
            "[domain-scope/isolation] domains/marketing/a.mjs (domain:marketing) -> domains/coding/b.mjs (domain:coding)",
        ]
    );
}

#[test]
fn port_wiring_lets_infra_reach_use_case_only_through_the_port_it_implements_and_leaves_inward_reach_to_order_downward(
) {
    let m = model(
        vec![hexagon()],
        vec![
            component(
                "surface",
                &["src/cli/"],
                json!({"hexagon": "entry"}),
                json!([]),
            ),
            component(
                "app",
                &["src/app/"],
                json!({"hexagon": "use-case"}),
                json!([]),
            ),
            component(
                "core",
                &["src/core/"],
                json!({"hexagon": "domain"}),
                json!([]),
            ),
            component(
                "adapter",
                &["src/adapter/"],
                json!({"hexagon": "infra"}),
                json!([]),
            ),
            component(
                "other-adapter",
                &["src/other/"],
                json!({"hexagon": "infra"}),
                json!([]),
            ),
        ],
        vec![port("driven", "app", "src/app/port.mjs", &["adapter"])],
    );
    let l = &m.layers.layerings[0];
    let found = judged(
        &m,
        l,
        &[
            ("src/app/run.mjs", "src/adapter/fs.mjs"),
            ("src/core/rule.mjs", "src/adapter/fs.mjs"),
            ("src/other/fs.mjs", "src/app/port.mjs"),
            ("src/adapter/fs.mjs", "src/app/run.mjs"),
            ("src/adapter/fs.mjs", "src/app/port.mjs"),
            ("src/adapter/fs.mjs", "src/core/rule.mjs"),
            ("src/cli/main.mjs", "src/adapter/fs.mjs"),
            ("src/cli/main.mjs", "src/app/port.mjs"),
            ("src/adapter/fs.mjs", "src/other/fs.mjs"),
            ("src/adapter/fs.mjs", "src/cli/main.mjs"),
        ],
    )
    .unwrap();
    // Inner code reaching an adapter, and an adapter reaching entry, is order-downward's alone; port-wiring
    // names only an adapter reaching use-case through no port it implements, so no edge counts twice.
    assert_eq!(
        messages(&found),
        [
            "[hexagon/order-downward] src/app/run.mjs (use-case) -> src/adapter/fs.mjs (infra)",
            "[hexagon/order-downward] src/core/rule.mjs (domain) -> src/adapter/fs.mjs (infra)",
            "[hexagon/order-downward] src/adapter/fs.mjs (infra) -> src/cli/main.mjs (entry)",
            "[hexagon/port-wiring] src/other/fs.mjs (infra) -> src/app/port.mjs (use-case)",
            "[hexagon/port-wiring] src/adapter/fs.mjs (infra) -> src/app/run.mjs (use-case)",
        ]
    );
}

#[test]
fn a_file_row_in_exceptions_beats_its_directory_and_an_exception_giving_the_same_value_is_reported()
{
    let stack_comp = |exceptions: Value| {
        vec![
            component(
                "delivery",
                &["src/state/"],
                json!({"stack": "T3-event"}),
                json!([]),
            ),
            component(
                "workflow",
                &["src/workflow/"],
                json!({"stack": "T1-identity"}),
                exceptions,
            ),
        ]
    };
    let with_exception = model(
        vec![stack()],
        stack_comp(json!([{
            "path": "src/workflow/to-state.mjs",
            "stack": "T3-event",
            "reason": "a named port that reads the Work store",
        }])),
        vec![],
    );
    let l = &with_exception.layers.layerings[0];
    assert!(judged(
        &with_exception,
        l,
        &[("src/workflow/to-state.mjs", "src/state/store.mjs")]
    )
    .unwrap()
    .is_empty());
    assert_eq!(
        judged(
            &with_exception,
            l,
            &[("src/workflow/clean.mjs", "src/state/store.mjs")]
        )
        .unwrap()
        .len(),
        1
    );
    assert!(exceptions_changing_nothing(l, &with_exception.components).is_empty());

    let no_change = model(
        vec![stack()],
        stack_comp(json!([{
            "path": "src/workflow/x.mjs",
            "stack": "T1-identity",
            "reason": "same as its component",
        }])),
        vec![],
    );
    assert_eq!(
        exceptions_changing_nothing(&no_change.layers.layerings[0], &no_change.components),
        ["[stack] src/workflow/x.mjs: its component already gives T1-identity, drop it from exceptions"]
    );
}

#[test]
fn the_longest_path_owns_a_file_and_a_layering_from_paths_reads_the_path_alone() {
    let comps = [
        component("wide", &["src/"], json!({"hexagon": "kernel"}), json!([])),
        component(
            "narrow",
            &["src/a/", "src/b/one.mjs"],
            json!({"hexagon": "infra"}),
            json!([]),
        ),
    ];
    let owner = |file: &str| match owner_of(file, &comps) {
        Owner::One(c) => Some(c.id.clone()),
        _ => None,
    };
    assert_eq!(owner("src/a/x.mjs").as_deref(), Some("narrow"));
    assert_eq!(owner("src/b/one.mjs").as_deref(), Some("narrow"));
    assert_eq!(owner("src/b/two.mjs").as_deref(), Some("wide"));
    assert_eq!(owner("docs/x.md"), None);

    let scope = domain_scope();
    assert_eq!(
        layering_value_for_file("domains/coding/a.mjs", &scope, &[]).as_deref(),
        Some("domain:coding")
    );
    assert_eq!(
        layering_value_for_file("src/a.mjs", &scope, &[]).as_deref(),
        Some("core")
    );
}

#[test]
fn model_coverage_catches_unowned_files_and_a_prefix_two_components_claim() {
    let comps = [
        component("a", &["src/a/"], json!({}), json!([])),
        component("b", &["src/a/"], json!({}), json!([])),
        component("c", &["src/c/"], json!({}), json!([])),
    ];
    let files: Vec<String> = ["src/c/ok.rs", "src/d/orphan.rs", "src/a/dup.mjs"]
        .map(String::from)
        .into();
    let gaps = check_model_coverage(&files, &comps);
    assert_eq!(gaps.unowned, ["src/d/orphan.rs"]);
    assert_eq!(gaps.ambiguous.len(), 1);
    assert!(
        gaps.ambiguous[0].contains("Multiple components claiming same longest prefix"),
        "{}",
        gaps.ambiguous[0]
    );
}

fn tree_of(files: &[(&str, &str)]) -> MemTree {
    files
        .iter()
        .fold(MemTree::new(), |tree, (path, text)| tree.with(*path, *text))
}

fn listed(tree: &MemTree) -> Vec<String> {
    tree.paths()
}

struct Rows(BTreeSet<&'static str>);

impl BacklogRows for Rows {
    fn exists(&self, row_id: &str) -> bool {
        self.0.contains(row_id)
    }
}

fn layered_model(exceptions: Value) -> Model {
    model(
        vec![stack()],
        vec![
            component(
                "low",
                &["src/low/"],
                json!({"stack": "T0-native"}),
                exceptions,
            ),
            component(
                "high",
                &["src/high/"],
                json!({"stack": "T3-event"}),
                json!([]),
            ),
        ],
        vec![],
    )
}

const HIGH: (&str, &str) = ("src/high/h.mjs", "export const h = 1;");

#[test]
fn a_whole_tree_run_reports_and_counts_violations_without_failing_and_fails_on_an_unowned_file() {
    let m = layered_model(json!([]));
    let tree = tree_of(&[
        ("src/low/up.mjs", "import { h } from '../high/h.mjs';"),
        HIGH,
        ("src/stray/lost.mjs", "export {};"),
    ]);
    let files = listed(&tree);
    let report = check_all(
        &m,
        &Side {
            tree: &tree,
            listed: &files,
        },
    )
    .unwrap();
    assert_eq!(report.counts.violations, 1);
    assert_eq!(report.counts.by_rule[0].layering, "stack");
    assert_eq!(report.counts.by_rule[0].violations, 1);
    assert_eq!(report.violations[0].status, Status::Found);
    assert_eq!(report.counts.unowned, 1);
    assert_eq!(report.problems[0].code, "unowned-file");
    assert!(!report.ok);

    let owned = tree_of(&[
        ("src/low/up.mjs", "import { h } from '../high/h.mjs';"),
        HIGH,
    ]);
    let files = listed(&owned);
    let report = check_all(
        &m,
        &Side {
            tree: &owned,
            listed: &files,
        },
    )
    .unwrap();
    assert!(
        report.ok,
        "a violation alone does not fail a whole-tree run: {:?}",
        report.problems
    );
}

#[test]
fn a_covered_source_file_no_reader_reads_is_listed_as_unchecked() {
    let m = layered_model(json!([]));
    let tree = tree_of(&[("src/low/page.ts", "import x from '../high/h';"), HIGH]);
    let files = listed(&tree);
    let report = check_all(
        &m,
        &Side {
            tree: &tree,
            listed: &files,
        },
    )
    .unwrap();
    assert_eq!(report.unchecked, ["src/low/page.ts"]);
    assert_eq!(report.counts.unchecked, 1);
}

fn diff_report(
    head_model: &Model,
    base_model: Option<&Model>,
    base: &MemTree,
    head: &MemTree,
    renames: &[(String, String)],
    touched: &[&str],
    rows: &[&'static str],
) -> fgos_component_authority::check::Report {
    let (base_files, head_files) = (listed(base), listed(head));
    let touched: Vec<String> = touched.iter().map(|t| (*t).to_owned()).collect();
    check_diff(&DiffInput {
        head_model,
        base_model,
        head: Side {
            tree: head,
            listed: &head_files,
        },
        base: Side {
            tree: base,
            listed: &base_files,
        },
        change: Change {
            renames,
            touched: &touched,
        },
        backlog: &Rows(rows.iter().copied().collect()),
    })
    .unwrap()
}

#[test]
fn a_diff_refuses_an_edge_it_adds_that_breaks_a_rule_and_only_reports_an_old_violation_on_a_touched_file(
) {
    let m = layered_model(json!([]));
    let old_import = "import { h } from '../high/h.mjs';";
    let base = tree_of(&[("src/low/a.mjs", old_import), HIGH]);
    let head = tree_of(&[
        (
            "src/low/a.mjs",
            "import { h } from '../high/h.mjs';\nimport { g } from '../high/g.mjs';",
        ),
        HIGH,
        ("src/high/g.mjs", "export const g = 1;"),
    ]);
    let report = diff_report(
        &m,
        Some(&m),
        &base,
        &head,
        &[],
        &["src/low/a.mjs", "src/high/g.mjs"],
        &[],
    );
    assert!(!report.ok);
    let by_status = |status| -> Vec<String> {
        report
            .violations
            .iter()
            .filter(|f| f.status == status)
            .map(|f| f.violation.to_string())
            .collect()
    };
    assert_eq!(
        by_status(Status::New),
        ["[stack/order-downward] src/low/a.mjs (T0-native) -> src/high/g.mjs (T3-event)"]
    );
    assert_eq!(
        by_status(Status::Old),
        ["[stack/order-downward] src/low/a.mjs (T0-native) -> src/high/h.mjs (T3-event)"]
    );
    assert_eq!(
        (
            report.counts.new,
            report.counts.old,
            report.counts.violations
        ),
        (1, 1, 2)
    );
    assert!(report.text().contains("src/high/g.mjs (T3-event) (new)"));

    // The same file touched with no new edge: the old violation is only reported, and the run passes.
    let head = tree_of(&[
        ("src/low/a.mjs", &format!("{old_import}\n// touched")),
        HIGH,
    ]);
    let report = diff_report(&m, Some(&m), &base, &head, &[], &["src/low/a.mjs"], &[]);
    assert!(report.ok, "{:?}", report.problems);
    assert_eq!(by_status_of(&report, Status::Old), 1);
    assert_eq!(by_status_of(&report, Status::New), 0);

    // An old violation on a file the change does not touch is not listed at all.
    let report = diff_report(&m, Some(&m), &base, &base, &[], &[], &[]);
    assert!(report.ok && report.violations.is_empty());
    assert_eq!(report.counts.violations, 1);
}

fn by_status_of(report: &fgos_component_authority::check::Report, status: Status) -> usize {
    report
        .violations
        .iter()
        .filter(|f| f.status == status)
        .count()
}

#[test]
fn a_moved_file_keeps_its_old_edges_old() {
    let m = layered_model(json!([]));
    let base = tree_of(&[
        ("src/low/a.mjs", "import { h } from '../high/h.mjs';"),
        HIGH,
    ]);
    let head = tree_of(&[
        ("src/low/renamed.mjs", "import { h } from '../high/h.mjs';"),
        HIGH,
    ]);
    let renames = [("src/low/a.mjs".to_owned(), "src/low/renamed.mjs".to_owned())];
    let report = diff_report(
        &m,
        Some(&m),
        &base,
        &head,
        &renames,
        &["src/low/renamed.mjs", "src/low/a.mjs"],
        &[],
    );
    assert!(report.ok, "{:?}", report.violations);
    assert_eq!(by_status_of(&report, Status::Old), 1);

    let report = diff_report(
        &m,
        Some(&m),
        &base,
        &head,
        &[],
        &["src/low/renamed.mjs"],
        &[],
    );
    assert!(!report.ok, "without the rename the same edge is a new one");
}

#[test]
fn a_file_the_change_adds_under_no_component_is_refused_and_an_old_unowned_file_is_not() {
    let m = layered_model(json!([]));
    let base = tree_of(&[("src/stray/old.mjs", "export {};"), HIGH]);
    let head = tree_of(&[
        ("src/stray/old.mjs", "export {};"),
        ("src/stray/new.mjs", "export {};"),
        HIGH,
    ]);
    let report = diff_report(&m, Some(&m), &base, &head, &[], &["src/stray/new.mjs"], &[]);
    assert!(!report.ok);
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].detail.starts_with("src/stray/new.mjs"));
}

fn whole_tree_problems(m: &Model, tree: &MemTree) -> Vec<(String, String)> {
    let files = listed(tree);
    let report = check_all(
        m,
        &Side {
            tree,
            listed: &files,
        },
    )
    .unwrap();
    report
        .problems
        .into_iter()
        .map(|p| (p.code, p.detail))
        .collect()
}

fn contract(id: &str, provider: &str, consumers: &[&str], path: &str, status: &str) -> Contract {
    serde_json::from_value(json!({
        "id": id,
        "canonical": id,
        "aliases": [],
        "meaning": "m",
        "provider": provider,
        "consumers": consumers,
        "path": path,
        "evidence": [],
        "status": status,
    }))
    .unwrap()
}

#[test]
fn a_live_component_with_no_code_contract_or_door_is_refused_and_a_provided_contract_keeps_it_live()
{
    let ghost = || component("ghost", &["src/ghost/"], json!({}), json!([]));
    let m = model(vec![], vec![ghost()], vec![]);
    let tree = tree_of(&[("src/other/o.mjs", "export {};")]);
    let problems = whole_tree_problems(&m, &tree);
    assert!(
        problems.contains(&(
            "status-without-code".to_owned(),
            "ghost: status is live but no covered file lies under its paths and it provides no contract and owns no door".to_owned()
        )),
        "{problems:?}"
    );

    let provides = model(
        vec![],
        vec![ghost()],
        vec![contract("C1", "ghost", &[], "docs/c1.md", "live")],
    );
    assert!(whole_tree_problems(&provides, &tree)
        .iter()
        .all(|(code, _)| code != "status-without-code"));
}

#[test]
fn a_designed_or_planned_component_with_code_under_its_paths_is_refused() {
    for status in ["designed", "planned"] {
        let m = model(
            vec![],
            vec![component(
                "early",
                &["src/early/"],
                json!({"status": status}),
                json!([]),
            )],
            vec![],
        );
        let tree = tree_of(&[("src/early/e.mjs", "export {};")]);
        let problems = whole_tree_problems(&m, &tree);
        assert_eq!(
            problems,
            [(
                "code-without-live-status".to_owned(),
                format!("early: status is {status} but src/early/e.mjs lies under its paths")
            )]
        );
    }
}

#[test]
fn a_live_contract_consumer_needs_an_import_into_the_provider_or_a_file_naming_the_contract_path() {
    let m = model(
        vec![],
        vec![
            component("provider", &["src/provider/"], json!({}), json!([])),
            component("importer", &["src/importer/"], json!({}), json!([])),
            component("namer", &["src/namer/"], json!({}), json!([])),
            component("stranger", &["src/stranger/"], json!({}), json!([])),
        ],
        vec![
            contract(
                "C1",
                "provider",
                &["importer", "namer", "stranger"],
                "src/provider/api.mjs",
                "live",
            ),
            contract(
                "C2",
                "provider",
                &["stranger"],
                "src/provider/api.mjs",
                "designed",
            ),
        ],
    );
    let tree = tree_of(&[
        ("src/provider/api.mjs", "export const api = 1;"),
        (
            "src/importer/i.mjs",
            "import { api } from '../provider/api.mjs';",
        ),
        ("src/namer/n.mjs", "// reads src/provider/api.mjs by exec"),
        ("src/stranger/s.mjs", "export {};"),
    ]);
    let problems = whole_tree_problems(&m, &tree);
    assert_eq!(
        problems,
        [(
            "consumer-without-edge".to_owned(),
            "C1: consumer stranger has no import or crate dependency into provider and names no contract path"
                .to_owned()
        )]
    );
}

#[test]
fn a_diff_refuses_a_status_or_consumer_claim_the_change_makes_false_and_not_one_the_base_already_had(
) {
    let claims = |status: &str, consumers: &[&str]| {
        model(
            vec![],
            vec![
                component("provider", &["src/provider/"], json!({}), json!([])),
                component(
                    "later",
                    &["src/later/"],
                    json!({"status": status}),
                    json!([]),
                ),
                component("user", &["src/user/"], json!({}), json!([])),
            ],
            vec![contract(
                "C1",
                "provider",
                consumers,
                "src/provider/api.mjs",
                "live",
            )],
        )
    };
    let provider = ("src/provider/api.mjs", "export const api = 1;");
    let base = tree_of(&[provider, ("src/user/u.mjs", "export {};")]);
    let head = tree_of(&[
        provider,
        ("src/user/u.mjs", "export {};"),
        ("src/later/l.mjs", "export {};"),
    ]);
    // The base has no code under `later` and `user` consumes nothing: only the code the change adds is new.
    let m = claims("designed", &["user"]);
    let report = diff_report(&m, Some(&m), &base, &head, &[], &["src/later/l.mjs"], &[]);
    let codes: Vec<&str> = report.problems.iter().map(|p| p.code.as_str()).collect();
    assert_eq!(codes, ["code-without-live-status"]);
    assert!(!report.ok);

    let unchanged = diff_report(&m, Some(&m), &base, &base, &[], &[], &[]);
    assert!(unchanged.problems.is_empty(), "{:?}", unchanged.problems);
}

fn exception(reason: &str) -> Value {
    json!([{"path": "src/low/special.mjs", "stack": "T3-event", "reason": reason}])
}

#[test]
fn a_new_exception_needs_a_reason_naming_an_existing_backlog_row_and_a_valid_one_is_listed_for_the_land_report(
) {
    let base_model = layered_model(json!([]));
    let tree = tree_of(&[("src/low/special.mjs", "export {};"), HIGH]);
    let run = |reason: &str, rows: &[&'static str]| {
        let head_model = layered_model(exception(reason));
        diff_report(&head_model, Some(&base_model), &tree, &tree, &[], &[], rows)
    };

    let none = run("  ", &["p-abc123xyz0"]);
    assert_eq!(none.problems[0].code, "exception-no-reason");
    let no_row = run("a named port that reads the Work store", &["p-abc123xyz0"]);
    assert_eq!(no_row.problems[0].code, "exception-no-row");
    let unknown = run("goes away with p-zzzzzzzzzz.", &["p-abc123xyz0"]);
    assert_eq!(unknown.problems[0].code, "exception-row-unknown");
    assert!(unknown.problems[0].detail.contains("p-zzzzzzzzzz"));
    assert!(!none.ok && !no_row.ok && !unknown.ok);

    let valid = run("goes away with p-abc123xyz0.", &["p-abc123xyz0"]);
    assert!(valid.ok, "{:?}", valid.problems);
    assert_eq!(
        valid.text().lines().next().unwrap(),
        "land-report: exception src/low/special.mjs stack=T3-event (p-abc123xyz0)"
    );
    assert_eq!(valid.counts.exceptions, 1);
}

#[test]
fn an_exception_line_already_at_the_base_is_not_new_even_when_its_reason_is_reworded() {
    let base_model = layered_model(exception("goes away with p-abc123xyz0."));
    let head_model = layered_model(exception("reworded, no row named"));
    let tree = tree_of(&[("src/low/special.mjs", "export {};"), HIGH]);
    let report = diff_report(&head_model, Some(&base_model), &tree, &tree, &[], &[], &[]);
    assert!(report.ok, "{:?}", report.problems);
    assert!(report.exceptions.is_empty());

    // With no model at the base every line is new.
    let report = diff_report(&head_model, None, &tree, &tree, &[], &[], &[]);
    assert_eq!(report.problems[0].code, "exception-no-row");
}

#[test]
fn a_new_exception_that_changes_nothing_is_refused() {
    let base_model = layered_model(json!([]));
    let head_model = layered_model(json!([{
        "path": "src/low/special.mjs",
        "stack": "T0-native",
        "reason": "p-abc123xyz0",
    }]));
    let tree = tree_of(&[("src/low/special.mjs", "export {};"), HIGH]);
    let report = diff_report(
        &head_model,
        Some(&base_model),
        &tree,
        &tree,
        &[],
        &[],
        &["p-abc123xyz0"],
    );
    assert!(!report.ok);
    assert_eq!(report.problems[0].code, "exception-changes-nothing");
}

fn plan_rows(rows: Value) -> Vec<PlanRow> {
    serde_json::from_value(rows).unwrap()
}

#[test]
fn a_plan_row_with_a_layering_or_value_the_model_does_not_list_is_returned() {
    let m = layered_model(json!([]));
    let report = check_plan(
        &m,
        &plan_rows(json!([
            {"path": "src/low/new.mjs", "layerings": {"colour": "red"}},
            {"path": "src/low/other.mjs", "layerings": {"stack": "T9-nope"}},
            {"path": "src/low/ok.mjs", "layerings": {"stack": "T1-identity"}},
        ])),
    )
    .unwrap();
    let codes: Vec<&str> = report.problems.iter().map(|p| p.code.as_str()).collect();
    assert_eq!(codes, ["unknown-layering", "unknown-value"]);
    assert!(report.problems[1].detail.contains("T3-event, T2-workspace"));
    assert!(!report.ok);
}

#[test]
fn a_plan_value_that_puts_orchestration_ring_against_stack_is_returned() {
    let ring = layering(
        "orchestration-ring",
        &["surface", "orchestrator", "driver", "none"],
        &["order-downward"],
        "declared",
    );
    let m = model(
        vec![stack(), ring],
        vec![
            component(
                "parent",
                &["src/parent/"],
                json!({"stack": "T3-event", "orchestration-ring": "orchestrator"}),
                json!([]),
            ),
            component(
                "child",
                &["src/child/"],
                json!({"stack": "T2-workspace", "orchestration-ring": "driver", "parent": "parent"}),
                json!([]),
            ),
        ],
        vec![],
    );
    let conflict = check_plan(
        &m,
        &plan_rows(json!([{
            "path": "src/child/new.mjs",
            "component": "child",
            "layerings": {"stack": "T0-native", "orchestration-ring": "surface"},
        }])),
    )
    .unwrap();
    assert!(!conflict.ok);
    assert_eq!(conflict.problems[0].code, "layering-order-conflict");

    let fine = check_plan(
        &m,
        &plan_rows(json!([{"path": "src/child/new.mjs", "component": "child"}])),
    )
    .unwrap();
    assert!(fine.ok, "{:?}", fine.problems);
}

#[test]
fn a_plan_edge_it_expects_that_breaks_a_rule_is_returned_and_a_path_no_component_owns_is_too() {
    let m = layered_model(json!([]));
    let report = check_plan(
        &m,
        &plan_rows(json!([
            {"path": "src/low/new.mjs", "uses": ["src/high/h.mjs"]},
            {"path": "src/low/fine.mjs", "uses": ["src/low/new.mjs"]},
            {"path": "src/nowhere/x.mjs"},
            {"path": "src/nowhere/placed.mjs", "component": "high", "uses": ["src/low/new.mjs"]},
        ])),
    )
    .unwrap();
    assert!(!report.ok);
    assert_eq!(
        report
            .violations
            .iter()
            .map(|f| f.violation.to_string())
            .collect::<Vec<_>>(),
        ["[stack/order-downward] src/low/new.mjs (T0-native) -> src/high/h.mjs (T3-event)"]
    );
    assert_eq!(report.problems.len(), 1);
    assert_eq!(report.problems[0].code, "unowned-file");
    assert!(report.problems[0].detail.starts_with("src/nowhere/x.mjs"));

    let clean = check_plan(
        &m,
        &plan_rows(json!([{"path": "src/high/new.mjs", "uses": ["src/low/anything.mjs"]}])),
    )
    .unwrap();
    assert!(clean.ok);
}
