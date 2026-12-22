//! The plan-file guard's rules, as byte cases of `plan_file_change`: the owning proofs of the rules that moved out
//! of the land door (footprint, host, marker) and the branch claim rule that left the land-time checkpoint, judged
//! under the plan model the coding pack declares. The head land frame's port that hands it the bytes and the models
//! is proven where the port lives.
use fgos_supervision::plan_guard::{
    frontmatter_entries, model_for, plan_file_change, string_key_in, PlanFileRefusal, PlanModel,
    PlanRules,
};

/// The model `domains/coding/pack.yaml` declares.
fn coding() -> Vec<PlanModel> {
    vec![PlanModel {
        contract: "plan-v1".into(),
        files: "plans/*/plan.md".into(),
    }]
}

/// Every rule on.
const ALL: PlanRules = PlanRules {
    footprint: true,
    host: true,
    marker: true,
    claim: true,
    lane: true,
};

const PLAN_PATH: &str = "plans/260101-0000-demo/plan.md";

const LEAD: PlanRules = PlanRules {
    footprint: true,
    host: true,
    marker: true,
    claim: false,
    lane: true,
};

/// What every paths land of a head is held to: host and marker, no footprint.
const HEAD: PlanRules = PlanRules {
    footprint: false,
    host: true,
    marker: true,
    claim: false,
    lane: true,
};

fn plan_text(footprint: &[&str]) -> String {
    let lines: String = footprint.iter().map(|f| format!("  - {f}\n")).collect();
    format!("---\ncontract: plan-v1\ntitle: demo\nstatus: running\npriority: P2\nfootprint:\n{lines}created: 2026-01-01\n---\n\n# Demo\n\n## Phases\n\n| Phase | Title | Depends on | Footprint | Wave | Status |\n|---|---|---|---|---|---|\n| 01 | one | - | src/** | 1 | pending |\n")
}

/// The plan text with a `host` line (and the given status) added to its frontmatter.
fn plan_with_host(status: &str, host: Option<&str>) -> String {
    let text = plan_text(&["src/**"]).replace("status: running", &format!("status: {status}"));
    match host {
        Some(h) => text.replace("priority: P2", &format!("priority: P2\nhost: {h}")),
        None => text,
    }
}

fn judge(trunk: Option<&str>, new: Option<&str>, rules: PlanRules) -> Result<(), PlanFileRefusal> {
    plan_file_change(
        &coding(),
        PLAN_PATH,
        trunk.map(str::as_bytes),
        new.map(str::as_bytes),
        rules,
    )
}

