//! The environment the host sets on the processes it starts, and what a child of those processes must not inherit.
//!
//! The host names itself to a pack in `FGOS_HOST_BIN`, so the pack calls back into the host that started it. A
//! process the pack starts for the project (a test runner, `cargo test`) must not see it: a runner that reuses any
//! `FGOS_HOST_BIN` would run the project's tests against that host instead of the one its own checkout builds. The
//! pinned state root is never scrubbed: a nested `fgos` resolves the same root and the same machine locks.

use std::process::Command;

/// The variable the host sets to its own binary when it starts a pack.
pub const HOST_BIN_VAR: &str = "FGOS_HOST_BIN";

/// The variable a checks-only run sets on a check it reruns at the branch point: the JSON list of the test names that
/// failed at the tip. A test runner that reads it runs only those; one that does not runs everything, as before.
pub const ONLY_TESTS_VAR: &str = "FGOS_TEST_ONLY_NAMES";

/// Set beside [`ONLY_TESTS_VAR`]: the same tests as a JSON list of full identities, so a runner that reads it runs
/// only the languages that hold one.
pub const ONLY_TEST_IDS_VAR: &str = "FGOS_TEST_ONLY_IDS";

/// Removes what the host set for its own children from `command`'s environment: exactly [`HOST_BIN_VAR`].
pub fn scrub_host_set(command: &mut Command) {
    command.env_remove(HOST_BIN_VAR);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn scrub_removes_the_host_bin_and_nothing_else() {
        let mut command = Command::new("true");
        command
            .env(HOST_BIN_VAR, "/release/bin/fgos")
            .env("FGOS_STATE_ROOT", "/state")
            .env("PATH", "/bin");
        scrub_host_set(&mut command);
        let envs: Vec<(&OsStr, Option<&OsStr>)> = command.get_envs().collect();
        assert!(envs.contains(&(OsStr::new(HOST_BIN_VAR), None)), "{envs:?}");
        assert!(envs.contains(&(OsStr::new("FGOS_STATE_ROOT"), Some(OsStr::new("/state")))));
        assert!(envs.contains(&(OsStr::new("PATH"), Some(OsStr::new("/bin")))));
        assert_eq!(envs.len(), 3);
    }
}
