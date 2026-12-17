//! `locate`: rank the model's components, contracts and doors against a sentence.
//!
//! Both sides are lowercased and Vietnamese diacritics are folded, then tokenised. Ranking, best first: the
//! whole sentence equals a canonical id (`EXACT_CANONICAL_BASE`), the whole sentence equals an alias
//! (`EXACT_ALIAS_BASE`), a canonical phrase inside the sentence, an alias phrase inside the sentence, then
//! token overlap with the meaning sentence. Ties break by kind, then id.
//!
//! That is the text rank. A caller that also searched the component rows by meaning hands the ids it found, best
//! first, to `rank_components_by_meaning`, which reorders the component rows of the text rank and leaves every
//! contract and door row where it is. This crate does not search by meaning itself and links no search engine.

use crate::authority::model::{component_layering_values, Model, Severity};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const EXACT_CANONICAL_BASE: u32 = 4_000;
const EXACT_ALIAS_BASE: u32 = 3_500;
const CANONICAL_BASE: u32 = 3_000;
const ALIAS_BASE: u32 = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchKind {
    Component,
    Contract,
    Door,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchedOn {
    Canonical,
    Alias,
    /// Words of the sentence are words of the row's meaning sentence.
    Meaning,
    /// No word of the sentence matched the row: a search by meaning found it (`rank_components_by_meaning`). Its
    /// score is 0.
    Semantic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub kind: MatchKind,
    pub id: String,
    pub canonical: String,
    pub matched_on: MatchedOn,
    pub score: u32,
    /// The door row's severity; absent for every other kind of match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<Severity>,
    /// The component's layering values (including derived `domain-scope`); absent for non-component matches.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layerings: BTreeMap<String, String>,
}

/// Lowercases and folds Vietnamese diacritics (`đ` to `d`, combining marks dropped).
pub fn fold(text: &str) -> String {
    const GROUPS: &[(char, &str)] = &[
        ('a', "àáảãạăằắẳẵặâầấẩẫậ"),
        ('e', "èéẻẽẹêềếểễệ"),
        ('i', "ìíỉĩị"),
        ('o', "òóỏõọôồốổỗộơờớởỡợ"),
        ('u', "ùúủũụưừứửữự"),
        ('y', "ỳýỷỹỵ"),
        ('d', "đ"),
    ];
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| {
            GROUPS
                .iter()
                .find(|(_, set)| set.contains(c))
                .map_or(c, |(base, _)| *base)
        })
        .collect()
}

fn tokens(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Words that carry no subject: a sentence is not matched on them alone.
fn is_filler(word: &str) -> bool {
    word.len() < 3
        || matches!(
            word,
            "the"
                | "and"
                | "for"
                | "with"
                | "that"
                | "this"
                | "from"
                | "into"
                | "are"
                | "its"
                | "how"
        )
}

fn contains_phrase(sentence: &[String], phrase: &[String]) -> bool {
    !phrase.is_empty()
        && sentence.len() >= phrase.len()
        && sentence
            .windows(phrase.len())
            .any(|window| window == phrase)
}

struct Row<'a> {
    kind: MatchKind,
    id: &'a str,
    canonical: &'a str,
    aliases: &'a [String],
    meaning: &'a str,
    severity: Option<Severity>,
    layerings: BTreeMap<String, String>,
}

fn score(sentence: &[String], row: &Row<'_>) -> Option<(MatchedOn, u32)> {
    let canonical = tokens(row.canonical);
    if !canonical.is_empty() && sentence == canonical.as_slice() {
        return Some((
            MatchedOn::Canonical,
            EXACT_CANONICAL_BASE + canonical.len() as u32,
        ));
    }
    let exact_alias = row
        .aliases
        .iter()
        .map(|alias| tokens(alias))
        .filter(|alias| !alias.is_empty() && sentence == alias.as_slice())
        .map(|alias| alias.len() as u32)
        .max();
    if let Some(words) = exact_alias {
        return Some((MatchedOn::Alias, EXACT_ALIAS_BASE + words));
    }
    if contains_phrase(sentence, &canonical) {
        return Some((
            MatchedOn::Canonical,
            CANONICAL_BASE + canonical.len() as u32,
        ));
    }
    let alias_hit = row
        .aliases
        .iter()
        .map(|alias| tokens(alias))
        .filter(|alias| contains_phrase(sentence, alias))
        .map(|alias| alias.len() as u32)
        .max();
    if let Some(words) = alias_hit {
        return Some((MatchedOn::Alias, ALIAS_BASE + words));
    }
    let meaning: BTreeSet<String> = tokens(row.meaning)
        .into_iter()
        .filter(|word| !is_filler(word))
        .collect();
    let overlap = sentence
        .iter()
        .filter(|word| !is_filler(word))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|word| meaning.contains(*word))
        .count() as u32;
    (overlap > 0).then_some((MatchedOn::Meaning, overlap))
}

