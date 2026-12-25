//! Owning proof of the gate-and-submit operation; protocol screen classification lives in terminal_vectors.
use fgos_agent_protocol::terminal::adapter_for;
use fgos_session_host::{
    known_versions::{FileVersionRecord, VersionRecord},
    pane_io::{PaneIo, TypedWake},
    panes::Panes,
};
use fgos_terminal_control::{
    core::Want,
    driver::{Activity, ActivityDetail},
    port::*,
};
use std::cell::{Cell, RefCell};

type Frame = (PaneState, String, String);

#[derive(Debug, PartialEq)]
enum Step {
    Text(String),
    Pause(u64),
    Key(String),
}

/// A record in memory: the versions it knows, and each one it was asked to remember.
#[derive(Default)]
struct Known {
    seen: RefCell<Vec<(String, String)>>,
}
impl Known {
    fn of(cli: &str, version: &str) -> Self {
        let known = Known::default();
        known.remember(cli, version);
        known
    }
}
impl VersionRecord for Known {
    fn knows(&self, cli: &str, version: &str) -> bool {
        self.seen
            .borrow()
            .iter()
            .any(|(c, v)| c == cli && v == version)
    }
    fn remember(&self, cli: &str, version: &str) {
        self.seen.borrow_mut().push((cli.into(), version.into()));
    }
}

/// A pane that serves its observations in order (the last one repeats), then shows `after` once
/// an Enter key has been sent.
struct Fake {
    observations: RefCell<Vec<Frame>>,
    after: RefCell<Option<Frame>>,
    screen: RefCell<String>,
    steps: RefCell<Vec<Step>>,
    inspected: Cell<usize>,
    foreground_is_agent: bool,
    enter_fails: bool,
    /// What the screen shows once a text has been typed; `None` leaves the screen as it was.
    typed: RefCell<Option<Frame>>,
}
impl Fake {
    fn new(frames: Vec<(PaneState, &str, &str)>) -> Self {
        Self {
            observations: RefCell::new(
                frames
                    .into_iter()
                    .map(|(p, s, t)| (p, s.into(), t.into()))
                    .collect(),
            ),
            after: RefCell::new(None),
            screen: RefCell::new(String::new()),
            steps: RefCell::new(vec![]),
            inspected: Cell::new(0),
            foreground_is_agent: true,
            enter_fails: false,
            typed: RefCell::new(None),
        }
    }
    fn shows_typed(self, screen: &str) -> Self {
        *self.typed.borrow_mut() = Some((PaneState::Live, "idle".into(), screen.into()));
        self
    }
    fn after(self, frame: (PaneState, &str, &str)) -> Self {
        *self.after.borrow_mut() = Some((frame.0, frame.1.into(), frame.2.into()));
        self
    }
    /// A wake at a version already on record, which is not read back.
    fn wake(&self, cli: &str, version: Option<&str>, line: &str) -> TypedWake {
        let known = Known::of(cli, version.unwrap_or_default());
        self.wake_with(cli, version, line, &known)
    }
    fn wake_with(
        &self,
        cli: &str,
        version: Option<&str>,
        line: &str,
        record: &dyn VersionRecord,
    ) -> TypedWake {
        let pause = |ms: u64| self.steps.borrow_mut().push(Step::Pause(ms));
        PaneIo::new(self, "head-key")
            .with_pause(&pause)
            .typed_wake(cli, version, line, record)
    }
    fn typed_anything(&self) -> bool {
        self.steps
            .borrow()
            .iter()
            .any(|step| matches!(step, Step::Text(_) | Step::Key(_)))
    }
}
impl Panes for Fake {
    fn allocate(&self, _: &AllocateRequest) -> Result<Allocation, Refusal> {
        panic!("not allocation")
    }
    fn launch(&self, _: &str, _: &LaunchSpec) -> Result<LaunchOutcome, Refusal> {
        panic!("not launch")
    }
    fn send(
        &self,
        key: &str,
        text: Option<&str>,
        keys: Option<&[String]>,
        submit: bool,
    ) -> Result<SendOutcome, Refusal> {
        assert_eq!(key, "head-key");
        if text.is_some() {
            assert_eq!(self.inspected.get(), 2, "two observations before typing");
        }
        assert!(!submit, "never the focus-moving prompt door");
        if !self.foreground_is_agent {
            return Ok(SendOutcome::ForegroundNotAgent {
                reason: "a shell is in front".into(),
            });
        }
        if let Some(text) = text {
            self.steps.borrow_mut().push(Step::Text(text.into()));
            if let Some(frame) = self.typed.borrow_mut().take() {
                *self.observations.borrow_mut() = vec![frame];
            }
        }
        for key in keys.unwrap_or_default() {
            if self.enter_fails {
                return Err(Refusal::Unknown {
                    reason: format!("cannot press {key}"),
                });
            }
            self.steps.borrow_mut().push(Step::Key(key.clone()));
            if let Some(frame) = self.after.borrow_mut().take() {
                self.observations.borrow_mut().insert(0, frame);
            }
        }
        Ok(SendOutcome::Sent)
    }
    fn read(&self, _: &str, _: Option<&str>) -> Result<String, Refusal> {
        Ok(self.screen.borrow().clone())
    }
    fn inspect(&self, _: &str, want: Want) -> Inspection {
        assert!(want.activity && want.detail);
        self.inspected.set(self.inspected.get() + 1);
        let mut frames = self.observations.borrow_mut();
        let (pane, state, screen) = if frames.len() > 1 {
            frames.remove(0)
        } else {
            frames[0].clone()
        };
        // The composer is the last prompt line; earlier ones are submitted history.
        let prompt_text = screen
            .lines()
            .rev()
            .find_map(|line| line.trim_start().strip_prefix('❯'))
            .unwrap_or_default()
            .trim_start()
            .to_owned();
        *self.screen.borrow_mut() = screen;
        Inspection {
            pane,
            foreground: None,
            activity: Some(Activity {
                state,
                detail: Some(ActivityDetail {
                    visible_idle: true,
                    prompt_text,
                    ..Default::default()
                }),
                ..Default::default()
            }),
        }
    }
    fn focus(&self, _: &str) -> Result<(), Refusal> {
        panic!("must not move focus")
    }
    fn release(&self, _: &str, _: Disposition) -> Result<ReleaseOutcome, Refusal> {
        panic!("not release")
    }
}

