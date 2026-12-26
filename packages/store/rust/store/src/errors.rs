//! The store's error is the core's; what only the git half of this crate needs is added here.
pub use fgos_store_core::error::{Error, ErrorCode, Installed};

pub(crate) fn from_install_error(error: fgos_durable_file::InstallError) -> Error {
    Error {
        code: ErrorCode::StoreIo,
        detail: error.to_string(),
        durable_install: error.installed.map(|installed| match installed {
            fgos_durable_file::Installed::Created => Installed::Created,
            fgos_durable_file::Installed::AlreadyExists => Installed::AlreadyExists,
        }),
        retained_temporary: error.temporary,
    }
}

/// The cause Git's config door reports when a config file changed between the stamp taken before a read and the
/// one taken after it: another process was writing the repository's config while the read ran.
pub const CONFIG_CHANGED_DURING_READ: &str = "repository-config-changed-during-read";

/// Whether a Git operation's cause is the config race, so a caller holding the raw operation error (the resolve
/// door keeps it whole) classifies it the same way `Error` does.
pub fn is_config_race(cause: &str) -> bool {
    cause == CONFIG_CHANGED_DURING_READ
}

pub(crate) use fgos_store_core::error::invalid;
/// Builds the io-failure mapper for `.map_err(io("open", path))`: the detail
/// names the failed operation and the path (never file content) so a failure
/// seen only in CI can be traced to its call site.
pub(crate) fn io<'a>(
    operation: &'static str,
    path: &'a std::path::Path,
) -> impl FnOnce(std::io::Error) -> Error + 'a {
    move |error| {
        Error::new(
            ErrorCode::StoreIo,
            format!(
                "{:?}: {error} (during {operation} of {})",
                error.kind(),
                path.display()
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_error_names_operation_and_path() {
        let path = std::path::Path::new("/nonexistent-store-dir/missing.jsonl");
        let error = std::fs::read(path).map_err(io("read", path)).unwrap_err();
        assert_eq!(error.code, ErrorCode::StoreIo);
        assert!(error.detail.starts_with("NotFound: "), "{}", error.detail);
        assert!(error.detail.contains("during read of"), "{}", error.detail);
        assert!(
            error.detail.contains(&path.display().to_string()),
            "{}",
            error.detail
        );
    }
}
