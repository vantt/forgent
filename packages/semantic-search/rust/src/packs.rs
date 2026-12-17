//! The pack and profile texts this crate ships for a space whose owner links neither this crate nor the engine.
//!
//! The owner of a space normally keeps its own profile and pack text. The coding pack's model code must stay free
//! of the search engine's vocabulary, so the texts of its space `authority` live here, embedded, and the pack's
//! verb hands them back in `SpaceInputs` when it opens the space.

/// The path, inside the mirror corpus of space `authority`, of the one file the space reads: the component list
/// of the model. The host hands in the bytes of the model's `components.yaml` under this path.
pub const AUTHORITY_CORPUS_FILE: &str = "components.yaml";

/// The file name of the pack of space `authority`, as its profile names it.
pub const AUTHORITY_PACK_FILE: &str = "authority.yaml";

/// The pack of space `authority`: each entry of the component list is one unit, named by its `id`.
pub const AUTHORITY_PACK: &str = include_str!("../../packs/authority.yaml");

/// The profile of space `authority`: the one file [`AUTHORITY_CORPUS_FILE`], read as YAML, typed `component`.
pub const AUTHORITY_PROFILE: &str = include_str!("../../packs/authority.profile.yaml");
