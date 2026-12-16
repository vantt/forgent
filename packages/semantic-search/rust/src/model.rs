//! The embedding model every space shares: checking it and fetching it. One model directory serves a whole machine;
//! the caller names it.

use std::path::{Path, PathBuf};

use pkm_lifecycle::install::model as installer;

/// The embedding model under a model directory, as a readiness row sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCheck {
    /// `<model id>@<commit>`: the one model version this release reads.
    pub version: String,
    /// The directory the model's files belong in.
    pub dir: PathBuf,
    /// Files that are absent, by their path inside `dir`.
    pub missing: Vec<String>,
    /// Files that are present with the wrong size or sha256.
    pub corrupt: Vec<String>,
}

impl ModelCheck {
    /// Whether every file is present and correct, so a fetch would download nothing.
    pub fn usable(&self) -> bool {
        self.missing.is_empty() && self.corrupt.is_empty()
    }
}

/// Where to fetch the model from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ModelSource {
    /// Hugging Face, at the exact commit this release pins.
    #[default]
    HuggingFace,
    /// Another `https://` root that serves the same files at `<root>/<file>` (an internal mirror).
    Url(String),
    /// A local directory that holds the files (a machine without network).
    Dir(PathBuf),
}

impl ModelSource {
    /// Reads a configured source: `huggingface`, an `https://` root, or a local directory. Any other scheme
    /// (`http://` included) is refused.
    pub fn parse(text: &str) -> Result<ModelSource, String> {
        Ok(match installer::ModelSource::parse(text)? {
            installer::ModelSource::HuggingFace => ModelSource::HuggingFace,
            installer::ModelSource::Url(url) => ModelSource::Url(url),
            installer::ModelSource::Dir(dir) => ModelSource::Dir(dir),
        })
    }
}

/// Checks every file of the embedding model under `model_dir` against its size and sha256. Reads only.
pub fn check(model_dir: &Path) -> ModelCheck {
    let probe = installer::probe(model_dir, &pkm_embed::model::E5_SMALL);
    ModelCheck {
        version: probe.version,
        dir: probe.dir,
        missing: probe.missing,
        corrupt: probe.corrupt,
    }
}

/// Makes the embedding model under `model_dir` complete and correct, and returns its directory. A correct file
/// stays; a missing or wrong one is fetched, lands under a temporary name and is renamed only after its sha256
/// matches. `progress` hears one line per file.
///
/// A URL source downloads with the `curl` program, the one place this crate runs another program; a directory
/// source copies.
pub fn fetch(
    model_dir: &Path,
    source: &ModelSource,
    progress: &mut dyn FnMut(String),
) -> Result<PathBuf, String> {
    let source = match source {
        ModelSource::HuggingFace => installer::ModelSource::HuggingFace,
        ModelSource::Url(url) => installer::ModelSource::Url(url.clone()),
        ModelSource::Dir(dir) => installer::ModelSource::Dir(dir.clone()),
    };
    installer::ensure(
        model_dir,
        &pkm_embed::model::E5_SMALL,
        &source,
        &pkm_lifecycle::install::fetch::curl,
        &mut |event| match event {
            installer::Progress::Ready => progress("the model is already complete".into()),
            installer::Progress::Fetching { path, size } => {
                progress(format!("fetching {path} ({size} bytes)"))
            }
            installer::Progress::Fetched { path } => progress(format!("fetched {path}")),
        },
    )
}
