//! Explicit transaction-local lock order, from the same registry Node reads.
use crate::{
    acquire, holders, validate, Acquire, BorrowedHandle, Handle, HoldersList, Mode, Resource,
    UnavailableReason, Wait, DEFAULT_KILL_WAIT_MS,
};
use std::{collections::BTreeMap, path::PathBuf, sync::OnceLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldLock {
    pub name: String,
    pub rank: u64,
}
#[derive(Debug)]
pub enum ScopeError {
    Registry(String),
    InvalidHandle(String),
    Order {
        held: Vec<HeldLock>,
        acquiring: HeldLock,
    },
    Acquire {
        name: String,
        acquire: Box<Acquire>,
        waited_ms: u64,
        resource: Resource,
    },
}
impl std::fmt::Display for ScopeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Registry(s) => write!(f, "lock-registry-invalid: {s}"),
            Self::InvalidHandle(s) => write!(f, "lock-handle-invalid: {s}"),
            Self::Order { held, acquiring } => write!(
                f,
                "lock-order-violation: held={held:?}, acquiring={acquiring:?}"
            ),
            Self::Acquire {
                name,
                acquire,
                waited_ms,
                resource,
            } => {
                match acquire.as_ref() {
                    Acquire::Held { reason, domain } => {
                        write!(
                            f,
                            "lock-busy: lock={name}, waited_ms={waited_ms}, reason={}",
                            reason.as_str()
                        )?;
                        if let Some(domain) = domain {
                            write!(f, ", domain={domain}")?;
                        }
                    }
                    Acquire::Timeout { waited_ms } => {
                        write!(f, "lock-busy: lock={name}, waited_ms={waited_ms}")?
                    }
                    Acquire::Unavailable { reason, detail } => {
                        return write!(
                            f,
                            "lock-unavailable: lock={name}, reason={}, detail={detail}",
                            reason.as_str()
                        )
                    }
                    Acquire::Acquired(_) => return write!(f, "lock-acquired: lock={name}"),
                }
                if let Some(held) = hold::current(resource) {
                    write!(f, ", {held}")?;
                }
                // Pollers inspect the refusal without paying for diagnostic process scans.
                // Observe holders only when someone actually reports this busy refusal.
                if let Ok(HoldersList::List(tuples)) = holders(resource) {
                    for holder in tuples {
                        let view = fgos_process::facts::view_of(
                            holder.pid,
                            &fgos_process::facts::ScanFilter {
                                env_keys: vec![],
                                include_self: true,
                            },
                        );
                        let verb = view
                            .and_then(|v| v.cmdline)
                            .map(|argv| holder_verb(&argv))
                            .unwrap_or_else(|| "<unreadable>".into());
                        write!(f, ", pid={} verb={verb}", holder.pid.0)?;
                    }
                }
                Ok(())
            }
        }
    }
}
impl std::error::Error for ScopeError {}

/// A bounded diagnostic verb, not the holder's command line.
pub fn holder_verb(argv: &[String]) -> String {
    let basename = |arg: &str| arg.rsplit(['/', '\\']).next().unwrap_or(arg).to_owned();
    let Some(program) = argv.first() else {
        return "<unreadable>".into();
    };
    let program = basename(program);
    let interpreter = matches!(program.as_str(), "node" | "bash" | "sh");
    let mut parts = vec![program];
    let mut rest = argv.iter().skip(1);
    if interpreter {
        if let Some(script) = rest.next() {
            parts.push(basename(script));
        }
    }
    if let Some(verb) = rest.find(|arg| !arg.starts_with('-')) {
        parts.push(verb.to_owned());
    }
    parts.join(" ").chars().take(80).collect()
}

/// The lock registry, parsed once from the embedded contract file.
pub(crate) fn registry() -> &'static serde_json::Value {
    static REGISTRY: OnceLock<serde_json::Value> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        serde_json::from_str(include_str!("../../contracts/lock-registry.v1.json"))
            .expect("embedded lock registry")
    })
}

/// The registry row named `name`.
pub(crate) fn entry(name: &str) -> Result<&'static serde_json::Value, ScopeError> {
    registry()["locks"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["name"] == name))
        .ok_or_else(|| ScopeError::Registry(format!("unknown-lock: {name}")))
}
pub fn rank(name: &str) -> Result<u64, ScopeError> {
    entry(name)?["rank"]
        .as_u64()
        .ok_or_else(|| ScopeError::Registry(name.into()))
}

