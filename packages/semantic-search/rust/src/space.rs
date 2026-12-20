//! The search spaces: the declaration file `packages/semantic-search/spaces.v1.json`, read once, and the id type
//! every other call takes. Nothing here links the index.

use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The declaration file, embedded so an installed host needs no `packages/` tree.
pub const SPACES_FILE: &str = include_str!("../../spaces.v1.json");

/// The contract name the declaration file must carry.
pub const SPACES_CONTRACT: &str = "semantic-search.spaces.v1";

/// The space `fgos doc locate` asks: the maintained documents of a project.
pub const DOC_LOCATE: &str = "doc-locate";
/// The space the rule check asks: the rule units of a project.
pub const RULES: &str = "rules";
/// The space the backlog write door asks: the open backlog rows.
pub const ROWS: &str = "rows";
/// The space the backlog write door advises from: the closed backlog rows and the plan files, own index.
pub const ROWS_CLOSED: &str = "rows-closed";
/// The space `fgos coding authority locate` asks: the component rows of the component authority model.
pub const AUTHORITY: &str = "authority";

/// The id of one declared search space.
///
/// The only way to get one is [`SpaceId::parse`] (or a row of [`catalogue`]), so a value of this type always
/// names a space of the declaration file, and no path is ever derived from an undeclared name. Every query,
/// lifecycle and open call takes exactly one `SpaceId`: there is no call over several spaces, because a score is
/// only comparable inside the corpus it was measured in.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct SpaceId(String);

impl SpaceId {
    /// The id named `text`, when the declaration file declares it; otherwise [`UnknownSpace`], which lists the
    /// declared ids.
    pub fn parse(text: &str) -> Result<SpaceId, UnknownSpace> {
        catalogue()
            .iter()
            .find(|space| space.id.0 == text)
            .map(|space| space.id.clone())
            .ok_or_else(|| UnknownSpace {
                asked: text.to_owned(),
            })
    }

    /// The id as written in the declaration file.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The declaration of this space.
    pub fn space(&self) -> &'static Space {
        catalogue()
            .iter()
            .find(|space| space.id == *self)
            .expect("a SpaceId only ever names a declared space")
    }
}

impl fmt::Display for SpaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The refusal of a space id the declaration file does not declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownSpace {
    /// The id that was asked for.
    pub asked: String,
}

impl fmt::Display for UnknownSpace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let known: Vec<&str> = catalogue().iter().map(|s| s.id.as_str()).collect();
        write!(
            f,
            "unknown search space \"{}\"; declared: {} [unknown-space]",
            self.asked,
            known.join(", ")
        )
    }
}

impl std::error::Error for UnknownSpace {}

/// One declared search space: what it answers, who owns it, what it reads and how its index is kept.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Space {
    /// The id; the index directory is derived from it.
    pub id: SpaceId,
    /// The component that owns the space and serves its door.
    pub owner: String,
    /// The question the space answers, in plain words (shown by the lifecycle door's catalogue).
    pub question: String,
    /// The verb a person or agent asks through, or `internal` when only a write gate asks.
    pub door: String,
    /// What the space reads.
    pub corpus: CorpusDecl,
    /// The score at or above which a hit asked by note counts as "the same"; `None` for a space that only ranks.
    /// This file is the one source of the number: the crate writes it into the profile the index reads.
    pub threshold: Option<Threshold>,
    /// Who runs the index worker.
    pub worker: WorkerKind,
    /// How long an idle worker stays alive; zero means it lives exactly as long as its caller.
    #[serde(serialize_with = "seconds")]
    pub worker_idle: Duration,
    /// What one hit of a query is: a whole note, or one unit inside a note.
    #[serde(skip_serializing_if = "Granularity::is_note")]
    pub granularity: Granularity,
}

/// What one hit of a query on a space is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Granularity {
    /// A whole note (one file of the corpus). The default: a declaration that does not name a granularity has
    /// this one.
    #[default]
    Note,
    /// One unit inside a note, as the owner's pack declares units (for example each entry of a YAML list, named
    /// by its `id`). One note gives several hits, each with its unit id; a match outside every unit comes back as
    /// a hit on the whole note, with no unit id.
    Unit,
}

