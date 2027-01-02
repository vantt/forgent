//! The outside-text scan and `strip`, from fixtures built here (no repository file is read).

use fgos_distribution::outside_text::{
    file_digest, scan, strip, Ancestors, FsPort, Kind, Port, ProblemKind, Readers, Scan, Span,
    StripError, Tools,
};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone)]
enum Entry {
    File(String),
    Link,
}

/// An in-memory tree; directories exist where a file path runs through them.
#[derive(Default)]
struct Mem(BTreeMap<PathBuf, Entry>);

impl Mem {
    fn file(mut self, path: &str, text: &str) -> Self {
        self.0
            .insert(PathBuf::from(path), Entry::File(text.to_string()));
        self
    }
    fn link(mut self, path: &str) -> Self {
        self.0.insert(PathBuf::from(path), Entry::Link);
        self
    }
}

impl Port for Mem {
    fn kind(&self, path: &Path) -> io::Result<Option<Kind>> {
        Ok(match self.0.get(path) {
            Some(Entry::File(_)) => Some(Kind::File),
            Some(Entry::Link) => Some(Kind::Symlink),
            None if self.0.keys().any(|k| k.starts_with(path)) => Some(Kind::Dir),
            None => None,
        })
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        match self.0.get(path) {
            Some(Entry::File(t)) => Ok(t.clone().into_bytes()),
            _ => Err(io::Error::new(io::ErrorKind::NotFound, "no file")),
        }
    }
    fn list(&self, path: &Path) -> io::Result<Vec<String>> {
        let mut names: Vec<String> = self
            .0
            .keys()
            .filter_map(|k| k.strip_prefix(path).ok())
            .filter_map(|r| r.components().next())
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        names.dedup();
        Ok(names)
    }
}

const ROOT: &str = "/p";

fn run(mem: &Mem, ancestors: &Ancestors) -> Scan {
    scan(
        Path::new(ROOT),
        &Readers::builtin(),
        &Tools::builtin(),
        ancestors,
        mem,
    )
}

fn plain(mem: &Mem) -> Scan {
    run(mem, &Ancestors::default())
}

fn at(path: &str) -> String {
    format!("{ROOT}/{path}")
}

fn gitnexus_block(stats: &str) -> String {
    format!(
        "<!-- gitnexus:start -->\n# GitNexus\n\n{stats}\n\n- keep this\n<!-- gitnexus:end -->\n"
    )
}

const STATS_A: &str = "This project is indexed by GitNexus as **forgent** (100 symbols, 200 relationships, 3 execution flows).";
const STATS_B: &str = "This project is indexed by GitNexus as **forgent** (999 symbols, 1 relationships, 7 execution flows). Re-run.";

const AK_HEADINGS: [(&str, &str); 8] = [
    ("Development Rules", "development-rules"),
    (
        "Project Documentation Management",
        "documentation-management",
    ),
    ("Orchestration Protocol", "orchestration-protocol"),
    ("Primary Workflow", "primary-workflow"),
    ("Process and Resource Management", "process-management"),
    (
        "Review, Audit, and Decision Rules",
        "review-audit-self-decision",
    ),
    ("Skill Domain Routing", "skill-domain-routing"),
    ("Skill Workflow Routing", "skill-workflow-routing"),
];

fn ak_file(title: &str, slash: &str) -> String {
    format!("# {title}\n\nUse {slash}cook here.\n\n```\n# not a heading\n```\n")
}

fn agentkit_block(label: &str, slash: &str) -> String {
    let body: Vec<String> = AK_HEADINGS.iter().map(|(t, _)| ak_file(t, slash)).collect();
    format!(
        "<!-- AGENTKIT-OMP:START:{label} -->\n{}<!-- AGENTKIT-OMP:END:{label} -->\n",
        body.join("\n")
    )
}

