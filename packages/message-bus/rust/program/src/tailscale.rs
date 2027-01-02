//! What `tailscale status --json` says: this machine's addresses, and the addresses of the peers that belong to the
//! same user. A tagged machine belongs to no user, so it counts on neither side.

use fgos_fgosd::files::{Machine, ProjectEntry};
use fgos_process::spawn::{resolve_program_in, run_bounded_command, Outcome};
use serde_json::Value;
use std::collections::BTreeSet;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Net {
    pub own: BTreeSet<IpAddr>,
    pub same_user: BTreeSet<IpAddr>,
}

/// Asks the `tailscale` found on `PATH`, else the first on the `PATH` of a project entry: `fgosd` starts this
/// process with the OS's own `PATH`, which on some systems has no place a person's tools are in.
pub(crate) fn status(machine: &Machine) -> Result<Net, String> {
    ask(Path::new("tailscale")).unwrap_or_else(|cannot_run| {
        match of_entries(&machine.read_entries().0) {
            Some(program) => ask(&program).unwrap_or_else(Err),
            None => Err(cannot_run),
        }
    })
}

/// The answer of `program`; the outer error says it could not be run at all.
fn ask(program: &Path) -> Result<Result<Net, String>, String> {
    let mut command = Command::new(program);
    command.args(["status", "--json"]);
    Ok(match run_bounded_command(command, None, LIMIT, |_| ()) {
        Ok(Outcome::Exited(output)) if output.status.success() => parse(&output.stdout),
        Ok(Outcome::Exited(output)) => Err(format!("tailscale status: {}", output.status)),
        Ok(Outcome::TimedOut { .. }) => Err("tailscale status gave no answer in time".to_owned()),
        Err(error) => return Err(format!("cannot run tailscale: {error}")),
    })
}

fn of_entries(entries: &[ProjectEntry]) -> Option<PathBuf> {
    entries.iter().find_map(|entry| {
        let set = |name| entry.env.get(name).map_or("", String::as_str);
        resolve_program_in(
            "tailscale",
            set("PATH"),
            set("PATHEXT"),
            cfg!(windows),
            true,
        )
    })
}

fn parse(bytes: &[u8]) -> Result<Net, String> {
    let status: Value = serde_json::from_slice(bytes)
        .map_err(|error| format!("tailscale status is not JSON: {error}"))?;
    if let Some(state) = status["BackendState"].as_str().filter(|s| *s != "Running") {
        return Err(format!("tailscale is {state}"));
    }
    let tagged = |node: &Value| node["Tags"].as_array().is_some_and(|tags| !tags.is_empty());
    let addresses = |node: &Value| -> Vec<IpAddr> {
        node["TailscaleIPs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|ip| ip.as_str()?.parse().ok())
            .collect()
    };
    let own = &status["Self"];
    let Some(user) = own["UserID"].as_u64().filter(|_| !tagged(own)) else {
        return Err("this machine belongs to no tailscale user".to_owned());
    };
    let own: BTreeSet<IpAddr> = addresses(own).into_iter().collect();
    if own.is_empty() {
        return Err("this machine has no tailscale address".to_owned());
    }
    let same_user = status["Peer"]
        .as_object()
        .into_iter()
        .flat_map(|peers| peers.values())
        .filter(|peer| peer["UserID"].as_u64() == Some(user) && !tagged(peer))
        .flat_map(addresses)
        .collect();
    Ok(Net { own, same_user })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tailscale_is_found_on_the_path_of_a_project_entry() {
        let dir = std::env::current_exe().unwrap();
        let dir = dir.parent().unwrap().join("tailscale-of-an-entry");
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join(format!("tailscale{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&program, "").unwrap();
        #[cfg(unix)]
        std::fs::set_permissions(
            &program,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        let entry = |path: &Path| ProjectEntry {
            stem: "one".into(),
            directory: dir.clone(),
            env: [("PATH".to_owned(), path.to_string_lossy().into_owned())].into(),
        };
        // Compared as files: Windows spells the extension it appends the way PATHEXT does.
        let found = of_entries(&[entry(&dir)]).map(|path| path.canonicalize().unwrap());
        assert_eq!(found, Some(program.canonicalize().unwrap()));
        assert_eq!(of_entries(&[entry(&dir.join("none"))]), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_untagged_peers_of_the_same_user_count() {
        let net = parse(
            br#"{"BackendState":"Running","Self":{"UserID":1,"TailscaleIPs":["100.0.0.1"]},"Peer":{
                "a":{"UserID":1,"TailscaleIPs":["100.0.0.2"]},
                "b":{"UserID":2,"TailscaleIPs":["100.0.0.3"]},
                "c":{"UserID":1,"Tags":["tag:ci"],"TailscaleIPs":["100.0.0.4"]}}}"#,
        )
        .unwrap();
        assert_eq!(net.same_user, ["100.0.0.2".parse().unwrap()].into());
        for refused in [
            r#"{"BackendState":"Stopped","Self":{"UserID":1,"TailscaleIPs":["100.0.0.1"]}}"#,
            r#"{"Self":{"UserID":1,"Tags":["tag:ci"],"TailscaleIPs":["100.0.0.1"]}}"#,
        ] {
            assert!(parse(refused.as_bytes()).is_err(), "{refused}");
        }
    }
}
