//! Which `fgos.start.context` record belongs to a session's first model call, and what that gives the
//! first-turn record: composed bytes, a match kind and a persona. Pure: facts in, a verdict out.
//!
//! Rules, in order (the match kind names the rule that decided):
//! 1. `ref`: the session runs in assignment `A` and a start record carries ref `start:A`; the earliest one.
//! 2. `session`: the session is outside any run directory and a hand-opened start record's subject is its id; the
//!    earliest one.
//! 3. `nearest`: the session runs in an assignment with a persona and no record matched by ref; the nearest head
//!    start record of that persona at or up to 60 s before the launch, unless a second candidate lies within 5 s of
//!    it.
//! 4. `none`: nothing is attributed. Absent means unknown, never zero.

use crate::record::types::Record;
use serde_json::Value;

/// Ref kind a head's start record uses to name its launch (the run's assignment id).
pub const START_REF_KIND: &str = "start";
const NEAREST_WINDOW_MS: i64 = 60_000;
const AMBIGUITY_MS: i64 = 5_000;
const BYTES_MEASURE: &str = "fgos.start.context.bytes";
const FACTS_ATTR: &str = "fgos.start.context.facts";

/// What a start record says, parsed once from the store's record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartFacts {
    pub subject_id: String,
    pub refs: Vec<(String, String)>,
    pub ts_ms: i64,
    pub session_type: Option<String>,
    pub persona: Option<String>,
    pub bytes: u64,
}

impl StartFacts {
    /// None when the record has no timestamp or no composed byte count.
    pub fn from_record(record: &Record) -> Option<Self> {
        let ts_ms = fgos_host_runtime::civil_time::parse_rfc3339_millis(&record.ts)?;
        let bytes = record.measures.get(BYTES_MEASURE)?.as_u64()?;
        let facts: Value = match record.attrs.get(FACTS_ATTR) {
            Some(crate::record::types::AttrValue::Str(text)) => {
                serde_json::from_str(text).unwrap_or(Value::Null)
            }
            _ => Value::Null,
        };
        let fact = |key: &str| facts.get(key).and_then(Value::as_str).map(str::to_owned);
        Some(Self {
            subject_id: record.subject.id.clone(),
            refs: record
                .refs
                .iter()
                .map(|r| (r.kind.clone(), r.id.clone()))
                .collect(),
            ts_ms,
            session_type: fact("sessionType"),
            persona: fact("persona"),
            bytes,
        })
    }
}

/// The session whose first call is being attributed.
#[derive(Debug, Clone, Copy)]
pub struct SessionFacts<'a> {
    pub session_id: &'a str,
    /// Set for a transcript kept in a run directory.
    pub assignment_id: Option<&'a str>,
    /// The run's persona, when its envelope names one.
    pub run_persona: Option<&'a str>,
    pub launched_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    Ref,
    Session,
    Nearest,
    None,
}

impl MatchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchKind::Ref => "ref",
            MatchKind::Session => "session",
            MatchKind::Nearest => "nearest",
            MatchKind::None => "none",
        }
    }
}

/// The start record that belongs to the session, and by which rule.
pub fn choose<'a>(
    session: &SessionFacts<'_>,
    starts: &'a [StartFacts],
) -> (MatchKind, Option<&'a StartFacts>) {
    let earliest = |hits: Vec<&'a StartFacts>| hits.into_iter().min_by_key(|s| s.ts_ms);
    if let Some(assignment) = session.assignment_id {
        let by_ref = earliest(
            starts
                .iter()
                .filter(|s| {
                    s.refs
                        .iter()
                        .any(|(kind, id)| kind == START_REF_KIND && id == assignment)
                })
                .collect(),
        );
        if let Some(found) = by_ref {
            return (MatchKind::Ref, Some(found));
        }
        return match nearest(session, starts) {
            Some(found) => (MatchKind::Nearest, Some(found)),
            None => (MatchKind::None, None),
        };
    }
    match earliest(
        starts
            .iter()
            .filter(|s| {
                s.subject_id == session.session_id
                    && s.session_type.as_deref() == Some("hand-opened")
            })
            .collect(),
    ) {
        Some(found) => (MatchKind::Session, Some(found)),
        None => (MatchKind::None, None),
    }
}

