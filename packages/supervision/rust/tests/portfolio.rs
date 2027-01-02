use std::fs;
use std::path::PathBuf;

use std::cell::RefCell;
use std::collections::BTreeMap;

use fgos_supervision::portfolio::{
    admission_hold, admission_verdict, body_has_heading, claim_planner_on_record, collisions,
    head_name, name_tag, plan_on_record, plan_overlaps, planner_claim_ended, read_plan,
    row_claim_ended, shaper_claim_ended, still_ended, supervisor_name, widened_text,
    widened_text_on_record, ArtifactFacts, ArtifactRecord, Plan, PlannerClaim, DISCUSSION_INPUT,
    ROW_INPUT, SHAPER_INPUT, UNSHAPED_ROW_INPUT,
};
use fgos_supervision::portfolio_verdict::{evaluate_units, plan_policy, units_of_phases};
use fgos_supervision::pull_order::plan_holds;

/// A fake work-item record: artifact facts and row statuses in memory, claims taken and refused by script.
#[derive(Default)]
struct Record {
    artifacts: BTreeMap<String, ArtifactFacts>,
    rows: BTreeMap<String, String>,
    refuse_claim: Option<String>,
    claims: RefCell<Vec<(String, String)>>,
    statuses: RefCell<Vec<(String, String)>>,
    /// What origin's claim ref says where it differs from the record; `None` for an origin that agrees with it.
    origin: Option<Option<(String, String)>>,
    refuse_status: bool,
}

impl ArtifactRecord for Record {
    fn holder_on_origin(&self, address: &str) -> Result<Option<(String, String)>, String> {
        Ok(match &self.origin {
            Some(differs) => differs.clone(),
            None => self
                .artifacts
                .get(address)
                .into_iter()
                .chain(self.artifacts.values())
                .find_map(|f| f.host.clone().zip(f.holder.clone())),
        })
    }
    fn artifacts(&self) -> Result<BTreeMap<String, ArtifactFacts>, String> {
        Ok(self.artifacts.clone())
    }
    fn item_status(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.rows.get(id).cloned())
    }
    fn claim(&self, address: &str, holder: &str, _: Option<&str>, _: &str) -> Result<(), String> {
        if let Some(text) = &self.refuse_claim {
            return Err(text.clone());
        }
        self.claims
            .borrow_mut()
            .push((address.to_owned(), holder.to_owned()));
        Ok(())
    }
    fn claim_reopening(&self, address: &str, holder: &str, why: &str) -> Result<(), String> {
        // As the door does: a refused claim writes neither, else the status goes before the claim, and a status that
        // cannot be written leaves no claim.
        if let Some(text) = &self.refuse_claim {
            return Err(text.clone());
        }
        self.set_status(address, "open")?;
        self.claim(address, holder, None, why)
    }
    fn release(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn set_status(&self, address: &str, status: &str) -> Result<(), String> {
        if self.refuse_status {
            return Err("store-busy".to_owned());
        }
        self.statuses
            .borrow_mut()
            .push((address.to_owned(), status.to_owned()));
        Ok(())
    }
}

fn discussion_record(status: &str) -> Record {
    let mut record = Record::default();
    record.artifacts.insert(
        "discussion:ds-aaaaaaaaaa".to_owned(),
        ArtifactFacts {
            status: Some(status.to_owned()),
            ..ArtifactFacts::default()
        },
    );
    record
}

/// The work-item record answering every plan with an item whose ceiling reaches `execute`.
fn committed(plans: &[Plan]) -> fgos_supervision::pull_order::Work {
    let mut work = fgos_supervision::pull_order::Work::default();
    for p in plans {
        let item: fgos_work_item::model::item::Item = serde_json::from_value(serde_json::json!({
            "id": format!("it-{}", p.dir), "title": "t", "domain": "coding", "work_type": "feature",
            "priority": "P2", "area": "work", "status": "todo", "status_category": "todo", "created": p.created,
            "ceiling": "execute", "links": { "source": [format!("plans/{}/plan.md", p.dir)] },
        }))
        .unwrap();
        work.view.items.insert(item.id.clone(), item);
    }
    work
}

/// The plans a supervisor may start when every plan is on this machine's list.
fn open(plans: &[Plan]) -> Vec<&Plan> {
    let listed: Vec<String> = plans.iter().map(|p| p.dir.clone()).collect();
    let view = fgos_supervision::supervisor::plans(
        plans,
        &[],
        &plan_holds(plans, &[], &committed(plans)),
        &[],
        "project",
        "p1",
        &|_| fgos_supervision::wake::Holder::NotLive,
        2,
        "m1",
        &listed,
    );
    view.rows
        .iter()
        .filter(|row| row.admissible)
        .filter_map(|row| plans.iter().find(|p| p.dir == row.dir))
        .collect()
}

/// A ready plan's overlaps with running plans under one portfolio verdict.
fn overlaps_of(plans: &[Plan], at: usize) -> Vec<(String, Vec<String>)> {
    if plans[at].status != "ready" {
        return Vec::new();
    }
    let verdict = admission_verdict(plans, &[]);
    plan_overlaps(&verdict, &plans[at], plans, &|p| p.status == "running")
}

// The byte-edit tests of the frontmatter claim writer are retired with the writer: the claim is a fact of the
// record, so `planner_claim_goes_through_the_door` owns "a settled discussion is claimed and the planner then
// holds it", and the two-machine exclusion is owned by phase 8's `two_machine_claims_end_with_one_holder`.
#[test]
fn planner_claim_goes_through_the_door() {
    let record = discussion_record("settled");
    let claimed = claim_planner_on_record(
        &record,
        "discussion:ds-aaaaaaaaaa",
        "head:planner-d",
        "m1",
        &DISCUSSION_INPUT,
    );
    assert_eq!(claimed, Ok(PlannerClaim::Claim));
    assert_eq!(
        *record.claims.borrow(),
        [(
            "discussion:ds-aaaaaaaaaa".to_owned(),
            "head:planner-d".to_owned()
        )]
    );
    // The door's refusal text is the answer; it records nothing.
    let mut refused = discussion_record("settled");
    refused.refuse_claim = Some("held-other-machine:m2".to_owned());
    assert_eq!(
        claim_planner_on_record(
            &refused,
            "discussion:ds-aaaaaaaaaa",
            "head:planner-d",
            "m1",
            &DISCUSSION_INPUT
        ),
        Ok(PlannerClaim::Refused("held-other-machine:m2".to_owned()))
    );
    assert!(refused.claims.borrow().is_empty());
}

#[test]
fn a_claim_held_in_the_record_is_ours_for_the_same_planner_and_refused_for_any_other() {
    let mut record = discussion_record("settled");
    let facts = record
        .artifacts
        .get_mut("discussion:ds-aaaaaaaaaa")
        .unwrap();
    facts.holder = Some("head:planner-d".to_owned());
    facts.host = Some("m1".to_owned());
    let claim = |planner: &str, machine: &str| {
        claim_planner_on_record(
            &record,
            "discussion:ds-aaaaaaaaaa",
            planner,
            machine,
            &DISCUSSION_INPUT,
        )
    };
    assert_eq!(claim("head:planner-d", "m1"), Ok(PlannerClaim::Ours));
    assert_eq!(
        claim("head:planner-x", "m1"),
        Ok(PlannerClaim::Refused(
            "held-claimed:head:planner-d".to_owned()
        ))
    );
    assert_eq!(
        claim("head:planner-d", "m2"),
        Ok(PlannerClaim::Refused("held-other-machine:m1".to_owned()))
    );
    assert!(record.claims.borrow().is_empty());
}

#[test]
fn a_claim_of_a_discussion_that_is_not_settled_in_the_record_is_refused() {
    // The file may say settled; only the record's status counts.
    let record = discussion_record("open");
    assert_eq!(
        claim_planner_on_record(
            &record,
            "discussion:ds-aaaaaaaaaa",
            "head:planner-d",
            "m1",
            &DISCUSSION_INPUT
        ),
        Err("discussion-not-settled".to_owned())
    );
}