fn names(scan: &Scan, tool: &str) -> Vec<String> {
    scan.units
        .iter()
        .filter(|u| u.tool == tool)
        .map(|u| u.name.clone())
        .collect()
}

#[test]
fn the_three_known_tools_are_found_in_one_agents_file() {
    let text = format!(
        "# Project\n\nOwn words.\n\n{}\n{}\n<!-- mdview:START -->\nmdview note\n<!-- mdview:END -->\n",
        gitnexus_block(STATS_A),
        agentkit_block("engineer", "/ak-")
    );
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), &text));
    assert_eq!(names(&scan, "gitnexus"), ["gitnexus"]);
    assert_eq!(names(&scan, "mdview"), ["mdview"]);
    assert_eq!(
        scan.units.iter().filter(|u| u.tool == "agentkit").count(),
        8
    );
    assert!(scan.problems.is_empty(), "{:?}", scan.problems);
    let own = scan
        .project_text
        .iter()
        .find(|t| t.path == "AGENTS.md")
        .unwrap();
    let plain_only = plain(&Mem::default().file(&at("AGENTS.md"), "# Project\n\nOwn words."));
    assert_eq!(
        own.digest, plain_only.project_text[0].digest,
        "unmarked text is the project's own"
    );
}

#[test]
fn an_agentkit_block_is_cut_into_its_eight_files_and_headings_inside_fences_do_not_cut() {
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), &agentkit_block("engineer", "/ak-")));
    let mut got = names(&scan, "agentkit");
    got.sort();
    let mut want: Vec<String> = AK_HEADINGS.iter().map(|(_, n)| n.to_string()).collect();
    want.sort();
    assert_eq!(got, want);
    let first = &scan
        .units
        .iter()
        .find(|u| u.name == "development-rules")
        .unwrap()
        .sources[0];
    assert!(first.span.start >= first.block.start && first.span.end <= first.block.end);
}

#[test]
fn a_gitnexus_stats_line_change_keeps_the_digest_but_not_the_held_bytes() {
    let a = plain(&Mem::default().file(&at("AGENTS.md"), &gitnexus_block(STATS_A)));
    let b = plain(&Mem::default().file(&at("AGENTS.md"), &gitnexus_block(STATS_B)));
    assert_eq!(a.units[0].digest, b.units[0].digest);
    assert_eq!(a.units[0].digest_skipped, [STATS_A]);
    assert!(
        b.units[0].bytes.contains("999 symbols"),
        "held bytes stay whole"
    );
}

#[test]
fn a_block_of_an_unknown_tool_is_held_whole_as_unknown_marker_name() {
    let scan = plain(&Mem::default().file(
        &at("AGENTS.md"),
        "<!-- acme:start -->\nacme rule\n<!-- acme:end -->\n",
    ));
    assert_eq!(scan.units.len(), 1);
    assert_eq!(scan.units[0].tool, "unknown:acme");
    assert_eq!(scan.units[0].name, "acme");
    assert_eq!(scan.units[0].bytes, "acme rule\n");
}

#[test]
fn the_begin_end_form_and_a_label_pair_the_same_way() {
    let scan = plain(&Mem::default().file(
        &at("AGENTS.md"),
        "<!-- BEGIN Zed:wing -->\nz\n<!-- END Zed:wing -->\n",
    ));
    assert_eq!(scan.units[0].tool, "unknown:zed");
    assert_eq!(scan.units[0].name, "wing");
}

#[test]
fn a_double_start_marker_pairs_with_the_nearest_start_and_the_identical_earlier_one_goes_with_the_block(
) {
    let text =
        "head\n<!-- acme:start -->\nlost\n<!-- acme:start -->\nbody\n<!-- acme:end -->\ntail\n";
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), text));
    assert_eq!(scan.units[0].bytes, "body\n");
    assert!(
        scan.problems.is_empty(),
        "an identical duplicate is not a problem: {:?}",
        scan.problems
    );
    let source = &scan.units[0].sources[0];
    assert_eq!(source.duplicate_starts.len(), 1);
    let out = strip(text, &source.file_digest, &source.cut_spans()).unwrap();
    assert!(!out.contains("acme:start"));
    assert!(out.contains("lost") && out.contains("head") && out.contains("tail"));
}

