//! What a head session's rotation hook knows, without any process, socket or Identity: how full the context
//! window is (`measure`), whether that means rotate now (`decide`, with the `sessionRotation` config it reads), and
//! the handoff a successor reads (`handoff`), and the last assistant message of a session from its transcript
//! (`last_message`), which a manual rotation's handoff carries, and what a rotation request may carry with the lineage
//! files its steps append to (`request`). The hook wiring in the host app only gathers facts, asks these and sends the
//! verbs; the rotation itself is the executor's (`apps/fgos/src/wiring/head_session/rotate.rs`).
//! Contract of the files read: `packages/session-host/contracts/rotation-files.v1.json`.

pub mod contributor;
pub mod conversation;
pub mod decide;
pub mod handoff;
pub mod handoff_writer;
pub mod last_message;
pub mod measure;
pub mod request;

/// A temp directory the rotation unit tests own: created fresh, removed when dropped, on a pass or a panic.
#[cfg(test)]
pub(crate) struct TestDir(std::path::PathBuf);

#[cfg(test)]
impl TestDir {
    pub(crate) fn new(prefix: &str, tag: &str) -> Self {
        let d = fgos_process::test_support::temp_dir()
            .join(format!("{prefix}-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Self(d)
    }
}

#[cfg(test)]
impl std::ops::Deref for TestDir {
    type Target = std::path::PathBuf;
    fn deref(&self) -> &std::path::PathBuf {
        &self.0
    }
}

#[cfg(test)]
impl AsRef<std::path::Path> for TestDir {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
