//! Test selection of the coding pack (`fgos coding test ...`): which of a project's tests a change can affect, from
//! the lists kept of earlier runs, what the adapters (`adapters`) say a change reaches and the change itself
//! (`changes`), by the rules of `select`; `plan` answers what a change selects and why, `run` runs it; `adapter` is
//! the one port to the adapters and `outcome` what a run says of each test. `keep` puts the results of a run, with
//! the `fingerprint` of what each depended on, into the result `store`.

pub mod adapter;
pub mod adapters;
pub mod changes;
pub mod depmap;
pub mod fingerprint;
pub mod junit;
pub mod keep;
pub mod outcome;
pub mod plan;
pub mod run;
pub mod seats;
pub mod select;
pub mod store;
