//! The verbs: `ask`, `answer`, `ack`, `cancel`, `list` and `show`. Each runs over the ports (the log and the
//! caller), refuses by name, and refreshes the per-machine view `.fgos/cache/questions.json` only after
//! writes. Reads render the stream's fold without changing any file.

use crate::caller::{Caller, CallerSource};
use crate::facts::Facts;
use crate::notifier::{Notifier, OwnerMailbox};
use crate::record::{
    Acked, AnswerPayload, Answered, Asked, Asker, Cancelled, Defaulted, DeliveryPending,
    QuestionOption, Recipient, ACKED, ANSWERED, ASKED, CANCELLED, DEFAULTED, DELIVERY_PENDING,
};
use crate::refcheck;
use crate::refusal::Refusal;
use crate::shape;
use crate::store::{fold, Fold, Question, QuestionLog, State};
use crate::time::{format_utc_millis, parse_rfc3339_millis};
use serde_json::{json, Value};
use std::path::Path;

/// The view file under the cache directory.
pub const VIEW_FILE: &str = "questions.json";

/// The one owner. `by` of every answer.
const OWNER: &str = "owner";
/// With `SECRETARY_ROLE`, the head role prefixes that may cancel a question they did not ask (`may_cancel`): a
/// session holding one keeps the owner's queue honest, so a question whose asker has ended does not sit open
/// forever.
const SUPERVISOR_ROLE: &str = "head:supervisor";
const SECRETARY_ROLE: &str = "head:secretary";
/// The persona whose `answer` records the owner's word on a question of its own discussion.
const SHAPER_PERSONA: &str = "shaper";
/// The route (`via`) of an answer the Claude Code hook read from the asking session's `AskUserQuestion` result.
pub const HOOK_CLAUDE_ROUTE: &str = "hook:claude";
/// The route of a click a confined head's hook forwarded over its request socket, when the host found the prompt in
/// the head's own transcript.
pub const HOOK_CLAUDE_FORWARDED_ROUTE: &str = "hook:claude-forwarded";
/// As [`HOOK_CLAUDE_FORWARDED_ROUTE`], when the head's launch declared no session folder, so nothing was checked.
pub const HOOK_CLAUDE_UNCHECKED_ROUTE: &str = "hook:claude-forwarded-unchecked";

/// How the asking session's `AskUserQuestion` result reached the door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickRoute {
    /// The session's own hook wrote the store.
    Hook,
    /// A confined head's hook asked the host; `checked` says the host found the prompt in the head's transcript.
    Forwarded { checked: bool },
}

impl ClickRoute {
    fn via(self) -> &'static str {
        match self {
            Self::Hook => HOOK_CLAUDE_ROUTE,
            Self::Forwarded { checked: true } => HOOK_CLAUDE_FORWARDED_ROUTE,
            Self::Forwarded { checked: false } => HOOK_CLAUDE_UNCHECKED_ROUTE,
        }
    }
}
/// The route (`via`) of an answer an agent recorded on the owner's word (`--on-word-of`); not a human route.
pub const AGENT_ROUTE: &str = "agent";

/// What a verb returns. Once an event is in the store the verb is not failed: a later step that fails
/// (re-reading the stream, rewriting the view, the cancel of a superseded question) becomes `warning`,
/// so a caller never retries a write that already happened.
#[derive(Debug)]
pub struct Done<T> {
    pub value: T,
    pub warning: Option<String>,
}

/// Which questions `list` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Open,
    Answered,
    All,
}

#[derive(Debug)]
pub struct Listing {
    /// How many questions wait for the owner.
    pub needs_you: usize,
    pub questions: Vec<Question>,
}

/// One option as the owner reads it: the letter of its place on screen and the option itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownOption<'a> {
    /// `A` for the first option shown, `B` for the second, and so on.
    pub letter: char,
    pub option: &'a QuestionOption,
}

/// The options in the order the owner reads them: the recommended one first, then the rest as the asker wrote
/// them. This one order gives both the display and the letter the owner answers with, so the two cannot drift.
/// The contract allows at most four options, so the places an answer can name are `A` to `D`; a longer list read
/// from an older record wraps the letter.
pub fn shown_options(options: &[QuestionOption]) -> Vec<ShownOption<'_>> {
    let (recommended, rest): (Vec<_>, Vec<_>) = options
        .iter()
        .partition(|option| option.recommended == Some(true));
    recommended
        .into_iter()
        .chain(rest)
        .enumerate()
        .map(|(index, option)| ShownOption {
            letter: char::from(b'A' + (index % 26) as u8),
            option,
        })
        .collect()
}