impl Granularity {
    /// The granularity as the declaration file writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Granularity::Note => "note",
            Granularity::Unit => "unit",
        }
    }

    fn is_note(&self) -> bool {
        *self == Granularity::Note
    }
}

fn seconds<S: serde::Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u64(d.as_secs())
}

/// The corpus of a space as the declaration file states it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorpusDecl {
    /// Whether the caller names a directory or hands in files.
    pub kind: CorpusKind,
    /// Plain words: which directory or which files this is.
    pub root: String,
    /// Whether the owner's profile is a constant or rendered from the corpus on each call.
    pub profile: ProfileKind,
    /// Which notes of the corpus are searched.
    pub scope: SearchScope,
}

/// The two kinds of corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CorpusKind {
    /// A directory the caller names. The crate only reads it; the profile's include and exclude rules select its
    /// notes.
    Tree,
    /// A list of files the caller hands in. The crate copies them into a tree under the space directory and is the
    /// only code that deletes there.
    Mirror,
}

impl CorpusKind {
    /// The kind as the declaration file writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            CorpusKind::Tree => "tree",
            CorpusKind::Mirror => "mirror",
        }
    }
}

/// How the owner's profile comes to be, which decides what a changed profile means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProfileKind {
    /// A constant of the owner's release. A changed profile is a changed declaration: the index starts over.
    Fixed,
    /// Rendered from the corpus on each call (it changes when the corpus layout does). The index reconciles such a
    /// change itself, so only a changed pack makes it start over.
    Rendered,
}

/// Which notes of the corpus enter the search index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SearchScope {
    /// Every note of the tree that the profile's exclude rules leave in.
    Tree,
    /// Only the notes the profile's include rules select, minus its exclude rules.
    Profile,
}

/// Who runs the index worker of a space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkerKind {
    /// A detached process the host starts through its `WorkerLauncher` port; for a large corpus whose first index
    /// outlives one call. The crate never spawns it.
    External,
    /// A thread of the calling process, alive only as long as the open session; for a small corpus. A caller of a
    /// thread space must wait for ready itself: a call that returns at once never finishes a first index.
    Thread,
}

impl WorkerKind {
    /// The kind as the declaration file writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            WorkerKind::External => "external",
            WorkerKind::Thread => "thread",
        }
    }
}

/// A space's threshold with where the number comes from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Threshold {
    /// The cosine at or above which a hit asked by note counts as "the same".
    pub value: f32,
    /// The measurement behind the number, or that there is none yet.
    pub source: ThresholdSource,
}