/// Resolve registry lock `name`'s template with `params`: every placeholder
/// needs a non-empty value without `<` or `>`, and the result is absolute. A verbatim drive
/// prefix in a value is written plainly and Windows separators are the platform's own.
/// The only place the template is filled; `acquire` and probes share it.
pub fn lock_path(name: &str, params: &BTreeMap<String, String>) -> Result<PathBuf, ScopeError> {
    let row = entry(name)?;
    let mut path = row["v3Path"]
        .as_str()
        .ok_or_else(|| ScopeError::Registry(name.into()))?
        .to_owned();
    while let Some(start) = path.find('<') {
        let end = path[start..]
            .find('>')
            .map(|n| start + n)
            .ok_or_else(|| ScopeError::Registry("malformed template".into()))?;
        let key = &path[start + 1..end];
        let value = params
            .get(key)
            .filter(|v| !v.is_empty() && !v.contains(['<', '>']))
            .ok_or_else(|| ScopeError::Registry(format!("lock-path-param-missing: {key}")))?;
        let plain = fgos_process::path::plain_path(std::path::Path::new(value));
        path.replace_range(start..=end, &plain.to_string_lossy());
    }
    // A Windows path is joined with the platform separator: a verbatim root turns slash
    // normalisation off, and one directory must name one lock file whichever way it is spelled.
    if cfg!(windows) {
        path = path.replace('/', std::path::MAIN_SEPARATOR_STR);
    }
    let path = PathBuf::from(path);
    if !path.is_absolute() {
        return Err(ScopeError::Registry("absolute lock path required".into()));
    }
    Ok(path)
}

/// Owns acquired locks and close-only copies of the caller's verified holds.
/// No global rank set; dropping the scope closes every description it owns.
#[derive(Debug)]
pub struct LockScope<'a> {
    seeded: Vec<BorrowedHandle<'a>>,
    // Declared before `acquired`: a hold is recorded and its record removed while the lock is still held, so no
    // two holders ever write these files at once.
    clocks: Vec<hold::Clock>,
    acquired: Vec<Handle>,
}
impl<'a> LockScope<'a> {
    pub fn seeded(held: Vec<BorrowedHandle<'a>>) -> Result<Self, ScopeError> {
        let mut ranks = std::collections::BTreeSet::new();
        for handle in &held {
            validate(handle.as_ref()).map_err(|e| ScopeError::InvalidHandle(e.to_string()))?;
            let name = handle.as_ref().name();
            if !ranks.insert(rank(name)?) {
                return Err(ScopeError::InvalidHandle(format!(
                    "duplicate held rank: {name}"
                )));
            }
        }
        Ok(Self {
            seeded: held,
            clocks: Vec::new(),
            acquired: Vec::new(),
        })
    }
    /// A verified hold remains opaque and borrowed for the scope lifetime.
    pub fn handle(&self, name: &str) -> Option<&Handle> {
        self.seeded
            .iter()
            .map(AsRef::as_ref)
            .chain(self.acquired.iter())
            .find(|h| h.name() == name)
    }
    pub fn holding(&self) -> Result<Vec<HeldLock>, ScopeError> {
        self.seeded
            .iter()
            .map(AsRef::as_ref)
            .chain(self.acquired.iter())
            .map(|h| {
                Ok(HeldLock {
                    name: h.name().into(),
                    rank: rank(h.name())?,
                })
            })
            .collect()
    }
    pub fn assert_can_acquire(&self, name: &str) -> Result<(), ScopeError> {
        let acquiring = HeldLock {
            name: name.into(),
            rank: rank(name)?,
        };
        let held = self.holding()?;
        if held.iter().any(|h| h.rank >= acquiring.rank) {
            return Err(ScopeError::Order { held, acquiring });
        }
        self.validate()
    }
    /// Recheck every authority, including immediately before an effect.
    pub fn validate(&self) -> Result<(), ScopeError> {
        for h in self
            .seeded
            .iter()
            .map(AsRef::as_ref)
            .chain(self.acquired.iter())
        {
            validate(h).map_err(|e| ScopeError::InvalidHandle(e.to_string()))?;
        }
        Ok(())
    }
    /// Resolve the registry's exact template; no guessed root or missing key.
    /// Order is checked before creating a directory or opening a description.
    pub fn acquire(
        &mut self,
        name: &str,
        params: &BTreeMap<String, String>,
        wait: Wait,
    ) -> Result<&Handle, ScopeError> {
        self.assert_can_acquire(name)?;
        let row = entry(name)?;
        if row["kind"] == "hot-mutex" {
            return Err(ScopeError::Registry(
                "hot-mutex requires the hot-state port".into(),
            ));
        }
        let path = lock_path(name, params)?;
        let resource = Resource::new(name, path);
        let started = std::time::Instant::now();
        let refusal = |answer: Acquire| {
            let waited_ms = started.elapsed().as_millis() as u64;
            ScopeError::Acquire {
                name: name.into(),
                acquire: Box::new(answer),
                waited_ms,
                resource: resource.clone(),
            }
        };
        std::fs::create_dir_all(
            resource
                .path
                .parent()
                .ok_or_else(|| ScopeError::Registry("lock parent missing".into()))?,
        )
        .map_err(|e| {
            refusal(Acquire::Unavailable {
                reason: UnavailableReason::IoError,
                detail: e.to_string(),
            })
        })?;
        match acquire(&resource, Mode::Ex, wait, DEFAULT_KILL_WAIT_MS) {
            Acquire::Acquired(handle) => {
                if row["recordHolds"] == true {
                    self.clocks.push(hold::Clock::start(&resource.path));
                }
                self.acquired.push(handle);
                Ok(self.acquired.last().expect("just acquired"))
            }
            other => Err(refusal(other)),
        }
    }
}

