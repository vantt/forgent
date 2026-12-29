//! The coding domain pack of fgOS: the code-ownership tool of software projects (`fgos coding authority ...`).
//!
//! The host routes `fgos coding <verb> ...` to the pack's binary (`src/main.rs`) through its pack lane; this library
//! holds the verbs (`authority`, `test`, `verify`, `plan`), the pack's argv reader over its embedded `pack.yaml`
//! (`cli`) and what the pack asks the host (`host`).

pub mod authority;
pub mod branch_point;
pub mod checks;
pub mod cli;
pub mod host;
pub mod plan;
pub mod reuse;
pub mod settings;
pub mod test;
pub mod verify;