#[test]
fn the_latest_status_and_the_claim_of_a_discussion_are_read_under_either_address_form() {
    const SHORT: &str = "discussion:ds-aaaaaaaaaa";
    const LONG: &str = "discussion:ds-aaaaaaaaaa-topic";
    let facts = |status: &str| ArtifactFacts {
        status: Some(status.to_owned()),
        ..ArtifactFacts::default()
    };
    let claim = |record: &Record, given: &str| {
        claim_planner_on_record(record, given, "head:planner-d", "m1", &DISCUSSION_INPUT)
    };
    // The short address holds the latest status: an older `settled` left under the directory form does not count.
    let mut reopened = Record::default();
    reopened.artifacts.insert(SHORT.to_owned(), facts("open"));
    reopened.artifacts.insert(LONG.to_owned(), facts("settled"));
    for given in [SHORT, LONG] {
        assert_eq!(
            claim(&reopened, given),
            Err("discussion-not-settled".to_owned()),
            "{given}"
        );
    }
    // A claim recorded under one form is the same claim asked under the other.
    let mut held = Record::default();
    held.artifacts.insert(SHORT.to_owned(), facts("settled"));
    let mut claimed = facts("settled");
    claimed.holder = Some("head:planner-d".to_owned());
    claimed.host = Some("m1".to_owned());
    held.artifacts.insert(LONG.to_owned(), claimed);
    assert_eq!(claim(&held, SHORT), Ok(PlannerClaim::Ours));
    assert!(held.claims.borrow().is_empty());
}

#[test]
fn a_discussion_settled_under_its_short_or_directory_address_is_claimed_under_the_given_address() {
    let settled = |key: &str| {
        let mut record = Record::default();
        record.artifacts.insert(
            key.to_owned(),
            ArtifactFacts {
                status: Some("settled".to_owned()),
                ..ArtifactFacts::default()
            },
        );
        record
    };
    for recorded in ["discussion:ds-aaaaaaaaaa", "discussion:ds-aaaaaaaaaa-topic"] {
        for given in ["discussion:ds-aaaaaaaaaa", "discussion:ds-aaaaaaaaaa-topic"] {
            let record = settled(recorded);
            assert_eq!(
                claim_planner_on_record(&record, given, "head:planner-d", "m1", &DISCUSSION_INPUT),
                Ok(PlannerClaim::Claim),
                "recorded {recorded}, given {given}"
            );
            assert_eq!(
                *record.claims.borrow(),
                vec![(given.to_owned(), "head:planner-d".to_owned())]
            );
        }
    }
    // Another discussion's status never counts, and a value with no `ds-` id reads the given address alone.
    assert_eq!(
        claim_planner_on_record(
            &settled("discussion:ds-bbbbbbbbbb"),
            "discussion:ds-aaaaaaaaaa-topic",
            "head:planner-d",
            "m1",
            &DISCUSSION_INPUT
        ),
        Err("discussion-not-settled".to_owned())
    );
    assert_eq!(
        claim_planner_on_record(
            &settled("discussion:odd"),
            "discussion:odd",
            "head:planner-d",
            "m1",
            &DISCUSSION_INPUT
        ),
        Ok(PlannerClaim::Claim)
    );
}

#[test]
fn a_plan_file_that_says_draft_reads_as_ready_when_the_record_says_ready() {
    let body = "| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | x/ | 1 | todo |\n";
    let file =
        format!("---\ntitle: t\nstatus: draft\npriority: P1\ncreated: 2026-11-01\n---\n\n{body}");
    let plan = read_plan("p", &file).unwrap();
    let mut facts = BTreeMap::new();
    assert_eq!(plan_on_record(plan.clone(), &facts).status, "draft");
    facts.insert(
        "plan:p".to_owned(),
        ArtifactFacts {
            status: Some("ready".to_owned()),
            ..ArtifactFacts::default()
        },
    );
    let on_record = plan_on_record(plan, &facts);
    assert_eq!(on_record.status, "ready");
    assert_eq!(on_record.phases.len(), 1, "the body stays the file's");
}

#[test]
fn a_plan_the_record_does_not_hold_is_never_ready_whatever_its_file_says() {
    let body = "| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | x/ | 1 | todo |\n";
    let file =
        format!("---\ntitle: t\nstatus: ready\npriority: P1\ncreated: 2026-11-01\n---\n\n{body}");
    let plan = read_plan("p", &file).unwrap();
    assert_eq!(plan.status, "ready");
    let mut facts = BTreeMap::new();
    assert_eq!(
        plan_on_record(plan.clone(), &facts).status,
        "draft",
        "no entry"
    );
    facts.insert("plan:p".to_owned(), ArtifactFacts::default());
    assert_eq!(
        plan_on_record(plan.clone(), &facts).status,
        "draft",
        "an entry without a status"
    );
    facts.insert(
        "plan:p".to_owned(),
        ArtifactFacts {
            status: Some("ready".to_owned()),
            ..ArtifactFacts::default()
        },
    );
    assert_eq!(plan_on_record(plan, &facts).status, "ready");
}

const ROW: &str = "---\nid: p-aaaaaaaaaa\ntitle: \"r\"\nstatus: proposed # keep inline\npriority: P2\n---\n\n# Row\n\nIntro.\n\n# Done when\n\n- it works\n";

#[test]
fn a_proposed_row_is_claimed_through_the_record_and_any_other_row_status_is_refused_row_not_ready()
{
    let claim = |status: &str| {
        let mut record = Record::default();
        record
            .rows
            .insert("p-aaaaaaaaaa".to_owned(), status.to_owned());
        let answer = claim_planner_on_record(
            &record,
            "discussion:p-aaaaaaaaaa",
            "head:planner-r",
            "m1",
            &ROW_INPUT,
        );
        let taken = record.claims.borrow().len();
        (answer, taken)
    };
    assert_eq!(claim("proposed"), (Ok(PlannerClaim::Claim), 1));
    for status in ["in-flight", "done", "parked", "dropped"] {
        assert_eq!(
            claim(status),
            (Err("row-not-ready".to_owned()), 0),
            "{status}"
        );
    }
}

#[test]
fn a_done_when_heading_matches_at_any_level_but_not_inside_a_code_fence() {
    let body = |row: &str| row.split_once("\n---\n").unwrap().1.to_owned();
    for heading in ["## Done when", "###### Done when  "] {
        let row = ROW.replace("# Done when", heading);
        assert!(body_has_heading(&body(&row), "Done when"), "{heading}");
    }
    assert!(!body_has_heading(
        &body(&ROW.replace("# Done when", "# Notes")),
        "Done when"
    ));
    for fence in ["```", "~~~"] {
        let fenced = ROW.replace(
            "# Done when\n\n- it works\n",
            &format!("{fence}\n# Done when\n{fence}\n"),
        );
        assert!(!body_has_heading(&body(&fenced), "Done when"), "{fence}");
    }
}

fn plan(
    dir: &str,
    status: &str,
    priority: &str,
    created: &str,
    blocked_by: &[&str],
    footprint: &[&str],
) -> Plan {
    let list = |items: &[&str]| {
        items
            .iter()
            .map(|s| format!("\n  - {s}"))
            .collect::<String>()
    };
    let text = format!(
        "---\ncontract: plan-v1\ntitle: t\nstatus: {status}\npriority: {priority}\nblockedBy:{}\nfootprint:{}\ncreated: {created}\n---\n\n# t\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | t | - | `x/` | 1 | todo |\n",
        if blocked_by.is_empty() { " []".to_string() } else { list(blocked_by) },
        if footprint.is_empty() { " []".to_string() } else { list(footprint) },
    );
    read_plan(dir, &text).expect("fixture plan reads")
}

#[test]
fn a_plan_blocked_by_a_plan_that_is_not_done_is_not_admissible() {
    let with_dep = |status: &str| {
        vec![
            plan("dep", status, "P1", "2026-11-01", &[], &["src/d/"]),
            plan("x", "ready", "P1", "2026-11-01", &["dep"], &["src/x/"]),
        ]
    };
    assert!(open(&with_dep("draft")).is_empty());
    assert_eq!(open(&with_dep("done")).len(), 1);
}

