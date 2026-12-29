//! Adapters for the `terminal` launch mode: the agent runs interactively in a
//! pane, and what happens is read off the screen and the detector's verdict.
//! One pure state machine per CLI over [`AgentIo`]; time only passes through
//! `AgentIo::pause`. An adapter never opens a pane, builds argv, changes a
//! timeout or decides a retry beyond the bounded re-type described on
//! [`Terminal::deliver_brief`].
//! Contract: `packages/agent-protocol/contracts/terminal-outcomes.v1.json`.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::direct::{
    is_provider_error, is_quota_limit, newest_result, provider_signal, screen_login,
};
use crate::outcome::{BlockedReason, ProviderSignal};
use crate::port::{AgentIo, Inspection, IoError, SendInput};

mod agy;
mod claude;
mod codex;
pub mod common;
mod omp;
mod pi;

use common::*;

/// The largest `result-<N>.json` the outbox reads; a claim is a few lines, so a bigger file is
/// not one.
pub const MAX_RESULT_BYTES: usize = 16 * 1024 * 1024;

/// Receipt reasons for the early ends the supervisor itself names (no adapter outcome behind
/// them). The adapter outcomes' own reasons come from [`TerminalOutcome::receipt_reason`].
pub const REASON_FOREGROUND_NOT_AGENT: &str = "terminal:foreground-not-agent";
pub const REASON_AGENT_NOT_STARTED: &str = "terminal:agent-not-started";
pub const REASON_RESULT_UNREADABLE: &str = "terminal:result-unreadable";
pub const REASON_COMPLETED_NO_EXIT: &str = "terminal:completed-no-exit";
/// A `needs-human` wait whose screen is the CLI's own first-run setup: a person finishes it once on that
/// profile, which answering a prompt in the pane does not do.
pub const REASON_NEEDS_SETUP: &str = "terminal:needs-setup";
/// A pane that never reached a prompt taking input, so the brief was never typed: told apart from a
/// brief that was typed and could not be confirmed (`terminal:delivery-unknown`).
pub const REASON_DELIVERY_UNKNOWN_NOT_READY: &str = "terminal:delivery-unknown:not-ready";

/// One outcome per step, exactly the contract's `outcomes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalOutcome {
    Ready,
    Blocked(BlockedReason),
    Delivered,
    DeliveryUnknown,
    Completed { result_path: PathBuf },
    NeedsHuman,
}

/// The input box state of a CLI: empty and ready for a typed wake line, containing half-typed
/// text or an unsubmitted draft, or unknown (busy, dialog open, setup, or unrecognised screen).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComposerState {
    Empty,
    NotEmpty,
    Unknown,
}

impl ComposerState {
    pub fn as_str(self) -> &'static str {
        match self {
            ComposerState::Empty => "empty",
            ComposerState::NotEmpty => "not-empty",
            ComposerState::Unknown => "unknown",
        }
    }
}

impl TerminalOutcome {
    /// The receipt's `reason` for an outcome that ends the run early; `None` for a step that went well.
    pub fn receipt_reason(&self) -> Option<String> {
        match self {
            TerminalOutcome::Blocked(reason) => {
                Some(format!("terminal:blocked:{}", reason.as_str()))
            }
            TerminalOutcome::NeedsHuman => Some("terminal:needs-human".into()),
            TerminalOutcome::DeliveryUnknown => Some("terminal:delivery-unknown".into()),
            TerminalOutcome::Ready
            | TerminalOutcome::Delivered
            | TerminalOutcome::Completed { .. } => None,
        }
    }
}

/// What ended the wait for the prompt, before any brief is typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// A screen rule (or a drawn, still screen) says the prompt takes input.
    Ready,
    /// The detector has no rule for this agent and the screen never settled:
    /// typed at anyway, as the Node controller did.
    Unverified,
    /// The detector has no verdict; typed at without waiting.
    NoDetector,
    Blocked(BlockedReason),
    /// A dialog that is neither a trust dialog nor a login, or a setup screen: only a person can answer it.
    NeedsHuman,
    /// The agent never reached a prompt that takes input. Nothing was typed.
    NotReady,
}

