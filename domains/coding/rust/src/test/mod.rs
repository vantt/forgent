//! Test selection of the coding pack (`fgos coding test ...`): which of a project's tests a change can affect, from
//! the measured dependency map (`depmap`), the adapters (`adapters`) and the change itself (`changes`), by the
//! rules of `select`; `plan` answers what a change selects and why, `run` runs it; `adapter` is the one port to the
//! adapters and `outcome` what a run says of each test.

pub mod adapter;
pub mod adapters;
pub mod changes;
pub mod depmap;
pub mod junit;
pub mod outcome;
pub mod plan;
pub mod run;
pub mod select;
