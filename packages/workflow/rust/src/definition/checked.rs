//! The definition validation every runner caller uses: the kernel validator, then the checks that read Execution's
//! seat vocabulary (declared seat ids by Convention's rule, roles from the seat vocabulary, tiers from the ladder). A
//! tier is a recommendation of a registered definition, so a units file carrying one is refused.

use serde_json::Value;

use fgos_execution::seat_resolver::{
    assert_no_seat_tier, assert_no_unit_tier, check_declared_seats, SeatResolutionError,
};

use super::validate::{validate_workflow, Source};
use super::{DefinitionError, ErrorClass, Result};

const UNITS_FILE: &str = "a units file";

fn seat_error(error: SeatResolutionError) -> DefinitionError {
    DefinitionError::new(ErrorClass::Seat, error.message)
}

/// Validate a raw definition and its declared seats; a malformed definition is the runner's config refusal.
pub fn validate_workflow_checked(raw: &Value, source: Source) -> Result<Value> {
    let workflow = validate_workflow(raw, source).map_err(DefinitionError::into_config)?;
    let tiers = fgos_execution::hosts::tiers();
    let units_file = source == Source::UnitsFile;
    for step in workflow["steps"].as_array().into_iter().flatten() {
        let step_id = step["id"].as_str().unwrap_or_default();
        for unit in step["units"].as_array().into_iter().flatten() {
            let unit_id = unit["id"].as_str().unwrap_or_default();
            let template = &unit["template"];
            if units_file {
                assert_no_unit_tier(template, UNITS_FILE).map_err(seat_error)?;
            }
            // The unit contract checks the same ladder when the unit runs; here a bad tier is refused when the
            // definition loads, naming its step and unit.
            if let Some(tier) = template.get("tier") {
                if !tier
                    .as_str()
                    .is_some_and(|t| tiers.iter().any(|known| known == t))
                {
                    return Err(DefinitionError::config(format!(
                        "step \"{step_id}\" unit \"{unit_id}\" tier \"{}\" must be one of [{}]",
                        fgos_execution::js::text(Some(tier)),
                        tiers.join(", ")
                    )));
                }
            }
            let Some(seats) = template.get("seats") else {
                continue;
            };
            let label = format!("step \"{step_id}\" unit \"{unit_id}\" seats");
            if units_file {
                assert_no_seat_tier(seats, UNITS_FILE).map_err(seat_error)?;
            }
            check_declared_seats(seats, &label, Some(&tiers))
                .map_err(|error| DefinitionError::config(error.message))?;
        }
    }
    Ok(workflow)
}
