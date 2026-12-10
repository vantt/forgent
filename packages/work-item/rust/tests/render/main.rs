//! Behaviour proofs of the render side, one module per rule set. Module names start with `render_` so the
//! name filter `render` selects every one of them.

#[path = "artifact.rs"]
mod render_artifact;
#[path = "classify.rs"]
mod render_classify;
#[path = "frontmatter.rs"]
mod render_frontmatter;
#[path = "index.rs"]
mod render_index;
#[path = "item.rs"]
mod render_item;
#[path = "roundtrip.rs"]
mod render_roundtrip;
mod support;