impl Readiness {
    /// The contract outcome for this wait. A pane that never became ready was
    /// never handed the brief, so it reports `delivery-unknown`.
    pub fn outcome(self) -> TerminalOutcome {
        match self {
            Readiness::Ready | Readiness::Unverified | Readiness::NoDetector => {
                TerminalOutcome::Ready
            }
            Readiness::Blocked(reason) => TerminalOutcome::Blocked(reason),
            Readiness::NeedsHuman => TerminalOutcome::NeedsHuman,
            Readiness::NotReady => TerminalOutcome::DeliveryUnknown,
        }
    }

    /// The receipt's `reason` when the wait ends the run early. A pane that never became ready names
    /// [`REASON_DELIVERY_UNKNOWN_NOT_READY`]; every other end names its outcome's reason.
    pub fn receipt_reason(self) -> Option<String> {
        match self {
            Readiness::NotReady => Some(REASON_DELIVERY_UNKNOWN_NOT_READY.into()),
            other => other.outcome().receipt_reason(),
        }
    }

    pub fn takes_brief(self) -> bool {
        matches!(
            self,
            Readiness::Ready | Readiness::Unverified | Readiness::NoDetector
        )
    }
}

/// How the supervisor asks the CLI to leave once the result file exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCommand {
    /// Typed, then Enter.
    Text(&'static str),
    /// Sent as keys.
    Keys(&'static [&'static str]),
}

/// The outbox as the adapter sees it: the newest result file that is complete. Any wait goes
/// through `io.pause`, the only way time passes in an adapter.
pub trait Outbox {
    fn newest_complete(&mut self, io: &mut dyn AgentIo) -> Option<PathBuf>;
}

/// Stable invalid publication evidence, including edits made between polls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableResult {
    path: PathBuf,
    bytes: Vec<u8>,
    modified: SystemTime,
}

/// Reads `launch.outboxDir`. A result counts only when it parses as a JSON
/// object and keeps its bytes and modified time across a short wait: pi creates `result-N.json`
/// empty and fills it a moment later, and only claude publishes by rename. A result is read
/// through a no-follow open, regular files only, at most [`MAX_RESULT_BYTES`]; anything else
/// is as good as absent.
pub struct FsOutbox {
    dir: PathBuf,
    stable_wait_ms: u64,
}

impl FsOutbox {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            stable_wait_ms: 20,
        }
    }

    /// A nonempty invalid result, unchanged across the publication settle wait.
    /// Keep the contents and timestamp so edits between supervisor polls reset the grace.
    pub fn newest_unreadable(&mut self, io: &mut dyn AgentIo) -> Option<UnreadableResult> {
        let found = self.stable_newest(io, |bytes| !bytes.is_empty() && !is_json_object(bytes))?;
        Some(UnreadableResult {
            path: found.path,
            bytes: found.bytes,
            modified: found.modified,
        })
    }

    fn newest_read(&self) -> Option<Found> {
        let names: Vec<String> = std::fs::read_dir(&self.dir)
            .ok()?
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .collect();
        let path = newest_result(&self.dir, names.iter().map(String::as_str))?;
        let (bytes, modified) = read_result(&self.dir, &path)?;
        Some(Found {
            path,
            bytes,
            modified,
        })
    }

    /// The newest result when `wanted` accepts its bytes and they, with the modified time, are
    /// unchanged after the stability window. A window the clock did not complete (the run ended
    /// during the wait) is not stable.
    fn stable_newest(&self, io: &mut dyn AgentIo, wanted: impl Fn(&[u8]) -> bool) -> Option<Found> {
        let first = self.newest_read().filter(|read| wanted(&read.bytes))?;
        let started = io.now_ms();
        io.pause(self.stable_wait_ms);
        if io.now_ms().saturating_sub(started) < self.stable_wait_ms {
            return None;
        }
        let (bytes, modified) = read_result(&self.dir, &first.path)?;
        (bytes == first.bytes && modified == first.modified).then_some(first)
    }
}

impl Outbox for FsOutbox {
    fn newest_complete(&mut self, io: &mut dyn AgentIo) -> Option<PathBuf> {
        self.stable_newest(io, is_json_object).map(|read| read.path)
    }
}

struct Found {
    path: PathBuf,
    bytes: Vec<u8>,
    modified: SystemTime,
}

fn is_json_object(bytes: &[u8]) -> bool {
    serde_json::from_slice::<Value>(bytes).is_ok_and(|value| value.is_object())
}