/// What a registry row with `recordHolds` leaves beside its lock file: who holds it now, and how long every past hold
/// lasted. Both are written by the holder itself, under the lock, and a failed write never fails the lock.
mod hold {
    use crate::Resource;
    use std::{
        fs,
        io::Write,
        path::{Path, PathBuf},
        time::{Instant, SystemTime, UNIX_EPOCH},
    };

    /// The history is rotated once past this size, keeping one older file.
    const HISTORY_CAP: u64 = 1024 * 1024;

    fn beside(lock: &Path, suffix: &str) -> PathBuf {
        let mut name = lock.file_name().unwrap_or_default().to_os_string();
        name.push(suffix);
        lock.with_file_name(name)
    }

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64)
    }

    /// The program's name and its first two words that are not flags: the verb, never its arguments' values.
    fn own_verb() -> String {
        let mut argv = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
        let program = argv.next().unwrap_or_default();
        let mut parts = vec![program
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or_default()
            .to_owned()];
        parts.extend(argv.filter(|a| !a.starts_with('-')).take(2));
        parts.join(" ").chars().take(80).collect()
    }

    /// The current holder of `resource` as its record names it.
    pub(super) fn current(resource: &Resource) -> Option<String> {
        let raw = fs::read(beside(&resource.path, ".holder.json")).ok()?;
        let record: serde_json::Value = serde_json::from_slice(&raw).ok()?;
        Some(format!(
            "holder_verb={}, holder_pid={}, held_ms={}",
            record["verb"].as_str()?,
            record["pid"].as_u64()?,
            now_ms().saturating_sub(record["since"].as_u64()?)
        ))
    }

    #[derive(Debug)]
    pub(super) struct Clock {
        lock: PathBuf,
        verb: String,
        since: u64,
        started: Instant,
    }

    impl Clock {
        pub(super) fn start(lock: &Path) -> Self {
            let clock = Self {
                lock: lock.to_path_buf(),
                verb: own_verb(),
                since: now_ms(),
                started: Instant::now(),
            };
            let record = serde_json::json!({
                "pid": std::process::id(), "verb": clock.verb, "since": clock.since,
            });
            let _ = fs::write(beside(lock, ".holder.json"), record.to_string());
            clock
        }
    }

    impl Drop for Clock {
        fn drop(&mut self) {
            let history = beside(&self.lock, ".holds.jsonl");
            if fs::metadata(&history).is_ok_and(|m| m.len() > HISTORY_CAP) {
                let _ = fs::rename(&history, beside(&self.lock, ".holds.jsonl.1"));
            }
            let line = serde_json::json!({
                "at": self.since,
                "pid": std::process::id(),
                "verb": self.verb,
                "heldMs": self.started.elapsed().as_millis() as u64,
            });
            if let Ok(mut file) = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(history)
            {
                let _ = writeln!(file, "{line}");
            }
            let _ = fs::remove_file(beside(&self.lock, ".holder.json"));
        }
    }
}
