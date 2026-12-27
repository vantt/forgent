//! The one error of the store. Its codes are generated from the versioned result-code registry at build time.
include!(concat!(env!("OUT_DIR"), "/result_codes.rs"));

/// What a failed write may already have left on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installed {
    Created,
    AlreadyExists,
}

#[derive(Debug, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct Error {
    pub code: ErrorCode,
    pub detail: String,
    /// A post-install failure must not be mistaken for a no-effect write.
    pub durable_install: Option<Installed>,
    pub retained_temporary: Option<std::path::PathBuf>,
}

impl Error {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            durable_install: None,
            retained_temporary: None,
        }
    }
}

/// A record or request that breaks the store's own rules.
pub fn invalid(detail: impl Into<String>) -> Error {
    Error::new(ErrorCode::StoreIntegrity, detail)
}
