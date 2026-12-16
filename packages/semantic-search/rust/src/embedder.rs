//! The embedder choice: the one host-facing switch between the real model and the deterministic test embedder.

/// Which embedder turns notes and questions into meaning vectors.
///
/// Production always selects [`EmbedderChoice::Model`]. The type lives in the default feature set so a crate
/// that only names the choice (a host struct, a re-export) links nothing of the index.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EmbedderChoice {
    /// The multilingual embedding model under the model directory the caller names (checked and fetched through
    /// the `model` module).
    #[default]
    Model,
    /// A deterministic embedder that loads no model, for tests only. It exists only when the crate is compiled
    /// with the `test-embedder` feature; without that feature the index reports the model as missing.
    Fake,
}
