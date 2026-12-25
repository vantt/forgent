//! The files of the bus. Its key is under `~/.fgos/private/message-bus/`, which every confined dispatch sees as
//! empty; the port it chose, the endpoint the host publishes and a status that is only a view are under
//! `<state root>/message-bus/`.

use fgos_config::machine;
use fgos_identity::bridge::Endpoint;
use fgos_message_bus_link::LinkKey;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(crate) struct Files {
    home: PathBuf,
    dir: PathBuf,
}

impl Files {
    pub fn open(home: &Path, state_root: &Path) -> std::io::Result<Self> {
        let dir = state_root.join("message-bus");
        fgos_holder_lock::state_root::create_state_root(&dir)?;
        Ok(Self {
            home: home.to_path_buf(),
            dir,
        })
    }

    /// The key of this bus, made once and readable by this user alone.
    pub fn key(&self) -> Result<LinkKey, String> {
        let lossy = self.home.to_string_lossy().into_owned();
        let global = machine::global_dir(|_| Some(lossy.clone())).ok_or("no global directory")?;
        std::fs::create_dir_all(&global).map_err(|e| format!("{}: {e}", global.display()))?;
        machine::ensure_private_dir(&global).map_err(|e| format!("private directory: {e:?}"))?;
        let dir = global.join("private").join("message-bus");
        fgos_holder_lock::state_root::create_state_root(&dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = dir.join("key");
        if !path.exists() {
            let made = LinkKey::generate().map_err(|e| e.to_string())?;
            fgos_durable_file::install_once_with_mode(&dir, "key", &made, 0o600)
                .map_err(|e| format!("cannot write the key: {e}"))?;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        LinkKey::from_pkcs8(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn port(&self) -> Option<u16> {
        let text = std::fs::read_to_string(self.dir.join("port")).ok()?;
        text.trim().parse().ok().filter(|port| *port != 0)
    }

    pub fn keep_port(&self, port: u16) {
        let _ = fgos_durable_file::replace_durably_with_mode(
            &self.dir,
            "port",
            format!("{port}\n").as_bytes(),
            0o600,
        );
    }

    pub fn forget_port(&self) {
        let _ = std::fs::remove_file(self.dir.join("port"));
    }

    /// Writes `endpoint.json` when it says something else.
    pub fn publish(&self, endpoint: &Endpoint) -> std::io::Result<()> {
        let bytes = serde_json::to_vec(endpoint)?;
        if std::fs::read(self.dir.join("endpoint.json")).is_ok_and(|held| held == bytes) {
            return Ok(());
        }
        fgos_durable_file::replace_durably_with_mode(&self.dir, "endpoint.json", &bytes, 0o600)
            .map(|_| ())
            .map_err(std::io::Error::other)
    }

    /// A lost status is written again at the next turn.
    pub fn status(&self, status: &Value) {
        let _ = fgos_durable_file::replace_unsynced(
            &self.dir,
            "status.json",
            status.to_string().as_bytes(),
        );
    }
}
