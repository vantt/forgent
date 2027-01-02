//! The owning proof of the documentation check's rules: the code reproduces the answers `scripts/doc-health.mjs`
//! gave (`contracts/doc-checks-vectors.v1.json`), reader by reader and scene by scene, and keeps the behaviours the
//! host adds (a project without governance gets the links rule alone; a finding already in the base version of a
//! file is reported as old). The corpus answer is replayed through the binary in `apps/fgos/tests/doc_check.rs`.

use fgos_documentation::doc_checks::markdown::{
    clickable, header_block, list_anchors, local_destination, related_links,
};
use fgos_documentation::doc_checks::{
    check_documents, check_scoped, rule_claims, Classification, DocTree, Finding, Outside,
    Placement, GOVERNANCE,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn vectors() -> Value {
    serde_json::from_str(include_str!("../../contracts/doc-checks-vectors.v1.json"))
        .expect("the vectors are JSON")
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("an array")
        .iter()
        .map(|v| v.as_str().expect("a string").to_owned())
        .collect()
}

#[test]
fn the_readers_give_the_links_headers_destinations_anchors_and_claims_the_script_gave() {
    let vectors = vectors();
    let readers = &vectors["readers"];
    for case in readers["links"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let got: Vec<(String, usize)> = clickable(text)
            .into_iter()
            .map(|l| (l.target, line_of(text, l.target_start)))
            .collect();
        let want: Vec<(String, usize)> = case["links"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                (
                    l["target"].as_str().unwrap().to_owned(),
                    l["line"].as_u64().unwrap() as usize,
                )
            })
            .collect();
        assert_eq!(got, want, "links of {text:?}");
    }
    for case in readers["related"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let got: Vec<(String, usize)> = related_links(text)
            .into_iter()
            .map(|l| (l.target, line_of(text, l.target_start)))
            .collect();
        let want: Vec<(String, usize)> = case["links"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                (
                    l["target"].as_str().unwrap().to_owned(),
                    l["line"].as_u64().unwrap() as usize,
                )
            })
            .collect();
        assert_eq!(got, want, "related links of {text:?}");
        assert_eq!(
            header_block(text),
            case["header"].as_str(),
            "header block of {text:?}"
        );
    }
    for case in readers["destinations"].as_array().unwrap() {
        let (file, target) = (
            case["file"].as_str().unwrap(),
            case["target"].as_str().unwrap(),
        );
        let got = match local_destination(file, target) {
            Err(_) => Value::String("invalid".into()),
            Ok(None) => Value::Null,
            Ok(Some(d)) => serde_json::json!({ "path": d.path, "fragment": d.fragment }),
        };
        assert_eq!(got, case["result"], "destination of {target:?} in {file}");
    }
    for case in readers["anchors"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let got: Vec<(String, String)> = list_anchors(text)
            .into_iter()
            .map(|a| (a.anchor, a.github_slug))
            .collect();
        let want: Vec<(String, String)> = case["anchors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| {
                (
                    a["anchor"].as_str().unwrap().to_owned(),
                    a["githubSlug"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(got, want, "anchors of {text:?}");
    }
    for case in readers["claims"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let got: Vec<(String, String, usize)> = rule_claims(text)
            .into_iter()
            .map(|c| (c.id, c.title, c.line))
            .collect();
        let want: Vec<(String, String, usize)> = case["claims"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    c["id"].as_str().unwrap().to_owned(),
                    c["title"].as_str().unwrap().to_owned(),
                    c["line"].as_u64().unwrap() as usize,
                )
            })
            .collect();
        assert_eq!(got, want, "claims of {text:?}");
    }
}

/// A source held in memory: the files, and every directory they imply.
struct Memory {
    files: BTreeMap<String, String>,
}

impl Memory {
    fn new(files: impl IntoIterator<Item = (String, String)>) -> Self {
        Self {
            files: files.into_iter().collect(),
        }
    }
}