#[test]
fn a_start_with_no_end_stays_in_place_and_is_reported() {
    let text = "<!-- acme:start -->\nnever closed\n";
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), text));
    assert!(scan.units.is_empty());
    assert_eq!(scan.problems.len(), 1);
    assert_eq!(scan.problems[0].kind, ProblemKind::UnpairedStart);
}

#[test]
fn the_same_gitnexus_block_in_claude_and_agents_is_one_unit_with_two_sources() {
    let mem = Mem::default()
        .file(&at("AGENTS.md"), &gitnexus_block(STATS_A))
        .file(&at("CLAUDE.md"), &gitnexus_block(STATS_B));
    let scan = plain(&mem);
    assert_eq!(scan.units.len(), 1);
    let paths: Vec<&str> = scan.units[0]
        .sources
        .iter()
        .map(|s| s.path.as_str())
        .collect();
    assert_eq!(paths, ["AGENTS.md", "CLAUDE.md"]);
}

#[test]
fn the_real_agentkit_marker_with_a_label_is_outside_text_and_fgos_own_markers_are_not() {
    let text = format!(
        "<!-- fgos:instruction-projection:start -->\nmanaged\n<!-- fgos:instruction-projection:end -->\n\n{}",
        agentkit_block("engineer", "/ak-")
    );
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), &text));
    assert!(scan.units.iter().all(|u| u.tool == "agentkit"));
    assert_eq!(scan.units.len(), 8);
    let own_only = plain(&Mem::default().file(
        &at("AGENTS.md"),
        "<!-- fgos:instruction-projection:start -->\nmanaged\n<!-- fgos:instruction-projection:end -->\n",
    ));
    assert!(own_only.units.is_empty() && own_only.problems.is_empty());
}

#[test]
fn a_hostile_or_over_long_name_becomes_a_digest_slug_and_is_reported() {
    let long = "a".repeat(70);
    for raw in ["../../x", long.as_str()] {
        let text = format!("<!-- {raw}:start -->\nx\n<!-- {raw}:end -->\n");
        let scan = plain(&Mem::default().file(&at("AGENTS.md"), &text));
        let unit = &scan.units[0];
        let slug = unit.tool.strip_prefix("unknown:").unwrap();
        assert!(slug.starts_with("x-") && slug.len() == 14, "{slug}");
        assert!(slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
        assert!(scan
            .problems
            .iter()
            .any(|p| p.kind == ProblemKind::SluggedName && p.detail == raw));
    }
}

#[test]
fn a_symlinked_file_or_folder_is_a_problem_and_is_never_read() {
    let mem = Mem::default()
        .link(&at("CLAUDE.md"))
        .file(&at(".claude/rules/real.md"), "real\n")
        .link(&at(".claude/rules/x.md"));
    let scan = plain(&mem);
    let linked: Vec<&str> = scan
        .problems
        .iter()
        .filter(|p| p.kind == ProblemKind::Symlink)
        .map(|p| p.path.as_str())
        .collect();
    assert!(linked.contains(&"CLAUDE.md"), "{linked:?}");
    assert!(linked.contains(&".claude/rules/x.md"), "{linked:?}");
    assert_eq!(names(&scan, "unknown:real"), ["real"]);

    let behind = Mem::default()
        .link(&at(".claude"))
        .file(&at(".claude/rules/y.md"), "y\n");
    let scan = plain(&behind);
    assert!(scan.units.is_empty());
    assert!(scan.problems.iter().any(|p| p.kind == ProblemKind::Symlink));
}

#[test]
fn a_real_symlink_on_disk_is_refused_through_the_file_system_port() {
    let dir =
        fgos_process::test_support::temp_dir().join(format!("fgos-outside-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("secret.md"),
        "<!-- acme:start -->\ns\n<!-- acme:end -->\n",
    )
    .unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.join("secret.md"), dir.join("AGENTS.md")).unwrap();
    #[cfg_attr(not(unix), allow(unused_variables))]
    let scan = scan(
        &dir,
        &Readers::builtin(),
        &Tools::builtin(),
        &Ancestors::default(),
        &FsPort,
    );
    #[cfg(unix)]
    {
        assert!(scan.units.is_empty());
        assert!(scan.problems.iter().any(|p| p.kind == ProblemKind::Symlink));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_block_slice_and_the_rules_file_of_one_agentkit_unit_are_one_unit_with_two_sources() {
    let block_text = agentkit_block("engineer", "/ak-");
    // The folder copy writes /ak: and ends with extra blank lines.
    let file_text = format!("{}\n\n\n", ak_file("Development Rules", "/ak:"));
    let mem = Mem::default()
        .file(&at("AGENTS.md"), &block_text)
        .file(&at(".claude/rules/development-rules.md"), &file_text);
    let scan = plain(&mem);
    let unit = scan
        .units
        .iter()
        .find(|u| u.name == "development-rules")
        .unwrap();
    assert_eq!(unit.sources.len(), 2, "{:?}", unit.sources);
    assert_eq!(scan.units.len(), 8);
}

#[test]
fn a_project_without_rules_folders_scans_clean() {
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), "# only mine\n"));
    assert!(scan.units.is_empty() && scan.problems.is_empty() && scan.unselectable.is_empty());
    let empty = plain(&Mem::default());
    assert!(empty.units.is_empty() && empty.problems.is_empty());
}

