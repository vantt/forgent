//! The locate question of a space ("which notes already hold this draft, and where would new content go?") and its
//! recall measurement over a gold set. The owner's door keeps its own work around these: the region it lets a
//! writer guess, how it names paths, what it prints.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use pkm_core::structure::eval::{parse_gold, Case};
use pkm_core::structure::locate::Request;
use serde_json::Value;

use crate::error::SearchError;
use crate::session::Session;
use crate::status::IndexStatus;

/// One locate question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocateRequest {
    /// Draft passages in the corpus language; each part is answered on its own.
    pub parts: Vec<String>,
    /// The region the writer guesses, as `(facet, values)` in the order given; a facet with no value is left out
    /// by the caller. A facet the profile does not declare is [`SearchError::Invalid`]. The index does not judge
    /// the values: one that no document carries puts every candidate outside the region, so the owner checks the
    /// values against its own list before it asks.
    pub region: Vec<(String, Vec<String>)>,
    /// At most this many candidates per part.
    pub top: usize,
}

/// The answer to a locate question. Every path is relative to the corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocateReply {
    /// The search index when it answered. Anything but `ready` means the candidates come from a partial index
    /// (text alone, or part of the corpus).
    pub status: IndexStatus,
    /// One answer per part, in order.
    pub parts: Vec<LocatedPart>,
    /// Parts that share a home; present only for a question with more than one part.
    pub groups: Option<Vec<LocateGroup>>,
}

/// The answer for one draft part.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocatedPart {
    /// The notes that may already hold the part, best first.
    pub candidates: Vec<LocateCandidate>,
    /// Where new content would go: per facet value, how many candidates carry it and its home folder.
    pub places: Vec<LocatePlace>,
}

/// One note that may already hold a draft part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocateCandidate {
    /// 1 is the best.
    pub rank: usize,
    /// The note, by its path inside the corpus.
    pub path: String,
    /// The note's title.
    pub title: String,
    /// The heading path of the best section, outermost first; empty when the note has no headings.
    pub section: Vec<String>,
    /// A passage of the best section.
    pub excerpt: Option<String>,
    /// The note's value on each facet of the profile; a facet with no value is absent.
    pub facets: BTreeMap<String, String>,
    /// The note lies outside the region the writer guessed. A note with no value on a guessed facet is not
    /// outside.
    pub outside_region: bool,
}

/// How many candidates carry one facet value, and that value's home folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatePlace {
    /// The facet.
    pub facet: String,
    /// The value.
    pub value: String,
    /// The home folder of the value inside the corpus, as the profile's home template gives it.
    pub home: Option<String>,
    /// How many candidates carry the value.
    pub candidates: usize,
}

/// Parts that share a home: a hint to write them together or apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocateGroup {
    /// Part numbers, starting at 1.
    pub parts: Vec<usize>,
    /// The shared home folder inside the corpus.
    pub home: Option<String>,
}

impl Session {
    /// Answers a locate question over the space, after checking the graph index against the files.
    ///
    /// A search index that cannot answer at all is [`SearchError::NotReady`] with the state it reported (the
    /// caller then answers "partial, no candidates" in its own words); an index that answers partially is an
    /// `Ok` whose [`LocateReply::status`] is not `ready`. A wrong question (a region facet the profile does not
    /// declare) is [`SearchError::Invalid`]; a failure of the machinery is [`SearchError::Failed`].
    pub fn locate(&self, request: &LocateRequest) -> Result<LocateReply, SearchError> {
        self.search()?;
        let mut region = IndexMap::new();
        for (facet, values) in &request.region {
            region.insert(facet.clone(), values.clone());
        }
        let asked = Request {
            parts: request.parts.clone(),
            region,
            top: request.top,
            explain: true,
        };
        let reply = self.index.locate(&asked).map_err(SearchError::Failed)?;
        if let Some(error) = reply.get("error") {
            return Err(match self.reply_error("locate", error, &reply) {
                not_ready @ SearchError::NotReady { .. } => not_ready,
                _ => SearchError::Invalid(
                    error
                        .as_str()
                        .map_or_else(|| error.to_string(), str::to_owned),
                ),
            });
        }
        Ok(LocateReply {
            status: self.status(),
            parts: list(&reply["parts"]).map(part).collect(),
            groups: reply
                .get("group")
                .and_then(Value::as_array)
                .map(|groups| groups.iter().map(group).collect()),
        })
    }

