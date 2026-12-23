//! The stage is derived from facts; a hand-written stage is refused.

use fgos_work_item::model::refusal::code;
use fgos_work_item::model::stage::{
    derive_stage, is_last_stage, reject_hand_written, StageDecl, StageInput,
};

fn coding() -> Vec<StageDecl> {
    vec![
        StageDecl::new("discover", &["discovery"]),
        StageDecl::new("exploring", &["exploring"]),
        StageDecl::new("plan", &["planning"]),
        StageDecl::new("execute", &["executing"]),
        StageDecl::new("retrospective", &["retro"]),
        StageDecl::new("cleanup", &["clean"]),
    ]
}

fn input<'a>(status: &'a str) -> StageInput<'a> {
    StageInput {
        domain: "coding",
        work_type: "feature",
        status,
        ..StageInput::default()
    }
}

#[test]
fn a_step_declared_in_two_stages_is_not_resolved_to_the_first() {
    let mut decls = coding();
    decls[3] = StageDecl::new("execute", &["executing", "planning"]);
    let with_step = |step| StageInput {
        step: Some(step),
        ..input("todo")
    };
    let refusal = derive_stage(&decls, &with_step("planning")).unwrap_err();
    assert_eq!(refusal.code, code::STAGE_NOT_DERIVABLE);
    assert!(derive_stage(&decls, &with_step("executing")).is_ok());
}

#[test]
fn a_step_gives_its_stage() {
    let d = derive_stage(
        &coding(),
        &StageInput {
            step: Some("planning"),
            ..input("todo")
        },
    )
    .unwrap();
    assert_eq!(
        (d.stage.as_str(), d.step.as_deref()),
        ("plan", Some("planning"))
    );
}

#[test]
fn an_unknown_step_cannot_derive_a_stage() {
    let refusal = derive_stage(
        &coding(),
        &StageInput {
            step: Some("nope"),
            ..input("todo")
        },
    )
    .unwrap_err();
    assert_eq!(refusal.code, code::STAGE_NOT_DERIVABLE);
    assert_eq!(refusal.carries["domain"], "coding");
}

#[test]
fn a_workflow_stage_outside_the_root_list_cannot_derive() {
    let decls = vec![StageDecl::new("clarify", &["x"])];
    assert_eq!(
        derive_stage(&decls, &input("todo")).unwrap_err().code,
        code::STAGE_NOT_DERIVABLE
    );
}

#[test]
fn a_workflow_declaring_no_stage_lives_in_execute() {
    let d = derive_stage(&[], &input("todo")).unwrap();
    assert_eq!(d.stage, "execute");
    assert!(is_last_stage(&[], "execute"));
}

#[test]
fn a_backlog_item_is_in_init_and_a_started_one_with_no_record_in_the_first_declared_stage() {
    assert_eq!(
        derive_stage(&coding(), &input("backlog")).unwrap().stage,
        "init"
    );
    assert_eq!(
        derive_stage(&coding(), &input("todo")).unwrap().stage,
        "discover"
    );
}

#[test]
fn the_recorded_stage_holds_until_a_step_or_wait_moves_it() {
    let d = derive_stage(
        &coding(),
        &StageInput {
            recorded_stage: Some("exploring"),
            ..input("todo")
        },
    )
    .unwrap();
    assert_eq!(d.stage, "shape", "a stage recorded under its old word");
    let bad = StageInput {
        recorded_stage: Some("somewhere"),
        ..input("todo")
    };
    assert_eq!(
        derive_stage(&coding(), &bad).unwrap_err().code,
        code::STAGE_NOT_DERIVABLE
    );
}

#[test]
fn a_wait_between_stages_belongs_to_the_next_stage() {
    let d = derive_stage(
        &coding(),
        &StageInput {
            between_after: Some("plan"),
            ..input("awaiting-approval")
        },
    )
    .unwrap();
    assert_eq!((d.stage.as_str(), d.step), ("execute", None));
    let last = derive_stage(
        &coding(),
        &StageInput {
            between_after: Some("cleanup"),
            ..input("awaiting-human")
        },
    )
    .unwrap();
    assert_eq!(
        last.stage, "cleanup",
        "no stage after the last: the wait stays in it"
    );
}

#[test]
fn delivered_holds_through_retrospective_and_cleanup() {
    let at_execute = StageInput {
        recorded_stage: Some("execute"),
        ..input("delivered")
    };
    assert_eq!(
        derive_stage(&coding(), &at_execute).unwrap().stage,
        "retrospective"
    );
    let at_cleanup = StageInput {
        recorded_stage: Some("cleanup"),
        ..input("delivered")
    };
    assert_eq!(
        derive_stage(&coding(), &at_cleanup).unwrap().stage,
        "cleanup"
    );
    let short = vec![
        StageDecl::new("plan", &["p"]),
        StageDecl::new("execute", &["e"]),
    ];
    assert_eq!(
        derive_stage(
            &short,
            &StageInput {
                recorded_stage: Some("execute"),
                ..input("delivered")
            }
        )
        .unwrap()
        .stage,
        "execute"
    );
}

#[test]
fn the_ceiling_is_inclusive_and_clamps_later_stages() {
    let at = StageInput {
        ceiling: Some("plan"),
        step: Some("planning"),
        ..input("todo")
    };
    let d = derive_stage(&coding(), &at).unwrap();
    assert_eq!((d.stage.as_str(), d.clamped), ("plan", false));
    let past = StageInput {
        ceiling: Some("plan"),
        step: Some("executing"),
        ..input("todo")
    };
    let d = derive_stage(&coding(), &past).unwrap();
    assert_eq!((d.stage.as_str(), d.clamped), ("plan", true));
    let bad = StageInput {
        ceiling: Some("clarify"),
        ..input("todo")
    };
    assert_eq!(
        derive_stage(&coding(), &bad).unwrap_err().code,
        code::INVALID_CEILING
    );
}

#[test]
fn a_ceiling_and_a_workflow_stage_under_the_old_word_hold_an_item_at_shape() {
    for ceiling in ["exploring", "shape"] {
        let past = StageInput {
            ceiling: Some(ceiling),
            step: Some("planning"),
            ..input("todo")
        };
        let d = derive_stage(&coding(), &past).unwrap();
        assert_eq!((d.stage.as_str(), d.clamped), ("shape", true), "{ceiling}");
    }
    assert!(is_last_stage(
        &[StageDecl::new("exploring", &["exploring"])],
        "shape"
    ));
}

#[test]
fn the_last_declared_stage_is_where_done_may_follow() {
    assert!(is_last_stage(&coding(), "cleanup"));
    assert!(!is_last_stage(&coding(), "execute"));
}

#[test]
fn a_hand_written_stage_is_refused() {
    reject_hand_written(None).unwrap();
    let refusal = reject_hand_written(Some("plan")).unwrap_err();
    assert_eq!(refusal.code, code::HAND_WRITTEN_STAGE);
    assert_eq!(refusal.carries["stage"], "plan");
}
