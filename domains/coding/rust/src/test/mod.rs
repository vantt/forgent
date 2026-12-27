//! Test selection of the coding pack (`fgos coding test ...`): which of a project's tests a change can affect, from
//! the measured dependency map (`depmap`), the Node test files and import graph (`node`), the Rust workspace
//! (`cargo`) and the change itself (`changes`), by the rules of `select`; `plan` answers what a change selects and why,
//! `run` runs it; `toolchain` is the one port to the per-language adapters (`cargo`, `node`).

pub mod cargo;
pub mod changes;
pub mod depmap;
pub mod junit;
pub mod node;
pub mod plan;
pub mod run;
pub mod select;
pub mod toolchain;