/// The bytes and modified time of the result `path` inside `dir`; `None` for a missing file, a
/// link, anything but a regular file, or one over [`MAX_RESULT_BYTES`]. Never blocks on a FIFO.
#[cfg(unix)]
fn read_result(dir: &Path, path: &Path) -> Option<(Vec<u8>, SystemTime)> {
    let opened = fgos_durable_file::open_beneath(dir, Path::new(path.file_name()?)).ok()??;
    let bytes = opened.read(MAX_RESULT_BYTES).ok()?.bytes;
    Some((
        bytes,
        std::fs::symlink_metadata(path).ok()?.modified().ok()?,
    ))
}

#[cfg(windows)]
fn read_result(_dir: &Path, path: &Path) -> Option<(Vec<u8>, SystemTime)> {
    use std::io::Read as _;
    let mut file =
        fgos_durable_file::open_no_reparse(std::fs::OpenOptions::new().read(true), path).ok()?;
    let metadata = file.metadata().ok()?;
    if metadata.len() > MAX_RESULT_BYTES as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    (&mut file)
        .take(MAX_RESULT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= MAX_RESULT_BYTES).then_some((bytes, metadata.modified().ok()?))
}

/// What differs between CLIs; everything else is shared.
pub struct Profile {
    pub cli: &'static str,
    pub exit: ExitCommand,
    /// Gap between typing the brief and pressing Enter. A CLI that reads a
    /// quick text-then-Enter as one paste turns the Enter into a newline.
    pub enter_gap_ms: u64,
    /// The brief goes in one prompt-door send (text plus submit) instead of
    /// typed text, a gap and a separate Enter. For a CLI whose composer
    /// swallows Enter after a long typed paste.
    pub submit_by_prompt_door: bool,
    /// Lowercase wordings of this CLI's folder-trust dialog.
    pub trust_markers: &'static [&'static str],
    /// Start banners this CLI draws over its prompt; one is dismissed before anything is typed.
    pub start_banners: &'static [StartBanner],
    /// Lowercase wordings of a setup screen only a person can finish (a first-run wizard). Never
    /// answered with a key and never a login: the same profile needs the person, not another account.
    pub setup_markers: &'static [&'static str],
    /// Inspects whether the CLI's input box is empty, not empty, or unknown.
    pub composer_state: fn(&str, &Inspection) -> ComposerState,
    /// The text the input box holds, wrapped lines kept; `None` when the screen shows no input box
    /// this profile can read whole.
    pub composer_text: fn(&str) -> Option<String>,
}

/// A start banner and the key that closes it.
pub struct StartBanner {
    /// Lowercase wording specific to the banner, never to the ready screen.
    pub marker: &'static str,
    /// The key name the pane's send-keys takes.
    pub dismiss_key: &'static str,
}

/// The adapter for one CLI.
#[derive(Clone, Copy)]
pub struct Terminal {
    profile: &'static Profile,
}

/// The adapter for an envelope's `agentProtocol.cli`; a CLI without a terminal
/// adapter is refused before launch (`agent-protocol-unsupported`).
pub fn adapter_for(cli: &str) -> Option<Terminal> {
    let profile = match cli.trim().to_ascii_lowercase().as_str() {
        "claude" => &claude::PROFILE,
        "codex" => &codex::PROFILE,
        "agy" => &agy::PROFILE,
        "pi" => &pi::PROFILE,
        "omp" => &omp::PROFILE,
        _ => return None,
    };
    Some(Terminal { profile })
}

/// The provider's refusal the bottom of a screen shows where the agent has stopped: a used-up quota, or
/// an API error.
fn provider_stop_on(screen: &str) -> Option<BlockedReason> {
    let lines = lines_of_interest(screen);
    if lines.iter().any(|line| is_quota_limit(line)) {
        return Some(BlockedReason::UsageLimit);
    }
    lines
        .iter()
        .any(|line| is_provider_error(line))
        .then_some(BlockedReason::ProviderError)
}

/// The provider's own signal in the bottom of a screen (`provider_stop_on`'s window).
fn stop_signal_on(screen: &str) -> Option<ProviderSignal> {
    let lines = lines_of_interest(screen);
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    provider_signal(&lines)
}

fn lines_of_interest(screen: &str) -> Vec<String> {
    bottom_lines(screen, 12)
        .lines()
        .map(|l| l.trim().to_string())
        .collect()
}