/// The words of a label an asker lettered by hand (`B. Keeper's lead ...`): the letter `A` to `D`, a dot and an
/// optional space are dropped, so the display can give the label the letter of its place instead.
fn hand_lettered(label: &str) -> Option<&str> {
    let mut characters = label.chars();
    let letter = characters.next()?;
    if !matches!(letter, 'A'..='D') {
        return None;
    }
    let rest = characters.as_str().strip_prefix('.')?;
    let words = rest.strip_prefix(' ').unwrap_or(rest);
    (!words.trim().is_empty()).then_some(words)
}

/// A shown option's label: the letter of its place on screen, a dot and the option's own words. A letter the asker
/// wrote by hand in front of the label is replaced by the letter of the place the option holds now, so a label is
/// never lettered twice and never carries a place it no longer holds.
pub fn shown_label(shown: &ShownOption<'_>) -> String {
    let prefix = format!("{}.", shown.letter);
    let label = shown.option.label.as_str();
    match hand_lettered(label) {
        Some(words) => format!("{prefix} {}", words.trim()),
        None => format!("{prefix} {label}"),
    }
}

/// The option a `--option` value names: an option whose label is exactly the value, or the option at the place on
/// screen a single letter `A` to `D` (in either case) names. An exact label is matched first, so a label that is
/// itself one letter (`B`) names its own option, and the letter is the way to name a place. A letter past the last
/// option, and any letter past `D`, names nothing.
pub fn resolve_option<'a>(
    options: &'a [QuestionOption],
    value: &str,
) -> Option<&'a QuestionOption> {
    if let Some(named) = options.iter().find(|option| option.label == value) {
        return Some(named);
    }
    let mut characters = value.trim().chars();
    let letter = characters.next()?.to_ascii_uppercase();
    if characters.next().is_none() && matches!(letter, 'A'..='D') {
        if let Some(shown) = shown_options(options).get((letter as u8 - b'A') as usize) {
            return Some(shown.option);
        }
    }
    None
}

/// The wiring of one call.
pub struct Questions<'a> {
    pub log: &'a dyn QuestionLog,
    pub caller: &'a dyn CallerSource,
    /// The clock, id mint, role rule and checkout head.
    pub facts: &'a dyn Facts,
    /// The caller's own checkout root: a ref is checked here.
    pub checkout: &'a Path,
    /// `.fgos/cache` of the project.
    pub cache_dir: &'a Path,
}

fn platform(log: &dyn QuestionLog) -> Result<(), Refusal> {
    if log.platform_supported() {
        Ok(())
    } else {
        Err(Refusal::new(
            "store-unsupported-platform",
            "the Store does not run on this platform, so questions are unavailable",
        ))
    }
}

fn unknown(id: &str) -> Refusal {
    Refusal::new("question-unknown", format!("no question has the id {id}"))
}

fn not_open(id: &str, verb: &str, state: State) -> Refusal {
    Refusal::new(
        "question-not-open",
        format!("{id} is {state:?}, which `{verb}` does not take").to_lowercase(),
    )
}

/// Whether the caller holds at least one `head:` role that the question's asker held.
fn same_head_role(caller: &Caller, question: &Question) -> bool {
    question
        .asked
        .asker
        .head_roles()
        .any(|role| caller.roles.iter().any(|own| own == role))
}

/// Who may ack a question (and whose own question `ask --supersedes` may cancel): the asker session; a session
/// holding the same `head:` role; any head session for a migrated question or one whose asker held no `head:` role.
fn may_close(caller: &Caller, question: &Question) -> bool {
    let asker = &question.asked.asker;
    if caller.session_id == asker.session_id {
        return true;
    }
    if same_head_role(caller, question) {
        return true;
    }
    (question.asked.migrated || asker.head_roles().next().is_none()) && caller.is_head()
}