#[test]
fn a_file_fgos_rendered_in_a_rules_folder_is_not_outside_text() {
    let mem = Mem::default()
        .file(
            &at(".claude/rules/mine.md"),
            "<!-- Generated by fgOS skill assembly from core/x -->\nbody\n",
        )
        .file(&at(".claude/rules/theirs.md"), "their rule\n");
    let scan = plain(&mem);
    assert_eq!(scan.units.len(), 1);
    assert_eq!(scan.units[0].tool, "unknown:theirs");
}

#[test]
fn outside_text_in_a_folder_above_the_project_is_reported_unselectable_with_its_size() {
    let rules = "<!-- acme:start -->\nabove\n<!-- acme:end -->\n";
    let mem = Mem::default()
        .file("/above/.claude/rules/acme.md", "above rules\n")
        .file("/above/CLAUDE.md", rules)
        .file("/above/AGENTS.md", rules);
    let ancestors = Ancestors {
        folders: vec![PathBuf::from("/above")],
        ..Ancestors::default()
    };
    let scan = run(&mem, &ancestors);
    assert!(scan.units.is_empty(), "above-project text is never a unit");
    let rules_file = scan
        .unselectable
        .iter()
        .find(|u| {
            u.path
                .replace('\\', "/")
                .ends_with("/.claude/rules/acme.md")
        })
        .unwrap();
    assert_eq!(rules_file.bytes, "above rules\n".len() as u64);
    assert_eq!(rules_file.clis, ["claude"]);
    assert_eq!(rules_file.scope, "ancestor");
    let claude = scan
        .unselectable
        .iter()
        .find(|u| u.path.replace('\\', "/").ends_with("/above/CLAUDE.md"))
        .unwrap();
    assert_eq!(claude.units[0].tool, "unknown:acme");
    assert_eq!(claude.clis, ["claude"]);
    let agents = scan
        .unselectable
        .iter()
        .find(|u| u.path.replace('\\', "/").ends_with("/above/AGENTS.md"))
        .unwrap();
    assert_eq!(
        agents.clis,
        ["pi"],
        "pi takes the first file that exists in a folder, AGENTS.md before CLAUDE.md"
    );
}

