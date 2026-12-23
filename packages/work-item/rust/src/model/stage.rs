//! Stage and step. The stage is derived from facts and never accepted as written. A workflow declares its
//! stages (each a root stage) and the steps inside them; a workflow that declares none lives wholly in Execute.

use super::refusal::{code, Refusal};
use super::vocabulary::vocabulary;

/// One stage a workflow declares: a root stage and the steps inside it, in workflow order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageDecl {
    pub stage: String,
    pub steps: Vec<String>,
}

impl StageDecl {
    pub fn new(stage: &str, steps: &[&str]) -> Self {
        Self {
            stage: stage.to_string(),
            steps: steps.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// What the stage is derived from.
#[derive(Debug, Clone, Copy, Default)]
pub struct StageInput<'a> {
    pub domain: &'a str,
    pub work_type: &'a str,
    /// Stored layer-a status.
    pub status: &'a str,
    /// The stage the door last recorded.
    pub recorded_stage: Option<&'a str>,
    /// The step the item is in.
    pub step: Option<&'a str>,
    /// The stage that just finished when the item waits between stages: the wait belongs to the next stage.
    pub between_after: Option<&'a str>,
    /// Root stage the item does not pass (inclusive).
    pub ceiling: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derived {
    pub stage: String,
    pub step: Option<String>,
    /// The ceiling held the item back from a later stage.
    pub clamped: bool,
}

fn not_derivable(input: &StageInput<'_>) -> Refusal {
    Refusal::new(code::STAGE_NOT_DERIVABLE)
        .with("domain", input.domain)
        .with("workType", input.work_type)
}

/// The workflow's stages, or the one-stage Execute fallback when it declares none.
fn declared(decls: &[StageDecl]) -> Vec<StageDecl> {
    if decls.is_empty() {
        vec![StageDecl::new("execute", &[])]
    } else {
        decls.to_vec()
    }
}

/// A stage a caller wrote by hand is refused: the door derives it.
pub fn reject_hand_written(stage: Option<&str>) -> Result<(), Refusal> {
    match stage {
        Some(stage) => Err(Refusal::new(code::HAND_WRITTEN_STAGE).with("stage", stage)),
        None => Ok(()),
    }
}

/// Whether `stage` is a valid root stage of the closed list.
pub fn check_ceiling(ceiling: &str) -> Result<(), Refusal> {
    match vocabulary().stage_index(ceiling) {
        Some(_) => Ok(()),
        None => Err(Refusal::new(code::INVALID_CEILING).with("ceiling", ceiling)),
    }
}

/// Derive the item's root stage (and step) from its facts and its workflow's declared stages.
pub fn derive_stage(decls: &[StageDecl], input: &StageInput<'_>) -> Result<Derived, Refusal> {
    let vocab = vocabulary();
    let decls = declared(decls);
    if decls.iter().any(|d| vocab.stage_index(&d.stage).is_none()) {
        return Err(not_derivable(input));
    }
    let index_of = |stage: &str| {
        let stage = vocab.stage_name(stage);
        decls
            .iter()
            .position(|d| vocab.stage_name(&d.stage) == stage)
    };

    let (stage, step) = if let Some(step) = input.step {
        // A step name must belong to exactly one stage; naming two is ambiguous, never resolved to the first.
        let mut owners = decls.iter().filter(|d| d.steps.iter().any(|s| s == step));
        let decl = match (owners.next(), owners.next()) {
            (Some(decl), None) => decl,
            _ => return Err(not_derivable(input)),
        };
        (decl.stage.clone(), Some(step.to_string()))
    } else if let Some(done) = input.between_after {
        // A wait between stages belongs to the stage it waits to enter.
        let i = index_of(done).ok_or_else(|| not_derivable(input))?;
        (decls[(i + 1).min(decls.len() - 1)].stage.clone(), None)
    } else if let Some(recorded) = input.recorded_stage {
        if vocab.stage_index(recorded).is_none() {
            return Err(not_derivable(input));
        }
        (recorded.to_string(), None)
    } else if input.status == "backlog" {
        ("init".to_string(), None)
    } else {
        (decls[0].stage.clone(), None)
    };

    // `delivered` holds through the optional Retrospective and Cleanup stages the workflow declares.
    let stage =
        if input.status == "delivered" && !matches!(stage.as_str(), "retrospective" | "cleanup") {
            decls
                .iter()
                .find(|d| matches!(d.stage.as_str(), "retrospective" | "cleanup"))
                .map_or(stage, |d| d.stage.clone())
        } else {
            stage
        };

    if let Some(ceiling) = input.ceiling {
        let limit = vocab
            .stage_index(ceiling)
            .ok_or_else(|| Refusal::new(code::INVALID_CEILING).with("ceiling", ceiling))?;
        if vocab.stage_index(&stage).is_some_and(|i| i > limit) {
            return Ok(Derived {
                stage: vocab.stage_name(ceiling).to_string(),
                step: None,
                clamped: true,
            });
        }
    }
    Ok(Derived {
        stage: vocab.stage_name(&stage).to_string(),
        step,
        clamped: false,
    })
}

/// Whether `stage` is the last stage the workflow declares (the `done` condition after `delivered`).
pub fn is_last_stage(decls: &[StageDecl], stage: &str) -> bool {
    let vocab = vocabulary();
    let decls = declared(decls);
    decls
        .last()
        .is_some_and(|d| vocab.stage_name(&d.stage) == vocab.stage_name(stage))
}