#[test]
fn a_lead_change_to_the_footprint_of_its_plan_file_refuses() {
    let refusal = judge(
        Some(&plan_text(&["src/**"])),
        Some(&plan_text(&["src/**", "docs/**"])),
        LEAD,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(
        refusal
            .detail
            .contains("changes the footprint of its own plan"),
        "{refusal}"
    );
    // Emptying the footprint is a change too.
    let refusal = judge(Some(&plan_text(&["src/**"])), Some(&plan_text(&[])), LEAD).unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
}

#[test]
fn a_lead_that_deletes_its_plan_file_is_refused() {
    let refusal = judge(Some(&plan_text(&["src/**"])), None, LEAD).unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(refusal.detail.contains("is deleted"), "{refusal}");
    // Without the footprint rule a deletion is no other rule's business.
    judge(Some(&plan_text(&["src/**"])), None, HEAD).unwrap();
}

#[test]
fn a_lead_plan_file_whose_new_bytes_cannot_be_read_refuses_with_the_footprint_code() {
    let refusal = judge(Some(&plan_text(&["src/**"])), Some("not a plan\n"), LEAD).unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
    assert!(
        refusal
            .detail
            .contains("committed footprint cannot be read"),
        "{refusal}"
    );
    // An unreadable trunk footprint cannot be shown to be kept.
    let refusal = judge(Some("not a plan\n"), Some(&plan_text(&["src/**"])), LEAD).unwrap_err();
    assert_eq!(refusal.code, "footprint-change-refused", "{refusal}");
}

#[test]
fn a_lead_edit_of_its_plan_file_that_keeps_the_footprint_set_passes() {
    // The list is reordered and the body edited; the footprint is the same set.
    let mut text = plan_text(&["docs/**", "src/**"]);
    text.push_str("\nA note.\n");
    judge(Some(&plan_text(&["src/**", "docs/**"])), Some(&text), LEAD).unwrap();
}

#[test]
fn a_change_to_the_host_of_a_running_plan_refuses_for_every_head() {
    for (before, after) in [(None, "machine-b"), (Some("machine-a"), "machine-b")] {
        let refusal = judge(
            Some(&plan_with_host("running", before)),
            Some(&plan_with_host("running", Some(after))),
            HEAD,
        )
        .unwrap_err();
        assert_eq!(refusal.code, "host-change-refused", "{refusal}");
        assert!(refusal.detail.contains(PLAN_PATH), "{refusal}");
    }
}

#[test]
fn the_admission_change_that_writes_host_while_turning_a_plan_running_passes() {
    judge(
        Some(&plan_with_host("ready", None)),
        Some(&plan_with_host("running", Some("machine-a"))),
        HEAD,
    )
    .unwrap();
}

#[test]
fn a_ready_plan_may_change_its_host_and_a_running_one_may_change_its_body() {
    judge(
        Some(&plan_with_host("ready", Some("machine-a"))),
        Some(&plan_with_host("ready", Some("machine-b"))),
        HEAD,
    )
    .unwrap();
    let mut text = plan_with_host("running", Some("machine-b"));
    text.push_str("\nA note.\n");
    judge(
        Some(&plan_with_host("running", Some("machine-b"))),
        Some(&text),
        HEAD,
    )
    .unwrap();
}

#[test]
fn without_the_footprint_rule_a_footprint_change_passes() {
    judge(
        Some(&plan_text(&["src/**"])),
        Some(&plan_text(&["docs/**"])),
        HEAD,
    )
    .unwrap();
}

#[test]
fn dropping_the_plan_v1_marker_refuses_and_a_legacy_plan_without_it_passes() {
    let without_marker = plan_text(&["src/**"]).replace("contract: plan-v1\n", "");
    let marker_only = PlanRules {
        marker: true,
        ..PlanRules::default()
    };
    let refusal = judge(
        Some(&plan_text(&["src/**"])),
        Some(&without_marker),
        marker_only,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "plan-contract-marker-removed", "{refusal}");
    assert!(refusal.detail.contains(PLAN_PATH), "{refusal}");
    // A legacy plan without the marker lands a status edit.
    let legacy_before = without_marker.replace("status: running", "status: pending");
    let legacy_after = without_marker.replace("status: running", "status: done");
    judge(Some(&legacy_before), Some(&legacy_after), LEAD).unwrap();
    // A second model with its own glob and id keeps its own marker, and the coding id is no marker of it.
    let models = [
        coding().remove(0),
        PlanModel {
            contract: "brief-v1".into(),
            files: "briefs/*/brief.md".into(),
        },
    ];
    let brief = "briefs/q1/brief.md";
    let marked = plan_text(&["src/**"]).replace("plan-v1", "brief-v1");
    let unmarked = marked.replace("contract: brief-v1\n", "");
    let refusal = plan_file_change(
        &models,
        brief,
        Some(marked.as_bytes()),
        Some(unmarked.as_bytes()),
        marker_only,
    )
    .unwrap_err();
    assert_eq!(refusal.code, "plan-contract-marker-removed", "{refusal}");
    assert!(refusal.detail.contains("`contract: brief-v1`"), "{refusal}");
    plan_file_change(
        &models,
        brief,
        Some(plan_text(&["src/**"]).as_bytes()),
        Some(without_marker.as_bytes()),
        marker_only,
    )
    .unwrap();
}

// The claim lines left the land-time checkpoint (its import refused a claim fact off the claim path); no other proof
// judges a branch's claim lines.
#[test]
fn a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass() {
    let claim = PlanRules {
        marker: true,
        claim: true,
        ..PlanRules::default()
    };
    let trunk = plan_text(&["src/**"]);
    for (key, value) in [
        ("lead", "lead:S9"),
        ("planner", "head:planner-x"),
        ("host", "machine-b"),
        ("base", "abc"),
    ] {
        let edited = trunk.replace("priority: P2", &format!("priority: P2\n{key}: {value}"));
        let refusal = judge(Some(&trunk), Some(&edited), claim).unwrap_err();
        assert_eq!(refusal.code, "claim-not-held", "{key}: {refusal}");
        assert!(refusal.detail.contains(&format!("`{key}`")), "{refusal}");
        // A plan file the branch adds carries no claim line either; removing one is a change too.
        assert_eq!(
            judge(None, Some(&edited), claim).unwrap_err().code,
            "claim-not-held"
        );
        assert_eq!(
            judge(Some(&edited), Some(&trunk), claim).unwrap_err().code,
            "claim-not-held"
        );
        // Without the rule (a paths land renders the record's claim lines), the same edit passes.
        judge(
            Some(&trunk),
            Some(&edited),
            PlanRules {
                claim: false,
                ..claim
            },
        )
        .unwrap();
    }
    // A status or phase edit that keeps the claim lines lands, and so does a new plan without them or a deletion.
    let held = trunk.replace(
        "priority: P2",
        "priority: P2\nlead: lead:S1\nhost: machine-a",
    );
    judge(
        Some(&held),
        Some(&held.replace("| pending |", "| done |")),
        claim,
    )
    .unwrap();
    judge(None, Some(&trunk), claim).unwrap();
    judge(Some(&held), None, claim).unwrap();
    // A covered file with no `contract:` id, or one no model declares, is still held to the claim rule: leaving the
    // marker out does not leave the guard.
    let lead_line = trunk.replace("priority: P2", "priority: P2\nlead: lead:S9");
    for unmarked in [
        lead_line.replace("contract: plan-v1\n", ""),
        lead_line.replace("plan-v1", "made-up-v9"),
    ] {
        assert_eq!(
            judge(None, Some(&unmarked), claim).unwrap_err().code,
            "claim-not-held"
        );
    }
}

#[test]
fn a_path_that_is_not_a_plan_file_and_an_unchanged_plan_file_always_pass() {
    let broken = Some("not a plan\n".as_bytes());
    let claimed = plan_text(&["src/**"]).replace("priority: P2", "priority: P2\nlead: lead:S9");
    // A file no declared model covers is not judged, with every rule on; with no model, not even a plan path is.
    for (models, path) in [
        (coding(), "plans/260101-0000-demo/phase-01.md"),
        (coding(), "plans/a/b/plan.md"),
        (coding(), "docs/notes/plan.md"),
        (Vec::new(), PLAN_PATH),
    ] {
        plan_file_change(&models, path, broken, None, ALL).unwrap();
        plan_file_change(&models, path, None, Some(claimed.as_bytes()), ALL).unwrap();
    }
    let text = plan_text(&["src/**"]);
    judge(Some(&text), Some(&text), LEAD).unwrap();
}

#[test]
fn the_frontmatter_readers_the_checkpoint_reuses_read_the_plan_shape() {
    let models = coding();
    assert_eq!(model_for(&models, PLAN_PATH), models.first());
    assert_eq!(model_for(&models, "plans/plan.md"), None);
    assert_eq!(model_for(&models, "plans//plan.md"), None);
    let text = plan_with_host("running", Some("machine-a"));
    assert_eq!(
        string_key_in(PLAN_PATH, text.as_bytes(), "host").as_deref(),
        Some("machine-a")
    );
    assert_eq!(string_key_in(PLAN_PATH, text.as_bytes(), "missing"), None);
    let entries = frontmatter_entries(PLAN_PATH, text.as_bytes()).unwrap();
    assert!(entries.iter().any(|(k, _)| k == "footprint"));
    assert!(frontmatter_entries(PLAN_PATH, b"---\nstatus: open\n").is_err());
    assert!(frontmatter_entries(PLAN_PATH, b"no fence\n").is_err());
}

// The fast lane's approved frame hangs on the `lane` line; no other rule reads it.
#[test]
fn a_land_that_adds_drops_or_changes_the_lane_of_a_plan_the_trunk_has_refuses_whatever_its_status()
{
    let lane = PlanRules {
        lane: true,
        ..PlanRules::default()
    };
    for status in ["ready", "running", "done"] {
        let normal =
            plan_text(&["src/**"]).replace("status: running", &format!("status: {status}"));
        let fast = normal.replace("priority: P2", "priority: P2\nlane: fast");
        let other = normal.replace("priority: P2", "priority: P2\nlane: slow");
        for (before, after) in [(&normal, &fast), (&fast, &normal), (&fast, &other)] {
            let refusal = judge(Some(before), Some(after), lane).unwrap_err();
            assert_eq!(refusal.code, "lane-change-refused", "{status}: {refusal}");
        }
        // The fast-lane door's first land adds the file, and an edit that keeps the lane lands.
        judge(None, Some(&fast), lane).unwrap();
        judge(
            Some(&fast),
            Some(&fast.replace("| pending |", "| done |")),
            lane,
        )
        .unwrap();
    }
}