    /// Measures locate over a gold set (YAML: `cases:` with `id`, `text`, `expect`, optional `exclude`, `section`
    /// and `region`) and returns the report: `cases`, `owned`, `recall@3`, `recall@10`, `section`, `results` and
    /// `misses`.
    ///
    /// `path_prefix` is what the gold set's paths carry in front of the corpus path (`docs/` for a gold set
    /// written in repository paths over a corpus rooted at `docs`; empty for none): it is stripped from the gold
    /// set's paths before measuring and put back on every path of the report.
    ///
    /// Measure only on a ready index (a partial one measures the text branch alone); the call does not check that
    /// for you beyond what the index refuses itself, which is [`SearchError::NotReady`]. A gold set that does not
    /// read is [`SearchError::Invalid`].
    pub fn locate_eval(&self, gold: &str, path_prefix: &str) -> Result<Value, SearchError> {
        self.search()?;
        let strip = |path: &str| path.strip_prefix(path_prefix).unwrap_or(path).to_owned();
        let cases: Vec<Case> = parse_gold(gold)
            .map_err(SearchError::Invalid)?
            .into_iter()
            .map(|mut case| {
                case.expect = case.expect.iter().map(|p| strip(p)).collect();
                case.exclude = case.exclude.iter().map(|p| strip(p)).collect();
                case.sections = case
                    .sections
                    .into_iter()
                    .map(|(path, section)| (strip(&path), section))
                    .collect();
                case
            })
            .collect();
        let mut report =
            self.index
                .locate_eval(&cases)
                .map_err(|failure| match failure.get("error") {
                    Some(error) if failure.get("state").is_some() => {
                        self.reply_error("the locate measurement", error, &failure)
                    }
                    Some(error) => SearchError::Invalid(
                        error
                            .as_str()
                            .map_or_else(|| error.to_string(), str::to_owned),
                    ),
                    None => SearchError::Failed(failure.to_string()),
                })?;
        let prefix = |value: &mut Value| {
            if let Some(path) = value.as_str() {
                *value = Value::String(format!("{path_prefix}{path}"));
            }
        };
        for line in report["results"].as_array_mut().into_iter().flatten() {
            for path in line["top"].as_array_mut().into_iter().flatten() {
                prefix(path);
            }
        }
        for miss in report["misses"].as_array_mut().into_iter().flatten() {
            for top in miss["top"].as_array_mut().into_iter().flatten() {
                prefix(&mut top["path"]);
            }
        }
        Ok(report)
    }
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn count(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}

fn part(value: &Value) -> LocatedPart {
    LocatedPart {
        candidates: list(&value["candidates"]).map(candidate).collect(),
        places: list(&value["places"])
            .map(|place| LocatePlace {
                facet: text(&place["facet"]),
                value: text(&place["value"]),
                home: place["home"].as_str().map(str::to_owned),
                candidates: count(&place["candidates"]),
            })
            .collect(),
    }
}

fn candidate(value: &Value) -> LocateCandidate {
    LocateCandidate {
        rank: count(&value["rank"]),
        path: text(&value["path"]),
        title: text(&value["title"]),
        section: list(&value["section"])
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        excerpt: value["excerpt"].as_str().map(str::to_owned),
        facets: value["facets"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(facet, placed)| {
                placed["value"]
                    .as_str()
                    .map(|v| (facet.clone(), v.to_owned()))
            })
            .collect(),
        outside_region: value["region"].as_str() == Some("outside-region"),
    }
}

fn group(value: &Value) -> LocateGroup {
    LocateGroup {
        parts: list(&value["parts"])
            .filter_map(Value::as_u64)
            .map(|n| n as usize)
            .collect(),
        home: value["home"].as_str().map(str::to_owned),
    }
}
