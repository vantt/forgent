//! Render side: an item's frontmatter, `plans/backlog.md`, a plan's and a discussion's rendered fields from the
//! store, and the reverse-load diff of a file against its last render. Pure functions, text in and text out; the
//! host reads and writes the files. Prose is never rendered and never imported.

pub mod artifact;
pub mod blob;
pub mod diff;
pub mod frontmatter;
pub mod index;
pub mod item;

pub use artifact::{
    artifact_fields, artifact_fields_of_text, phase_rows, render_artifact, render_artifact_keeping,
    PhaseRow, Scope,
};
pub use blob::blob_sha;
pub use diff::{classify, diff, Change, Classified, Verdict};
pub use frontmatter::{
    emit_entry, emit_scalar, entries, patch_front, split, Entry, Field, ParseError, Split,
};
pub use index::{
    archive_moves, render_index, same_index, ArchiveMove, CitingDiscussion, CitingPlan,
};
pub use item::{
    event_value, item_fields, item_fields_of_text, item_of_text, priorities, prose_of,
    render_frontmatter, render_item, render_item_over, Fields, RenderedItem, DEFAULT_DOMAIN,
    DEFAULT_WORK_TYPE, INVALID_FIELD,
};