/// Who may cancel: everyone who may ack, plus a session holding a `head:supervisor*` or `head:secretary*` role.
/// Those two heads close a moot question whatever its asker's state, because they watch the plans around it.
fn may_cancel(caller: &Caller, question: &Question) -> bool {
    may_close(caller, question)
        || caller
            .head_roles()
            .any(|role| role.starts_with(SUPERVISOR_ROLE) || role.starts_with(SECRETARY_ROLE))
}

fn not_asker(id: &str) -> Refusal {
    Refusal::new(
        "not-asker",
        format!(
            "only the asker, a session of the asker's head role or (for a migrated question) a head may ack {id}"
        ),
    )
}

fn not_asker_cancel(id: &str) -> Refusal {
    Refusal::new(
        "not-asker",
        format!(
            "only the asker, a session of the asker's head role, a head:supervisor or head:secretary session or (for a migrated question) a head may cancel {id}"
        ),
    )
}

/// Checks an answer and returns the label of the option it names, which is what the record keeps: the option's
/// own label, or the letter at that place on screen. A question with no options keeps a free-text option.
fn check_answer<'a>(
    question: &'a Question,
    option: Option<&'a str>,
    text: Option<&str>,
) -> Result<Option<&'a str>, Refusal> {
    let Some(value) = option else {
        if text.is_none() {
            return Err(Refusal::incomplete(
                "an answer needs option, text or both",
                vec!["option|text".into()],
            ));
        }
        return Ok(None);
    };
    let options = &question.asked.parts.options;
    if options.is_empty() {
        return Ok(Some(value));
    }
    resolve_option(options, value)
        .map(|chosen| Some(chosen.label.as_str()))
        .ok_or_else(|| {
            Refusal::unclear(
                "option",
                "must be the label of one of the options, or the letter A to D of its place on screen",
            )
        })
}

fn io_refusal(detail: impl Into<String>) -> Refusal {
    Refusal::new("store-io", detail)
}

