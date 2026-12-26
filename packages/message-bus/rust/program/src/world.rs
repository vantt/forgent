//! What the machine says now: the switch, the paired machines, the projects and the peers that may be used. Every
//! answer that cannot be had reads as "nothing", with the reason.

use crate::tailscale::Net;
use fgos_config::{detect::NoDetectors, machine, snapshot::SessionClass};
use fgos_fgosd::files::Machine;
use fgos_identity::{bridge, pins, project};
use fgos_message_bus::decide::{Peer, Project};
use fgos_message_bus::outbox::Outbox;
use fgos_message_bus_link::{self as link, PublicKey};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::Path;

/// `messageBus.enabled` of the machine's global configuration under `home`.
pub(crate) fn enabled(home: &Path) -> Result<bool, String> {
    let lossy = home.to_string_lossy().into_owned();
    let global = machine::global_dir(|_| Some(lossy.clone())).ok_or("no global directory")?;
    let context = machine::context(&NoDetectors).map_err(|e| format!("configuration: {e:?}"))?;
    let snapshot = machine::snapshot(&context, &global, SessionClass::Confined)
        .map_err(|e| format!("configuration: {e:?}"))?;
    Ok(snapshot.value["messageBus"]["enabled"] != false)
}

/// Whether the owner confirmed any machine but this one.
pub(crate) fn paired(state_root: &Path) -> Result<bool, String> {
    let own = fgos_identity::machine::read(state_root).ok();
    let pins = pins::list(state_root).map_err(|e| e.detail)?;
    Ok(pins
        .iter()
        .any(|pin| pin.state == pins::PinState::Confirmed && own.as_ref() != Some(&pin.machine_id)))
}

/// The listed projects that have a project id.
pub(crate) fn projects(machine: &Machine) -> Vec<Project> {
    let (entries, _) = machine.read_entries();
    entries
        .into_iter()
        .filter_map(|entry| {
            Some(Project {
                id: project::read(&entry.directory).ok()?.project_id,
                clone: Outbox::of_checkout(&entry.directory).clone_id(),
                dir: entry.directory,
                env: entry.env,
            })
        })
        .collect()
}

/// The machines that may be connected to now, for the services and for the link. A record's address counts only
/// when it is an address of a peer of this machine's tailscale user; a machine with none left is no peer.
pub(crate) fn peers(
    state_root: &Path,
    net: &Net,
) -> Result<(Vec<Peer>, BTreeMap<String, link::Peer>), String> {
    let mut services = Vec::new();
    let mut links = BTreeMap::new();
    for peer in bridge::usable_peers(state_root).map_err(|e| e.detail)? {
        let Some(key) = PublicKey::from_hex(&peer.endpoint.bridge_key) else {
            continue;
        };
        let addresses: Vec<SocketAddr> = peer
            .endpoint
            .addresses
            .iter()
            .filter(|ip| net.same_user.contains(ip))
            .map(|&ip| SocketAddr::new(ip, peer.endpoint.port))
            .collect();
        if addresses.is_empty() {
            continue;
        }
        services.push(Peer {
            machine: peer.machine.clone(),
            projects: peer.projects.into_iter().collect(),
        });
        links.insert(peer.machine, link::Peer { key, addresses });
    }
    Ok((services, links))
}
