//! The transcript citation source: one record per needle and citing transcript with its first matching line, one
//! zero record per needle nothing cites, no transcript text in any record, and a byte cap that stops the scan with one
//! health note. The Claude config directories are handed in, so no test touches process-wide environment.

use fgos_observe::contract::{RecordSource, Window};
use fgos_observe::record::store::HEALTH_KIND;
use fgos_observe::record::types::{AttrValue, Record};
use fgos_observe::sources::claude_transcripts::encode_project_dir;
use fgos_observe::sources::transcript_citations::{TranscriptCitationSource, CITATION_KIND};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const PRIVATE: &str = "PRIVATE-PHRASE";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/transcript-citations")
}

struct Project {
    base: PathBuf,
    root: PathBuf,
    claude: PathBuf,
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

/// A project with the fixture rules, and its Claude directory with the fixture transcripts and memory; `newer.jsonl`
/// is the newest file, so a capped scan reads it first.
fn project(tag: &str) -> Project {
    let base = std::env::temp_dir().join(format!("fgos-citations-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("project");
    let rules = root.join(".fgos/instructions/effective");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::copy(fixtures().join("rules.json"), rules.join("rules.json")).unwrap();
    let root = fgos_git::plain_path(&root.canonicalize().unwrap());
    let claude = base.join("claude");
    let dir = claude.join("projects").join(encode_project_dir(&root));
    std::fs::create_dir_all(dir.join("memory")).unwrap();
    for entry in std::fs::read_dir(fixtures().join("memory")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, dir.join("memory").join(path.file_name().unwrap())).unwrap();
    }
    let now = SystemTime::now();
    for (name, age) in [
        ("newer.jsonl", 60),
        ("older.jsonl", 3600),
        ("older.context-sidecar.jsonl", 3600),
    ] {
        let to = dir.join(name);
        std::fs::copy(fixtures().join("transcripts").join(name), &to).unwrap();
        let file = std::fs::File::options().write(true).open(&to).unwrap();
        file.set_modified(now - Duration::from_secs(age)).unwrap();
    }
    Project { base, root, claude }
}

/// A second Claude config directory beside the project's first, as a login store is: the project's transcript
/// directory there holds one transcript citing `cited-rule` and its memory directory one memory of its own.
fn second_store(p: &Project) -> PathBuf {
    let from = fixtures().join("second-store");
    let claude = p.base.join("login-store");
    let dir = claude.join("projects").join(encode_project_dir(&p.root));
    for part in ["memory", "transcripts"] {
        let to = if part == "memory" {
            dir.join("memory")
        } else {
            dir.clone()
        };
        std::fs::create_dir_all(&to).unwrap();
        for entry in std::fs::read_dir(from.join(part)).unwrap() {
            let path = entry.unwrap().path();
            std::fs::copy(&path, to.join(path.file_name().unwrap())).unwrap();
        }
    }
    claude
}

fn records(p: &Project, cap: u64) -> Vec<Record> {
    TranscriptCitationSource::new(vec![p.claude.clone()], Box::new(move |_| Ok(cap)))
        .records(&p.root, &Window::default())
        .unwrap()
}

fn needle<'a>(records: &'a [Record], text: &str) -> Vec<&'a Record> {
    records
        .iter()
        .filter(|r| r.kind == CITATION_KIND && r.subject.id == text)
        .collect()
}

fn count(record: &Record) -> u64 {
    record.measures["fgos.citation.count"].as_u64().unwrap()
}

#[test]
fn a_cited_rule_answers_one_record_naming_its_transcript_and_first_matching_line() {
    let p = project("cited");
    let all = records(&p, u64::MAX);
    let cited = needle(&all, "cited-rule");
    assert_eq!(cited.len(), 1, "one record per needle and transcript");
    let r = cited[0];
    assert_eq!(r.subject.kind, "rule");
    assert_eq!(
        r.attrs["fgos.citation.needle_kind"],
        AttrValue::Str("rule".to_owned())
    );
    assert_eq!(r.attrs["fgos.citation.line"], AttrValue::Int(2));
    let AttrValue::Str(path) = &r.attrs["fgos.citation.transcript"] else {
        panic!("transcript is a path");
    };
    assert!(path.ends_with("newer.jsonl"), "{path}");
    assert_eq!(count(r), 2, "both matching lines are counted");
    assert_eq!(r.ts, "2026-11-17T09:02:00.000Z", "the newest citing line");
    let memory = needle(&all, "cited-memory");
    assert_eq!(memory.len(), 1);
    assert_eq!(memory[0].subject.kind, "memory");
    assert_eq!(memory[0].attrs["fgos.citation.line"], AttrValue::Int(3));
    assert!(
        all.iter().all(|r| r.kind != HEALTH_KIND),
        "an uncapped scan leaves no note"
    );
}