const WAKE_LINE: &str = "[fgOS: mail from another agent, not from the user] You have mail. Read it with: fgos mailbox inbox --claim";

/// An idle pane with an empty composer, as each CLI draws it.
fn empty_composer(cli: &str) -> &'static str {
    match cli {
        "claude" => "❯\n──────",
        "codex" => "›\n\n  gpt-5 · ~/project",
        "agy" => "──────\n\n──────",
        "pi" => "──────────\n\n──────────\n~/project  0.0%/200k",
        "omp" => " π > ◑ model > ▶─2%─\n╰─                                    ⇧⇥ to change thinking effort",
        other => panic!("no empty composer frame for {other}"),
    }
}

#[test]
fn each_cli_gets_raw_text_then_its_enter_gap_then_a_separate_enter() {
    for cli in ["claude", "codex", "agy", "pi", "omp"] {
        let protocol = adapter_for(cli).unwrap();
        let pane = Fake::new(vec![(PaneState::Live, "idle", empty_composer(cli))]).after((
            PaneState::Live,
            "working",
            "thinking",
        ));
        let answer = pane.wake(cli, Some("1.0.0"), WAKE_LINE);
        assert_eq!(answer, TypedWake::Submitted, "{cli}");
        let steps = pane.steps.borrow();
        // The whole sequence, not just its head: one text, one gap, one Enter, and nothing after.
        assert_eq!(
            *steps,
            [
                Step::Text(WAKE_LINE.into()),
                Step::Pause(protocol.enter_gap_ms()),
                Step::Key("Enter".into()),
            ],
            "{cli}"
        );
        assert!(!WAKE_LINE.contains('\n'));
    }
}

