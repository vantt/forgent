//! The locate use case: check the question, open the locator, keep the ten best, and beside them list where the
//! corpus files hold each literal term of the draft.

use std::collections::HashMap;

use crate::knowledge::resolve::registered_unit;
use crate::knowledge::view::View;
use crate::port::{
    Answer, Freshness, IndexKind, LocateError, Locator, MentionScanner, Part, Query, Registration,
    CANDIDATES_MAX, PARTS_MAX, TERMS_MAX, TERM_MIN_CHARS,
};

/// Says of every candidate and mention section whether the knowledge registry holds its page, judging each path
/// once. A registry that could not be read leaves every mark `Unknown` and puts the reason in `action`. Rank and
/// selection stay as they are.
pub fn mark_registration(answer: &mut Answer, registry: Result<&View, &str>) {
    let view = match registry {
        Ok(view) => view,
        Err(why) => {
            add_note(
                answer,
                format!("the knowledge registry could not be read: {why}"),
            );
            return;
        }
    };
    let mut judged: HashMap<String, Registration> = HashMap::new();
    let mut judge = |path: &str| {
        *judged.entry(path.to_owned()).or_insert_with(|| {
            if registered_unit(view, path).is_some() {
                Registration::Registered
            } else {
                Registration::Unregistered
            }
        })
    };
    for part in &mut answer.parts {
        for candidate in &mut part.candidates {
            candidate.registration = judge(&candidate.path);
        }
        for at in part.mentions.iter_mut().flat_map(|m| &mut m.sections) {
            at.registration = judge(&at.path);
        }
    }
}

/// Answers `query`. The question is checked before anything opens. Opening the locator is what makes sure an index
/// worker runs (the search space starts one when none holds the index); a worker that fails to start leaves the
/// answer partial and names the failure in `action`. A locator that cannot open or fails still answers, partial and
/// without candidates. The mention scan reads the files on disk after the locator answers, so it runs whatever
/// state the index is in; a failed scan leaves `mentions` empty and says so in `action`, never failing the call.
pub fn locate<L: Locator>(
    open: impl FnOnce() -> Result<L, LocateError>,
    scanner: &dyn MentionScanner,
    query: &Query,
) -> Result<Answer, LocateError> {
    let parts: Vec<String> = query
        .parts
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    if parts.is_empty() {
        return Err(LocateError::Invalid(
            "locate needs at least one non-empty draft part".into(),
        ));
    }
    if parts.len() > PARTS_MAX {
        return Err(LocateError::Invalid(format!(
            "locate takes at most {PARTS_MAX} draft parts, got {}",
            parts.len()
        )));
    }
    let query = Query {
        parts,
        ..query.clone()
    };
    let mut start_failure = None;
    let mut freshness = Freshness::default();
    let located = open().and_then(|locator| {
        start_failure = locator.worker_failure();
        let answer = locator.locate(&query);
        freshness = locator.freshness();
        answer
    });
    let mut answer = match located {
        Ok(answer) => answer,
        Err(LocateError::Failed(e)) => {
            let mut answer = Answer {
                partial: true,
                state: IndexKind::Broken,
                action: None,
                parts: Vec::new(),
                group: None,
                index_updated_ms: None,
                stale_documents: None,
            };
            add_note(&mut answer, format!("the locator failed: {e}"));
            answer
        }
        Err(invalid) => return Err(invalid),
    };
    answer.index_updated_ms = freshness.updated_ms;
    answer.stale_documents = freshness.stale_documents;
    for part in &mut answer.parts {
        part.candidates.truncate(CANDIDATES_MAX);
    }
    match attach_mentions(&mut answer, &query, scanner) {
        Ok(()) => {
            let no_candidates = answer.parts.iter().all(|p| p.candidates.is_empty());
            let any_mention = answer.parts.iter().any(|p| !p.mentions.is_empty());
            if answer.partial && no_candidates && any_mention {
                add_note(
                    &mut answer,
                    "the index is partial, so missed-by-search counts every mention".into(),
                );
            }
        }
        Err(e) => add_note(&mut answer, format!("the mention scan failed: {e}")),
    }
    if let Some(e) = start_failure {
        add_note(&mut answer, format!("the index worker did not start: {e}"));
    }
    Ok(answer)
}

