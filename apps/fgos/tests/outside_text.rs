//! `fgos internal outside-text <scan|capture|check> --protocol 1` as a process over a temporary project: the
//! three known tools' blocks, AgentKit's eight `.claude/rules` files and a block no adapter knows are held byte for
//! byte and cut from their files; a second run changes nothing; a re-written block keeps or pends its label; and
//! hostile names, symlinks, a moving file and a crash between hold and cut are safe. The scan and the cut
//! (`packages/distribution/rust`) and the held store (`packages/agent-context-engine/rust`) own their rules; this
//! file proves the wiring of the binary over them. The read-only check also reaches the SessionStart hook (project
//! files only), for a hand-opened session and for a head.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use fgos_agent_context_engine::outside::{hold, read_held, read_label, HoldInput};
use serde_json::{json, Value};

const PREFIX: &str = "\u{1e}FGOS-OUTSIDE-TEXT ";

static PROJECTS: AtomicUsize = AtomicUsize::new(0);

const STATS_A: &str = "This project is indexed by GitNexus as **forgent** (100 symbols, 200 relationships, 3 execution flows).";
const STATS_B: &str = "This project is indexed by GitNexus as **forgent** (999 symbols, 1 relationships, 7 execution flows).";

const AK: [(&str, &str); 8] = [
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

fn temp_project() -> PathBuf {
    let project = std::env::temp_dir().join(format!(
        "fgos-outside-text-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&project);
    fs::create_dir_all(project.join("home")).unwrap();
    fs::create_dir_all(project.join("repo")).unwrap();
    project.join("repo")
}

/// One door call: the exit code and the answer line behind the prefix. The home folder is empty, so no real
/// account file is read.
fn door(project: &Path, op: &str) -> (i32, Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_fgos"))
        .args(["internal", "outside-text", op, "--protocol", "1", "--root"])
        .arg(project)
        .env("HOME", project.parent().unwrap().join("home"))
        .env("USERPROFILE", project.parent().unwrap().join("home"))
        .env_remove("CODEX_HOME")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let line = stdout
        .lines()
        .find_map(|l| l.strip_prefix(PREFIX))
        .unwrap_or_else(|| {
            panic!(
                "no answer line: {stdout} {}",
                String::from_utf8_lossy(&output.stderr)
            )
        });
    (
        output.status.code().unwrap(),
        serde_json::from_str(line).unwrap(),
    )
}

fn ok(project: &Path, op: &str) -> Value {
    let (code, line) = door(project, op);
    assert_eq!(code, 0, "{op}: {line}");
    line["result"].clone()
}

fn gitnexus_block(stats: &str) -> String {
    format!(
        "<!-- gitnexus:start -->\n# GitNexus\n\n{stats}\n\n- keep this\n<!-- gitnexus:end -->\n"
    )
}

fn ak_file(title: &str, slash: &str) -> String {
    format!("# {title}\n\nUse {slash}cook here.\n\n```\n# not a heading\n```\n")
}

fn ak_block(slash: &str) -> String {
    let body: Vec<String> = AK.iter().map(|(t, _)| ak_file(t, slash)).collect();
    format!(
        "<!-- AGENTKIT-OMP:START:engineer -->\n{}<!-- AGENTKIT-OMP:END:engineer -->\n",
        body.join("\n")
    )
}

const MDVIEW: &str = "<!-- mdview:START -->\nmdview note\n<!-- mdview:END -->\n";
const ACME: &str = "<!-- acme:start -->\nacme rule\n<!-- acme:end -->\n";
const OWN: &str = "# Project\n\nOwn words.\n\n";

fn agents_text(stats: &str, acme: &str) -> String {
    format!(
        "{OWN}{}\n{}\n{MDVIEW}\n{acme}",
        gitnexus_block(stats),
        ak_block("/ak-")
    )
}

/// The project of the three tools: their blocks in `AGENTS.md`, GitNexus again in `CLAUDE.md`, AgentKit's eight
/// files in `.claude/rules`, and a hand-inserted `acme` block.
fn fixture() -> PathBuf {
    let project = temp_project();
    fs::write(project.join("AGENTS.md"), agents_text(STATS_A, ACME)).unwrap();
    #[cfg(unix)]
    fs::set_permissions(project.join("AGENTS.md"), fs::Permissions::from_mode(0o640)).unwrap();
    fs::write(
        project.join("CLAUDE.md"),
        format!("# Claude\n\n{}", gitnexus_block(STATS_A)),
    )
    .unwrap();
    let rules = project.join(".claude/rules");
    fs::create_dir_all(&rules).unwrap();
    for (title, name) in AK {
        fs::write(rules.join(format!("{name}.md")), ak_file(title, "/ak:")).unwrap();
    }
    project
}

fn held_text(project: &Path, tool: &str, unit: &str) -> String {
    read_held(project)
        .unwrap()
        .into_iter()
        .find(|h| h.entry.tool == tool && h.entry.unit == unit)
        .unwrap_or_else(|| panic!("{tool}/{unit} is not held"))
        .text
}

fn label_path(project: &Path, tool_dir: &str, unit: &str) -> PathBuf {
    project
        .join(".fgos/instructions/outside")
        .join(tool_dir)
        .join(format!("{unit}.label.json"))
}

fn write_label(project: &Path, tool_dir: &str, unit: &str, digest: &str) {
    fs::write(
        label_path(project, tool_dir, unit),
        json!({
            "forDigest": digest, "job": "Does the thing.", "kind": "how-to", "when": {},
            "load": "skill", "writer": "agent"
        })
        .to_string(),
    )
    .unwrap();
}

#[test]
fn capture_holds_every_unit_byte_for_byte_and_cuts_it_from_the_project_files() {
    let project = fixture();
    let (code, line) = door(&project, "capture");
    assert_eq!(code, 0, "{line}");
    let result = &line["result"];
    assert_eq!(result["refused"], json!([]), "{result}");
    assert_eq!(result["problems"], json!([]), "{result}");
    assert_eq!(result["held"].as_array().unwrap().len(), 11, "{result}");

    // Held bytes are the bytes the tool wrote (the inner text of its block, marker lines excluded).
    assert_eq!(
        held_text(&project, "gitnexus", "gitnexus"),
        "# GitNexus\n\n".to_owned() + STATS_A + "\n\n- keep this\n"
    );
    assert_eq!(held_text(&project, "mdview", "mdview"), "mdview note\n");
    assert_eq!(
        held_text(&project, "unknown:acme", "acme"),
        "acme rule\n",
        "a block no adapter knows is held under its marker name"
    );
    for (title, name) in AK {
        assert_eq!(
            held_text(&project, "agentkit", name),
            ak_file(title, "/ak-"),
            "{name}"
        );
    }
    let held = read_held(&project).unwrap();
    let gitnexus = held.iter().find(|h| h.entry.tool == "gitnexus").unwrap();
    assert_eq!(
        gitnexus.entry.sources,
        ["AGENTS.md", "CLAUDE.md"],
        "one digest read from two files is held once with two sources"
    );
    let digest = gitnexus.entry.digest.clone();

    // The project's own words stay; the cut text and the rules folder files are gone.
    let agents = fs::read_to_string(project.join("AGENTS.md")).unwrap();
    assert!(agents.starts_with(OWN), "{agents:?}");
    for gone in [
        "gitnexus:start",
        "AGENTKIT-OMP",
        "mdview:START",
        "acme:start",
    ] {
        assert!(!agents.contains(gone), "{gone} is still in {agents:?}");
    }
    #[cfg(unix)]
    assert_eq!(
        fs::metadata(project.join("AGENTS.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o7777,
        0o640,
        "the file keeps its mode"
    );
    assert_eq!(
        fs::read_to_string(project.join("CLAUDE.md")).unwrap(),
        "# Claude\n\n\n"
    );
    for (_, name) in AK {
        assert!(!project.join(format!(".claude/rules/{name}.md")).exists());
    }

    // Nothing unheld is left, and the held digest is the comparison digest the scan computed.
    let scan = ok(&project, "scan");
    assert_eq!(scan["units"], json!([]), "{scan}");
    assert_eq!(scan["problems"], json!([]), "{scan}");
    assert_eq!(scan["held"].as_array().unwrap().len(), 11);
    assert_eq!(
        scan["held"]
            .as_array()
            .unwrap()
            .iter()
            .find(|h| h["tool"] == "gitnexus")
            .unwrap()["digest"],
        digest
    );
}

#[test]
fn a_second_capture_changes_nothing() {
    let project = fixture();
    ok(&project, "capture");
    let files = |p: &Path| {
        [
            fs::read(p.join("AGENTS.md")).unwrap(),
            fs::read(p.join("CLAUDE.md")).unwrap(),
            fs::read(p.join(".fgos/instructions/outside/held.json")).unwrap(),
        ]
    };
    let before = files(&project);
    let second = ok(&project, "capture");
    assert_eq!(second["held"], json!([]));
    assert_eq!(second["changed"], json!([]));
    assert_eq!(second["cut"], json!([]));
    assert_eq!(second["unchanged"].as_array().unwrap().len(), 11);
    assert_eq!(files(&project), before);
}

#[test]
fn check_lists_the_unheld_units_one_line_each_and_never_writes() {
    let project = fixture();
    let (code, line) = door(&project, "check");
    assert_eq!(code, 1, "{line}");
    let units = line["result"]["units"].as_array().unwrap();
    assert_eq!(units.len(), 11, "{line}");
    let acme = units.iter().find(|u| u["tool"] == "unknown:acme").unwrap();
    assert_eq!(acme["file"], "AGENTS.md");
    assert_eq!(acme["bytes"], "acme rule\n".len());
    assert!(acme["digest"].as_str().unwrap().len() == 64);
    assert!(!project.join(".fgos").exists(), "check writes nothing");
    assert!(fs::read_to_string(project.join("AGENTS.md"))
        .unwrap()
        .contains("acme:start"));

    ok(&project, "capture");
    let (code, line) = door(&project, "check");
    assert_eq!(code, 0, "{line}");
    assert_eq!(line["result"]["units"], json!([]));
}

#[test]
fn a_rewritten_block_keeps_its_label_when_unchanged_and_pends_it_when_its_text_changed() {
    let project = fixture();
    ok(&project, "capture");
    let held = read_held(&project).unwrap();
    let digest_of = |tool: &str| {
        held.iter()
            .find(|h| h.entry.tool == tool)
            .unwrap()
            .entry
            .digest
            .clone()
    };
    write_label(&project, "gitnexus", "gitnexus", &digest_of("gitnexus"));
    write_label(&project, "unknown-acme", "acme", &digest_of("unknown:acme"));

    // `gitnexus analyze` rewrites the stats line; the acme block gets new text; AgentKit writes /ak- again.
    let acme_v2 = "<!-- acme:start -->\nacme rule, second edition\n<!-- acme:end -->\n";
    fs::write(project.join("AGENTS.md"), agents_text(STATS_B, acme_v2)).unwrap();
    let result = ok(&project, "capture");

    assert_eq!(result["refused"], json!([]), "{result}");
    let changed = result["changed"].as_array().unwrap();
    assert_eq!(changed.len(), 1, "{result}");
    assert_eq!(changed[0]["unit"], "acme");
    assert_eq!(changed[0]["previousDigest"], digest_of("unknown:acme"));
    let held_again: Vec<&str> = result["held"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["unit"].as_str().unwrap())
        .collect();
    assert!(held_again.contains(&"gitnexus"), "{result}");
    assert!(
        held_again.contains(&"development-rules"),
        "an unchanged unit is reported, never re-held under another digest: {result}"
    );

    let now = read_held(&project).unwrap();
    let unit = |tool: &str| now.iter().find(|h| h.entry.tool == tool).unwrap();
    // The unchanged digest keeps its label for the digest it was written for ...
    assert_eq!(unit("gitnexus").entry.digest, digest_of("gitnexus"));
    assert_eq!(
        read_label(&project, unit("gitnexus"))
            .unwrap()
            .unwrap()
            .input
            .for_digest,
        unit("gitnexus").entry.digest
    );
    // ... and a changed one leaves its old label on file, written for the old digest: the unit is pending.
    let acme = unit("unknown:acme");
    assert_ne!(acme.entry.digest, digest_of("unknown:acme"));
    assert_eq!(acme.text, "acme rule, second edition\n");
    assert_eq!(
        read_label(&project, acme)
            .unwrap()
            .unwrap()
            .input
            .for_digest,
        digest_of("unknown:acme")
    );
}

#[cfg(unix)]
#[test]
fn a_hostile_name_stays_inside_the_held_store_and_a_symlinked_file_is_reported_and_left_alone() {
    let project = temp_project();
    fs::write(
        project.join("AGENTS.md"),
        "<!-- ../../escape:start -->\nhostile\n<!-- ../../escape:end -->\n",
    )
    .unwrap();
    let secret = project.parent().unwrap().join("secret.md");
    fs::write(&secret, format!("outside\n{ACME}")).unwrap();
    std::os::unix::fs::symlink(&secret, project.join("CLAUDE.md")).unwrap();
    fs::create_dir_all(project.join(".claude/rules")).unwrap();
    std::os::unix::fs::symlink(&secret, project.join(".claude/rules/development-rules.md"))
        .unwrap();

    let result = ok(&project, "capture");
    let held = read_held(&project).unwrap();
    assert_eq!(held.len(), 1, "{result}");
    let entry = &held[0].entry;
    assert!(entry.tool.starts_with("unknown:x-"), "{}", entry.tool);
    assert!(entry.unit.starts_with("x-"), "{}", entry.unit);
    assert!(
        entry.held_path.starts_with(".fgos/instructions/outside/")
            && !entry.held_path.contains(".."),
        "{}",
        entry.held_path
    );
    let kinds: Vec<&str> = result["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["kind"].as_str().unwrap())
        .collect();
    assert!(kinds.contains(&"slugged-name"), "{result}");
    assert!(kinds.contains(&"symlink"), "{result}");
    // The link targets were never read or written, and nothing leaked beside the store.
    assert_eq!(
        fs::read_to_string(&secret).unwrap(),
        format!("outside\n{ACME}")
    );
    assert!(project
        .join("CLAUDE.md")
        .symlink_metadata()
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(
        fs::read_dir(project.join(".fgos/instructions/outside"))
            .unwrap()
            .count(),
        2,
        "held.json and the one tool folder"
    );
}

#[test]
fn a_crash_between_hold_and_cut_leaves_the_unit_held_but_present_and_the_next_capture_converges_it()
{
    let project = temp_project();
    fs::write(project.join("AGENTS.md"), format!("{OWN}{ACME}")).unwrap();
    // The state a crash leaves: the unit is held, the file still carries it.
    let scan = ok(&project, "scan");
    let unit = &scan["units"][0];
    hold(
        &project,
        &HoldInput {
            tool: "unknown:acme",
            unit: "acme",
            text: "acme rule\n",
            digest: unit["digest"].as_str().unwrap(),
            version: None,
            sources: &["AGENTS.md".to_owned()],
        },
    )
    .unwrap();
    let scan = ok(&project, "scan");
    assert_eq!(scan["units"][0]["state"], "held-but-present", "{scan}");

    let result = ok(&project, "capture");
    assert_eq!(result["held"][0]["was"], "held-but-present", "{result}");
    assert_eq!(result["cut"], json!(["AGENTS.md"]));
    assert_eq!(
        fs::read_to_string(project.join("AGENTS.md")).unwrap(),
        format!("{OWN}\n")
    );
    assert_eq!(ok(&project, "scan")["units"], json!([]));
}

#[test]
fn a_gitignored_copy_is_cut_only_once_a_held_unit_equals_it() {
    let project = temp_project();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&project)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    fs::write(project.join(".gitignore"), ".claude/rules/\n").unwrap();
    fs::create_dir_all(project.join(".claude/rules")).unwrap();
    let copy = project.join(".claude/rules/development-rules.md");
    fs::write(&copy, ak_file("Development Rules", "/ak:")).unwrap();
    git(&["add", ".gitignore"]);

    // Only the ignored copy carries it: it is reported and left.
    let (code, line) = door(&project, "capture");
    assert_eq!(code, 1, "{line}");
    assert_eq!(
        line["result"]["refused"][0]["reason"], "untracked-source-not-held",
        "{line}"
    );
    assert!(copy.exists());
    assert!(read_held(&project).unwrap().is_empty());

    // A tracked twin holds the unit; the ignored copy equals it and is cut by the exact path the scan names.
    let block = format!(
        "<!-- AGENTKIT-OMP:START:engineer -->\n{}<!-- AGENTKIT-OMP:END:engineer -->\n",
        ak_file("Development Rules", "/ak-")
    );
    fs::write(project.join("AGENTS.md"), block).unwrap();
    git(&["add", "AGENTS.md"]);
    let result = ok(&project, "capture");
    assert_eq!(result["refused"], json!([]), "{result}");
    assert!(!copy.exists());
    assert_eq!(
        read_held(&project).unwrap()[0].entry.sources,
        ["AGENTS.md"],
        "only the tracked source is recorded as a source"
    );
}

#[test]
fn the_route_needs_its_protocol_and_a_known_op() {
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_fgos"))
            .args(["internal", "outside-text"])
            .args(args)
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .output()
            .unwrap();
        out.status.code().unwrap()
    };
    assert_eq!(run(&["scan"]), 3);
    assert_eq!(run(&["frobnicate", "--protocol", "1"]), 2);
}

/// The SessionStart hook as a process over the project: the `additionalContext` it prints, or `None` for no output.
/// `head` sets the environment of a head with no rotation waiting.
#[cfg(unix)]
fn session_start_context(project: &Path, head: bool) -> Option<String> {
    fs::create_dir_all(project.join(".fgos")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_fgos"));
    command
        .args(["hook", "session-rotation", "--event", "session-start"])
        .current_dir(project)
        .env("HOME", project.parent().unwrap().join("home"))
        .env("USERPROFILE", project.parent().unwrap().join("home"))
        .env("CLAUDE_PROJECT_DIR", project)
        .env_remove("CODEX_HOME")
        .env_remove("FGOS_HEAD_ROLE")
        .env_remove("FGOS_HEAD_PROJECT_ROOT")
        .env_remove("FGOS_HEAD_REQUEST_SOCKET");
    if head {
        command
            .env("FGOS_HEAD_ROLE", "lead")
            .env("FGOS_HEAD_PERSONA", "fgos-lead")
            .env("FGOS_HEAD_NAME", "t");
    }
    let out = command.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = stdout.lines().find(|l| !l.trim().is_empty())?;
    let answer: Value = serde_json::from_str(line).unwrap();
    assert_eq!(
        answer["hookSpecificOutput"]["hookEventName"],
        "SessionStart"
    );
    Some(
        answer["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .to_owned(),
    )
}

// The session start hook prints nothing on Windows, where the head request socket does not exist (named gap:
// backlog row p-nltemxpxeu).
#[cfg(unix)]
#[test]
fn a_session_start_lists_the_changed_and_unheld_outside_units_and_a_clean_project_prints_nothing() {
    for head in [false, true] {
        let project = fixture();
        let context = session_start_context(&project, head).expect("unheld units are listed");
        assert!(
            context.contains("outside text (unknown:acme, unheld): AGENTS.md 10 bytes "),
            "{context}"
        );
        assert!(
            context.lines().last() == Some("run fgos init to hold them"),
            "{context}"
        );
        assert_eq!(
            context
                .lines()
                .filter(|l| l.starts_with("outside text"))
                .count(),
            11
        );

        ok(&project, "capture");
        assert_eq!(session_start_context(&project, head), None, "held: clean");

        // The acme block is written back with other text: the changed unit is listed again.
        let text = fs::read_to_string(project.join("AGENTS.md")).unwrap();
        let acme_v2 = ACME.replace("acme rule", "acme rule, second edition");
        fs::write(project.join("AGENTS.md"), format!("{text}\n{acme_v2}")).unwrap();
        let context = session_start_context(&project, head).expect("a re-written block is listed");
        assert!(
            context.contains("(unknown:acme, changed): AGENTS.md"),
            "{context}"
        );
        assert_eq!(
            context.lines().count(),
            2,
            "one unit and the hint: {context}"
        );
    }
}
