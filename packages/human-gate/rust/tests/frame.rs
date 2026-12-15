//! Frame coverage: what a grant allows. A change inside the approved frame is covered; a write outside it, a
//! capability it lacks or a higher risk class is not; a digest-bound subject is covered only by the same digest.

use fgos_human_gate::frame::{coverage, path_in, Coverage, Frame, RiskClass};
use fgos_human_gate::subject::{Subject, SubjectKind};

fn subject(kind: SubjectKind, writes: &[&str], deletes: &[&str], capabilities: &[&str]) -> Subject {
    let mut subject = Subject::new(kind, "work:w-1");
    subject.facts.writes = writes.iter().map(|s| (*s).to_owned()).collect();
    subject.facts.deletes = deletes.iter().map(|s| (*s).to_owned()).collect();
    subject.facts.capabilities = capabilities.iter().map(|s| (*s).to_owned()).collect();
    subject
}

fn frame(paths: &[&str], capabilities: &[&str], risk_class: RiskClass) -> Frame {
    Frame {
        paths: paths.iter().map(|s| (*s).to_owned()).collect(),
        capabilities: capabilities.iter().map(|s| (*s).to_owned()).collect(),
        risk_class,
        budget: None,
        digest: None,
    }
}

/// Writes, deletes, capabilities, the subject's risk class, and the coverage expected.
type Row<'a> = (
    &'a [&'a str],
    &'a [&'a str],
    &'a [&'a str],
    RiskClass,
    Coverage,
);

#[test]
fn a_subject_inside_its_frame_is_covered_and_one_outside_it_is_not() {
    let granted = frame(
        &["packages/human-gate/**", "docs/a.md"],
        &["net"],
        RiskClass::Medium,
    );
    let rows: &[Row] = &[
        (
            &["packages/human-gate/rust/src/ops.rs"],
            &[],
            &[],
            RiskClass::Low,
            Coverage::Covered,
        ),
        (
            &["docs/a.md"],
            &["packages/human-gate/x"],
            &["net"],
            RiskClass::Medium,
            Coverage::Covered,
        ),
        (&[], &[], &[], RiskClass::Low, Coverage::Covered),
        // A write outside the frame.
        (
            &["packages/questions/rust/src/lib.rs"],
            &[],
            &[],
            RiskClass::Low,
            Coverage::Outside,
        ),
        // A deletion outside the frame.
        (
            &["docs/a.md"],
            &["docs/b.md"],
            &[],
            RiskClass::Low,
            Coverage::Outside,
        ),
        // A capability the frame lacks.
        (
            &["docs/a.md"],
            &[],
            &["push"],
            RiskClass::Low,
            Coverage::Outside,
        ),
        // A higher risk class.
        (&["docs/a.md"], &[], &[], RiskClass::High, Coverage::Outside),
    ];
    for (writes, deletes, capabilities, risk, expected) in rows {
        let s = subject(SubjectKind::Plan, writes, deletes, capabilities);
        assert_eq!(
            coverage(&granted, &s, *risk),
            *expected,
            "writes {writes:?} deletes {deletes:?} capabilities {capabilities:?} risk {risk:?}"
        );
    }
}

#[test]
fn the_frame_of_a_subject_covers_that_subject() {
    let s = subject(
        SubjectKind::Context,
        &["a/b.rs", "c/**"],
        &["a/b.rs"],
        &["net"],
    );
    let own = Frame::of(&s, RiskClass::Medium);
    assert_eq!(own.paths, vec!["a/b.rs".to_owned(), "c/**".to_owned()]);
    assert_eq!(coverage(&own, &s, RiskClass::Medium), Coverage::Covered);
    assert_eq!(coverage(&own, &s, RiskClass::High), Coverage::Outside);
}

#[test]
fn a_merge_is_covered_only_by_the_same_digest() {
    let mut merge = subject(SubjectKind::Merge, &["docs/a.md"], &[], &[]);
    merge.digest = Some("patch-1".into());
    let mut granted = frame(&["**"], &[], RiskClass::High);
    // Paths alone never cover a merge.
    assert_eq!(coverage(&granted, &merge, RiskClass::Low), Coverage::Stale);
    granted.digest = Some("patch-0".into());
    assert_eq!(coverage(&granted, &merge, RiskClass::Low), Coverage::Stale);
    granted.digest = Some("patch-1".into());
    assert_eq!(
        coverage(&granted, &merge, RiskClass::High),
        Coverage::Covered
    );
}

#[test]
fn a_frame_glob_matches_as_a_write_scope_does() {
    let globs = |g: &[&str]| g.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert!(path_in("src/a/b.mjs", &globs(&["src/**"])));
    assert!(path_in("src/a/b.mjs", &globs(&["src/a"])));
    assert!(path_in("src/a/b.mjs", &globs(&["src/*/b.mjs"])));
    assert!(!path_in("src/ab/c.mjs", &globs(&["src/a"])));
    assert!(path_in(".fgos/config.yaml", &globs(&[".fgos/config.yaml"])));
    assert!(
        !path_in(".fgos/config.yaml", &globs(&["**"])),
        ".fgos/** never matches by wildcard"
    );
    // A malformed glob matches nothing, so it never widens a grant.
    assert!(!path_in("etc/passwd", &globs(&["/etc/**"])));
}
