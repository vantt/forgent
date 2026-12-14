//! What every Git command re-proves about its configuration, remembered across
//! processes in the driver's trusted state root. An answer is trusted exactly as
//! the in-process caches trust theirs: only while the stamp of every file it was
//! read from (identity, length, mtime, ctime; a missing input counts too) still
//! matches, and only while the Git binary, `PATH`, `HOME` and every `GIT_*`
//! variable are the ones it was made under. A memo that cannot be read, written
//! or matched costs the next process one probe, never a wrong answer.
use super::*;
use serde_json::{json, Value};

const CONFIG_MEMO: &str = "git-config-memo.json";
const MEMO_MAX_BYTES: u64 = 4 * 1024 * 1024;
const MEMO_REPOS: usize = 16;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}
fn stamp_json(stamp: &ConfigStamp) -> Option<Value> {
    let paths = stamp
        .paths
        .iter()
        .map(|p| p.to_str().map(Value::from))
        .collect::<Option<Vec<_>>>()?;
    Some(json!({ "paths": paths, "files": stamp.files }))
}
fn stamp_from_json(value: &Value) -> Option<ConfigStamp> {
    Some(ConfigStamp {
        paths: value
            .get("paths")?
            .as_array()?
            .iter()
            .map(|p| p.as_str().map(PathBuf::from))
            .collect::<Option<_>>()?,
        files: value
            .get("files")?
            .as_array()?
            .iter()
            .map(|f| match f {
                Value::Null => Some(None),
                other => other.as_str().map(|s| Some(s.to_owned())),
            })
            .collect::<Option<_>>()?,
    })
}
fn formats_json(formats: Option<(ObjectFormat, RefStorage)>) -> Value {
    match formats {
        None => Value::Null,
        Some((object, refs)) => json!([
            match object {
                ObjectFormat::Sha1 => "sha1",
                ObjectFormat::Sha256 => "sha256",
            },
            match refs {
                RefStorage::Files => "files",
                RefStorage::Reftable => "reftable",
            }
        ]),
    }
}
fn formats_from_json(value: &Value) -> Option<Option<(ObjectFormat, RefStorage)>> {
    if value.is_null() {
        return Some(None);
    }
    let pair = value.as_array()?;
    let object = match pair.first()?.as_str()? {
        "sha1" => ObjectFormat::Sha1,
        "sha256" => ObjectFormat::Sha256,
        _ => return None,
    };
    let refs = match pair.get(1)?.as_str()? {
        "files" => RefStorage::Files,
        "reftable" => RefStorage::Reftable,
        _ => return None,
    };
    Some(Some((object, refs)))
}