/// Where a threshold comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThresholdSource {
    /// Measured: the repository path of the report or plan that holds the measurement.
    Measured(String),
    /// Carried over or guessed; not yet measured on this corpus.
    Provisional,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileShape {
    contract: String,
    spaces: Vec<SpaceShape>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceShape {
    id: String,
    owner: String,
    question: String,
    door: String,
    corpus: CorpusDecl,
    threshold: Option<ThresholdShape>,
    worker: WorkerKind,
    worker_idle: u64,
    #[serde(default)]
    granularity: Granularity,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThresholdShape {
    value: f32,
    source: String,
}

/// Reads a declaration file. An id may hold only lower-case letters, digits and `-`, because the index directory
/// is named after it; ids are unique.
fn parse_file(text: &str) -> Result<Vec<Space>, String> {
    let file: FileShape = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if file.contract != SPACES_CONTRACT {
        return Err(format!(
            "contract is \"{}\", expected \"{SPACES_CONTRACT}\"",
            file.contract
        ));
    }
    let mut spaces: Vec<Space> = Vec::new();
    for shape in file.spaces {
        let id_ok = !shape.id.is_empty()
            && !shape.id.starts_with('-')
            && shape
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !id_ok {
            return Err(format!(
                "space id \"{}\" may hold only a-z, 0-9 and -",
                shape.id
            ));
        }
        if spaces.iter().any(|s| s.id.0 == shape.id) {
            return Err(format!("space id \"{}\" is declared twice", shape.id));
        }
        for (field, value) in [
            ("owner", &shape.owner),
            ("question", &shape.question),
            ("door", &shape.door),
            ("corpus.root", &shape.corpus.root),
        ] {
            if value.trim().is_empty() {
                return Err(format!("space \"{}\": {field} is empty", shape.id));
            }
        }
        let threshold = match shape.threshold {
            None => None,
            Some(t) if !(t.value > 0.0 && t.value <= 1.0) => {
                return Err(format!(
                    "space \"{}\": threshold {} is not in (0, 1]",
                    shape.id, t.value
                ));
            }
            Some(t) if t.source.trim().is_empty() => {
                return Err(format!(
                    "space \"{}\": threshold source is empty (name the measurement or write provisional)",
                    shape.id
                ));
            }
            Some(t) => Some(Threshold {
                value: t.value,
                source: if t.source == "provisional" {
                    ThresholdSource::Provisional
                } else {
                    ThresholdSource::Measured(t.source)
                },
            }),
        };
        spaces.push(Space {
            id: SpaceId(shape.id),
            owner: shape.owner,
            question: shape.question,
            door: shape.door,
            corpus: shape.corpus,
            threshold,
            worker: shape.worker,
            worker_idle: Duration::from_secs(shape.worker_idle),
            granularity: shape.granularity,
        });
    }
    Ok(spaces)
}

/// Every declared space, in file order. The lifecycle door lists this when no space is named.
///
/// # Panics
///
/// When the embedded declaration file does not read. The file is compiled in and the crate's own test reads it,
/// so this is a defect of the release, never a runtime condition.
pub fn catalogue() -> &'static [Space] {
    static SPACES: OnceLock<Vec<Space>> = OnceLock::new();
    SPACES.get_or_init(|| {
        parse_file(SPACES_FILE)
            .unwrap_or_else(|why| panic!("packages/semantic-search/spaces.v1.json: {why}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(space: &str) -> String {
        format!("{{\"contract\": \"{SPACES_CONTRACT}\", \"spaces\": [{space}]}}")
    }

    const ROW: &str = r#"{"id": "a-1", "owner": "o", "question": "q", "door": "internal",
        "corpus": {"kind": "tree", "root": "r", "profile": "fixed", "scope": "profile"},
        "threshold": {"value": 0.5, "source": "provisional"}, "worker": "thread", "worker_idle": 0}"#;

    #[test]
    fn a_declaration_with_a_bad_id_a_repeated_id_an_unknown_field_or_a_bad_threshold_does_not_read()
    {
        let read = parse_file(&file(ROW)).unwrap();
        assert_eq!(read.len(), 1);
        assert_eq!(
            read[0].granularity,
            Granularity::Note,
            "a declaration that names no granularity answers with whole notes"
        );
        let unit = ROW.replace("\"worker\"", "\"granularity\": \"unit\", \"worker\"");
        assert_eq!(
            parse_file(&file(&unit)).unwrap()[0].granularity,
            Granularity::Unit
        );
        for (broken, why) in [
            (ROW.replace("a-1", "../x"), "may hold only"),
            (ROW.replace("a-1", "A"), "may hold only"),
            (format!("{ROW}, {ROW}"), "declared twice"),
            (
                ROW.replace("\"owner\"", "\"extra\": 1, \"owner\""),
                "unknown field",
            ),
            (ROW.replace("0.5", "1.5"), "not in (0, 1]"),
            (ROW.replace("provisional", " "), "threshold source is empty"),
            (ROW.replace("\"q\"", "\"\""), "question is empty"),
            (
                ROW.replace("\"worker\"", "\"granularity\": \"line\", \"worker\""),
                "unknown variant",
            ),
        ] {
            let error = parse_file(&file(&broken)).unwrap_err();
            assert!(error.contains(why), "{why}: {error}");
        }
        let other = file(ROW).replace(SPACES_CONTRACT, "other.v9");
        assert!(parse_file(&other).unwrap_err().contains("contract is"));
    }
}
