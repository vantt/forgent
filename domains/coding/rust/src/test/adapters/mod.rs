//! The adapters of the one port (`adapter`): each holds what knows one language's tools, and `declared` the ones a
//! project declares in its configuration.

pub mod declared;
pub mod node;
pub mod rust;

use super::adapter::Adapters;
use crate::settings::TestSettings;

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
