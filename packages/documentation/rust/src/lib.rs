//! Document identity: the locate port (`port`), its use case (`locate`), the adapter that answers it from the
//! `doc-locate` search space (`space`) and the profile that space reads, rendered from the corpus (`profile`), and the
//! knowledge registry of topics and docs folded from the project stream (`knowledge`). The crate knows no fgOS layout
//! beyond the docs tree and holds no index path: the composition root hands it the project, the corpus, the model
//! folder and every stream, and `fgos-semantic-search` keeps the index. `doc_checks` is the documentation check:
//! the body rules over documents it reads through a port. `writer_door` is the write door's ticket and the checks of its
//! `write` moment.

pub mod doc_checks;
pub mod knowledge;
pub mod locate;
pub mod port;
pub mod profile;
pub mod scan;
pub mod space;
pub mod writer_door;

/// The Observe kinds this crate owns (`fgos.doc.locate`), embedded so an installed host needs no `packages/` tree.
pub const OBSERVE_KINDS: &str = include_str!("../observe-kinds.json");