fn nearest<'a>(session: &SessionFacts<'_>, starts: &'a [StartFacts]) -> Option<&'a StartFacts> {
    let (persona, launched) = (session.run_persona?, session.launched_ms?);
    let mut candidates: Vec<&StartFacts> = starts
        .iter()
        .filter(|s| {
            s.session_type.as_deref() == Some("head")
                && s.persona.as_deref() == Some(persona)
                && s.ts_ms <= launched
                && launched - s.ts_ms <= NEAREST_WINDOW_MS
        })
        .collect();
    candidates.sort_by_key(|s| std::cmp::Reverse(s.ts_ms));
    let first = *candidates.first()?;
    match candidates.get(1) {
        Some(second) if first.ts_ms - second.ts_ms <= AMBIGUITY_MS => None,
        _ => Some(first),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(subject: &str, ts_ms: i64, kind: &str, persona: &str, bytes: u64) -> StartFacts {
        StartFacts {
            subject_id: subject.to_owned(),
            refs: Vec::new(),
            ts_ms,
            session_type: Some(kind.to_owned()),
            persona: Some(persona.to_owned()),
            bytes,
        }
    }

    fn run<'a>(assignment: &'a str, persona: Option<&'a str>, launched: i64) -> SessionFacts<'a> {
        SessionFacts {
            session_id: "sess",
            assignment_id: Some(assignment),
            run_persona: persona,
            launched_ms: Some(launched),
        }
    }

    fn plain(id: &str) -> SessionFacts<'_> {
        SessionFacts {
            session_id: id,
            assignment_id: None,
            run_persona: None,
            launched_ms: None,
        }
    }

    #[test]
    fn a_start_ref_naming_the_assignment_wins_and_the_earliest_of_them_is_taken() {
        let mut late = start("x", 9_000, "head", "planner", 2);
        late.refs = vec![("start".into(), "head-planner-a-1".into())];
        let mut early = start("y", 1_000, "head", "planner", 1);
        early.refs = vec![("start".into(), "head-planner-a-1".into())];
        let near = start("z", 99_000, "head", "planner", 3);
        let starts = [late, near, early];
        let (kind, found) = choose(&run("head-planner-a-1", Some("planner"), 100_000), &starts);
        assert_eq!((kind, found.map(|s| s.bytes)), (MatchKind::Ref, Some(1)));
    }

    #[test]
    fn a_session_outside_a_run_takes_the_earliest_hand_opened_record_of_its_id() {
        let starts = [
            start("sess", 5_000, "hand-opened", "secretary", 20),
            start("sess", 1_000, "hand-opened", "secretary", 10),
            start("other", 0, "hand-opened", "secretary", 99),
            start("sess", 0, "head", "planner", 98),
        ];
        let (kind, found) = choose(&plain("sess"), &starts);
        assert_eq!(
            (kind, found.map(|s| s.bytes)),
            (MatchKind::Session, Some(10))
        );
    }

    #[test]
    fn the_nearest_head_start_of_the_persona_within_sixty_seconds_before_launch_matches() {
        let starts = [
            start("a", 40_000, "head", "planner", 1),
            start("b", 100_000, "head", "planner", 2),
            start("c", 110_000, "head", "planner", 5),
            start("d", 99_000, "head", "lead", 3),
        ];
        let session = run("head-planner-q-1", Some("planner"), 160_000);
        // The 40 s record is 120 s before (out); of the two inside, the 110 s record is the nearest.
        let (kind, found) = choose(&session, &starts);
        assert_eq!(
            (kind, found.map(|s| s.bytes)),
            (MatchKind::Nearest, Some(5))
        );

        let edge = [start("a", 100_000, "head", "planner", 7)];
        assert_eq!(choose(&session, &edge).0, MatchKind::Nearest);
        let out = [start("a", 99_000, "head", "planner", 7)];
        assert_eq!(choose(&session, &out), (MatchKind::None, None));
    }

    #[test]
    fn a_second_candidate_within_five_seconds_of_the_nearest_leaves_the_start_unmatched() {
        let session = run("head-planner-q-1", Some("planner"), 100_000);
        let close = [
            start("a", 90_000, "head", "planner", 1),
            start("b", 86_000, "head", "planner", 2),
        ];
        assert_eq!(choose(&session, &close), (MatchKind::None, None));
        let apart = [
            start("a", 90_000, "head", "planner", 1),
            start("b", 84_000, "head", "planner", 2),
        ];
        assert_eq!(choose(&session, &apart).0, MatchKind::Nearest);
    }

    #[test]
    fn a_start_after_the_launch_and_a_run_without_persona_are_not_matched() {
        let after = [start("a", 100_001, "head", "planner", 1)];
        assert_eq!(
            choose(&run("h", Some("planner"), 100_000), &after),
            (MatchKind::None, None)
        );
        let before = [start("a", 99_000, "head", "planner", 1)];
        assert_eq!(
            choose(&run("w", None, 100_000), &before),
            (MatchKind::None, None)
        );
        assert_eq!(MatchKind::None.as_str(), "none");
    }
}