fn add_note(answer: &mut Answer, note: String) {
    answer.action = Some(match answer.action.take() {
        Some(a) => format!("{a} ({note})"),
        None => note,
    });
}

/// The spans of `text` between matching backtick runs, trimmed, at least `TERM_MIN_CHARS` long, in order of first
/// appearance and without repeats. A span opens at a run of `n` backticks and closes at the next run of exactly `n`.
fn backticked(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let run_at = |from: usize| chars[from..].iter().take_while(|c| **c == '`').count();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '`' {
            i += 1;
            continue;
        }
        let open = run_at(i);
        let start = i + open;
        let mut j = start;
        let mut close = None;
        while j < chars.len() {
            if chars[j] == '`' {
                let n = run_at(j);
                if n == open {
                    close = Some(j);
                    break;
                }
                j += n;
            } else {
                j += 1;
            }
        }
        match close {
            Some(end) => {
                let span: String = chars[start..end].iter().collect();
                let span = span.trim();
                if span.chars().count() >= TERM_MIN_CHARS && !out.iter().any(|t| t == span) {
                    out.push(span.to_owned());
                }
                i = end + open;
            }
            None => i = start,
        }
    }
    out
}

/// The terms of one part: each `exact` string, then its backticked spans not already present (so the cap never drops
/// the writer's explicit terms); the number cut at
/// `TERMS_MAX` is returned beside them.
fn terms(part: &str, exact: &[String]) -> (Vec<String>, usize) {
    let mut all: Vec<String> = Vec::new();
    for e in exact {
        if !e.trim().is_empty() && !all.contains(e) {
            all.push(e.clone());
        }
    }
    for span in backticked(part) {
        if !all.contains(&span) {
            all.push(span);
        }
    }
    let dropped = all.len().saturating_sub(TERMS_MAX);
    all.truncate(TERMS_MAX);
    (all, dropped)
}

