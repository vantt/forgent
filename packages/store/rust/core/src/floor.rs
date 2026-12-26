//! A floor: the point below which one clone has replaced a ledger's events by state. This module holds the record;
//! the rules that place, lower and merge floors belong here too.
use crate::{ledger::LedgerId, order::Positions, state::Row};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FloorState {
    pub fold: String,
    pub rule_version: u32,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Floor {
    pub ledger: LedgerId,
    /// The highest number of each writer the states include.
    pub covers: Positions,
    /// The hash of every number covered, by writer.
    pub hashes: BTreeMap<String, BTreeMap<u64, String>>,
    pub states: Vec<FloorState>,
    /// The highest step counter seen below the floor.
    pub step: u64,
}