impl DocTree for Memory {
    fn files(&self) -> Vec<String> {
        self.files
            .keys()
            .filter(|f| f.ends_with(".md"))
            .cloned()
            .collect()
    }
    fn exists(&self, path: &str) -> bool {
        let dir = format!("{}/", path.trim_end_matches('/'));
        self.files.contains_key(path) || self.files.keys().any(|f| f.starts_with(&dir))
    }
    fn read(&self, path: &str) -> Result<String, String> {
        if let Some(text) = self.files.get(path) {
            return Ok(text.clone());
        }
        if self.exists(path) {
            return Ok(String::new());
        }
        Err(format!("read a path that is not there: {path}"))
    }
}

/// The world outside the documents, as one scene declares it.
struct Scene {
    classify: BTreeMap<String, Classification>,
    default: Classification,
    commits: Vec<String>,
    verbs: BTreeSet<String>,
    placement: Vec<Placement>,
    classify_calls: Vec<Vec<String>>,
}

fn classification(value: &Value) -> Classification {
    Classification {
        kind: value["kind"].as_str().unwrap().to_owned(),
        canonical: value["canonical"].as_bool().unwrap(),
        metadata_exempt: value["metadataExempt"].as_bool().unwrap(),
    }
}

impl Outside for Scene {
    fn classify(&mut self, files: &[String]) -> Result<BTreeMap<String, Classification>, String> {
        self.classify_calls.push(files.to_vec());
        Ok(files
            .iter()
            .map(|f| {
                (
                    f.clone(),
                    self.classify.get(f).unwrap_or(&self.default).clone(),
                )
            })
            .collect())
    }
    fn is_commit(&mut self, token: &str) -> Result<bool, String> {
        Ok(self.commits.iter().any(|c| c == token))
    }
    fn placement(&mut self, _paths: &[String]) -> Result<Vec<Placement>, String> {
        Ok(self.placement.clone())
    }
    fn verbs(&mut self) -> Result<BTreeSet<String>, String> {
        Ok(self.verbs.clone())
    }
}

fn sorted(findings: &[Finding]) -> Vec<(String, usize, String, String)> {
    let mut rows: Vec<_> = findings
        .iter()
        .map(|f| (f.path.clone(), f.line, f.kind.clone(), f.message.clone()))
        .collect();
    rows.sort();
    rows
}

fn expected(rows: &Value) -> Vec<(String, usize, String, String)> {
    let mut rows: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["path"].as_str().unwrap().to_owned(),
                r["line"].as_u64().unwrap() as usize,
                r["type"].as_str().unwrap().to_owned(),
                r["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn scene_of(case: &Value) -> (Memory, Scene, Option<Vec<String>>) {
    let mut files: BTreeMap<String, String> = case["files"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect();
    // The recording gave every scene the same minimal governance document.
    files.insert(GOVERNANCE.to_owned(), governance_text());
    let scene = Scene {
        classify: case["classify"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), classification(v)))
            .collect(),
        default: classification(&case["defaultClass"]),
        commits: strings(&case["commits"]),
        verbs: strings(&case["verbs"]).into_iter().collect(),
        placement: case["placement"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| Placement {
                path: p["path"].as_str().unwrap().to_owned(),
                code: p["code"].as_str().unwrap().to_owned(),
                message: p["message"].as_str().unwrap().to_owned(),
                block: p["posture"].as_str() == Some("block"),
            })
            .collect(),
        classify_calls: Vec::new(),
    };
    let paths = case["paths"].as_array().map(|_| strings(&case["paths"]));
    (Memory::new(files), scene, paths)
}