/// Scans the corpus once for every part's terms, then gives each part its own mentions with `missed_by_search` set on
/// each section whose document is not among that part's candidates.
fn attach_mentions(
    answer: &mut Answer,
    query: &Query,
    scanner: &dyn MentionScanner,
) -> Result<(), LocateError> {
    let per_part: Vec<(Vec<String>, usize)> =
        query.parts.iter().map(|p| terms(p, &query.exact)).collect();
    let mut union: Vec<String> = Vec::new();
    for term in per_part.iter().flat_map(|(t, _)| t) {
        if !union.contains(term) {
            union.push(term.clone());
        }
    }
    if union.is_empty() {
        return Ok(());
    }
    // A partial answer may carry no parts; the mentions still need one per draft part.
    answer.parts.resize_with(query.parts.len(), Part::default);
    for (part, (_, dropped)) in answer.parts.iter_mut().zip(&per_part) {
        part.dropped_terms = *dropped;
    }
    let found = scanner.scan(&union)?;
    for (part, (part_terms, _)) in answer.parts.iter_mut().zip(&per_part) {
        part.mentions = part_terms
            .iter()
            .filter_map(|term| found.iter().find(|m| &m.term == term))
            .cloned()
            .map(|mut m| {
                for at in &mut m.sections {
                    at.missed_by_search = !part.candidates.iter().any(|c| c.path == at.path);
                }
                m
            })
            .collect();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::{Candidate, IndexKind, IndexState, Mention, MentionAt};
    use std::cell::Cell;
    use std::collections::BTreeMap;

    struct FakeLocator {
        kind: IndexKind,
        candidates: usize,
        /// Why the worker did not start when this locator opened.
        worker_failure: Option<&'static str>,
    }

    impl Locator for FakeLocator {
        fn locate(&self, query: &Query) -> Result<Answer, LocateError> {
            let candidate = |rank| Candidate {
                rank,
                path: format!("docs/{rank}.md"),
                title: String::new(),
                section: Vec::new(),
                excerpt: None,
                axes: BTreeMap::new(),
                outside_region: false,
                registration: Registration::Unknown,
            };
            Ok(Answer {
                partial: self.kind != IndexKind::Ready,
                state: self.kind,
                action: None,
                parts: query
                    .parts
                    .iter()
                    .map(|_| Part {
                        candidates: (1..=self.candidates).map(candidate).collect(),
                        ..Part::default()
                    })
                    .collect(),
                group: None,
                index_updated_ms: None,
                stale_documents: None,
            })
        }
        fn state(&self) -> IndexState {
            IndexState {
                kind: self.kind,
                action: String::new(),
            }
        }
        fn worker_failure(&self) -> Option<String> {
            self.worker_failure.map(str::to_owned)
        }
    }

    fn query(parts: &[&str]) -> Query {
        Query {
            parts: parts.iter().map(|p| (*p).to_owned()).collect(),
            ..Query::default()
        }
    }

    /// The answer, and whether the locator was opened.
    fn run(
        worker_failure: Option<&'static str>,
        kind: IndexKind,
        candidates: usize,
        parts: &[&str],
    ) -> (Result<Answer, LocateError>, bool) {
        let opened = Cell::new(false);
        let answer = locate(
            || {
                opened.set(true);
                Ok(FakeLocator {
                    kind,
                    candidates,
                    worker_failure,
                })
            },
            &NoScan,
            &query(parts),
        );
        (answer, opened.get())
    }

    /// A scanner that finds nothing anywhere.
    struct NoScan;

    impl MentionScanner for NoScan {
        fn scan(&self, terms: &[String]) -> Result<Vec<Mention>, LocateError> {
            Ok(terms.iter().map(|t| mention(t, &[])).collect())
        }
    }

    /// A scanner that finds every term in the given documents.
    struct FoundIn(Vec<&'static str>);

    impl MentionScanner for FoundIn {
        fn scan(&self, terms: &[String]) -> Result<Vec<Mention>, LocateError> {
            Ok(terms.iter().map(|t| mention(t, &self.0)).collect())
        }
    }

    struct BrokenScan;

    impl MentionScanner for BrokenScan {
        fn scan(&self, _: &[String]) -> Result<Vec<Mention>, LocateError> {
            Err(LocateError::Failed("disk gone".into()))
        }
    }

    fn mention(term: &str, paths: &[&str]) -> Mention {
        Mention {
            term: term.to_owned(),
            total: paths.len(),
            truncated: false,
            sections: paths
                .iter()
                .map(|p| MentionAt {
                    path: (*p).to_owned(),
                    section: Vec::new(),
                    line: 1,
                    missed_by_search: false,
                    registration: Registration::Unknown,
                })
                .collect(),
        }
    }

    fn locate_with(
        scanner: &dyn MentionScanner,
        kind: IndexKind,
        candidates: usize,
        query: &Query,
    ) -> Answer {
        locate(
            || {
                Ok(FakeLocator {
                    kind,
                    candidates,
                    worker_failure: None,
                })
            },
            scanner,
            query,
        )
        .unwrap()
    }

    #[test]
    fn terms_are_the_exact_strings_then_the_backticked_spans_deduplicated_and_cut_at_sixteen() {
        let (t, dropped) = terms(
            "`fgos land` and ``a ` b`` and `ab` and ` fgos land ` and `x y z`",
            &["x y z".into(), "A.B (c)".into(), "  ".into()],
        );
        assert_eq!(t, vec!["x y z", "A.B (c)", "fgos land", "a ` b"]);
        assert_eq!(dropped, 0);
        let many: String = (0..20).map(|i| format!("`term{i:02}` ")).collect();
        let (t, dropped) = terms(&many, &["kept".into()]);
        assert_eq!((t.len(), dropped), (TERMS_MAX, 5));
        assert_eq!((t[0].as_str(), t[1].as_str()), ("kept", "term00"));
    }

    #[test]
    fn a_mention_in_a_document_the_search_did_not_return_is_marked_missed_by_search() {
        let q = query(&["the `fgos land` verb"]);
        let answer = locate_with(
            &FoundIn(vec!["docs/1.md", "docs/elsewhere.md"]),
            IndexKind::Ready,
            2,
            &q,
        );
        let sections = &answer.parts[0].mentions[0].sections;
        assert!(!sections[0].missed_by_search, "docs/1.md is a candidate");
        assert!(sections[1].missed_by_search);
        assert_eq!(answer.parts[0].candidates.len(), 2, "candidates unchanged");
    }

    #[test]
    fn mentions_are_listed_for_a_partial_answer_with_no_parts_and_for_exact_terms_alone() {
        let q = Query {
            parts: vec!["no names here".into(), "none either".into()],
            exact: vec!["a literal; term".into()],
            ..Query::default()
        };
        let answer = locate_with(&FoundIn(vec!["docs/x.md"]), IndexKind::Starting, 0, &q);
        assert!(answer.partial);
        assert_eq!(answer.parts.len(), 2);
        for part in &answer.parts {
            assert_eq!(part.mentions[0].term, "a literal; term");
            assert!(part.mentions[0].sections[0].missed_by_search);
        }
    }

    #[test]
    fn a_draft_with_no_terms_scans_nothing_and_adds_no_parts() {
        let answer = locate_with(
            &BrokenScan,
            IndexKind::Starting,
            0,
            &query(&["plain prose"]),
        );
        assert!(answer.parts.is_empty() || answer.parts[0].mentions.is_empty());
        assert_eq!(answer.action, None, "a scan that never ran cannot fail");
    }

    struct FailingLocator;

    impl Locator for FailingLocator {
        fn locate(&self, _: &Query) -> Result<Answer, LocateError> {
            Err(LocateError::Failed("index down".into()))
        }
        fn state(&self) -> IndexState {
            IndexState {
                kind: IndexKind::Broken,
                action: String::new(),
            }
        }
        fn worker_failure(&self) -> Option<String> {
            None
        }
    }

    #[test]
    fn a_locator_that_fails_or_cannot_open_still_answers_with_the_scan_mentions_and_names_the_failure(
    ) {
        let q = query(&["a `term` here"]);
        let found = FoundIn(vec!["docs/x.md"]);
        let failed = locate(|| Ok(FailingLocator), &found, &q).unwrap();
        let unopened = locate(
            || Err::<FailingLocator, _>(LocateError::Failed("no space".into())),
            &found,
            &q,
        )
        .unwrap();
        for (answer, why) in [(failed, "index down"), (unopened, "no space")] {
            assert!(answer.partial);
            assert_eq!(answer.state, IndexKind::Broken);
            assert!(answer.parts[0].candidates.is_empty());
            assert_eq!(answer.parts[0].mentions[0].term, "term");
            assert!(answer
                .action
                .unwrap()
                .contains(&format!("the locator failed: {why}")));
        }
    }

    #[test]
    fn a_failed_scan_leaves_mentions_empty_and_names_the_failure_in_action() {
        let answer = locate_with(&BrokenScan, IndexKind::Ready, 1, &query(&["a `term` here"]));
        assert!(answer.parts[0].mentions.is_empty());
        assert!(answer
            .action
            .unwrap()
            .contains("mention scan failed: disk gone"));
    }

    #[test]
    fn a_worker_that_fails_to_start_leaves_a_partial_answer_that_names_the_failure() {
        let (answer, _) = run(Some("no fork"), IndexKind::Starting, 0, &["a draft"]);
        let answer = answer.unwrap();
        assert!(answer.partial);
        assert!(answer.action.unwrap().contains("did not start: no fork"));
        let (started, _) = run(None, IndexKind::Starting, 0, &["a draft"]);
        assert_eq!(started.unwrap().action, None);
    }

    /// A registry with one live doc at `docs/1.md`, known also as `docs/old.md`, and two live docs that both
    /// claim `docs/2.md`.
    fn registry() -> View {
        let doc = |id: &str, path: &str, aliases: &[&str]| {
            serde_json::json!({
                "docId": id, "topicId": "t1", "role": id, "currentPath": path, "framework": "diataxis",
                "mode": "explanation", "docLifecycle": "provisional", "aliases": aliases,
                "sourceCaptureIds": [], "createdAt": "t0", "updatedAt": "t0",
            })
        };
        View {
            topics: serde_json::from_value(serde_json::json!({
                "t1": {"topicId": "t1", "purposeSlug": "s", "purposeTitle": "s", "status": "active",
                       "entities": [], "createdAt": "t0", "updatedAt": "t0"},
            }))
            .unwrap(),
            docs: serde_json::from_value(serde_json::json!({
                "d1": doc("d1", "docs/1.md", &["docs/old.md"]),
                "d2": doc("d2", "docs/2.md", &[]),
                "d3": doc("d3", "docs/2.md", &[]),
            }))
            .unwrap(),
            ..View::default()
        }
    }

    #[test]
    fn each_candidate_and_mention_says_whether_the_registry_holds_its_page_and_order_is_unchanged()
    {
        let mut answer = locate_with(
            &FoundIn(vec!["docs/1.md", "docs/old.md", "docs/out.md"]),
            IndexKind::Ready,
            3,
            &query(&["a `term` here"]),
        );
        let before = answer.clone();
        mark_registration(&mut answer, Ok(&registry()));
        use Registration::{Registered, Unregistered};
        let candidates: Vec<_> = answer.parts[0]
            .candidates
            .iter()
            .map(|c| (c.path.as_str(), c.rank, c.registration))
            .collect();
        assert_eq!(
            candidates,
            [
                ("docs/1.md", 1, Registered),
                ("docs/2.md", 2, Unregistered),
                ("docs/3.md", 3, Unregistered),
            ],
            "a current path, an ambiguous path and a page outside the registry"
        );
        let mentions: Vec<_> = answer.parts[0].mentions[0]
            .sections
            .iter()
            .map(|at| (at.path.as_str(), at.registration))
            .collect();
        assert_eq!(
            mentions,
            [
                ("docs/1.md", Registered),
                ("docs/old.md", Unregistered),
                ("docs/out.md", Unregistered),
            ],
            "an alias is not a registered page"
        );
        assert_eq!(answer.action, before.action);
    }

    #[test]
    fn a_registry_that_cannot_be_read_leaves_every_mark_unknown_and_names_the_reason_in_action() {
        let mut answer = locate_with(
            &FoundIn(vec!["docs/1.md"]),
            IndexKind::Ready,
            2,
            &query(&["a `term` here"]),
        );
        mark_registration(&mut answer, Err("older store"));
        assert!(answer.parts[0]
            .candidates
            .iter()
            .all(|c| c.registration == Registration::Unknown));
        assert_eq!(
            answer.parts[0].mentions[0].sections[0].registration,
            Registration::Unknown
        );
        assert!(!answer.partial, "the answer is otherwise full");
        assert!(answer
            .action
            .unwrap()
            .contains("registry could not be read: older store"));
    }

    #[test]
    fn a_question_needs_one_to_eight_non_empty_parts_and_keeps_ten_candidates_each() {
        let (empty, opened) = run(None, IndexKind::Ready, 14, &[" ", ""]);
        assert!(matches!(empty, Err(LocateError::Invalid(_))));
        assert!(!opened, "a refused question opens nothing");
        assert!(matches!(
            run(None, IndexKind::Ready, 14, &["x"; 9]).0,
            Err(LocateError::Invalid(_))
        ));
        let (answer, opened) = run(None, IndexKind::Ready, 14, &["one", "  ", "two"]);
        assert!(opened);
        let answer = answer.unwrap();
        assert_eq!(answer.parts.len(), 2);
        assert!(answer
            .parts
            .iter()
            .all(|p| p.candidates.len() == CANDIDATES_MAX));
    }
}