/// Every model row that matches `sentence`, best first.
pub fn locate(model: &Model, sentence: &str) -> Vec<Match> {
    let words = tokens(sentence);
    let mut rows: Vec<Row<'_>> = Vec::new();
    rows.extend(model.components.iter().map(|row| Row {
        kind: MatchKind::Component,
        id: &row.id,
        canonical: &row.canonical,
        aliases: &row.aliases,
        meaning: &row.meaning,
        severity: None,
        layerings: component_layering_values(&model.layers, row),
    }));
    rows.extend(model.contracts.iter().map(|row| Row {
        kind: MatchKind::Contract,
        id: &row.id,
        canonical: &row.canonical,
        aliases: &row.aliases,
        meaning: &row.meaning,
        severity: None,
        layerings: BTreeMap::new(),
    }));
    rows.extend(model.doors.iter().map(|row| Row {
        kind: MatchKind::Door,
        id: &row.slug,
        canonical: &row.job,
        aliases: &[],
        meaning: row.reason.as_deref().unwrap_or(""),
        severity: Some(row.severity),
        layerings: BTreeMap::new(),
    }));
    let mut found: Vec<Match> = rows
        .iter()
        .filter_map(|row| {
            score(&words, row).map(|(matched_on, score)| Match {
                kind: row.kind,
                id: row.id.to_owned(),
                canonical: row.canonical.to_owned(),
                matched_on,
                score,
                severity: row.severity,
                layerings: row.layerings.clone(),
            })
        })
        .collect();
    found.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.kind.cmp(&b.kind))
            .then(a.id.cmp(&b.id))
    });
    found
}