impl Questions<'_> {
    fn read(&self) -> Result<Fold, Refusal> {
        self.log.folded()
    }

    /// Rewrites the view with a durable replace.
    fn refresh_view(&self, fold: &Fold) -> Option<String> {
        let view = json!({
            "v": 1,
            "questions": fold.questions().collect::<Vec<_>>(),
        });
        let bytes = match serde_json::to_vec(&view) {
            Ok(bytes) => bytes,
            Err(e) => return Some(format!("{VIEW_FILE}: {e}")),
        };
        let write = self.facts.replace_file(self.cache_dir, VIEW_FILE, &bytes);
        write.err().map(|e| format!("{VIEW_FILE}: {e}"))
    }

    /// Re-reads the stream after a write so the view carries it. Never fails: the write is done.
    fn finish<T>(&self, value: T) -> Result<Done<T>, Refusal> {
        self.finish_with(value, None)
    }

    fn finish_with<T>(&self, value: T, earlier: Option<String>) -> Result<Done<T>, Refusal> {
        let later = match self.read() {
            Ok(fold) => self.refresh_view(&fold),
            Err(refusal) => Some(format!(
                "{VIEW_FILE} not refreshed: {}: {}",
                refusal.code, refusal.detail
            )),
        };
        let warning = match (earlier, later) {
            (Some(a), Some(b)) => Some(format!("{a}; {b}")),
            (a, b) => a.or(b),
        };
        Ok(Done { value, warning })
    }

    fn append<P: serde::Serialize>(&self, event_type: &str, payload: &P) -> Result<(), Refusal> {
        let payload =
            serde_json::to_value(payload).map_err(|e| io_refusal(format!("event payload: {e}")))?;
        self.log.append(event_type, payload)
    }

    /// Checks the input and the ref, fills the asker, mints the id and appends `questions.asked`; with
    /// `supersedes`, cancels the old question with reason `superseded:<new id>`. Returns the new id.
    pub fn ask(&self, input: &Value) -> Result<Done<String>, Refusal> {
        self.ask_with_notifier(input, &OwnerMailbox)
    }

    /// Uses the registered outbound channel adapter. Delivery failures never undo
    /// or fail a durable ask: the pending record and warning expose them instead.
    pub fn ask_with_notifier(
        &self,
        input: &Value,
        notifier: &dyn Notifier,
    ) -> Result<Done<String>, Refusal> {
        platform(self.log)?;
        let caller = self.caller.caller()?;
        let checked = shape::check(self.facts, input)?;
        let origin = refcheck::check(self.facts, self.checkout, &checked.reference)?;
        let fold = self.read()?;
        if let Some(old) = &checked.supersedes {
            let question = fold.get(old).ok_or_else(|| unknown(old))?;
            if !matches!(
                question.state,
                State::Open | State::Defaulted | State::Answered
            ) {
                return Err(not_open(old, "supersede", question.state));
            }
            if !may_close(&caller, question) {
                return Err(not_asker(old));
            }
        }
        let id = self
            .facts
            .mint_question_id()
            .map_err(|e| io_refusal(format!("minting a question id: {e}")))?;
        let now = self.facts.now();
        let boundary = checked.parsed_boundary();
        let asked = Asked {
            id: id.clone(),
            to: checked.to,
            asked_at: now.clone(),
            asker: Asker {
                session_id: caller.session_id.clone(),
                handle: caller.handle.clone(),
                roles: caller.roles.clone(),
                persona: caller.persona.clone(),
                pane: caller.pane.clone(),
                machine: caller.machine.clone(),
            },
            stage: checked.stage,
            origin,
            headline: checked.headline,
            blocks: checked.blocks,
            parts: checked.parts,
            migrated: checked.migrated,
            supersedes: checked.supersedes.clone(),
            deadline: checked.deadline,
            boundary,
        };
        self.append(ASKED, &asked)?;
        let mut earlier = notifier.deliver(&asked).err().map(|refusal| {
            let pending = DeliveryPending {
                id: id.clone(),
                reason: refusal.code.clone(),
                at: now.clone(),
            };
            match self.append(DELIVERY_PENDING, &pending) {
                Ok(()) => format!(
                    "{id} delivery pending: {}: {}",
                    refusal.code, refusal.detail
                ),
                Err(error) => format!(
                    "{id} delivery pending: {}; pending record not written: {error}",
                    refusal.code
                ),
            }
        });
        // The new question is written; a refused cancel leaves the old one open and is reported, not
        // failed, so a retry does not ask twice.
        if let Some(old) = checked.supersedes {
            let cancel = self.append(
                CANCELLED,
                &Cancelled {
                    id: old.clone(),
                    by: caller.handle,
                    reason: format!("superseded:{id}"),
                    at: now,
                },
            );
            if let Err(refusal) = cancel {
                let warning = format!(
                    "{old} is still open, its cancel was refused: {}: {}; run cancel on it",
                    refusal.code, refusal.detail
                );
                earlier = Some(match earlier {
                    Some(delivery) => format!("{delivery}; {warning}"),
                    None => warning,
                });
            }
        }
        self.finish_with(id, earlier)
    }

    /// Appends `questions.answered` once. Only the owner answers: an agent CLI among the caller's process
    /// ancestors refuses, except the secretary head through its socket (`source` `secretary`) and a shaper
    /// recording what the owner said about a question it asked on its own discussion (`source` `shaper`: the
    /// caller's persona is `shaper`, the question's asker holds the calling `head:` role, and the question's ref
    /// names the discussion whose branch its checkout is on). `source` is the route and is kept as `via`; one
    /// other than these and `gateway:<caller>` gives no exemption. Any other agent records the owner's word
    /// when it names where the owner said it (`on_word_of`, owner answer A to q-bxmxnspogs, 2026-12-20): the
    /// event keeps the caller as `writer`, the source as `onWordOf` and the route as `via` `agent`, which is
    /// never a human route, so it grants no gate; without the source the call is refused
    /// `on-word-of-required`.
    pub fn answer(
        &self,
        id: &str,
        option: Option<&str>,
        text: Option<&str>,
        source: Option<&str>,
        on_word_of: Option<&str>,
    ) -> Result<Done<()>, Refusal> {
        platform(self.log)?;
        let caller = self.caller.caller()?;
        let on_word_of = on_word_of.map(str::trim).filter(|s| !s.is_empty());
        let mut agent_route = false;
        let owner = match source {
            Some("secretary") => caller
                .roles
                .iter()
                .any(|role| role.starts_with(SECRETARY_ROLE)),
            Some("shaper") => {
                caller.persona.as_deref() == Some(SHAPER_PERSONA)
                    && self.read()?.get(id).is_some_and(|question| {
                        same_head_role(&caller, question)
                            && refcheck::is_own_discussion(
                                self.facts,
                                self.checkout,
                                &question.asked.origin,
                                &caller.roles,
                            )
                    })
            }
            Some(route) if route.starts_with("gateway:") => !caller.is_agent,
            _ => {
                agent_route = caller.is_agent;
                true
            }
        };
        if agent_route && on_word_of.is_none() {
            return Err(Refusal::new(
                "on-word-of-required",
                "an agent records the owner's answer only with --on-word-of naming where the owner said it (a message, a chat or a question)",
            ));
        }
        if !owner {
            return Err(Refusal::new(
                "answer-not-owner",
                "only the owner answers a question: an agent CLI is among this caller's process ancestors. For your own question, ask the owner with AskUserQuestion carrying its [q-id]; the click is recorded",
            ));
        }
        let (option, text) = (
            option.filter(|s| !s.is_empty()),
            text.filter(|s| !s.is_empty()),
        );
        let fold = self.read()?;
        let question = fold.get(id).ok_or_else(|| unknown(id))?;
        match question.state {
            State::Open | State::Defaulted => {}
            State::Acked if question.answer.is_none() => {}
            State::Answered | State::Acked => {
                return Err(Refusal::new(
                    "question-already-answered",
                    format!("{id} already has an answer"),
                ))
            }
            State::Cancelled => return Err(not_open(id, "answer", question.state)),
        }
        let option = check_answer(question, option, text)?;
        self.append(
            ANSWERED,
            &Answered {
                id: id.to_owned(),
                option: option.map(str::to_owned),
                text: text.map(str::to_owned),
                by: OWNER.to_owned(),
                via: if agent_route {
                    Some(AGENT_ROUTE.to_owned())
                } else {
                    source.map(str::to_owned)
                },
                answered_at: self.facts.now(),
                answerer: None,
                channel: None,
                untrusted: false,
                writer: caller.is_agent.then(|| caller.session_id.clone()),
                on_word_of: on_word_of.filter(|_| agent_route).map(str::to_owned),
            },
        )?;
        self.finish(())
    }

    /// Records the option the owner picked in the asking session's own `AskUserQuestion` prompt, as the Claude
    /// Code hook read it from the tool's result: `questions.answered` with `by` the owner and `via` the route's. The
    /// question must be open, asked by the calling session or by a `head:` role it holds (a rotation successor), and
    /// `selected` must name one of its options ([`resolve_option`]); otherwise nothing is written and the refusal
    /// names why (`question-unknown`, `question-not-open`, `not-asker`, `question-unclear`). The caller-ancestry rule
    /// of [`Self::answer`] does not apply: the answer is the tool result the agent CLI recorded, not a verb an agent
    /// typed (the limits the spec states).
    pub fn answer_from_tool_result(
        &self,
        id: &str,
        selected: &str,
        route: ClickRoute,
    ) -> Result<Done<()>, Refusal> {
        platform(self.log)?;
        let caller = self.caller.caller()?;
        let fold = self.read()?;
        let question = fold.get(id).ok_or_else(|| unknown(id))?;
        if question.state != State::Open {
            return Err(not_open(id, "answer_from_tool_result", question.state));
        }
        if question.asked.asker.session_id != caller.session_id
            && !same_head_role(&caller, question)
        {
            return Err(Refusal::new(
                "not-asker",
                format!(
                    "{id} was asked by another session; only its asker's own prompt answers it"
                ),
            ));
        }
        let option = resolve_option(&question.asked.parts.options, selected).ok_or_else(|| {
            Refusal::unclear(
                "option",
                "the selected text is none of the question's options",
            )
        })?;
        self.append(
            ANSWERED,
            &Answered {
                id: id.to_owned(),
                option: Some(option.label.clone()),
                text: None,
                by: OWNER.to_owned(),
                via: Some(route.via().to_owned()),
                answered_at: self.facts.now(),
                answerer: None,
                channel: None,
                untrusted: false,
                // A forwarded click keeps who sent it, for audit.
                writer: (route != ClickRoute::Hook).then(|| caller.session_id.clone()),
                on_word_of: None,
            },
        )?;
        self.finish(())
    }

    /// Accepts an attestation from a trusted channel adapter, not raw webhook
    /// identity claims. Signature checking is the gateway adapter's responsibility.
    /// Content stays untrusted even when the answerer's identity was verified.
    pub fn answer_external(
        &self,
        id: &str,
        answerer: &Recipient,
        payload: &AnswerPayload,
        channel: &str,
    ) -> Result<Done<()>, Refusal> {
        platform(self.log)?;
        let fold = self.read()?;
        let question = fold.get(id).ok_or_else(|| unknown(id))?;
        if !(matches!(question.state, State::Open | State::Defaulted)
            || (question.state == State::Acked && question.answer.is_none()))
        {
            return Err(not_open(id, "answer_external", question.state));
        }
        if question.asked.to.as_ref() != Some(answerer) {
            return Err(Refusal::new(
                "answerer-mismatch",
                "the channel's attested answerer is not this question's recipient",
            ));
        }
        if channel.trim().is_empty() {
            return Err(Refusal::incomplete(
                "an external answer needs a channel",
                vec!["channel".into()],
            ));
        }
        let option = payload.option.as_deref().filter(|s| !s.is_empty());
        let text = payload.text.as_deref().filter(|s| !s.is_empty());
        let option = check_answer(question, option, text)?;
        self.append(
            ANSWERED,
            &Answered {
                id: id.to_owned(),
                option: option.map(str::to_owned),
                text: text.map(str::to_owned),
                by: answerer.reference().to_owned(),
                via: None,
                answered_at: self.facts.now(),
                answerer: Some(answerer.clone()),
                channel: Some(channel.to_owned()),
                untrusted: true,
                writer: None,
                on_word_of: None,
            },
        )?;
        self.finish(())
    }

    /// Appends `questions.acked`: the asker confirms it received the answer.
    pub fn ack(&self, id: &str) -> Result<Done<()>, Refusal> {
        platform(self.log)?;
        let caller = self.caller.caller()?;
        let fold = self.read()?;
        let question = fold.get(id).ok_or_else(|| unknown(id))?;
        if !may_close(&caller, question) {
            return Err(not_asker(id));
        }
        if !matches!(question.state, State::Answered | State::Defaulted) {
            return Err(not_open(id, "ack", question.state));
        }
        self.append(
            ACKED,
            &Acked {
                id: id.to_owned(),
                by: caller.handle,
                at: self.facts.now(),
            },
        )?;
        self.finish(())
    }

    /// Appends `questions.cancelled` for a question that is open or answered. The record names the closer as `by`
    /// and keeps the reason; no answer is written.
    pub fn cancel(&self, id: &str, reason: &str) -> Result<Done<()>, Refusal> {
        platform(self.log)?;
        let caller = self.caller.caller()?;
        if reason.trim().is_empty() {
            return Err(Refusal::incomplete(
                "a cancel needs --reason",
                vec!["reason".into()],
            ));
        }
        let fold = self.read()?;
        let question = fold.get(id).ok_or_else(|| unknown(id))?;
        if !may_cancel(&caller, question) {
            return Err(not_asker_cancel(id));
        }
        if !matches!(
            question.state,
            State::Open | State::Defaulted | State::Answered
        ) {
            return Err(not_open(id, "cancel", question.state));
        }
        self.append(
            CANCELLED,
            &Cancelled {
                id: id.to_owned(),
                by: caller.handle,
                reason: reason.to_owned(),
                at: self.facts.now(),
            },
        )?;
        self.finish(())
    }

    /// The questions of `which`, with how many wait for the owner.
    pub fn list(&self, which: Which) -> Result<Done<Listing>, Refusal> {
        platform(self.log)?;
        let fold = match which {
            Which::Open => self.log.folded_in(&[State::Open])?,
            Which::Answered => self.log.folded_in(&[State::Open, State::Answered])?,
            Which::All => self.read()?,
        };
        let needs_you = fold
            .questions()
            .filter(|q| q.state == State::Open && q.asked.to.is_none())
            .count();
        let questions = fold
            .questions()
            .filter(|q| match which {
                Which::Open => q.state == State::Open,
                Which::Answered => q.state == State::Answered,
                Which::All => true,
            })
            .cloned()
            .collect();
        Ok(Done {
            warning: None,
            value: Listing {
                needs_you,
                questions,
            },
        })
    }

    /// One question with its conflicts.
    pub fn show(&self, id: &str) -> Result<Done<Question>, Refusal> {
        platform(self.log)?;
        let fold = self.read()?;
        let question = fold.get(id).ok_or_else(|| unknown(id))?.clone();
        Ok(Done {
            warning: None,
            value: question,
        })
    }
}

