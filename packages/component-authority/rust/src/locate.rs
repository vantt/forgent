//! `locate`: rank the model's components, decision kinds, contracts and doors against a sentence.
//!
//! Both sides are lowercased and Vietnamese diacritics are folded, then tokenised. Ranking, best first: the
//! whole sentence equals a canonical id (`EXACT_CANONICAL_BASE`), the whole sentence equals an alias
//! (`EXACT_ALIAS_BASE`), a canonical phrase inside the sentence, an alias phrase inside the sentence, then
//! token overlap with the meaning sentence. Ties break by kind, then id. Meaning search beyond this waits for the documentation search door.

use crate::model::{component_layering_values, Model, Severity};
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
    DecisionKind,
    Contract,
    Door,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchedOn {
    Canonical,
    Alias,
    Meaning,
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
    rows.extend(model.decision_kinds.iter().map(|row| Row {
        kind: MatchKind::DecisionKind,
        id: &row.id,
        canonical: &row.canonical,
        aliases: &row.aliases,
        meaning: &row.meaning,
        severity: None,
        layerings: BTreeMap::new(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Component, Coverage, Layers};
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
            decision_kinds: vec![],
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
        m.doors.push(crate::model::Door {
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

    #[test]
    fn a_sentence_with_no_shared_subject_matches_nothing() {
        let m = model(vec![component("a", "alpha", &[], "the quick brown fox")]);
        assert!(locate(&m, "zebra").is_empty());
    }

    #[test]
    fn a_component_match_carries_its_four_layerings_with_domain_scope_from_paths() {
        use crate::model::{Layering, LayeringValue};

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
        m.doors.push(crate::model::Door {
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
        m.doors.push(crate::model::Door {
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
