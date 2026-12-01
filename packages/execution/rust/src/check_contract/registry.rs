//! Merged three-source registry of check contracts and eval suites.
//! Embedded declarations, release payload, and project `.fgos/` are merged in order;
//! any duplicate id across or within sources is refused (`source-duplicate`), never shadowed.

use super::discover::{
    discover_payload_checks, discover_payload_suites, discover_project_checks,
    discover_project_suites,
};
use super::types::{
    CaseContractRef, CheckContract, CheckContractError, EvalSuite,
};
use super::validate::{parse_check_contract, parse_eval_suite};
use std::collections::BTreeMap;
use std::path::Path;

/// An embedded check contract or eval suite JSON source.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedSource<'a> {
    pub origin: &'a str,
    pub json: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoadedCheckContract {
    pub origin: String,
    pub contract: CheckContract,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoadedEvalSuite {
    pub origin: String,
    pub suite: EvalSuite,
}

#[derive(Debug, Clone, Default)]
pub struct CheckRegistry {
    contracts: BTreeMap<String, LoadedCheckContract>,
    suites: BTreeMap<String, LoadedEvalSuite>,
}

impl CheckRegistry {
    /// Load and merge embedded, payload, and project check contracts and eval suites.
    pub fn load(
        embedded_checks: &[EmbeddedSource<'_>],
        embedded_suites: &[EmbeddedSource<'_>],
        payload_root: Option<&Path>,
        project_root: Option<&Path>,
    ) -> Result<Self, CheckContractError> {
        let mut check_sources: Vec<(String, String)> = embedded_checks
            .iter()
            .map(|e| (format!("embedded:{}", e.origin), e.json.to_owned()))
            .collect();
        if let Some(root) = payload_root {
            for f in discover_payload_checks(root)? {
                check_sources.push((f.origin, f.text));
            }
        }
        if let Some(root) = project_root {
            for f in discover_project_checks(root)? {
                check_sources.push((f.origin, f.text));
            }
        }

        let mut suite_sources: Vec<(String, String)> = embedded_suites
            .iter()
            .map(|e| (format!("embedded:{}", e.origin), e.json.to_owned()))
            .collect();
        if let Some(root) = payload_root {
            for f in discover_payload_suites(root)? {
                suite_sources.push((f.origin, f.text));
            }
        }
        if let Some(root) = project_root {
            for f in discover_project_suites(root)? {
                suite_sources.push((f.origin, f.text));
            }
        }

        Self::from_raw_sources(&check_sources, &suite_sources)
    }

    /// Parse and merge raw `(origin, json_text)` pairs for check contracts and eval suites.
    pub fn from_raw_sources(
        check_sources: &[(String, String)],
        suite_sources: &[(String, String)],
    ) -> Result<Self, CheckContractError> {
        let mut contracts: BTreeMap<String, LoadedCheckContract> = BTreeMap::new();
        for (origin, text) in check_sources {
            let contract = parse_check_contract(origin, text, true)?;
            let id = contract
                .id
                .clone()
                .expect("require_id=true guarantees Some(id)");
            if let Some(existing) = contracts.get(&id) {
                return Err(CheckContractError::SourceDuplicate {
                    what: "check contract",
                    id,
                    first: existing.origin.clone(),
                    second: origin.clone(),
                });
            }
            contracts.insert(
                id,
                LoadedCheckContract {
                    origin: origin.clone(),
                    contract,
                },
            );
        }

        let mut suites: BTreeMap<String, LoadedEvalSuite> = BTreeMap::new();
        for (origin, text) in suite_sources {
            let suite = parse_eval_suite(origin, text)?;
            if let Some(existing) = suites.get(&suite.id) {
                return Err(CheckContractError::SourceDuplicate {
                    what: "eval suite",
                    id: suite.id,
                    first: existing.origin.clone(),
                    second: origin.clone(),
                });
            }
            for case in &suite.cases {
                if let CaseContractRef::Id(contract_id) = &case.contract {
                    if !contracts.contains_key(contract_id) {
                        return Err(CheckContractError::SuiteContractUnknown {
                            origin: origin.clone(),
                            suite_id: suite.id.clone(),
                            case_id: case.id.clone(),
                            contract_id: contract_id.clone(),
                        });
                    }
                }
            }
            suites.insert(
                suite.id.clone(),
                LoadedEvalSuite {
                    origin: origin.clone(),
                    suite,
                },
            );
        }

        Ok(Self { contracts, suites })
    }

    pub fn contract(&self, id: &str) -> Option<&LoadedCheckContract> {
        self.contracts.get(id)
    }

    pub fn suite(&self, id: &str) -> Option<&LoadedEvalSuite> {
        self.suites.get(id)
    }

    pub fn contract_ids(&self) -> impl Iterator<Item = &str> {
        self.contracts.keys().map(String::as_str)
    }

    pub fn suite_ids(&self) -> impl Iterator<Item = &str> {
        self.suites.keys().map(String::as_str)
    }

    /// Collect all referenced check contracts for `suite`, keyed by contract id.
    pub fn resolve_suite_contracts(
        &self,
        suite: &EvalSuite,
    ) -> Result<BTreeMap<String, CheckContract>, CheckContractError> {
        let mut resolved = BTreeMap::new();
        for case in &suite.cases {
            if let CaseContractRef::Id(contract_id) = &case.contract {
                let loaded = self.contracts.get(contract_id).ok_or_else(|| {
                    CheckContractError::SuiteContractUnknown {
                        origin: suite.id.clone(),
                        suite_id: suite.id.clone(),
                        case_id: case.id.clone(),
                        contract_id: contract_id.clone(),
                    }
                })?;
                resolved.insert(contract_id.clone(), loaded.contract.clone());
            }
        }
        Ok(resolved)
    }
}