/// One open decision question that will be defaulted: asked on this machine, no `boundary`, a stated default.
struct Defaultable {
    id: String,
    default_text: String,
    deadline: String,
    deadline_ms: i64,
}

/// The questions `apply_due_defaults` may default, each with its deadline (`asked.deadline`, else
/// `askedAt + default_after_minutes`). The one place the eligibility rules live; `[]` when the switch is 0.
fn defaultable(
    log: &dyn QuestionLog,
    machine: &str,
    default_after_minutes: u64,
) -> Result<Vec<Defaultable>, Refusal> {
    if default_after_minutes == 0 {
        return Ok(Vec::new());
    }
    platform(log)?;
    let default_after_ms = i64::try_from(default_after_minutes)
        .ok()
        .and_then(|minutes| minutes.checked_mul(60_000))
        .ok_or_else(|| Refusal::unclear("default_after_minutes", "duration overflow"))?;
    let folded = fold(&log.read()?);
    let mut found = Vec::new();
    for question in folded.questions() {
        if question.state != State::Open || question.answer.is_some() {
            continue;
        }
        let asked = &question.asked;
        if asked.asker.machine != machine || asked.boundary.is_some() {
            continue;
        }
        if shape::is_exempt(&asked.stage, &asked.origin.value, asked.migrated)
            || asked.parts.options.is_empty()
        {
            continue;
        }
        let Some(default_text) = asked
            .parts
            .default
            .as_deref()
            .filter(|text| !text.trim().is_empty())
        else {
            continue;
        };
        let (deadline, deadline_ms) = match &asked.deadline {
            Some(own) => {
                let Some(ms) = parse_rfc3339_millis(own) else {
                    continue;
                };
                (own.clone(), ms)
            }
            None => {
                let Some(asked_ms) = parse_rfc3339_millis(&asked.asked_at) else {
                    continue;
                };
                let Some(ms) = asked_ms.checked_add(default_after_ms) else {
                    continue;
                };
                let Some(formatted) = format_utc_millis(ms) else {
                    continue;
                };
                (formatted, ms)
            }
        };
        found.push(Defaultable {
            id: asked.id.clone(),
            default_text: default_text.to_owned(),
            deadline,
            deadline_ms,
        });
    }
    Ok(found)
}