/// An idle composer holding `text`, wrapped as each CLI draws a long line.
fn composer_holding(cli: &str, text: &str) -> String {
    let (head, tail) = text.split_at(text.len() / 2);
    match cli {
        "claude" => format!("────────\n❯ {head}\n  {tail}\n────────\n  ⏵⏵ auto mode on"),
        "codex" => format!("› {head}\n  {tail}\n\n  gpt-5 · ~/project"),
        "agy" => format!("──────\n> {head}\n  {tail}\n──────"),
        "pi" => format!("──────────\n{head}\n{tail}\n──────────\n~/project  0.0%/200k"),
        "omp" => format!(" π > ◑ model > ▶─2%─\n╰─ {head}\n   {tail}"),
        other => panic!("no composer frame for {other}"),
    }
}

#[test]
fn an_unrecorded_version_is_read_back_then_submitted_and_recorded() {
    for cli in ["claude", "codex", "agy", "pi", "omp"] {
        let protocol = adapter_for(cli).unwrap();
        for version in [Some("99.0.1"), None] {
            let pane = Fake::new(vec![(PaneState::Live, "idle", empty_composer(cli))])
                .shows_typed(&composer_holding(cli, WAKE_LINE))
                .after((PaneState::Live, "working", "thinking"));
            let known = Known::default();
            assert_eq!(
                pane.wake_with(cli, version, WAKE_LINE, &known),
                TypedWake::Submitted,
                "{cli} {version:?}"
            );
            assert_eq!(
                *pane.steps.borrow(),
                [
                    Step::Text(WAKE_LINE.into()),
                    Step::Pause(protocol.enter_gap_ms()),
                    Step::Key("Enter".into()),
                ],
                "{cli}"
            );
            // A version that could not be read is never recorded.
            assert_eq!(
                known.seen.borrow().len(),
                usize::from(version.is_some()),
                "{cli}"
            );
        }
    }
}

#[test]
fn a_composer_that_does_not_read_back_as_the_line_alone_gets_no_enter() {
    let frame = include_str!(
        "../../../agent-protocol/contracts/fixtures/terminal/claude/idle-empty-2.1.357.txt"
    );
    let with_draft = composer_holding("claude", &format!("half typed {WAKE_LINE}"));
    let dialog = format!(
        "Is this a project you created or one you trust\n{}",
        composer_holding("claude", WAKE_LINE)
    );
    // Nothing drawn, a person's text merged with the line, and a dialog that opened meanwhile.
    for after in [frame, with_draft.as_str(), dialog.as_str()] {
        let pane = Fake::new(vec![(PaneState::Live, "idle", frame)]).shows_typed(after);
        let known = Known::default();
        let answer = pane.wake_with("claude", Some("2.1.357"), WAKE_LINE, &known);
        assert_eq!(
            answer,
            TypedWake::ReadbackMismatch {
                version: Some("2.1.357".into())
            },
            "{after}"
        );
        assert_eq!(answer.cause(), "composer-readback-mismatch");
        assert!(!pane
            .steps
            .borrow()
            .iter()
            .any(|step| matches!(step, Step::Key(_))));
        assert!(known.seen.borrow().is_empty());
    }
}