#[test]
fn a_plan_whose_footprint_overlaps_a_running_plan_is_admissible_and_its_row_lists_the_overlap() {
    let plans = vec![
        plan("run", "running", "P1", "2026-11-01", &[], &["src/a/**"]),
        plan(
            "hit",
            "ready",
            "P1",
            "2026-11-02",
            &[],
            &["src/a/inner.mjs"],
        ),
        plan("free", "ready", "P1", "2026-11-03", &[], &["src/b/"]),
    ];
    let dirs: Vec<&str> = open(&plans).iter().map(|p| p.dir.as_str()).collect();
    assert_eq!(dirs, ["hit", "free"]);

    use fgos_supervision::{supervisor, wake::Holder};
    let view = supervisor::plans(
        &plans,
        &[],
        &plan_holds(&plans, &[], &committed(&plans)),
        &[],
        "project",
        "p1",
        &|_| Holder::NotLive,
        2,
        "m1",
        &["hit".to_owned()],
    );
    let json = view.to_json();
    assert_eq!(json["plans"][1]["admissible"], true);
    assert_eq!(
        json["plans"][1]["overlaps"],
        serde_json::json!([{"plan": "run", "paths": ["src/a/inner.mjs"]}])
    );
    for i in [0, 2] {
        assert!(json["plans"][i].get("overlaps").is_none());
    }
}

#[test]
fn head_name_keeps_the_handle_prefix_and_fits_the_limit() {
    let long = "261118-0947-session-verb-for-agent-sessions";
    let name = head_name("forgent", long);
    assert_eq!(name.chars().count(), 32);
    assert!(name.starts_with("forgent-261118-0947-sessio-"));
    assert_eq!(supervisor_name(&"p".repeat(50)).chars().count(), 32);
    // A directory that fits is kept whole, with no tag.
    assert_eq!(
        head_name("forgent", "261121-0707-head-tab"),
        "forgent-261121-0707-head-tab"
    );
}

#[test]
fn head_names_of_plans_sharing_their_first_24_characters_differ_and_the_tag_is_pinned() {
    let long = "261118-0947-session-verb-for-agent-sessions";
    let twin = format!("{long}-2");
    assert_ne!(head_name("forgent", long), head_name("forgent", &twin));
    assert_eq!(name_tag(long, 5), "f24d0");
    assert_eq!(name_tag(&twin, 5), "1062f");
    let plans = vec![
        plan(long, "ready", "P1", "2026-11-18", &[], &[]),
        plan(&twin, "draft", "P1", "2026-11-18", &[], &[]),
    ];
    assert!(collisions(&plans, "forgent").is_empty());
}

#[test]
fn a_whole_name_that_starts_another_collides_unless_the_plan_is_done() {
    let plans = vec![
        plan("short", "ready", "P1", "2026-11-18", &[], &[]),
        plan("short-2", "ready", "P1", "2026-11-18", &[], &[]),
    ];
    assert_eq!(
        collisions(&plans, "forgent"),
        [("short".to_string(), "short-2".to_string())]
    );
    let plans = vec![
        plan("short", "done", "P1", "2026-11-18", &[], &[]),
        plan("short-2", "ready", "P1", "2026-11-18", &[], &[]),
    ];
    assert!(collisions(&plans, "forgent").is_empty());
}

#[test]
fn every_contract_plan_of_this_repo_reads() {
    let plans_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../plans");
    let mut read = 0;
    for entry in fs::read_dir(&plans_dir).expect("plans dir") {
        let path = entry.expect("entry").path().join("plan.md");
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if !text
            .lines()
            .take(12)
            .any(|l| l.trim() == "contract: plan-v1")
        {
            continue;
        }
        let dir = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .expect("dir name");
        let plan = read_plan(dir, &text).unwrap_or_else(|e| panic!("{dir}: {e}"));
        // A plan dropped before it was written has no phase table either.
        if plan.status != "draft" && plan.status != "withdrawn" {
            assert!(!plan.phases.is_empty(), "{dir}: phase table read");
        }
        read += 1;
    }
    assert!(read > 0, "at least one contract plan exists");
}

#[test]
fn the_observe_kinds_declaration_parses_and_accepts_a_tick_record() {
    use fgos_observe::record::registry::{EmbeddedDeclaration, Registry};
    use fgos_observe::record::types::Record;
    // The land-attempt kind names `fgos.duration`, which the run-result source declares.
    let registry = Registry::from_embedded(&[
        EmbeddedDeclaration {
            label: "supervision",
            json: include_str!("../observe-kinds.json"),
        },
        EmbeddedDeclaration {
            label: "run-result",
            json: include_str!("../../../run-result/rust/observe-kinds.json"),
        },
    ])
    .expect("declaration parses and merges with the shared names");
    let tick: Record = serde_json::from_str(
        r#"{"v": 2, "id": "tick-1", "kind": "fgos.watcher.tick",
            "ts": "2026-11-18T03:00:00Z", "endTs": "2026-11-18T03:00:01Z",
            "subject": {"kind": "session", "id": "watcher-1"},
            "attrs": {"fgos.watcher.mode": "active", "fgos.watcher.outcome": "noop"},
            "measures": {"fgos.watcher.interval": 60, "fgos.plans.ready": 2, "fgos.watcher.raised": 1},
            "basis": "observed", "origin": {"source": "supervision-test"}}"#,
    )
    .expect("record shape");
    registry.validate(&tick).expect("tick record is valid");
}

// ---- footprint rule: the old cut-at-first-star rule against the shared write-scope rule ---------

#[derive(Debug, PartialEq)]
enum Verdict {
    Overlap,
    Disjoint,
    Refused,
}

/// The admission hold of `plans[at]` under the portfolio verdict (a held footprint, never a wait).
fn hold_of(plans: &[Plan], at: usize) -> Option<String> {
    let verdict = admission_verdict(plans, &[]);
    admission_hold(&plans[at], &[], &verdict)
}

fn verdict(a: &[&str], b: &[&str]) -> Verdict {
    let run = |status: &str, name: &str, f: &[&str]| plan(name, status, "P1", "2026-11-01", &[], f);
    // Only the candidate's own footprint decides refusal; build both sides without a table check.
    let mut mine = run("ready", "mine", &["x/"]);
    let mut theirs = run("running", "theirs", &["y/"]);
    mine.footprint = a.iter().map(|s| s.to_string()).collect();
    theirs.footprint = b.iter().map(|s| s.to_string()).collect();
    let plans = vec![theirs, mine];
    if hold_of(&plans, 0).is_some() || hold_of(&plans, 1).is_some() {
        return Verdict::Refused;
    }
    if !overlaps_of(&plans, 1).is_empty() {
        Verdict::Overlap
    } else {
        Verdict::Disjoint
    }
}

/// (a, b, outcome of the removed rule, outcome now). The old column was recorded by running the
/// removed function over these inputs before it was replaced.
#[test]
fn the_footprint_rule_outcomes_are_recorded_against_the_removed_rule() {
    use Verdict::*;
    let table: &[(&str, &str, bool, Verdict)] = &[
        // Divergence: a glob is cut to its whole-segment prefix, so two globs in one directory meet.
        (
            "apps/fgos/tests/questions_*.rs",
            "apps/fgos/tests/supervision_*.rs",
            false,
            Overlap,
        ),
        ("src/a*", "src/ab/x", false, Overlap),
        ("src/a*/x", "src/b/x", false, Overlap),
        // Same outcome.
        ("src/**", "src/a/b.rs", true, Overlap),
        ("src/**", "lib/x", false, Disjoint),
        ("*", "src/x", true, Overlap),
        ("src/a/", "src/a/b.rs", true, Overlap),
        ("src/*.rs", "src/x/y", true, Overlap),
        ("src/a", "src/b", false, Disjoint),
        // Divergence: an entry that is no repo-relative path is refused, not compared.
        ("", "src/x", true, Refused),
        (".", "src/x", false, Refused),
        ("..", "src/x", false, Refused),
        ("/etc/x", "etc/x", false, Refused),
        ("/etc/x", "/etc", true, Refused),
        ("src\\a\\b", "src/a", true, Refused),
        ("ab**", "ab/x", true, Refused),
    ];
    for (a, b, old_overlapped, now) in table {
        assert_eq!(
            verdict(&[a], &[b]),
            *now,
            "{a:?} against {b:?} (the removed rule said overlap={old_overlapped})"
        );
    }
    // An empty list: the removed rule found no overlap; now the plan is refused as empty.
    assert_eq!(
        hold_of(&[plan("e", "ready", "P1", "2026-11-01", &[], &[])], 0).as_deref(),
        Some("held-footprint-empty")
    );
}