impl Terminal {
    pub fn cli(&self) -> &'static str {
        self.profile.cli
    }

    /// The pause between typing a line and pressing Enter.
    pub fn enter_gap_ms(&self) -> u64 {
        self.profile.enter_gap_ms
    }

    pub fn exit_command(&self) -> ExitCommand {
        self.profile.exit
    }

    /// Whether the CLI's input box is empty, so a typed wake never merges with a person's
    /// half-typed text or an unsent draft. Busy panes, dialogs and setups evaluate to
    /// [`ComposerState::Unknown`]. The CLI version plays no part: the screen is what is read.
    pub fn composer_state(&self, screen: &str, inspection: &Inspection) -> ComposerState {
        if self.classify_blocked(screen).is_some() || self.setup_line(screen).is_some() {
            return ComposerState::Unknown;
        }
        if inspection.visible_blocker || inspection.state.as_deref() == Some("blocked") {
            return ComposerState::Unknown;
        }
        if inspection.visible_working || inspection.state.as_deref() == Some("working") {
            return ComposerState::Unknown;
        }
        if has_working_tail(&bottom_lines(screen, 6)) {
            return ComposerState::Unknown;
        }
        (self.profile.composer_state)(screen, inspection)
    }

    /// Whether the input box holds `line` and nothing else, with no dialog or setup on screen.
    /// Whitespace is ignored, so a line the TUI wraps still matches.
    pub fn composer_holds_only(&self, screen: &str, inspection: &Inspection, line: &str) -> bool {
        if inspection.visible_blocker
            || inspection.state.as_deref() == Some("blocked")
            || self.classify_blocked(screen).is_some()
            || self.setup_line(screen).is_some()
        {
            return false;
        }
        (self.profile.composer_text)(screen).is_some_and(|held| squash(&held) == squash(line))
    }

    /// A dialog or error on screen that only a person can clear: a trust dialog or a dead login.
    pub fn classify_blocked(&self, screen: &str) -> Option<BlockedReason> {
        let lowered = bottom_lines(screen, 20).to_lowercase();
        if self
            .profile
            .trust_markers
            .iter()
            .any(|marker| lowered.contains(marker))
        {
            return Some(BlockedReason::TrustDialog);
        }
        lines_of_interest(screen)
            .iter()
            .any(|line| screen_login(line))
            .then_some(BlockedReason::Login)
    }

    /// The screen line that shows a setup screen only a person can finish, as evidence.
    pub fn setup_line(&self, screen: &str) -> Option<String> {
        bottom_lines(screen, 20)
            .lines()
            .find(|line| {
                let lowered = line.to_lowercase();
                self.profile
                    .setup_markers
                    .iter()
                    .any(|marker| lowered.contains(marker))
            })
            .map(|line| line.trim().to_string())
    }

    /// What the screen alone says ends the wait for the prompt: a trust dialog or dead login is
    /// `Blocked`, a setup screen is `NeedsHuman`.
    fn screen_stop(&self, screen: &str) -> Option<Readiness> {
        match self.classify_blocked(screen) {
            Some(reason) => Some(Readiness::Blocked(reason)),
            None => self.setup_line(screen).map(|_| Readiness::NeedsHuman),
        }
    }

    /// What the provider itself said at the bottom of the screen, to read next to `stop_reason`.
    pub fn stop_signal(&self, screen: &str) -> Option<ProviderSignal> {
        stop_signal_on(screen)
    }

    /// Why the agent has stopped on this screen: a blocking dialog, a dead login, a used-up
    /// quota or a provider's API error. Only for the places that already know the agent stopped (an idle screen, a deadline
    /// stop); the screen-only checks (start banner, ready gate, unruled wait) use `screen_stop`,
    /// so quota text left in scrollback never stops a launch.
    pub fn stop_reason(&self, screen: &str) -> Option<BlockedReason> {
        self.classify_blocked(screen)
            .or_else(|| provider_stop_on(screen))
    }

    fn blocked_readiness(&self, io: &mut dyn AgentIo) -> Readiness {
        match io
            .screen()
            .ok()
            .and_then(|screen| self.stop_reason(&screen))
        {
            Some(reason) => Readiness::Blocked(reason),
            None => Readiness::NeedsHuman,
        }
    }

    fn blocked_outcome(&self, io: &mut dyn AgentIo) -> TerminalOutcome {
        match self.blocked_readiness(io) {
            Readiness::Blocked(reason) => TerminalOutcome::Blocked(reason),
            _ => TerminalOutcome::NeedsHuman,
        }
    }

    /// The start banner this CLI draws on the screen, if one is up and no trust dialog, dead
    /// login or setup screen is on it (those are answered by a person, never by a key press).
    fn start_banner_on(&self, io: &mut dyn AgentIo) -> Option<(&'static StartBanner, String)> {
        if self.profile.start_banners.is_empty() {
            return None;
        }
        let screen = io.screen().ok()?;
        if self.screen_stop(&screen).is_some() {
            return None;
        }
        let lowered = bottom_lines(&screen, 20).to_lowercase();
        let banner = self
            .profile
            .start_banners
            .iter()
            .find(|b| lowered.contains(b.marker))?;
        Some((banner, screen))
    }

    /// A ready verdict is only believed when the screen shows no trust dialog,
    /// dead login or setup screen.
    fn ready_gate(&self, io: &mut dyn AgentIo, verdict: Readiness) -> Readiness {
        // A dialog can open over a prompt that already looked ready (codex asks about the folder a
        // moment after its first screen), so the detector is asked again after the settle wait.
        if io
            .inspect()
            .is_ok_and(|seen| seen.visible_blocker || seen.state.as_deref() == Some("blocked"))
        {
            return self.blocked_readiness(io);
        }
        io.screen()
            .ok()
            .and_then(|screen| self.screen_stop(&screen))
            .unwrap_or(verdict)
    }

    /// Wait until the prompt is up and takes input, before the brief is typed.
    ///
    /// The detector says `idle` both for an agent whose prompt is up and, for
    /// an agent it has no screen rule for, for a process that has not drawn
    /// its UI yet. A rule (or a visible idle prompt) is trusted; without one
    /// the screen has to change from the launch and then hold still for a
    /// settle period. A blocking dialog stops the wait at once (typing at it
    /// answers it), and so does a detector with no verdict.
    pub fn await_ready(&self, io: &mut dyn AgentIo, ready_ms: u64) -> Readiness {
        let deadline = io.now_ms() + ready_ms;
        let mut launch_screen: Option<String> = None;
        let mut last_screen: Option<String> = None;
        let mut stable_since: Option<u64> = None;
        let mut unruled_since: Option<u64> = None;
        let mut presses = 0;
        let mut pressed_on: Option<String> = None;
        loop {
            if let Some((banner, screen)) = self.start_banner_on(io) {
                // One key per changed screen, so a stale frame after a press never earns a second.
                if presses < MAX_BANNER_PRESSES && pressed_on.as_ref() != Some(&screen) {
                    // A refused key press leaves the banner up and nothing typed.
                    if io
                        .send(&SendInput {
                            text: None,
                            keys: Some(vec![banner.dismiss_key.to_string()]),
                            submit: false,
                        })
                        .is_err()
                    {
                        return Readiness::NotReady;
                    }
                    presses += 1;
                    // The banner screen is the baseline: the screen under it counts as the prompt drawing.
                    launch_screen = Some(screen.clone());
                    pressed_on = Some(screen);
                    last_screen = None;
                    stable_since = None;
                    unruled_since = None;
                }
                // No verdict is believed while the banner is up.
                if io.now_ms() >= deadline {
                    return Readiness::NotReady;
                }
                io.pause(POLL_MS);
                continue;
            }
            let seen = match io.inspect() {
                Ok(seen) => seen,
                Err(_) => return Readiness::NoDetector,
            };
            let Some(state) = seen.state.as_deref() else {
                return Readiness::NoDetector;
            };
            if seen.visible_blocker || state == "blocked" {
                return self.blocked_readiness(io);
            }
            if state == "idle" && !seen.visible_working {
                if seen.matched_rule || seen.visible_idle {
                    io.pause(PROMPT_SETTLE_MS);
                    // A banner that opened during the settle wait is dealt with at the top of the next pass.
                    if self.start_banner_on(io).is_none() {
                        return self.ready_gate(io, Readiness::Ready);
                    }
                    if io.now_ms() >= deadline {
                        return Readiness::NotReady;
                    }
                    continue;
                }
                let since = *unruled_since.get_or_insert_with(|| io.now_ms());
                let Ok(screen) = io.screen() else {
                    io.pause(PROMPT_SETTLE_MS);
                    return Readiness::Unverified;
                };
                if let Some(stop) = self.screen_stop(&screen) {
                    return stop;
                }
                if io.now_ms().saturating_sub(since) >= UNRULED_READY_MS.min(ready_ms) {
                    return Readiness::Unverified;
                }
                match &launch_screen {
                    None => launch_screen = Some(screen.clone()),
                    Some(launch) if &screen != launch && last_screen.as_ref() == Some(&screen) => {
                        let stable = *stable_since.get_or_insert_with(|| io.now_ms());
                        if io.now_ms().saturating_sub(stable) >= PROMPT_SETTLE_MS {
                            return Readiness::Ready;
                        }
                    }
                    Some(_) => stable_since = None,
                }
                last_screen = Some(screen);
            }
            if io.now_ms() >= deadline {
                return Readiness::NotReady;
            }
            io.pause(POLL_MS);
        }
    }

    fn type_brief(&self, io: &mut dyn AgentIo, message: &str) -> Result<(), IoError> {
        io.send(&SendInput {
            text: Some(message.to_string()),
            keys: None,
            submit: false,
        })
    }

    fn submit_brief(&self, io: &mut dyn AgentIo, message: &str) -> Result<(), IoError> {
        io.send(&SendInput {
            text: Some(message.to_string()),
            keys: None,
            submit: true,
        })
    }

    fn press_enter(&self, io: &mut dyn AgentIo) -> Result<(), IoError> {
        io.send(&SendInput {
            text: None,
            keys: Some(vec!["Enter".to_string()]),
            submit: false,
        })
    }

    /// Deliver the brief and confirm it, re-typing only when sure it was not
    /// taken: the typing call itself failed AND the pane is still showing what
    /// it showed before, idle, with no draft in the composer. At most
    /// `MAX_RESENDS` re-types; a brief whose typing call succeeded is never
    /// typed again, however quiet the screen stays.
    pub fn deliver_brief(
        &self,
        io: &mut dyn AgentIo,
        message: &str,
        outbox: &mut dyn Outbox,
    ) -> TerminalOutcome {
        let before = io.screen().unwrap_or_default();
        let mut resends = 0;
        loop {
            let sent = if self.profile.submit_by_prompt_door {
                self.submit_brief(io, message)
            } else {
                self.type_brief(io, message)
            };
            match sent {
                Ok(()) => {
                    if !self.profile.submit_by_prompt_door {
                        io.pause(self.profile.enter_gap_ms);
                        // A lost Enter leaves the draft in the composer; the confirm loop presses it again.
                        let _ = self.press_enter(io);
                    }
                    return self.confirm_submitted(io, message, outbox);
                }
                Err(_) => {
                    // A refused call may still have reached the CLI; give the
                    // TUI a render interval before judging the pane untouched.
                    io.pause(POLL_MS);
                    if resends >= MAX_RESENDS || !self.surely_untouched(io, message, &before) {
                        return TerminalOutcome::DeliveryUnknown;
                    }
                    resends += 1;
                }
            }
        }
    }

    fn surely_untouched(&self, io: &mut dyn AgentIo, message: &str, before: &str) -> bool {
        let Ok(now) = io.screen() else { return false };
        let Ok(seen) = io.inspect() else { return false };
        now == before
            && seen.state.as_deref() == Some("idle")
            && !seen.visible_working
            && !seen.visible_blocker
            && !draft_still_in_composer(message, &seen.prompt_text, &now)
    }

    /// After the brief is typed, make sure the CLI took it: an unsent draft or
    /// collapsed paste chip left in the composer is submitted with Enter
    /// (bounded, spaced). `Delivered` means the CLI shows working or an empty
    /// composer with the brief echoed in its conversation, or a complete result
    /// already exists; anything else it cannot confirm is `DeliveryUnknown`.
    pub fn confirm_submitted(
        &self,
        io: &mut dyn AgentIo,
        message: &str,
        outbox: &mut dyn Outbox,
    ) -> TerminalOutcome {
        let deadline = io.now_ms() + SUBMIT_CONFIRM_MS;
        let mut enters = 0;
        let mut last_enter: Option<u64> = None;
        let mut no_draft = 0;
        let mut working_since: Option<u64> = None;
        while io.now_ms() < deadline {
            if outbox.newest_complete(io).is_some() {
                return TerminalOutcome::Delivered;
            }
            let seen: Inspection = match io.inspect() {
                Ok(seen) => seen,
                Err(_) => return TerminalOutcome::DeliveryUnknown,
            };
            let Some(state) = seen.state.as_deref() else {
                return TerminalOutcome::DeliveryUnknown;
            };
            if seen.visible_blocker || state == "blocked" {
                return self.blocked_outcome(io);
            }
            // The TUI shows `working` while it takes in a long paste, before the Enter has submitted
            // anything. A working agent counts as having the brief when the composer no longer holds
            // it, or when it keeps working for longer than a paste takes to be ingested.
            if seen.visible_working || state == "working" {
                let screen = io.screen().unwrap_or_default();
                if !self.held_while_working(message, &seen.prompt_text, &screen) {
                    return TerminalOutcome::Delivered;
                }
                let since = *working_since.get_or_insert(io.now_ms());
                if io.now_ms().saturating_sub(since) >= SUBMIT_WORKING_MS {
                    return TerminalOutcome::Delivered;
                }
                io.pause(POLL_MS);
                continue;
            }
            working_since = None;
            let idle = state == "idle";
            let mut screen = String::new();
            if idle {
                // The detector's prompt text can be the window title, not the composer: look at the screen.
                screen = io.screen().unwrap_or_default();
                if seen.prompt_text.is_empty() && has_working_tail(&bottom_lines(&screen, 6)) {
                    return TerminalOutcome::Delivered;
                }
            }
            let draft = idle && draft_still_in_composer(message, &seen.prompt_text, &screen);
            no_draft = if draft { 0 } else { no_draft + 1 };
            if !draft && no_draft >= SUBMIT_NO_DRAFT_POLLS {
                let shown = if screen.is_empty() {
                    io.screen().unwrap_or_default()
                } else {
                    screen
                };
                return if brief_echoed(message, &shown) {
                    TerminalOutcome::Delivered
                } else {
                    TerminalOutcome::DeliveryUnknown
                };
            }
            if draft {
                if enters >= SUBMIT_MAX_ENTERS {
                    return TerminalOutcome::DeliveryUnknown;
                }
                let now = io.now_ms();
                if last_enter.is_none_or(|at| now.saturating_sub(at) >= SUBMIT_ENTER_EVERY_MS) {
                    if self.press_enter(io).is_err() {
                        return TerminalOutcome::DeliveryUnknown;
                    }
                    enters += 1;
                    last_enter = Some(now);
                }
            }
            io.pause(POLL_MS);
        }
        TerminalOutcome::DeliveryUnknown
    }

    /// Whether a working agent's composer still holds `message`. A composer the profile can read off
    /// the screen settles it: while the agent works, the detector's `prompt_text` is whatever region
    /// its rule matched, which can be the conversation with the submitted line echoed in it.
    fn held_while_working(&self, message: &str, prompt_text: &str, screen: &str) -> bool {
        match (self.profile.composer_text)(screen) {
            Some(composer) => draft_still_in_composer(message, &composer, &composer),
            None => draft_still_in_composer(message, prompt_text, screen),
        }
    }

    /// One look while the agent works: a complete result file wins over
    /// anything on screen; otherwise a dialog, a provider limit or a provider's API error the agent
    /// cannot get past ends the wait, named `blocked`. `None` keeps waiting.
    pub fn detect_completed(
        &self,
        io: &mut dyn AgentIo,
        outbox: &mut dyn Outbox,
    ) -> Option<TerminalOutcome> {
        if let Some(result_path) = outbox.newest_complete(io) {
            return Some(TerminalOutcome::Completed { result_path });
        }
        let seen = io.inspect().ok()?;
        let state = seen.state.as_deref()?;
        if seen.visible_blocker || state == "blocked" {
            return Some(self.blocked_outcome(io));
        }
        if state != "working" && !seen.visible_working {
            let screen = io.screen().ok()?;
            if let Some(reason) = provider_stop_on(&screen) {
                return Some(TerminalOutcome::Blocked(reason));
            }
        }
        None
    }
}

/// The brief shows in the conversation: its first or last 24 characters
/// (whitespace removed) are on screen.
fn brief_echoed(message: &str, screen: &str) -> bool {
    let chars: Vec<char> = squash(message).chars().collect();
    if chars.is_empty() {
        return false;
    }
    let head: String = chars.iter().take(24).collect();
    let tail: String = chars[chars.len().saturating_sub(24)..].iter().collect();
    let screen = squash(screen);
    screen.contains(&head) || screen.contains(&tail)
}