impl GitDriver {
    /// Everything a stored answer depends on besides the files it was read from.
    fn memo_header(&self) -> Option<Value> {
        let git = self.git.as_ref()?;
        let binary = ConfigStamp::read(vec![git.clone()]).ok()?;
        let mut env: Vec<(String, String)> = std::env::vars_os()
            .filter_map(|(name, value)| {
                let name = name.into_string().ok()?;
                let tracked = name.starts_with("GIT_")
                    || matches!(name.as_str(), "HOME" | "XDG_CONFIG_HOME" | "PATH");
                tracked.then(|| Some((name, value.into_string().ok()?)))?
            })
            .collect();
        env.sort();
        Some(json!({ "v": 1, "git": git.to_str()?, "binary": binary.files, "env": env }))
    }
    /// The stored file when it was made under this header, else an empty memo.
    fn memo_load(&self, header: &Value) -> Value {
        let path = self.state_root.join(CONFIG_MEMO);
        let stored = (|| {
            #[cfg(unix)]
            let file = {
                use std::os::unix::fs::OpenOptionsExt;
                fs::OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_NOFOLLOW)
                    .open(&path)
                    .ok()?
            };
            #[cfg(not(unix))]
            let file = fs::File::open(&path).ok()?;
            let mut bytes = Vec::new();
            file.take(MEMO_MAX_BYTES).read_to_end(&mut bytes).ok()?;
            serde_json::from_slice::<Value>(&bytes).ok()
        })();
        match stored {
            Some(memo) if memo.get("header") == Some(header) => memo,
            _ => json!({ "header": header }),
        }
    }
    fn memo_read(&self) -> Option<Value> {
        let header = self.memo_header()?;
        Some(self.memo_load(&header))
    }
    fn memo_write(&self, edit: impl FnOnce(&mut Value)) {
        let Some(header) = self.memo_header() else {
            return;
        };
        let mut memo = self.memo_load(&header);
        edit(&mut memo);
        if let Ok(bytes) = serde_json::to_vec(&memo) {
            if bytes.len() as u64 <= MEMO_MAX_BYTES {
                // A memo that cannot be written only costs the next process a probe.
                #[cfg(unix)]
                let _ = fgos_durable_file::replace_durably_with_mode(
                    &self.state_root,
                    CONFIG_MEMO,
                    &bytes,
                    0o600,
                );
                #[cfg(not(unix))]
                let _ = fgos_durable_file::replace_durably(&self.state_root, CONFIG_MEMO, &bytes);
            }
        }
    }

    /// The system and global config paths Git itself named under this environment.
    pub(super) fn memo_config_sources(&self) -> Option<Vec<PathBuf>> {
        self.memo_read()?
            .get("sources")?
            .as_array()?
            .iter()
            .map(|p| p.as_str().map(PathBuf::from))
            .collect()
    }
    pub(super) fn memo_store_config_sources(&self, sources: &[PathBuf]) {
        let Some(paths) = sources
            .iter()
            .map(|p| p.to_str().map(Value::from))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        self.memo_write(|memo| memo["sources"] = Value::Array(paths));
    }

    /// The floor key, while every config file it names is still as stamped in it.
    pub(super) fn memo_floor_key(&self) -> Option<Value> {
        let key = self.memo_read()?.get("floorKey")?.clone();
        let contract =
            crate::wal::canonical_digest(&include_str!("../../../contracts/git-floor.v1.json"))
                .ok()?;
        if key.get("contract")? != &json!(contract) {
            return None;
        }
        let mut paths = Vec::new();
        let mut recorded = Vec::new();
        for entry in key.get("configs")?.as_array()? {
            let pair = entry.as_array()?;
            paths.push(PathBuf::from(pair.first()?.as_str()?));
            recorded.push(match pair.get(1)? {
                Value::Null => None,
                other => Some(other.as_str()?.to_owned()),
            });
        }
        (ConfigStamp::read(paths).ok()?.files == recorded).then_some(key)
    }
    pub(super) fn memo_store_floor_key(&self, key: &Value) {
        self.memo_write(|memo| memo["floorKey"] = key.clone());
    }

    /// The repository's validated config, to be proven again by its stamp.
    pub(super) fn memo_repo_config(&self, git_dir: &Path) -> Option<ConfigCache> {
        let memo = self.memo_read()?;
        let entry = memo.get("repos")?.get(git_dir.to_str()?)?;
        let records = entry
            .get("records")?
            .as_array()?
            .iter()
            .map(|r| {
                let r = r.as_array()?;
                Some((
                    unhex(r.first()?.as_str()?)?,
                    r.get(1)?.as_str()?.to_owned(),
                    unhex(r.get(2)?.as_str()?)?,
                ))
            })
            .collect::<Option<Vec<ConfigRecord>>>()?;
        Some(ConfigCache {
            stamp: stamp_from_json(entry.get("stamp")?)?,
            records,
            formats: formats_from_json(entry.get("formats")?)?,
        })
    }
    pub(super) fn memo_store_repo_config(&self, git_dir: &Path, cache: &ConfigCache) {
        let (Some(dir), Some(stamp)) = (git_dir.to_str(), stamp_json(&cache.stamp)) else {
            return;
        };
        let records: Vec<Value> = cache
            .records
            .iter()
            .map(|(origin, key, value)| json!([hex(origin), key, hex(value)]))
            .collect();
        let entry = json!({
            "stamp": stamp,
            "records": records,
            "formats": formats_json(cache.formats),
        });
        self.memo_write(|memo| {
            if !memo.get("repos").is_some_and(Value::is_object) {
                memo["repos"] = json!({});
            }
            let repos = memo["repos"].as_object_mut().expect("repos object");
            repos.insert(dir.to_owned(), entry);
            while repos.len() > MEMO_REPOS {
                let Some(oldest) = repos.keys().find(|k| k.as_str() != dir).cloned() else {
                    break;
                };
                repos.remove(&oldest);
            }
        });
    }
}