#[test]
fn a_plan_with_a_malformed_footprint_entry_is_not_admissible_and_names_its_reason() {
    let plans = vec![
        plan("bad", "ready", "P1", "2026-11-01", &[], &["../escape"]),
        plan("free", "ready", "P1", "2026-11-02", &[], &["src/b/"]),
    ];
    assert_eq!(
        hold_of(&plans, 0).as_deref(),
        Some("held-footprint-entry-invalid")
    );
    assert_eq!(hold_of(&plans, 1), None);
    assert!(overlaps_of(&plans, 0).is_empty());
    let dirs: Vec<&str> = open(&plans).iter().map(|p| p.dir.as_str()).collect();
    assert_eq!(dirs, ["free"]);
}

#[test]
fn a_plan_with_an_empty_footprint_is_not_admissible_and_names_its_reason() {
    let plans = vec![
        plan("none", "ready", "P1", "2026-11-01", &[], &[]),
        plan("free", "ready", "P1", "2026-11-02", &[], &["src/b/"]),
    ];
    assert_eq!(hold_of(&plans, 0).as_deref(), Some("held-footprint-empty"));
    assert!(overlaps_of(&plans, 0).is_empty());
    let dirs: Vec<&str> = open(&plans).iter().map(|p| p.dir.as_str()).collect();
    assert_eq!(dirs, ["free"]);
}

#[test]
fn a_blocking_finding_naming_no_plan_holds_every_plan_and_a_refused_verdict_does_too() {
    let plans = [plan("free", "ready", "P1", "2026-11-01", &[], &["src/b/"])];
    let truncated: Result<serde_json::Value, fgos_supervision::portfolio_verdict::EvalRefusal> =
        Ok(serde_json::json!({
            "findings": [{"class": "blocking", "code": "facts-truncated", "nodes": []}]
        }));
    assert_eq!(
        admission_hold(&plans[0], &[], &truncated).as_deref(),
        Some("held-facts-truncated")
    );
    let refused = Err(fgos_supervision::portfolio_verdict::EvalRefusal {
        code: "limits-exceeded",
        detail: "too many".into(),
    });
    assert_eq!(
        admission_hold(&plans[0], &[], &refused).as_deref(),
        Some("held-verdict-refused:limits-exceeded")
    );
}

#[test]
fn an_overlap_names_the_focused_plans_entries_whichever_plan_comes_first() {
    let run = plan("run", "running", "P1", "2026-11-01", &[], &["src/a/**"]);
    let hit = plan(
        "hit",
        "ready",
        "P1",
        "2026-11-02",
        &[],
        &["src/a/inner.mjs"],
    );
    for plans in [vec![run.clone(), hit.clone()], vec![hit, run]] {
        let at = plans.iter().position(|p| p.dir == "hit").unwrap();
        assert_eq!(
            overlaps_of(&plans, at),
            vec![("run".to_owned(), vec!["src/a/inner.mjs".to_owned()])]
        );
    }
}

#[test]
fn only_comparable_running_plans_contribute_overlap_advice() {
    // The JSON wiring test covers one pair; this owns status filtering and incomparable peers.
    let mut plans = vec![
        plan("peer", "running", "P1", "2026-11-01", &[], &["src/**"]),
        plan("mine", "ready", "P1", "2026-11-02", &[], &["src/b/"]),
    ];
    for status in ["ready", "draft", "done", "withdrawn"] {
        plans[0].status = status.into();
        assert!(overlaps_of(&plans, 1).is_empty(), "{status}");
    }
    plans[0].status = "running".into();
    // A peer with no footprint claims nothing, so there is nothing to overlap.
    plans[0].footprint = vec![];
    assert_eq!(open(&plans).len(), 1);
    assert!(overlaps_of(&plans, 1).is_empty());
    // A peer with one invalid entry is blocked itself and never holds this plan; its valid entry still
    // overlaps, and the overlap is reported.
    plans[0].footprint = vec!["src/**".into(), "/abs".into()];
    assert_eq!(open(&plans).len(), 1);
    assert_eq!(
        overlaps_of(&plans, 1),
        vec![("peer".to_owned(), vec!["src/b/".to_owned()])]
    );
}

// ---- the honest phase-table reader ---------------------------------------------------------------

fn text_with(front_extra: &str, body: &str) -> String {
    format!("---\ntitle: t\nstatus: ready\npriority: P1\ncreated: 2026-11-01\n{front_extra}---\n\n{body}")
}

const HEAD: &str =
    "| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n";

fn refusal(front_extra: &str, body: &str) -> String {
    read_plan("p", &text_with(front_extra, body))
        .unwrap_err()
        .code()
        .to_string()
}

#[test]
fn the_reader_keeps_every_star_in_a_footprint_cell() {
    let body =
        format!("{HEAD}| 1 | a | - | `apps/fgos/tests/questions_*.rs`, `src/**` | 1 | todo |\n");
    let plan = read_plan("p", &text_with("", &body)).unwrap();
    assert_eq!(
        plan.phases[0].footprint,
        ["apps/fgos/tests/questions_*.rs", "src/**"][..]
    );
    let body = format!("{HEAD}| 1 | a | - | [src/**](x.md) | 2 | todo |\n");
    let plan = read_plan("p", &text_with("", &body)).unwrap();
    assert_eq!(plan.phases[0].footprint, ["src/**"]);
    assert_eq!(plan.phases[0].wave, Some(2));
}

/// The referee's answer over one plan text's phases, under the shipped plan policy.
fn plan_verdict(body: &str) -> serde_json::Value {
    let plan = read_plan("p", &text_with("", body)).unwrap();
    let (ruleset, policy) = plan_policy();
    evaluate_units(&units_of_phases(&plan), &ruleset, &policy).unwrap()
}

