//! The parts of fgOS that `fgosd` keeps alive (`packages/fgosd/contracts/parts.v1.json`). The list is here, in
//! the program: nothing a project or a configuration writes can add to it.
//!
//! A part's standard input stays open while `fgosd` wants it; closed, it is asked to stop. It says it is up with
//! the line [`READY`] on standard output.

use crate::decide::Ms;

/// One part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    /// Its name in the status.
    pub name: &'static str,
    /// The program's file beside `fgosd`, without the platform's suffix.
    pub program: &'static str,
    /// Its arguments.
    pub args: &'static [&'static str],
    /// The component that owns it.
    pub owner: &'static str,
}

/// Every part; each is always on and decides by itself what to do.
pub const PARTS: &[Part] = &[Part {
    name: "message-bus",
    program: "fgos-message-bus",
    args: &["run"],
    owner: "message-bus",
}];

/// The line a part prints once it is up.
pub const READY: &str = "ready";
/// Between asking a part to stop and ending it.
pub const PART_STOP_LIMIT_MS: Ms = 5_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contract_lists_the_parts_of_the_program() {
        let contract: serde_json::Value =
            serde_json::from_str(include_str!("../../contracts/parts.v1.json")).unwrap();
        let listed: Vec<serde_json::Value> = PARTS
            .iter()
            .map(|part| {
                serde_json::json!({
                    "name": part.name,
                    "program": part.program,
                    "args": part.args,
                    "when": "always",
                    "ready": READY,
                    "owner": part.owner,
                })
            })
            .collect();
        assert_eq!(contract["parts"], serde_json::Value::Array(listed));
        assert_eq!(contract["stopSeconds"], PART_STOP_LIMIT_MS / 1000);
    }
}
