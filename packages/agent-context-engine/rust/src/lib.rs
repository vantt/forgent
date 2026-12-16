//! Rule units for fgOS: the schema (`rule`), the registry of `when:` keys (`when_keys`), composition of the rules in
//! force (`compose`), the write-time check and compile (`check`), the compiled set with its digest and its reader
//! (`set`), the held outside units with their labels and the label door (`outside`), and the refusals (`refusal`). The store (`store`, feature `store`) asks the search spaces `rules` and `rows` of
//! `fgos-semantic-search`: which rules are in force, and what is nearest to a unit or a row. Everything else builds
//! without it, so a reader of the compiled set links no search engine.

pub mod check;
pub mod compose;
pub mod outside;
pub mod refusal;
pub mod rule;
pub mod set;
pub mod when_keys;

#[cfg(feature = "store")]
pub mod store;