fn finding_codes(answer: &serde_json::Value) -> Vec<String> {
    answer["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| f["code"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn a_table_without_waves_is_judged_on_its_computed_waves_and_a_mixed_one_is_refused_by_layer_missing(
) {
    // No wave column, then empty wave cells: 1 and 2 are independent but share a path, 3 depends on 1.
    let no_column = "| ID | Title | DependsOn | Footprint | Status |\n|---|---|---|---|---|\n\
        | 1 | a | - | src/a.rs | todo |\n| 2 | b | - | src/a.rs | todo |\n| 3 | c | 1 | src/c.rs | todo |\n";
    let empty_cells = format!(
        "{HEAD}| 1 | a | - | src/a.rs |  | todo |\n| 2 | b | - | src/a.rs |  | todo |\n| 3 | c | 1 | src/c.rs |  | todo |\n"
    );
    for body in [no_column, empty_cells.as_str()] {
        let plan = read_plan("p", &text_with("", body)).unwrap();
        assert!(plan.phases.iter().all(|p| p.wave.is_none()));
        let answer = plan_verdict(body);
        assert_eq!(answer["verdict"], "accept", "{answer}");
        let layers: Vec<Vec<String>> = answer["graph"]["layers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| serde_json::from_value(l["nodes"].clone()).unwrap())
            .collect();
        let layer_of = |id: &str| layers.iter().position(|l| l.iter().any(|n| n == id));
        assert_ne!(layer_of("1"), layer_of("2"), "{layers:?}");
        assert!(layer_of("3") > layer_of("1"), "{layers:?}");
    }
    // A written wave is still checked: one that breaks a dependency fails.
    let broken =
        format!("{HEAD}| 1 | a | - | src/a.rs | 1 | todo |\n| 2 | b | 1 | src/b.rs | 1 | todo |\n");
    assert!(finding_codes(&plan_verdict(&broken)).contains(&"layer-order-violation".to_owned()));
    // All or none: a table that mixes written and empty waves is refused by name.
    let mixed =
        format!("{HEAD}| 1 | a | - | src/a.rs | 1 | todo |\n| 2 | b | 1 | src/b.rs |  | todo |\n");
    let answer = plan_verdict(&mixed);
    assert_eq!(answer["verdict"], "reject", "{answer}");
    assert!(finding_codes(&answer).contains(&"layer-missing".to_owned()));
}

#[test]
fn a_ready_plan_whose_phase_table_is_unsound_is_refused_by_name() {
    assert_eq!(refusal("", "# no table\n"), "phase-table-missing");
    assert_eq!(
        refusal("", "| a | b |\n|---|---|\n| 1 | 2 |\n"),
        "phase-table-missing"
    );
    assert_eq!(refusal("", HEAD), "phase-table-empty");
    let two = format!(
        "{HEAD}| 1 | a | - | x/ | 1 | todo |\n\ntext\n\n{HEAD}| 2 | a | - | y/ | 1 | todo |\n"
    );
    assert_eq!(refusal("", &two), "phase-table-ambiguous");
    let no_status = "| ID | Title | DependsOn | Footprint | Wave |\n|---|---|---|---|---|\n| 1 | a | - | x/ | 1 |\n";
    assert_eq!(refusal("", no_status), "phase-table-column-missing");
    for wave in ["0", "x", "1.5", "-1"] {
        let body = format!("{HEAD}| 1 | a | - | x/ | {wave} | todo |\n");
        assert_eq!(refusal("", &body), "phase-wave-invalid", "wave {wave:?}");
    }
    let dup = format!("{HEAD}| 1 | a | - | x/ | 1 | todo |\n| 1 | b | - | y/ | 2 | todo |\n");
    assert_eq!(refusal("", &dup), "phase-id-duplicate");
}

#[test]
fn a_non_string_frontmatter_entry_is_refused_not_dropped() {
    let body = format!("{HEAD}| 1 | a | - | x/ | 1 | todo |\n");
    assert_eq!(
        refusal("footprint:\n  - src/a/\n  - 7\n", &body),
        "plan-frontmatter-entry-invalid"
    );
    assert_eq!(
        refusal("blockedBy:\n  - [a]\n", &body),
        "plan-frontmatter-entry-invalid"
    );
}

#[test]
fn a_draft_plan_without_a_table_still_reads() {
    let text =
        "---\ntitle: t\nstatus: draft\npriority: P1\ncreated: 2026-11-01\n---\n\nno table yet\n";
    assert!(read_plan("p", text).unwrap().phases.is_empty());
}

#[test]
fn a_present_frontmatter_list_key_that_is_not_a_list_is_refused() {
    let body = format!("{HEAD}| 1 | a | - | x/ | 1 | todo |\n");
    for key in ["blockedBy: 7\n", "footprint: src/a/\n", "source: true\n"] {
        assert_eq!(
            refusal(key, &body),
            "plan-frontmatter-entry-invalid",
            "{key:?}"
        );
    }
}

#[test]
fn a_malformed_table_is_refused_for_every_status_but_no_table_stays_readable() {
    let head = "---\ntitle: t\nstatus: draft\npriority: P1\ncreated: 2026-11-01\n---\n\n";
    let wave0 = format!("{head}{HEAD}| 1 | a | - | x/ | 0 | todo |\n");
    assert_eq!(
        read_plan("p", &wave0).unwrap_err().code(),
        "phase-wave-invalid"
    );
    assert_eq!(
        read_plan("p", &format!("{head}{HEAD}")).unwrap_err().code(),
        "phase-table-empty"
    );
    assert!(read_plan("p", &format!("{head}no table\n")).is_ok());
}

#[test]
fn only_whole_entry_markdown_is_unwrapped_in_a_footprint_cell() {
    let body = format!(
        "{HEAD}| 1 | a | - | `src/[a](b)/x`, [`src/c/**`](d.md), src/[e](f)/g | 1 | todo |\n"
    );
    let plan = read_plan("p", &text_with("", &body)).unwrap();
    assert_eq!(
        plan.phases[0].footprint,
        ["src/[a](b)/x", "src/c/**", "src/[e](f)/g"][..]
    );
}

// The admission byte-edit tests are retired with the frontmatter writer: admission writes no file. Their behaviour
// (status, lead, host and base land on the plan) is owned by `admission_reads_ready_from_the_record` in
// tests/wake.rs, over the record's claim and status.

#[test]
fn host_frontmatter_is_read_and_a_malformed_machine_id_is_refused() {
    let body = format!("{HEAD}| 1 | a | - | x/ | 1 | todo |\n");
    let ok = read_plan("p", &text_with("host: fg-box-abc123\n", &body)).unwrap();
    assert_eq!(ok.host.as_deref(), Some("fg-box-abc123"));
    assert_eq!(read_plan("p", &text_with("", &body)).unwrap().host, None);
    let bad = read_plan("p", &text_with("host: Not A Machine\n", &body)).unwrap_err();
    assert_eq!(bad.code(), "plan-host-invalid");
}

// A widen stays a fact of the record: the plan read on record carries it in the plan and phase footprints, a phase
// marked done included, and the text a fast-lane rule reads carries it too; a widen of a gone phase adds nothing there.
#[test]
fn the_widens_of_the_record_are_in_the_footprint_of_the_plan_read_on_record() {
    use fgos_supervision::portfolio::text_with_widens;
    let widen = |phase: &str, path: &str| fgos_work_item::model::item::LiveWiden {
        phase: phase.into(),
        path: path.into(),
        reason: "criterion 1".into(),
    };
    let body = format!(
        "## Acceptance criteria\n\n1. One.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | done |\n| 2 | b | - | `src/**` | 1 | running |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);
    let widens = vec![
        widen("1", "lib/one.rs"),
        widen("2", "src/covered.rs"),
        widen("9", "lib/gone.rs"),
    ];
    let record = BTreeMap::from([(
        "plan:p".to_owned(),
        ArtifactFacts {
            widens: widens.clone(),
            ..ArtifactFacts::default()
        },
    )]);
    let plan = plan_on_record(read_plan("p", &original).unwrap(), &record);
    assert_eq!(plan.footprint, ["src/**", "lib/one.rs", "lib/gone.rs"]);
    assert_eq!(plan.phases[0].footprint, ["src/**", "lib/one.rs"]);
    assert_eq!(plan.phases[1].footprint, ["src/**"]);
    let text = text_with_widens(&original, &widens, None).unwrap();
    // The record's status, not the file's word, judges the edited plan; without one the widen is refused by
    // name, never dropped.
    let unknown = original.replacen("status: ", "status: unknown-", 1);
    assert_ne!(unknown, original);
    let on_record = text_with_widens(&unknown, &widens, Some("running")).unwrap();
    assert!(on_record.contains("- lib/one.rs"), "{on_record}");
    let refused = text_with_widens(&unknown, &widens, None).unwrap_err();
    assert_eq!(refused.code(), "plan-reread-failed", "{refused}");
    assert!(
        text.contains("- lib/one.rs") && text.contains("`lib/one.rs`"),
        "{text}"
    );
    assert!(!text.contains("lib/gone.rs"), "{text}");
}

// No other test reads a plan whose file status would change how the rest of the file is judged.
#[test]
fn the_recorded_status_not_the_files_says_how_strictly_a_plan_is_read() {
    use fgos_supervision::portfolio::read_plan_on_record;
    let record = |status: &str| {
        BTreeMap::from([(
            "plan:p".to_owned(),
            ArtifactFacts {
                status: Some(status.to_owned()),
                ..ArtifactFacts::default()
            },
        )])
    };
    // No phase table: a plan still being written may be so, a ready or running one may not.
    let file = |status: &str| format!("---\nstatus: {status}\n---\n\nbody\n");

    let draft = read_plan_on_record("p", &file("running"), &record("draft")).unwrap();
    assert_eq!(draft.status, "draft");
    let refused = read_plan_on_record("p", &file("done"), &record("running")).unwrap_err();
    assert_eq!(refused.code(), "phase-table-missing");
    let unknown = read_plan_on_record("p", &file("finished"), &record("draft")).unwrap();
    assert_eq!(unknown.status, "draft");
}

#[test]
fn widened_text_writes_both_copies_when_path_is_new_to_both() {
    let body = format!(
        "## Acceptance criteria\n\n1. Criterion one.\n2. Criterion two.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);
    let widened =
        widened_text(&original, "1", &["packages/supervision/rust/src/lib.rs"], 2).unwrap();
    assert!(widened.text.is_some());
    assert_eq!(widened.added, ["packages/supervision/rust/src/lib.rs"]);
    assert!(widened.unchanged.is_empty());
    assert_eq!(widened.criterion_text, "Criterion two.");

    let edited = widened.text.unwrap();
    let read = read_plan("p", &edited).unwrap();
    assert!(read
        .footprint
        .contains(&"packages/supervision/rust/src/lib.rs".to_string()));
    assert!(read.phases[0]
        .footprint
        .contains(&"packages/supervision/rust/src/lib.rs".to_string()));
}

#[test]
fn widened_text_keeps_every_other_byte_of_plan_md() {
    let body = format!(
        "# Title\n\nSome introductory notes.\n\n## Acceptance criteria\n\n1. First criterion.\n2. Second criterion.\n\n## Phases\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n| 2 | b | 1 | `tests/**` | 2 | ready |\n\nSome trailing notes.\n"
    );
    let original = text_with("# Frontmatter comment\nfootprint:\n  - src/**\n", &body);
    let widened = widened_text(&original, "1", &["lib/new_module.rs"], 1).unwrap();
    let edited = widened.text.unwrap();

    let expected = format!(
        "---\ntitle: t\nstatus: ready\npriority: P1\ncreated: 2026-11-01\n# Frontmatter comment\nfootprint:\n  - src/**\n  - lib/new_module.rs\n---\n\n# Title\n\nSome introductory notes.\n\n## Acceptance criteria\n\n1. First criterion.\n2. Second criterion.\n\n## Phases\n\n{HEAD}| 1 | a | - | `src/**`, `lib/new_module.rs` | 1 | ready |\n| 2 | b | 1 | `tests/**` | 2 | ready |\n\nSome trailing notes.\n"
    );
    assert_eq!(edited, expected);
}

#[test]
fn widened_text_canonicalizes_phase_cell_entries_before_comparing() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `./src/existing.rs` | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);
    let widened = widened_text(&original, "1", &["src/existing.rs"], 1).unwrap();
    assert!(widened.text.is_none());
    assert!(widened.added.is_empty());
    assert_eq!(widened.unchanged, ["src/existing.rs"]);
}

#[test]
fn widened_text_refuses_when_comment_inside_footprint_list() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  # comment inside list\n  - src/**\n", &body);
    let err = widened_text(&original, "1", &["tests/new.rs"], 1).unwrap_err();
    assert_eq!(err.code(), "comment-would-be-lost");
}

#[test]
fn widened_text_treats_covered_path_as_frontmatter_noop_and_adds_to_phase_cell() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `src/existing.rs` | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);
    let widened = widened_text(&original, "1", &["src/new.rs"], 1).unwrap();
    assert!(widened.text.is_some());
    assert_eq!(widened.added, ["src/new.rs"]);
    assert!(widened.unchanged.is_empty());

    let edited = widened.text.unwrap();
    let read = read_plan("p", &edited).unwrap();
    // Frontmatter was NOT modified because src/** already covers src/new.rs
    assert_eq!(read.footprint, ["src/**"]);
    // Phase 1 footprint cell added src/new.rs
    assert_eq!(read.phases[0].footprint, ["src/existing.rs", "src/new.rs"]);
}