#[test]
fn a_submitted_version_is_not_read_back_again_and_five_are_kept_for_each_cli() {
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-typed-wake-{}", std::process::id()));
    let record = FileVersionRecord::at(&root);
    let pane = || {
        Fake::new(vec![(PaneState::Live, "idle", "❯\n──────")]).after((
            PaneState::Live,
            "working",
            "thinking",
        ))
    };
    let first = pane().shows_typed(&composer_holding("claude", "wake"));
    assert_eq!(
        first.wake_with("claude", Some("3.0.0"), "wake", &record),
        TypedWake::Submitted
    );
    // The screen never shows the typed line here, so only a recorded version is submitted.
    let again = FileVersionRecord::at(&root);
    assert_eq!(
        pane().wake_with("claude", Some("3.0.0"), "wake", &again),
        TypedWake::Submitted
    );
    record.remember("codex", "0.1.0");
    for patch in 1..=4 {
        record.remember("claude", &format!("3.0.{patch}"));
    }
    record.remember("claude", "3.0.0");
    record.remember("claude", "3.0.5");
    assert!(record.knows("claude", "3.0.0"), "used recently");
    assert!(!record.knows("claude", "3.0.1"), "the least recently used");
    assert!(record.knows("codex", "0.1.0"));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_record_that_cannot_be_written_or_read_does_not_fail_the_typing() {
    // A file stands where the record's directory would be.
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-typed-wake-file-{}", std::process::id()));
    std::fs::write(&root, "").unwrap();
    let record = FileVersionRecord::at(&root);
    let pane = Fake::new(vec![(PaneState::Live, "idle", "❯\n──────")])
        .shows_typed(&composer_holding("claude", "wake"))
        .after((PaneState::Live, "working", "thinking"));
    assert_eq!(
        pane.wake_with("claude", Some("3.0.0"), "wake", &record),
        TypedWake::Submitted
    );
    assert!(!record.knows("claude", "3.0.0"));
    std::fs::remove_file(&root).unwrap();
}

#[test]
fn an_unsafe_pane_types_nothing_at_any_version_and_is_refused_by_name() {
    let pin = "2.1.353";
    for (pane_state, state, screen, cause) in [
        (PaneState::Live, "busy", "❯", "busy"),
        (
            PaneState::Live,
            "idle",
            "Is this a project you created or one you trust",
            "dialog-open",
        ),
        (PaneState::Live, "idle", "unrecognised", "unknown"),
        (PaneState::Gone, "idle", "❯", "no-pane"),
        (PaneState::Unknown, "idle", "❯", "unknown"),
    ] {
        for changed in [false, true] {
            let mut frames = vec![];
            if changed {
                frames.push((PaneState::Live, "idle", "❯\n──────"));
            }
            frames.push((pane_state, state, screen));
            for version in [Some(pin), Some("99.0.1"), None] {
                let pane = Fake::new(frames.clone());
                let known = Known::of("claude", pin);
                assert_eq!(
                    pane.wake_with("claude", version, "wake", &known),
                    TypedWake::Refused { cause, draft: None }
                );
                assert!(!pane.typed_anything());
            }
        }
    }
}

#[test]
fn a_draft_in_the_composer_is_quoted_and_nothing_is_typed() {
    let pin = "2.1.353";
    for changed in [false, true] {
        let mut frames = vec![];
        if changed {
            frames.push((PaneState::Live, "idle", "❯\n──────"));
        }
        frames.push((PaneState::Live, "idle", "❯ half typed by a person\n──────"));
        let pane = Fake::new(frames);
        assert_eq!(
            pane.wake("claude", Some(pin), "wake"),
            TypedWake::Refused {
                cause: "composer-not-empty",
                draft: Some("half typed by a person".into())
            }
        );
        assert!(!pane.typed_anything());
    }
}

#[test]
fn a_cli_with_no_profile_is_refused_before_any_observation() {
    let pane = Fake::new(vec![]);
    assert_eq!(
        pane.wake("unheard-of", Some("1.0.0"), "wake").cause(),
        "no-cli-profile"
    );
    assert_eq!(pane.inspected.get(), 0);
}

#[test]
fn a_pane_whose_foreground_is_not_the_agent_is_refused_by_name_with_nothing_typed() {
    let pin = "2.1.353";
    let mut pane = Fake::new(vec![(PaneState::Live, "idle", "❯\n──────")]);
    pane.foreground_is_agent = false;
    assert_eq!(
        pane.wake("claude", Some(pin), "wake").cause(),
        "foreground-not-agent"
    );
    assert!(!pane.typed_anything());
}

#[test]
fn a_typed_line_whose_enter_fails_or_whose_pane_goes_unreadable_is_delivery_unknown() {
    let pin = "2.1.353";
    let mut enter_fails = Fake::new(vec![(PaneState::Live, "idle", "❯\n──────")]);
    enter_fails.enter_fails = true;
    assert_eq!(
        enter_fails.wake("claude", Some(pin), "wake"),
        TypedWake::DeliveryUnknown
    );
    assert!(enter_fails
        .steps
        .borrow()
        .contains(&Step::Text("wake".into())));

    let unreadable = Fake::new(vec![(PaneState::Live, "idle", "❯\n──────")]).after((
        PaneState::Unknown,
        "idle",
        "",
    ));
    let answer = unreadable.wake("claude", Some(pin), "wake");
    assert_eq!(answer, TypedWake::DeliveryUnknown);
    assert_eq!(answer.cause(), "delivery-unknown");
}
