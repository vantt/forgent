//! The documentation write door's ticket: the place a writer chose before it writes, and the checks of the `write`
//! moment that judge it (doc-writer-door spec). `ticket` is its shape, read from the writer's file with the locate
//! normalizer `knowledge attest` and `knowledge handoff` use; `answer` reads back the locate answer it came from;
//! `checks` judges it through the [`checks::World`] port; `store` keeps it in `.fgos-doc/tickets/`. Nothing here
//! writes prose, and no check judges by likeness.

pub mod answer;
pub mod checks;
pub mod store;
pub mod ticket;