#[test]
fn widened_text_returns_none_and_reports_unchanged_when_neither_copy_changes() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);
    let widened = widened_text(&original, "1", &["src/**"], 1).unwrap();
    assert!(widened.text.is_none());
    assert!(widened.added.is_empty());
    assert_eq!(widened.unchanged, ["src/**"]);
    assert_eq!(widened.criterion_text, "Item one.");
}

#[test]
fn widened_text_refuses_when_plan_is_not_widenable() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n"
    );
    for status in ["draft", "done", "withdrawn"] {
        let text = format!("---\ntitle: t\nstatus: {status}\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/**\n---\n\n{body}");
        let err = widened_text(&text, "1", &["src/foo.rs"], 1).unwrap_err();
        assert_eq!(err.code(), "plan-not-widenable", "{status}");
    }
}

#[test]
fn widened_text_refuses_when_criterion_is_not_found() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);
    let err = widened_text(&original, "1", &["src/foo.rs"], 2).unwrap_err();
    assert_eq!(err.code(), "criterion-not-found");

    let no_criteria_body = format!("{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n");
    let original_no_criteria = text_with("footprint:\n  - src/**\n", &no_criteria_body);
    let err = widened_text(&original_no_criteria, "1", &["src/foo.rs"], 1).unwrap_err();
    assert_eq!(err.code(), "criterion-not-found");
}