/// The governance document of the recording: the baseline fields, one per line, in a fenced block.
fn governance_text() -> String {
    let fields = vectors()["baseline"]
        .as_array()
        .map(|a| strings(&Value::Array(a.clone())))
        .expect("the vectors carry the baseline");
    format!(
        "# Governance\n\nRequired baseline:\n\n```txt\n{}\n```\n",
        fields
            .iter()
            .map(|f| format!("{f}:"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

#[test]
fn every_rule_over_a_scene_gives_the_findings_warnings_and_counts_the_script_gave() {
    let vectors = vectors();
    for case in vectors["scenes"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (tree, mut scene, paths) = scene_of(case);
        let report = check_documents(&tree, paths.as_deref(), &mut scene)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["expect"];
        assert_eq!(
            sorted(&report.findings),
            expected(&want["findings"]),
            "findings of {name}"
        );
        assert_eq!(
            sorted(&report.warnings),
            expected(&want["warnings"]),
            "warnings of {name}"
        );
        let counts = &want["counts"];
        assert_eq!(
            report.counts.files as u64, counts["files"],
            "files of {name}"
        );
        assert_eq!(
            report.counts.links as u64, counts["links"],
            "links of {name}"
        );
        assert_eq!(
            report.counts.metadata_exempt as u64, counts["metadataExempt"],
            "exempt of {name}"
        );
        assert_eq!(
            report.counts.findings as u64, counts["findings"],
            "count of {name}"
        );
        assert!(
            scene.classify_calls.len() <= 1,
            "{name}: one classify call for the whole check"
        );
    }
}

fn tree(files: &[(&str, &str)]) -> Memory {
    Memory::new(
        files
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned())),
    )
}

fn exempt_scene() -> Scene {
    Scene {
        classify: BTreeMap::new(),
        default: Classification {
            kind: "spec".into(),
            canonical: true,
            metadata_exempt: true,
        },
        commits: Vec::new(),
        verbs: BTreeSet::new(),
        placement: Vec::new(),
        classify_calls: Vec::new(),
    }
}

#[test]
fn a_project_without_governance_gets_the_links_rule_alone() {
    let project = tree(&[
        ("docs/guide.md", "# Guide\n\n[ok](other.md) [broken](missing.md) `src/gone.rs` `fgos nonsense`\n**RUL1 (x)** here\n"),
        ("docs/other.md", "# Other\n\n**RUL1 (x)** again\n"),
    ]);
    let mut outside = exempt_scene();
    let report = check_documents(&project, None, &mut outside).unwrap();
    let rows: Vec<_> = report
        .findings
        .iter()
        .map(|f| (f.path.as_str(), f.kind.as_str()))
        .collect();
    assert_eq!(rows, [("docs/guide.md", "unresolved-link")]);
    assert!(
        outside.classify_calls.is_empty(),
        "no classification is asked of a project that is not fgOS"
    );
}

#[test]
fn a_finding_already_in_the_base_version_of_a_file_is_old_and_does_not_refuse() {
    let broken = "# A\n\n[old break](gone.md)\n";
    let base = tree(&[("docs/guide.md", broken)]);
    let now = tree(&[(
        "docs/guide.md",
        "# A\n\n[old break](gone.md)\n\nA new paragraph.\n[new break](also-gone.md)\n",
    )]);
    let mut outside = exempt_scene();
    let paths = ["docs/guide.md".to_owned()];
    let report = check_scoped(&now, &base, &paths, &mut outside).unwrap();
    assert_eq!(
        report
            .findings
            .iter()
            .map(|f| f.target.clone().unwrap())
            .collect::<Vec<_>>(),
        ["also-gone.md"]
    );
    assert_eq!(
        report
            .old
            .iter()
            .map(|f| f.target.clone().unwrap())
            .collect::<Vec<_>>(),
        ["gone.md"]
    );
    assert_eq!((report.counts.findings, report.counts.old), (1, 1));
}

#[test]
fn a_link_the_change_broke_by_removing_its_target_is_new_even_though_the_text_did_not_change() {
    let base = tree(&[
        ("docs/guide.md", "# A\n\n[fine](other.md)\n"),
        ("docs/other.md", "# O\n"),
    ]);
    let now = tree(&[("docs/guide.md", "# A\n\n[fine](other.md)\n")]);
    let mut outside = exempt_scene();
    let paths = ["docs/guide.md".to_owned()];
    let report = check_scoped(&now, &base, &paths, &mut outside).unwrap();
    assert_eq!(report.findings.len(), 1);
    assert!(report.old.is_empty());
}