/// The deadline (milliseconds) of each open question that will be defaulted, in ask order: what the scheduler
/// raises a `due` event for. The same questions `apply_due_defaults` applies, so an event and a default never
/// disagree about which questions have a deadline.
pub fn default_deadlines(
    log: &dyn QuestionLog,
    machine: &str,
    default_after_minutes: u64,
) -> Result<Vec<(String, i64)>, Refusal> {
    Ok(defaultable(log, machine, default_after_minutes)?
        .into_iter()
        .map(|q| (q.id, q.deadline_ms))
        .collect())
}

/// Appends one `questions.defaulted` event for each question `defaultable` names whose deadline is at or before
/// `now`. Returns the ids defaulted in ask order. When `default_after_minutes` is 0, nothing is appended (own
/// deadlines included). Idempotent: questions already defaulted, answered, acked or cancelled are skipped.
pub fn apply_due_defaults(
    log: &dyn QuestionLog,
    machine: &str,
    now: &str,
    default_after_minutes: u64,
) -> Result<Vec<String>, Refusal> {
    let candidates = defaultable(log, machine, default_after_minutes)?;
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let now_ms = parse_rfc3339_millis(now)
        .ok_or_else(|| Refusal::unclear("now", "must be an RFC 3339 UTC instant"))?;
    let mut applied = Vec::new();
    for question in candidates.into_iter().filter(|q| q.deadline_ms <= now_ms) {
        let payload = serde_json::to_value(Defaulted {
            id: question.id.clone(),
            at: now.to_owned(),
            default: question.default_text,
            deadline: question.deadline,
        })
        .map_err(|e| io_refusal(format!("event payload: {e}")))?;
        log.append(DEFAULTED, payload)?;
        applied.push(question.id);
    }
    Ok(applied)
}