#[test]
fn a_global_file_is_reported_unselectable_through_the_home_folder() {
    let mem = Mem::default().file(
        "/home/u/.claude/CLAUDE.md",
        "<!-- acme:start -->\nglobal\n<!-- acme:end -->\n",
    );
    let ancestors = Ancestors {
        home: Some(PathBuf::from("/home/u")),
        ..Ancestors::default()
    };
    let scan = run(&mem, &ancestors);
    assert_eq!(scan.unselectable.len(), 1);
    assert_eq!(scan.unselectable[0].scope, "global");
}

#[test]
fn a_file_that_changed_since_the_scan_is_refused_and_nothing_is_cut() {
    let text = format!("{}\n", gitnexus_block(STATS_A));
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), &text));
    let source = &scan.units[0].sources[0];
    let edited = format!("{text}one more line\n");
    let err = strip(&edited, &source.file_digest, &source.cut_spans()).unwrap_err();
    assert!(matches!(err, StripError::FileChanged { .. }));
    let bad = strip(
        &text,
        &source.file_digest,
        &[Span {
            start: 0,
            end: text.len() + 5,
        }],
    )
    .unwrap_err();
    assert!(matches!(bad, StripError::BadSpan(_)));
}

#[test]
fn strip_leaves_one_blank_line_and_the_held_spans_rebuild_the_original() {
    let text = format!(
        "# Mine\n\nfirst\n\n{}\nmiddle\n{}\ntail é\n",
        gitnexus_block(STATS_A),
        agentkit_block("engineer", "/ak-")
    );
    let scan = plain(&Mem::default().file(&at("AGENTS.md"), &text));
    let digest = file_digest(&text);
    let mut spans: Vec<Span> = scan
        .units
        .iter()
        .flat_map(|u| u.sources[0].cut_spans())
        .collect();
    spans.sort();
    spans.dedup();
    let out = strip(&text, &digest, &spans).unwrap();
    assert!(
        out.starts_with("# Mine\n\nfirst\n\n\n\nmiddle\n"),
        "{out:?}"
    );
    assert!(out.ends_with("\n\ntail é\n"), "{out:?}");
    assert!(!out.contains("GitNexus") && !out.contains("AGENTKIT"));

    // Put each held span back over its single blank line: the original comes back byte for byte.
    let mut rebuilt = String::new();
    let (mut from_out, mut from_text) = (0, 0);
    for span in &spans {
        let keep = &text[from_text..span.start];
        rebuilt.push_str(keep);
        from_out += keep.len() + 1;
        rebuilt.push_str(&text[span.start..span.end]);
        from_text = span.end;
    }
    rebuilt.push_str(&out[from_out..]);
    assert_eq!(rebuilt, text);
}

#[test]
fn stripping_a_whole_file_unit_leaves_nothing() {
    let mem = Mem::default().file(&at(".claude/rules/theirs.md"), "their rule\n");
    let scan = plain(&mem);
    let source = &scan.units[0].sources[0];
    assert_eq!(
        strip("their rule\n", &source.file_digest, &source.cut_spans()).unwrap(),
        ""
    );
}

#[test]
fn a_path_that_climbs_out_of_the_root_is_never_read() {
    let readers = Readers::parse(
        r#"{"cli":{"x":{"files":[{"path":"../up/AGENTS.md","kind":"file","scope":"project","walk":"root-only"}]}}}"#,
    )
    .unwrap();
    let mem = Mem::default().file(
        "/up/AGENTS.md",
        "<!-- acme:start -->\nx\n<!-- acme:end -->\n",
    );
    let scan = scan(
        Path::new(ROOT),
        &readers,
        &Tools::builtin(),
        &Ancestors::default(),
        &mem,
    );
    assert!(scan.units.is_empty());
    assert_eq!(scan.problems[0].kind, ProblemKind::OutsideRoot);
}
