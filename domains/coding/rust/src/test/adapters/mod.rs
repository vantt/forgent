//! The adapters of the one port (`adapter`): each holds what knows one language's tools, and `declared` the ones a
//! project declares in its configuration.

pub mod declared;
pub mod node;
pub(crate) mod run_line;
pub mod rust;
pub mod settings;

pub(crate) use rust::compile_cache;

use super::adapter::Adapters;
use crate::settings::TestSettings;

/// Bare untracked paths a worktree holds when it links in dependencies or build output to reuse them: never a change.
pub(crate) const LINKED_BUILD_PATHS: [&str; 2] = ["node_modules", "target"];

/// What a project with no test at all is missing.
pub(crate) const NOTHING_TO_RUN: &str =
    "no file matches verify.tests.node.files and there is no Cargo workspace";

/// The adapters this pack ships for `languages`, in a fixed order.
pub(crate) fn built_in(languages: &[String]) -> Adapters {
    let has = |id: &str| languages.iter().any(|l| l == id);
    let mut out = Adapters::new();
    if has(rust::ID) {
        out.push(Box::new(rust::RustAdapter::default()));
    }
    if has(node::ID) {
        out.push(Box::new(node::NodeAdapter::default()));
    }
    out
}

/// One adapter per name the project declares under `verify.tests.adapters`, by name.
pub(crate) fn declared(settings: &TestSettings) -> Adapters {
    settings
        .declared_adapters()
        .map(|(name, adapter)| Box::new(declared::DeclaredAdapter::new(name, adapter)) as _)
        .collect()
}