#[test]
fn widened_text_refuses_when_phase_is_not_found_or_ended() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | src/** | 1 | ready |\n| 2 | b | 1 | tests/** | 2 | done |\n| 3 | c | 2 | docs/** | 3 | withdrawn |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);

    // Missing phase id
    let err = widened_text(&original, "99", &["src/foo.rs"], 1).unwrap_err();
    assert_eq!(err.code(), "phase-not-found");

    // Phase 2 is done
    let err = widened_text(&original, "2", &["src/foo.rs"], 1).unwrap_err();
    assert_eq!(err.code(), "phase-not-found");

    // Phase 3 is withdrawn
    let err = widened_text(&original, "3", &["src/foo.rs"], 1).unwrap_err();
    assert_eq!(err.code(), "phase-not-found");
}

#[test]
fn widened_text_refuses_invalid_footprint_entries() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | src/** | 1 | ready |\n"
    );
    let original = text_with("footprint:\n  - src/**\n", &body);

    for bad in [
        "-leading-dash",
        "./-leading-dash",
        "",
        "/abs/path",
        "../escape",
    ] {
        let err = widened_text(&original, "1", &[bad], 1).unwrap_err();
        assert_eq!(err.code(), "footprint-entry-invalid", "{bad}");
    }
}

fn parked_plan(second_status: &str) -> Plan {
    let text = format!(
        "---\ntitle: t\nstatus: running\npriority: P2\ncreated: 2026-11-01\nlead: head:lead-project-parked\nhost: m1\nfootprint:\n  - x/\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | [a](phase-01.md) | - | `x/` | 1 | done |\n| 2 | [b](phase-02.md) | - | `y/` | 2 | parked |\n| 3 | [c](phase-03.md) | - | `z/` | 2 | {second_status} |\n"
    );
    let mut plan = read_plan("parked", &text).unwrap();
    let park = |reason: &str, lifts: &str| {
        Some(fgos_supervision::portfolio::Parked {
            reason: reason.to_string(),
            lifts: lifts.to_string(),
        })
    };
    plan.phases[1].parked = park("waits on the owner", "q-abc123");
    if second_status == "parked" {
        plan.phases[2].parked = park("another plan lands first", "plan-two");
    }
    plan
}

#[test]
fn a_running_plan_whose_remaining_phases_are_all_parked_is_reported_parked_with_reason_and_lifter_and_not_restarted(
) {
    use fgos_supervision::{supervisor, wake::Holder};
    let view = |plan: Plan| {
        supervisor::plans(
            &[plan],
            &[],
            &Default::default(),
            &[],
            "project",
            "p1",
            &|_| Holder::NotLive,
            2,
            "m1",
            &[],
        )
    };
    let all = view(parked_plan("parked"));
    assert_eq!(
        all.rows[0].lead_live,
        Some(false),
        "no live lead: reported, and not offered for restart because the row is parked"
    );
    assert!(all.rows[0].parked.is_some());
    assert_eq!(all.to_json()["plans"][0]["leadLive"], false);
    let live = supervisor::plans(
        &[parked_plan("parked")],
        &[],
        &Default::default(),
        &[],
        "project",
        "p1",
        &|_| Holder::Live {
            project_id: "p1".to_string(),
        },
        2,
        "m1",
        &[],
    );
    assert_eq!(live.rows[0].lead_live, Some(true));
    assert!(live.rows[0].parked.is_some());
    assert_eq!(live.to_json()["plans"][0]["leadLive"], true);
    assert_eq!(
        all.to_json()["plans"][0]["parked"],
        serde_json::json!([
            {"phase": "2", "reason": "waits on the owner", "lifts": "q-abc123"},
            {"phase": "3", "reason": "another plan lands first", "lifts": "plan-two"}
        ])
    );
    // One parked phase beside a ready one changes nothing.
    let mixed = view(parked_plan("ready"));
    assert_eq!(mixed.rows[0].lead_live, Some(false));
    assert!(mixed.rows[0].parked.is_none());
    assert_eq!(
        mixed.to_json()["plans"][0]["parkedSome"][0]["lifts"],
        "q-abc123",
        "a park beside other work is still shown"
    );
}

#[test]
fn only_a_phase_row_may_be_parked_and_the_vocabulary_lists_it_once() {
    let vocab = fgos_supervision::portfolio::vocabulary();
    assert!(vocab.phase_statuses.contains(&"parked".to_string()));
    assert!(!vocab.statuses.contains(&"parked".to_string()));
    let body = format!("{HEAD}| 1 | t | - | `x/` | 1 | ready |\n");
    let text = text_with("", &body).replace("status: ready", "status: parked");
    assert_eq!(
        read_plan("p", &text).unwrap_err().code(),
        "plan-status-unknown"
    );
}

#[test]
fn a_lane_the_vocabulary_does_not_name_is_refused_when_the_plan_is_read() {
    let text =
        "---\ntitle: t\nlane: turbo\nstatus: draft\npriority: P2\ncreated: 2026-12-13\n---\n";
    let refused = read_plan("x", text).unwrap_err();
    assert_eq!(refused.code(), "plan-frontmatter-entry-invalid");
    assert!(refused.to_string().contains("turbo"), "{refused}");
}

#[test]
fn a_plans_head_name_is_the_one_in_its_recorded_lead_and_the_derived_name_only_when_none_is_recorded(
) {
    use fgos_supervision::portfolio::lead_head_name;
    let file = "---\ntitle: t\nstatus: running\npriority: P1\ncreated: 2026-11-01\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | x/ | 1 | todo |\n";
    let mut plan = read_plan("261209-0854-land-and-run-fail-early", file).unwrap();
    assert_eq!(
        lead_head_name(&plan, "forgent"),
        head_name("forgent", "261209-0854-land-and-run-fail-early")
    );
    plan.lead = Some("head:lead-forgent-261209-0854-land-and".to_owned());
    assert_eq!(
        lead_head_name(&plan, "forgent"),
        "forgent-261209-0854-land-and"
    );
}

// ---- pin (hard) and hint (soft): host-aware claims --------------------------------------------

#[test]
fn a_plan_takes_the_pin_of_the_record_or_of_the_row_it_cites_and_a_claim_host_beats_both() {
    let text = "---\ntitle: t\nstatus: ready\npriority: P1\ncreated: 2026-12-01\nsource:\n  - p-aaaaaaaaaa\n---\n\n| ID | Title | DependsOn | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 1 | a | - | x/ | 1 | todo |\n";
    let plan = read_plan("p", text).unwrap();
    let ready = ArtifactFacts {
        status: Some("ready".to_owned()),
        ..ArtifactFacts::default()
    };
    let row = ArtifactFacts {
        pin: Some("m2".to_owned()),
        ..ArtifactFacts::default()
    };
    let mut facts = BTreeMap::from([("plan:p".to_owned(), ready.clone())]);
    assert_eq!(plan_on_record(plan.clone(), &facts).host, None);
    // The row it cites pins: the plan inherits it.
    facts.insert("p-aaaaaaaaaa".to_owned(), row);
    let inherited = plan_on_record(plan.clone(), &facts);
    assert_eq!(inherited.host.as_deref(), Some("m2"));
    // Its own pin wins over the row's.
    facts.insert(
        "plan:p".to_owned(),
        ArtifactFacts {
            pin: Some("m4".to_owned()),
            ..ready.clone()
        },
    );
    assert_eq!(
        plan_on_record(plan.clone(), &facts).host.as_deref(),
        Some("m4")
    );
    // Once claimed, the plan is where its claim is.
    facts.insert(
        "plan:p".to_owned(),
        ArtifactFacts {
            holder: Some("lead".to_owned()),
            host: Some("m5".to_owned()),
            pin: Some("m4".to_owned()),
            ..ready
        },
    );
    assert_eq!(plan_on_record(plan, &facts).host.as_deref(), Some("m5"));
}

#[test]
fn a_widen_is_judged_by_the_recorded_status_when_the_file_still_says_draft() {
    let body = format!(
        "## Acceptance criteria\n\n1. Item one.\n\n{HEAD}| 1 | a | - | `src/**` | 1 | ready |\n"
    );
    let text = format!("---\ntitle: t\nstatus: draft\npriority: P1\ncreated: 2026-11-01\nfootprint:\n  - src/**\n---\n\n{body}");
    let judged = |text: &str, plan: &str, phase: Option<&str>| {
        widened_text_on_record(text, "1", &["lib/new.rs"], 1, Some(plan), phase)
    };
    assert_eq!(
        judged(&text, "running", None).unwrap().added,
        ["lib/new.rs"]
    );
    assert_eq!(
        judged(&text, "done", None).unwrap_err().code(),
        "plan-not-widenable"
    );
    // The recorded phase status judges too, whatever the table says.
    assert_eq!(
        judged(&text, "running", Some("done")).unwrap_err().code(),
        "phase-not-found"
    );
    let ended = text.replace("| 1 | ready |", "| 1 | done |");
    assert!(judged(&ended, "running", Some("running")).is_ok());
}

#[test]
fn a_lead_counts_as_parked_only_when_none_of_its_running_plans_has_work_left() {
    use fgos_supervision::portfolio::parked_leads;
    let led = |status: &str, lead: &str| {
        let mut plan = parked_plan(status);
        plan.lead = Some(lead.to_owned());
        plan
    };
    let parked = parked_leads(&[
        led("parked", "head:lead-stopped"),
        led("todo", "head:lead-working"),
        led("parked", "head:lead-both"),
        led("todo", "head:lead-both"),
    ]);
    assert_eq!(
        parked.into_iter().collect::<Vec<_>>(),
        ["head:lead-stopped"]
    );
}

// Why no existing test proves it: only a shaper starts on an unsettled discussion, and resumes a paused one.
#[test]
fn a_shaper_claims_an_unsettled_discussion_and_a_paused_one_is_open_again_once_claimed() {
    let take = |record: &Record| {
        claim_planner_on_record(
            record,
            "discussion:ds-aaaaaaaaaa",
            "head:shaper-d",
            "m1",
            &SHAPER_INPUT,
        )
    };
    for (status, reopened) in [("open", false), ("paused", true)] {
        let record = discussion_record(status);
        assert_eq!(take(&record), Ok(PlannerClaim::Claim), "{status}");
        assert_eq!(!record.statuses.borrow().is_empty(), reopened, "{status}");
    }
    assert_eq!(take(&Record::default()), Ok(PlannerClaim::Claim));
    assert_eq!(
        take(&discussion_record("settled")),
        Err("discussion-not-open".to_owned())
    );
}

// Why no existing test proves it: the test above reopens with a write that succeeds; a write that fails, or a death
// before it, leaves the claim and the paused status apart.
#[test]
fn a_reopening_that_fails_leaves_no_claim_and_a_restart_that_holds_one_reopens() {
    let take = |record: &Record| {
        claim_planner_on_record(
            record,
            "discussion:ds-aaaaaaaaaa",
            "head:shaper-d",
            "m1",
            &SHAPER_INPUT,
        )
    };
    let mut record = discussion_record("paused");
    record.refuse_status = true;
    assert_eq!(take(&record), Err("store-busy".to_owned()));
    assert!(record.claims.borrow().is_empty());

    let mut record = discussion_record("paused");
    let facts = record
        .artifacts
        .get_mut("discussion:ds-aaaaaaaaaa")
        .unwrap();
    facts.host = Some("m1".to_owned());
    facts.holder = Some("head:shaper-d".to_owned());
    assert_eq!(take(&record), Ok(PlannerClaim::Ours));
    assert_eq!(
        *record.statuses.borrow(),
        [("discussion:ds-aaaaaaaaaa".to_owned(), "open".to_owned())]
    );
    assert!(record.claims.borrow().is_empty());
}

// Why no existing test proves it: the release rules are asked of given statuses; this is when they are read.
#[test]
fn a_claim_judged_ended_is_kept_when_the_record_no_longer_says_so_right_before_its_release() {
    let row_over = |artifacts: &BTreeMap<String, ArtifactFacts>| {
        Ok(row_claim_ended(&[artifacts
            .get("discussion:ds-aaaaaaaaaa")
            .and_then(|facts| facts.status.clone())]))
    };
    let read = discussion_record("paused").artifacts;
    for (now, ended) in [("paused", true), ("open", false)] {
        assert_eq!(
            still_ended(&discussion_record(now), &read, &row_over),
            Ok(ended),
            "{now}"
        );
    }
}

// Why no existing test proves it: this row input asks for no `Done when` and no discussion.
#[test]
fn an_unshaped_proposed_row_is_claimed_without_a_done_when_or_a_discussion() {
    let claim = |status: &str| {
        let mut record = Record::default();
        record
            .rows
            .insert("p-aaaaaaaaaa".to_owned(), status.to_owned());
        claim_planner_on_record(
            &record,
            "discussion:p-aaaaaaaaaa",
            "head:shaper-d",
            "m1",
            &UNSHAPED_ROW_INPUT,
        )
    };
    assert_eq!(UNSHAPED_ROW_INPUT.needs_heading, None);
    assert_eq!(claim("proposed"), Ok(PlannerClaim::Claim));
    assert_eq!(claim("done"), Err("row-not-ready".to_owned()));
}

// Why no existing test proves it: a claim the record still names after a release cut off behind its ref delete
// reserves nothing, and only origin can say who holds it now.
#[test]
fn a_recorded_claim_is_ours_only_while_origin_holds_it_and_is_taken_again_when_origin_has_none() {
    let take = |origin: Option<Option<(&str, &str)>>| {
        let mut record = discussion_record("settled");
        let facts = record
            .artifacts
            .get_mut("discussion:ds-aaaaaaaaaa")
            .unwrap();
        facts.host = Some("m1".to_owned());
        facts.holder = Some("head:planner-d".to_owned());
        record.origin = origin.map(|held| held.map(|(h, who)| (h.to_owned(), who.to_owned())));
        let answer = claim_planner_on_record(
            &record,
            "discussion:ds-aaaaaaaaaa",
            "head:planner-d",
            "m1",
            &DISCUSSION_INPUT,
        );
        let taken = record.claims.borrow().len();
        (answer, taken)
    };
    assert_eq!(take(None), (Ok(PlannerClaim::Ours), 0));
    assert_eq!(take(Some(None)), (Ok(PlannerClaim::Claim), 1));
    assert_eq!(
        take(Some(Some(("m2", "head:planner-d")))),
        (
            Ok(PlannerClaim::Refused("held-other-machine:m2".to_owned())),
            0
        )
    );
    assert_eq!(
        take(Some(Some(("m1", "discover:p-x")))),
        (
            Ok(PlannerClaim::Refused(
                "held-claimed:discover:p-x".to_owned()
            )),
            0
        )
    );
}

// Why no existing test proves it: a row's claim ends on the statuses of its discussions, never on its own.
#[test]
fn a_rows_claim_ends_only_once_every_discussion_it_stands_on_is_settled_or_paused() {
    let claimed = |statuses: &[Option<&str>]| -> Vec<Option<String>> {
        statuses
            .iter()
            .map(|status| status.map(str::to_owned))
            .collect()
    };
    for (statuses, ended) in [
        (&[][..], false),
        (&[Some("open")][..], false),
        (&[None][..], false),
        (&[Some("settled"), Some("open")][..], false),
        (&[Some("settled")][..], true),
        (&[Some("paused"), Some("settled")][..], true),
    ] {
        assert_eq!(row_claim_ended(&claimed(statuses)), ended, "{statuses:?}");
    }
}

// Why no existing test proves it: which recorded facts end a claim is new, and each persona ends on its own.
#[test]
fn a_shaper_claim_ends_with_its_discussion_and_a_planner_claim_with_its_plans() {
    for (holder, status, ended) in [
        ("head:shaper-d", "settled", true),
        ("head:shaper-d", "paused", true),
        ("head:shaper-d", "open", false),
        ("head:planner-d", "settled", false),
        ("discover:p-aaaaaaaaaa", "paused", false),
    ] {
        assert_eq!(
            shaper_claim_ended(holder, Some(status)),
            ended,
            "{holder} {status}"
        );
    }
    let named = ["plans/discussions/ds-aaaaaaaaaa-topic/DISCUSSION.md".to_owned()];
    let row = ["p-bbbbbbbbbb".to_owned()];
    let other = ["p-cccccccccc".to_owned()];
    let ends = |address: &str, holder: &str, statuses: &[(&[String], &str)]| {
        planner_claim_ended(address, holder, statuses)
    };
    for status in ["ready", "running", "done", "withdrawn"] {
        assert!(ends(
            "discussion:ds-aaaaaaaaaa-topic",
            "head:planner-d",
            &[(&named, status)]
        ));
        assert!(ends(
            "discussion:p-bbbbbbbbbb",
            "head:planner-d",
            &[(&row, status)]
        ));
    }
    let planning = [(&row[..], "ready"), (&row[..], "draft")];
    assert!(!ends(
        "discussion:p-bbbbbbbbbb",
        "head:planner-d",
        &planning
    ));
    let elsewhere = [(&other[..], "done")];
    assert!(!ends(
        "discussion:p-bbbbbbbbbb",
        "head:planner-d",
        &elsewhere
    ));
    assert!(!ends(
        "discussion:p-bbbbbbbbbb",
        "head:shaper-d",
        &[(&row, "done")]
    ));
}

// Why no existing test proves it: a claim of closed work ends whatever its holder, which no holder's rule says.
#[test]
fn only_done_and_withdrawn_close_the_work_of_a_claim() {
    use fgos_supervision::portfolio::work_closed;
    for status in ["done", "withdrawn"] {
        assert!(work_closed(Some(status)), "{status}");
    }
    for status in [
        "draft", "open", "ready", "running", "parked", "paused", "settled",
    ] {
        assert!(!work_closed(Some(status)), "{status}");
    }
    assert!(!work_closed(None));
}

// Why no existing test proves it: none has a reopening whose claim fails.
#[test]
fn a_reopening_start_whose_claim_fails_writes_no_status() {
    let take = |refusal: Option<&str>| {
        let mut record = discussion_record("paused");
        record.refuse_claim = refusal.map(str::to_owned);
        let answer = claim_planner_on_record(
            &record,
            "discussion:ds-aaaaaaaaaa",
            "head:shaper-d",
            "m1",
            &fgos_supervision::portfolio::SHAPER_INPUT,
        );
        let written: Vec<String> = record
            .statuses
            .borrow()
            .iter()
            .map(|(_, status)| status.clone())
            .collect();
        (answer, written)
    };
    let (answer, written) = take(Some("claims-unavailable"));
    assert_eq!(answer, Err("claims-unavailable".to_owned()));
    assert!(written.is_empty(), "{written:?}");
    let (answer, written) = take(Some("held-other-machine:m2"));
    assert!(matches!(answer, Ok(PlannerClaim::Refused(_))));
    assert!(written.is_empty(), "{written:?}");
    let (answer, written) = take(None);
    assert_eq!(answer, Ok(PlannerClaim::Claim));
    assert_eq!(written, ["open"]);
}
