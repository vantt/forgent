//! Layer b and c. The chain is c -> b -> layer-a status -> category; each rung points only at the rung above.
//! A domain with no layer b uses the layer-a names as b; a workType with no layer c uses its b names.

use super::refusal::{code, Refusal};
use super::vocabulary::vocabulary;
use crate::DomainSpec;

/// How a stored layer-c id reads now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CDisplay {
    /// The id the item stored; it still displays when it has left the registry.
    pub status_c: String,
    /// The registry no longer declares the id, or its b no longer maps to the stored layer-a status.
    pub drifted: bool,
}

impl DomainSpec {
    /// The layer-a status a layer-b name maps to.
    pub fn a_of_b(&self, b: &str) -> Option<String> {
        if self.layer_b.is_empty() {
            vocabulary()
                .layer_a_statuses
                .contains_key(b)
                .then(|| b.to_string())
        } else {
            self.layer_b.get(b).cloned()
        }
    }

    /// The layer-b name a layer-c id of `work_type` points at; a workType with no layer c uses b names.
    pub fn b_of_c(&self, work_type: &str, c: &str) -> Option<String> {
        match self.layer_c.get(work_type) {
            Some(map) => map.get(c).cloned(),
            None => self.a_of_b(c).map(|_| c.to_string()),
        }
    }

    /// Whether `c` of `work_type` maps (through its b) to the layer-a `status`.
    fn c_maps_to(&self, work_type: &str, c: &str, status: &str) -> bool {
        self.b_of_c(work_type, c)
            .and_then(|b| self.a_of_b(&b))
            .is_some_and(|a| a == status)
    }

    /// Write-time check: the chosen c is declared for (domain, workType) and its b points at the item's
    /// current layer-a status.
    pub fn check_layer_c(&self, work_type: &str, c: &str, status: &str) -> Result<(), Refusal> {
        if self.c_maps_to(work_type, c, status) {
            Ok(())
        } else {
            Err(Refusal::new(code::UNKNOWN_LAYER_C)
                .with("statusC", c)
                .with("workType", work_type)
                .with("status", status))
        }
    }

    /// The c name for a position when the writer names none: the registry's default for the position, else
    /// the first declared c (by name) that maps to `status`, else the first b that does, else the status name.
    pub fn default_layer_c(&self, work_type: &str, status: &str) -> String {
        if let Some(c) = self.default_c.get(work_type).and_then(|m| m.get(status)) {
            return c.clone();
        }
        if let Some(map) = self.layer_c.get(work_type) {
            if let Some(c) = map.keys().find(|c| self.c_maps_to(work_type, c, status)) {
                return c.clone();
            }
        }
        self.layer_b
            .iter()
            .find(|(_, a)| a.as_str() == status)
            .map_or_else(|| status.to_string(), |(b, _)| b.clone())
    }

    /// A stored c id as it displays now. A tombstoned id still displays; it is flagged when the mapping drifted.
    pub fn display_layer_c(&self, work_type: &str, c: &str, status: &str) -> CDisplay {
        CDisplay {
            status_c: c.to_string(),
            drifted: !self.c_maps_to(work_type, c, status),
        }
    }
}