/// The text rank `text` (the answer of [`locate`]) with its component rows reordered by a search by meaning.
///
/// `by_meaning` holds the ids of the components that search found, best first; an id the model does not hold and
/// a repeated id are skipped. The rule:
///
/// - A contract or door row keeps its place in the list, exactly: only the places `text` gave to components are
///   refilled, so nothing a caller found among contracts and doors moves.
/// - Those places are filled, in order, with: the components the sentence names (matched on the canonical id or
///   an alias), in text order; then the components of `by_meaning`, in its order; then the remaining components
///   of `text`, in text order. So a component found both ways ranks above one found by text alone, and a named
///   component is never pushed down by a guess about meaning.
/// - A component of `by_meaning` that `text` does not hold is added (`MatchedOn::Semantic`, score 0). Components
///   that no place is left for follow the whole list.
///
/// An empty `by_meaning` returns `text` unchanged.
pub fn rank_components_by_meaning(
    model: &Model,
    text: Vec<Match>,
    by_meaning: &[String],
) -> Vec<Match> {
    let is_component = |row: &Match| row.kind == MatchKind::Component;
    let named = |row: &Match| matches!(row.matched_on, MatchedOn::Canonical | MatchedOn::Alias);
    let mut from_text: BTreeMap<String, Match> = BTreeMap::new();
    let mut text_order: Vec<String> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    for row in text.iter().filter(|row| is_component(row)) {
        text_order.push(row.id.clone());
        if named(row) {
            order.push(row.id.clone());
        }
        from_text.insert(row.id.clone(), row.clone());
    }
    let mut placed: BTreeSet<String> = order.iter().cloned().collect();
    for id in by_meaning {
        if placed.contains(id) {
            continue;
        }
        if !from_text.contains_key(id) {
            let Some(row) = model.components.iter().find(|row| row.id == *id) else {
                continue;
            };
            from_text.insert(
                id.clone(),
                Match {
                    kind: MatchKind::Component,
                    id: row.id.clone(),
                    canonical: row.canonical.clone(),
                    matched_on: MatchedOn::Semantic,
                    score: 0,
                    severity: None,
                    layerings: component_layering_values(&model.layers, row),
                },
            );
        }
        placed.insert(id.clone());
        order.push(id.clone());
    }
    order.extend(text_order.into_iter().filter(|id| !placed.contains(id)));
    let mut components = order.into_iter().filter_map(|id| from_text.remove(&id));
    let mut merged: Vec<Match> = text
        .into_iter()
        .map(|row| {
            if is_component(&row) {
                components
                    .next()
                    .expect("every component of the text rank is in the order")
            } else {
                row
            }
        })
        .collect();
    merged.extend(components);
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authority::model::{Component, Coverage, Layers};
    use std::collections::BTreeMap;

    fn component(id: &str, canonical: &str, aliases: &[&str], meaning: &str) -> Component {
        let mut layerings = BTreeMap::new();
        layerings.insert("hexagon".into(), "kernel".into());
        layerings.insert("stack".into(), "T0-native".into());
        layerings.insert("orchestration-ring".into(), "none".into());
        Component {
            id: id.into(),
            canonical: canonical.into(),
            aliases: aliases.iter().map(|a| (*a).into()).collect(),
            meaning: meaning.into(),
            summary: "s".into(),
            parent: None,
            paths: vec![],
            exceptions: vec![],
            owns: vec![],
            must_not_own: vec![],
            spec: "s".into(),
            decisions: None,
            status: "live".into(),
            reason: None,
            layerings,
        }
    }

    fn model(components: Vec<Component>) -> Model {
        Model {
            layers: Layers {
                contract: None,
                layerings: vec![],
                domains: vec![],
                coverage: Coverage::default(),
            },
            components,
            contracts: vec![],
            doors: vec![],
        }
    }

    #[test]
    fn a_canonical_hit_beats_an_alias_hit_which_beats_meaning_overlap() {
        let m = model(vec![
            component("m", "other", &[], "writes a file atomically to disk"),
            component("a", "other-two", &["write file"], "unrelated"),
            component("c", "write-file", &[], "unrelated"),
        ]);
        let found = locate(&m, "write file atomically");
        let order: Vec<_> = found
            .iter()
            .map(|f| (f.id.as_str(), f.matched_on))
            .collect();
        assert_eq!(
            order,
            [
                ("c", MatchedOn::Canonical),
                ("a", MatchedOn::Alias),
                ("m", MatchedOn::Meaning)
            ]
        );
    }

    #[test]
    fn vietnamese_diacritics_fold_to_the_same_match() {
        let m = model(vec![component(
            "d",
            "durable-file",
            &["ghi file nguyên tử"],
            "x",
        )]);
        assert_eq!(locate(&m, "GHI FILE NGUYEN TU").first().unwrap().id, "d");
        assert_eq!(fold("Đường nguyên tử"), "duong nguyen tu");
        assert_eq!(fold("nguye\u{302}\u{303}n tu\u{309}"), "nguyen tu");
    }

    #[test]
    fn ties_break_by_kind_then_id() {
        let m = model(vec![
            component("b", "same", &[], "x"),
            component("a", "same", &[], "x"),
        ]);
        let ids: Vec<_> = locate(&m, "same").into_iter().map(|f| f.id).collect();
        assert_eq!(ids, ["a", "b"]);
    }

    #[test]
    fn a_door_match_carries_its_severity_and_other_matches_carry_none() {
        let mut m = model(vec![component("c", "write-file", &[], "x")]);
        m.doors.push(crate::authority::model::Door {
            slug: "write-file-door".into(),
            job: "write file".into(),
            kind: "door".into(),
            severity: Severity::High,
            patterns: vec![],
            names: vec![],
            primitives: vec![],
            allowed: vec![],
            debt: vec![],
            reason: None,
            retired_by: None,
            owner: None,
        });
        let found = locate(&m, "write file");
        let door = found.iter().find(|f| f.kind == MatchKind::Door).unwrap();
        assert_eq!(door.severity, Some(Severity::High));
        let json = serde_json::to_value(&found).unwrap();
        let entries = json.as_array().unwrap();
        let component = entries.iter().find(|e| e["kind"] == "component").unwrap();
        assert!(component.get("severity").is_none());
        let door = entries.iter().find(|e| e["kind"] == "door").unwrap();
        assert_eq!(door["severity"], "high");
    }

    fn door(slug: &str, job: &str, reason: &str) -> crate::authority::model::Door {
        crate::authority::model::Door {
            slug: slug.into(),
            job: job.into(),
            kind: "door".into(),
            severity: Severity::Low,
            patterns: vec![],
            names: vec![],
            primitives: vec![],
            allowed: vec![],
            debt: vec![],
            reason: Some(reason.into()),
            retired_by: None,
            owner: None,
        }
    }

    /// Owns the merge of the text rank with a search by meaning. No other test proves it: `locate`'s tests cover
    /// the text rank alone.
    #[test]
    fn a_search_by_meaning_reorders_component_rows_only_and_contract_and_door_rows_keep_their_places(
    ) {
        let mut m = model(vec![
            component("lock", "holder-lock", &[], "grants a lock to a holder"),
            component("store", "event-store", &[], "keeps the lock journal"),
            component("clock", "clock", &[], "tells the time"),
            component("named", "journal", &[], "unrelated"),
        ]);
        // Two shared words put the first door between the components the text rank finds.
        m.doors
            .push(door("lock-door", "first", "opens the lock journal"));
        m.doors
            .push(door("late-door", "second", "reads the journal"));
        let rows = |found: &[Match]| -> Vec<(MatchKind, String, MatchedOn)> {
            found
                .iter()
                .map(|f| (f.kind, f.id.clone(), f.matched_on))
                .collect()
        };
        let ids = |found: &[Match]| -> Vec<String> { found.iter().map(|f| f.id.clone()).collect() };
        let by =
            |list: &[&str]| -> Vec<String> { list.iter().map(|id| (*id).to_owned()).collect() };

        let text = locate(&m, "lock journal");
        assert_eq!(
            ids(&text),
            ["named", "store", "lock-door", "lock", "late-door"],
            "the text rank: the named component, two shared words, then one"
        );

        // An empty list gives today's order exactly.
        assert_eq!(rank_components_by_meaning(&m, text.clone(), &[]), text);

        // A component found by both ranks above one found by text alone (`lock` over `store`); a component found
        // only by meaning appears (`clock`) and takes a component place; the component no place is left for
        // (`store`) follows the list; an id the model does not hold and a repeated id are skipped.
        let merged =
            rank_components_by_meaning(&m, text.clone(), &by(&["lock", "gone", "clock", "lock"]));
        assert_eq!(
            rows(&merged),
            [
                (
                    MatchKind::Component,
                    "named".to_owned(),
                    MatchedOn::Canonical
                ),
                (MatchKind::Component, "lock".to_owned(), MatchedOn::Meaning),
                (MatchKind::Door, "lock-door".to_owned(), MatchedOn::Meaning),
                (
                    MatchKind::Component,
                    "clock".to_owned(),
                    MatchedOn::Semantic
                ),
                (MatchKind::Door, "late-door".to_owned(), MatchedOn::Meaning),
                (MatchKind::Component, "store".to_owned(), MatchedOn::Meaning),
            ]
        );
        let found_by_meaning = merged.iter().find(|f| f.id == "clock").unwrap();
        assert_eq!(found_by_meaning.score, 0);
        assert_eq!(
            found_by_meaning
                .layerings
                .get("hexagon")
                .map(String::as_str),
            Some("kernel"),
            "a row added from the model carries its layerings like every component row"
        );

        // Contract and door rows keep their places, whatever the search found: the same indexes as in the text
        // rank, the same rows.
        for list in [
            by(&["clock"]),
            by(&["clock", "lock", "store", "named"]),
            by(&["store", "lock"]),
        ] {
            let merged = rank_components_by_meaning(&m, text.clone(), &list);
            for (place, row) in text.iter().enumerate() {
                if row.kind != MatchKind::Component {
                    assert_eq!(&merged[place], row, "{list:?}");
                }
            }
            assert_eq!(
                merged[0].id, "named",
                "the component the sentence names stays first: {list:?}"
            );
        }

        // With no component in the text rank there is no place to refill: the found components follow the list.
        let doors_only = locate(&m, "opens");
        assert_eq!(ids(&doors_only), ["lock-door"]);
        assert_eq!(
            ids(&rank_components_by_meaning(&m, doors_only, &by(&["clock"]))),
            ["lock-door", "clock"]
        );
    }

    #[test]
    fn a_sentence_with_no_shared_subject_matches_nothing() {
        let m = model(vec![component("a", "alpha", &[], "the quick brown fox")]);
        assert!(locate(&m, "zebra").is_empty());
    }

    #[test]
    fn a_component_match_carries_its_four_layerings_with_domain_scope_from_paths() {
        use crate::authority::model::{Layering, LayeringValue};

        let mut core_comp = component("runner", "runner", &[], "runs work");
        core_comp.paths = vec!["src/runner/".into()];
        let mut domain_comp = component("coding-domain", "coding-domain", &[], "coding doctrine");
        domain_comp
            .layerings
            .insert("stack".into(), "T7-domain".into());
        domain_comp
            .layerings
            .insert("hexagon".into(), "domain".into());
        domain_comp.paths = vec!["domains/coding/".into()];

        let mut m = model(vec![core_comp, domain_comp]);
        m.layers.layerings.push(Layering {
            id: "domain-scope".into(),
            aliases: vec![],
            questions: vec!["Core or domain?".into()],
            meaning: "Shared core or private domain.".into(),
            granularity: "path".into(),
            distinct_from: "hexagon".into(),
            values: vec![
                LayeringValue {
                    name: "core".into(),
                    meaning: "shared".into(),
                    aliases: vec![],
                    same_as: vec![],
                    distinct_from: vec![],
                },
                LayeringValue {
                    name: "domain".into(),
                    meaning: "domain".into(),
                    aliases: vec![],
                    same_as: vec![],
                    distinct_from: vec![],
                },
            ],
            rules: vec!["isolation".into()],
            source: "fromPaths".into(),
        });
        m.doors.push(crate::authority::model::Door {
            slug: "run-door".into(),
            job: "runs work".into(),
            kind: "door".into(),
            severity: Severity::Low,
            patterns: vec![],
            names: vec![],
            primitives: vec![],
            allowed: vec![],
            debt: vec![],
            reason: None,
            retired_by: None,
            owner: None,
        });

        let found_core = locate(&m, "runner");
        assert_eq!(
            found_core[0].layerings.get("hexagon").map(String::as_str),
            Some("kernel")
        );
        assert_eq!(
            found_core[0].layerings.get("stack").map(String::as_str),
            Some("T0-native")
        );
        assert_eq!(
            found_core[0]
                .layerings
                .get("orchestration-ring")
                .map(String::as_str),
            Some("none")
        );
        assert_eq!(
            found_core[0]
                .layerings
                .get("domain-scope")
                .map(String::as_str),
            Some("core")
        );

        let found_domain = locate(&m, "coding-domain");
        assert_eq!(
            found_domain[0]
                .layerings
                .get("domain-scope")
                .map(String::as_str),
            Some("domain")
        );

        let door_only = locate(&m, "runs work");
        let door_json = serde_json::to_value(
            door_only
                .iter()
                .find(|f| f.kind == MatchKind::Door)
                .unwrap(),
        )
        .unwrap();
        assert!(door_json.get("layerings").is_none());
    }

    #[test]
    fn a_query_equal_to_an_old_id_alias_ranks_the_successor_first() {
        let mut m = model(vec![component(
            "runner",
            "runner",
            &["work-driver"],
            "drives work",
        )]);
        m.doors.push(crate::authority::model::Door {
            slug: "work-only".into(),
            job: "work".into(),
            kind: "door".into(),
            severity: Severity::Low,
            patterns: vec![],
            names: vec![],
            primitives: vec![],
            allowed: vec![],
            debt: vec![],
            reason: None,
            retired_by: None,
            owner: None,
        });
        let found = locate(&m, "work-driver");
        assert_eq!(found[0].id, "runner");
        assert_eq!(found[0].matched_on, MatchedOn::Alias);
    }
}
