//! Document identity: the locate port (`port`), its use case (`locate`), the adapter that answers it from the
//! `doc-locate` search space (`space`) and the profile that space reads, rendered from the corpus (`profile`). The
//! crate knows no fgOS layout beyond the docs tree and holds no index path: the composition root hands it the
//! project, the corpus and the model folder, and `fgos-semantic-search` keeps the index.

pub mod locate;
pub mod port;
pub mod profile;
pub mod scan;
pub mod space;

/// The Observe kinds this crate owns (`fgos.doc.locate`), embedded so an installed host needs no `packages/` tree.
pub const OBSERVE_KINDS: &str = include_str!("../observe-kinds.json");