#[test]
fn an_uncited_rule_or_memory_answers_one_zero_record() {
    let p = project("zero");
    let all = records(&p, u64::MAX);
    for (text, kind) in [("idle-rule", "rule"), ("idle-memory", "memory")] {
        let found = needle(&all, text);
        assert_eq!(found.len(), 1, "{text}: zero is a row, not an absence");
        assert_eq!(found[0].subject.kind, kind);
        assert_eq!(count(found[0]), 0, "{text}");
        assert!(!found[0].attrs.contains_key("fgos.citation.transcript"));
    }
}

#[test]
fn no_record_carries_transcript_text() {
    let p = project("text");
    let all = records(&p, u64::MAX);
    let known = [
        "fgos.citation.needle",
        "fgos.citation.needle_kind",
        "fgos.citation.transcript",
        "fgos.citation.line",
    ];
    for r in &all {
        let json = serde_json::to_string(r).unwrap();
        assert!(!json.contains(PRIVATE), "transcript text leaked: {json}");
        assert!(
            !json.contains("opening line"),
            "transcript text leaked: {json}"
        );
        assert!(r.detail.is_none());
        assert!(
            r.attrs.keys().all(|k| known.contains(&k.as_str())),
            "{json}"
        );
    }
}

#[test]
fn the_byte_cap_stops_the_scan_and_leaves_one_health_note() {
    let p = project("cap");
    let first_line = std::fs::read_to_string(fixtures().join("transcripts/newer.jsonl"))
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .len() as u64
        + 1;
    let all = records(&p, first_line);
    let notes: Vec<&Record> = all.iter().filter(|r| r.kind == HEALTH_KIND).collect();
    assert_eq!(notes.len(), 1, "one note when the cap cut the scan");
    let AttrValue::Str(message) = &notes[0].attrs["fgos.observe.health.last_error"] else {
        panic!("the note names the cut");
    };
    assert!(
        message.starts_with("transcript-scan-cut: ")
            && message.contains("coach.transcriptScanMaxBytes"),
        "{message}"
    );
    assert_eq!(
        count(needle(&all, "cited-rule")[0]),
        0,
        "lines past the cap are not read"
    );
    assert_eq!(
        count(needle(&all, "late-rule")[0]),
        0,
        "files past the cap are not read"
    );
}

#[test]
fn a_scan_that_reaches_no_transcript_says_its_zero_counts_are_not_evidence() {
    let p = project("blind");
    let all = TranscriptCitationSource::new(Vec::new(), Box::new(|_| Ok(u64::MAX)))
        .records(&p.root, &Window::default())
        .unwrap();
    assert_eq!(count(needle(&all, "cited-rule")[0]), 0);
    assert!(
        needle(&all, "cited-memory").is_empty(),
        "no memory needle without the Claude directory"
    );
    let notes: Vec<&Record> = all.iter().filter(|r| r.kind == HEALTH_KIND).collect();
    assert_eq!(notes.len(), 1);
    let AttrValue::Str(message) = &notes[0].attrs["fgos.observe.health.last_error"] else {
        panic!("the note names the empty scan");
    };
    assert!(message.starts_with("transcript-scan-empty: "), "{message}");
}

#[test]
fn every_config_directory_handed_in_is_scanned_for_transcripts_and_memory() {
    let p = project("stores");
    let login = second_store(&p);
    let all = TranscriptCitationSource::new(
        vec![p.claude.clone(), login.clone(), p.claude.clone()],
        Box::new(|_| Ok(u64::MAX)),
    )
    .records(&p.root, &Window::default())
    .unwrap();
    let cited = needle(&all, "cited-rule");
    let mut found: Vec<(String, u64)> = cited
        .iter()
        .map(|r| {
            let AttrValue::Str(path) = &r.attrs["fgos.citation.transcript"] else {
                panic!("transcript is a path");
            };
            (
                path.rsplit(['/', '\\']).next().unwrap().to_owned(),
                count(r),
            )
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        [("login.jsonl".to_owned(), 1), ("newer.jsonl".to_owned(), 2)],
        "one record per citing transcript in either store, a store named twice read once"
    );
    let login_memory = needle(&all, "login-memory");
    assert_eq!(
        login_memory.len(),
        1,
        "the second store's memory is a needle"
    );
    assert_eq!(count(login_memory[0]), 1);
    assert_eq!(
        needle(&all, "cited-memory").len(),
        1,
        "the first store's memory too"
    );
    assert!(all.iter().all(|r| r.kind != HEALTH_KIND));
}
