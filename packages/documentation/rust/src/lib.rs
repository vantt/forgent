//! Document identity: the locate port (`port`), its use case (`locate`), the pkm adapter that answers it (`pkm`) and
//! the profile pkm reads, rendered from the corpus (`profile`), and the knowledge registry of topics and docs folded
//! from the project stream (`knowledge`). The crate knows no fgOS layout beyond the docs tree: the composition root
//! hands it every path and every stream.

pub mod knowledge;
pub mod locate;
pub mod pkm;
pub mod port;
pub mod profile;
pub mod scan;

/// The Observe kinds this crate owns (`fgos.doc.locate`), embedded so an installed host needs no `packages/` tree.
pub const OBSERVE_KINDS: &str = include_str!("../observe-kinds.json");
