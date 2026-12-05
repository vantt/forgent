//! The refusal policies checked at `send` (spec §5.3), in the fixed order of
//! plan decision 4; the first that fails wins. A refused message is never
//! recorded, but the attempt itself is counted first, so refused attempts
//! count toward the session budget and the lifetime cap.
use crate::ack::{AckStage, AckWatch};
use crate::counters::Account;
use crate::delivery::{Recipient, Refusal, SendRequest};
use crate::envelope::{Header, MessageState};
use crate::ids::{Cli, Generation, IdSource, MessageId, ShortName, WriterKey};
use crate::limits::Limits;
use crate::names::ResolveRefusal;
use crate::state::MailboxState;
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// `<key>@<generation>` of a registered sender: one lifetime count, never
/// reset; a new generation is a new key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LifetimeKey(String);

impl LifetimeKey {
    pub(crate) fn new(key: &WriterKey, generation: Generation) -> Self {
        Self(format!("{}@{}", key.as_str(), generation.get()))
    }

    /// The count of a sender on another machine, which has no generation here.
    pub(crate) fn remote(machine: &str, from: &WriterKey) -> Self {
        Self(format!("~{machine}/{}@0", from.as_str()))
    }

    /// Whether this count belongs to `key`, in any generation if `None`.
    pub(crate) fn is_of(&self, key: &WriterKey, generation: Option<Generation>) -> bool {
        match generation {
            Some(generation) => *self == Self::new(key, generation),
            None => self.0.split('@').next() == Some(key.as_str()),
        }
    }
}

/// A message bound for a session on another machine.
pub struct RemoteSend<'a> {
    pub from: &'a WriterKey,
    pub body_bytes: u64,
    /// The wire's own body cap; the effective cap is the smaller of this and
    /// `mailbox.maxBodyBytes`.
    pub max_body_bytes: u64,
    /// The label counters use for the recipient, for example `name@machine`.
    pub to: &'a str,
    /// The acknowledgement the sender asks for, if any.
    pub ack: Option<RemoteAck<'a>>,
}

/// A request for an acknowledgement of a message bound for another machine:
/// the sender watches it until the recipient's reply names it.
pub struct RemoteAck<'a> {
    pub within_sec: u64,
    /// The recipient's session id on its own machine.
    pub to: &'a WriterKey,
    /// The recipient's machine.
    pub machine: &'a str,
    /// The message of this record the send answers, when it does: a reply
    /// is never itself a request, as for a same-machine send.
    pub reply_to: Option<&'a MessageId>,
}

/// What a send that passed every check records.
pub(crate) struct Admitted {
    /// The role the mail is held for: the sender's own role intent, or the
    /// role an ended head held when the mail answers it.
    pub to_role: Option<String>,
    /// The sender's role as stamped on the mail: `from_role` when valid.
    pub reply_role: Option<String>,
    /// Set when the mail went to the role of an ended session it named.
    pub inherited_role: Option<String>,
    pub to: WriterKey,
    pub to_name: ShortName,
    pub to_generation: Generation,
    pub to_cli: Cli,
    pub to_head: String,
    /// Index of the derived parent in the header list.
    pub parent: Option<usize>,
    pub depth: u32,
}

impl MailboxState {
    /// The binding whose short name or key is exactly `query`, with the head
    /// role stamped on its latest role-carrying mail (`reply_role`), when the
    /// store judged that head dead; `None` when the binding is live or its
    /// mail never carried a role.
    fn ended_role_binding(
        &self,
        query: &str,
        dead: &std::collections::BTreeSet<WriterKey>,
        limits: &Limits,
    ) -> Option<(&crate::registry::Binding, String)> {
        let binding = self.bindings().find(|b| {
            dead.contains(&b.key) && (b.name.as_str() == query || b.key.as_str() == query)
        })?;
        let role = self
            .stamped_role(&binding.key)
            .filter(|r| valid_role(r, limits))?;
        Some((binding, role))
    }

    /// The binding of the head the store judged dead whose latest role-stamped
    /// mail names `role`, the most recent such head: where mail for a role
    /// with no live holder is kept until the role's next holder drains.
    fn ended_binding_of_role(
        &self,
        role: &str,
        dead: &std::collections::BTreeSet<WriterKey>,
        limits: &Limits,
    ) -> Option<&crate::registry::Binding> {
        if !valid_role(role, limits) {
            return None;
        }
        self.messages
            .iter()
            .rev()
            .filter(|h| h.reply_role.as_deref() == Some(role) && dead.contains(&h.from))
            .find(|h| self.stamped_role(&h.from).as_deref() == Some(role))
            .and_then(|h| self.binding(&h.from))
    }

    /// The role stamped on the latest mail `key` sent that carried one.
    fn stamped_role(&self, key: &WriterKey) -> Option<String> {
        self.messages
            .iter()
            .rev()
            .find(|h| &h.from == key && h.reply_role.is_some())?
            .reply_role
            .clone()
    }
}

/// Whether `role` is Identity's bounded `kind:name` form within the header
/// length cap, so no JSON escaping can inflate a header.
fn valid_role(role: &str, limits: &Limits) -> bool {
    role.len() <= limits.frame.max_header_chars as usize
        && role.split_once(':').is_some_and(|(kind, name)| {
            !kind.is_empty()
                && kind.bytes().all(|b| b.is_ascii_lowercase())
                && !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        })
}

/// Whether `header` went from `to` to `from`'s current generation.
fn offered_to(
    header: &Header,
    to: &WriterKey,
    from: &WriterKey,
    from_generation: Option<Generation>,
) -> bool {
    &header.from == to && &header.to == from && Some(header.to_generation) == from_generation
}

pub(crate) fn pending(header: &Header) -> bool {
    matches!(
        header.state,
        MessageState::Recorded | MessageState::InFlight { .. }
    )
}

impl MailboxState {
    /// Counts the attempt toward the rolling budget and, for a registered
    /// sender, the lifetime cap. Runs before any check.
    pub(crate) fn count_attempt(
        &mut self,
        account: &Account,
        from: &WriterKey,
        from_generation: Option<Generation>,
        now: Timestamp,
        limits: &Limits,
    ) {
        let lifetime = from_generation.map(|generation| LifetimeKey::new(from, generation));
        self.count_attempt_for(account, lifetime, now, limits);
    }

    /// [`MailboxState::count_attempt`] for a sender whose lifetime count is
    /// `lifetime` (`None` for the one identity no lifetime cap brakes).
    pub(crate) fn count_attempt_for(
        &mut self,
        account: &Account,
        lifetime: Option<LifetimeKey>,
        now: Timestamp,
        limits: &Limits,
    ) {
        let attempts = self.budget.entry(account.clone()).or_default();
        attempts.push_back(now);
        while attempts
            .front()
            .is_some_and(|at| now.is_past(*at, limits.human.fallback_window_sec))
        {
            attempts.pop_front();
        }
        while attempts.len() > limits.session.budget as usize + 1 {
            attempts.pop_front();
        }
        if let Some(key) = lifetime {
            let count = self.lifetime.entry(key).or_insert(0);
            *count = count.saturating_add(1);
        }
    }

    /// Admits a message that leaves this machine: counts the attempt, then
    /// checks the sender key, the body against the wire's own cap (at most
    /// `mailbox.maxBodyBytes`), the rolling budget and the lifetime cap, in
    /// the order of a local send. The message is not recorded here (its
    /// header lives on the receiving machine); a refusal bumps the counters
    /// under the label `req.to`. The attempt is counted before the caller
    /// writes the event, so a crash in between can only over-count the
    /// sender, never let a cap be passed.
    pub fn admit_remote(
        &mut self,
        req: &RemoteSend<'_>,
        now: Timestamp,
        limits: &Limits,
        ids: &mut dyn IdSource,
    ) -> Result<MessageId, Refusal> {
        self.sweep(now, limits, ids);
        let now = self.last_now;
        let account = self.account(req.from);
        let from_generation = self.binding(req.from).map(|b| b.generation);
        self.count_attempt(&account, req.from, from_generation, now, limits);
        let max_bytes = req.max_body_bytes.min(limits.max_body_bytes);
        let verdict = if req.body_bytes > max_bytes {
            Err(Refusal::TooLarge { max_bytes })
        } else {
            check_sender_key(req.from, limits)
                .and_then(|()| self.check_budget(&account, limits))
                .and_then(|()| self.check_lifetime(req.from, from_generation, limits))
        };
        let verdict = verdict.and_then(|()| match req.ack.as_ref().and_then(|ack| ack.reply_to) {
            Some(hint) if self.asked_ack(hint) => Err(Refusal::AckOnAck),
            _ => Ok(()),
        });
        match verdict {
            Ok(()) => {
                let id = MessageId::mint(ids);
                if let Some(ack) = &req.ack {
                    self.watch_ack(
                        AckWatch {
                            id: id.clone(),
                            from: req.from.clone(),
                            from_generation,
                            to: ack.to.clone(),
                            to_machine: Some(ack.machine.to_owned()),
                            to_label: Some(req.to.to_owned()),
                            reply_by_sec: ack.within_sec,
                            due: now.plus_secs(ack.within_sec),
                            offered_at: None,
                            stage: AckStage::Waiting,
                            acked: false,
                            changed_at: now,
                        },
                        limits,
                    );
                }
                Ok(id)
            }
            Err(refusal) => {
                self.counters
                    .bump(refusal.reason(), account.as_str(), req.to, now, limits);
                Err(refusal)
            }
        }
    }

    /// Runs checks 0-11 for an attempt already counted.
    pub(crate) fn admit(
        &self,
        req: &SendRequest<'_>,
        account: &Account,
        from_generation: Option<Generation>,
        now: Timestamp,
        limits: &Limits,
    ) -> Result<Admitted, Refusal> {
        check_sender_key(&req.from, limits)?;
        let role = match &req.to {
            Recipient::Role { role, .. } | Recipient::RoleHeld { role, .. } => {
                // Identity owns role resolution; admission only accepts its bounded
                // kind:name alphabet so no JSON escaping can inflate a header.
                if !valid_role(role, limits) {
                    return Err(Refusal::Alias(crate::delivery::AliasRefusal::Unknown {
                        candidates: Vec::new(),
                    }));
                }
                Some(role.as_str())
            }
            _ => None,
        };
        // The sender's own role goes through the same check; an invalid one
        // is dropped, so it can never inflate a header.
        let reply_role = req
            .from_role
            .as_deref()
            .filter(|r| valid_role(r, limits))
            .map(str::to_string);
        let mut inherited_role = None;
        let recipient = match &req.to {
            Recipient::Name(query) => match self.resolve_skipping(query, &req.dead_keys) {
                Ok(binding) => binding,
                Err(ResolveRefusal::Unknown { candidates }) => {
                    // A head the store judged dead that sent mail as a role
                    // holder: its name is the role's address, read by the
                    // role's next holder.
                    match self.ended_role_binding(query, &req.dead_keys, limits) {
                        Some((binding, held)) => {
                            inherited_role = Some(held);
                            binding
                        }
                        None => return Err(ResolveRefusal::Unknown { candidates }.into()),
                    }
                }
                Err(other) => return Err(other.into()),
            },
            Recipient::Key(key) | Recipient::Role { key, .. } => {
                self.resolve_key(key, &req.dead_keys)?
            }
            // A role alias with no live holder: held on the binding of the
            // latest ended head that held the role, for its next holder. A
            // role nobody ever held keeps the refusal it already had.
            Recipient::RoleHeld { role, otherwise } => {
                match self.ended_binding_of_role(role, &req.dead_keys, limits) {
                    Some(binding) => {
                        inherited_role = Some(role.clone());
                        binding
                    }
                    None => return Err(Refusal::Alias(otherwise.clone())),
                }
            }
            Recipient::Refused(refusal) => return Err(Refusal::Alias(refusal.clone())),
        };
        check_not_self(&req.from, &recipient.key)?;
        self.check_reply_hint(req, from_generation, &recipient.key)?;
        self.check_ack_on_ack(req, from_generation, &recipient.key, now, limits)?;
        check_size(req, limits)?;
        self.check_budget(account, limits)?;
        self.check_lifetime(&req.from, from_generation, limits)?;
        let parent = self.derived_parent(&recipient.key, &req.from, from_generation, now, limits);
        let depth = parent
            .and_then(|i| self.messages.get(i))
            .map_or(0, |h| h.depth.saturating_add(1));
        check_depth(depth, limits)?;
        self.check_loop(account, &recipient.key, now, limits)?;
        let role = role.or(inherited_role.as_deref());
        self.check_queue(&recipient.key, recipient.generation, role, limits)?;
        self.check_share(account, &recipient.key, recipient.generation, role, limits)?;
        Ok(Admitted {
            to_role: role.map(str::to_string),
            reply_role,
            inherited_role,
            to: recipient.key.clone(),
            to_name: recipient.name.clone(),
            to_generation: recipient.generation,
            to_cli: recipient.cli.clone(),
            to_head: recipient.head.clone(),
            parent,
            depth,
        })
    }

    /// Check 4: a hint must name a message the recipient offered to the
    /// sender's current generation. Notices live in their own lane and are
    /// never searched; a sender with no head was offered nothing.
    fn check_reply_hint(
        &self,
        req: &SendRequest<'_>,
        from_generation: Option<Generation>,
        to: &WriterKey,
    ) -> Result<(), Refusal> {
        let Some(hint) = &req.reply_to else {
            return Ok(());
        };
        let offered = self.messages.iter().any(|h| {
            &h.id == hint
                && offered_to(h, to, &req.from, from_generation)
                && matches!(h.state, MessageState::Offered { .. })
        });
        if offered {
            Ok(())
        } else {
            Err(Refusal::ReplyToNotOffered)
        }
    }

    /// Whether the message `id` names asked for an acknowledgement.
    fn asked_ack(&self, id: &MessageId) -> bool {
        self.messages
            .iter()
            .any(|h| &h.id == id && h.ack_within_sec.is_some())
    }

    /// Check 4b: a send that asks for an acknowledgement is not a reply to
    /// a message that asked for one, whether the link is the hint or the
    /// derived parent, so acknowledgements never ping-pong.
    fn check_ack_on_ack(
        &self,
        req: &SendRequest<'_>,
        from_generation: Option<Generation>,
        to: &WriterKey,
        now: Timestamp,
        limits: &Limits,
    ) -> Result<(), Refusal> {
        if req.need_ack.is_none() {
            return Ok(());
        }
        let parent_asked = self
            .derived_parent(to, &req.from, from_generation, now, limits)
            .and_then(|i| self.messages.get(i))
            .is_some_and(|h| h.ack_within_sec.is_some());
        if parent_asked
            || req
                .reply_to
                .as_ref()
                .is_some_and(|hint| self.asked_ack(hint))
        {
            return Err(Refusal::AckOnAck);
        }
        Ok(())
    }

    /// Check 6: attempts inside the rolling window, this one included.
    pub(crate) fn check_budget(&self, account: &Account, limits: &Limits) -> Result<(), Refusal> {
        let attempts = self.budget.get(account).map_or(0, VecDeque::len);
        if attempts > limits.session.budget as usize {
            return Err(Refusal::SessionBudget {
                budget: limits.session.budget,
                window_sec: limits.human.fallback_window_sec,
            });
        }
        Ok(())
    }

    /// Check 7: a registered sender's attempts over its generation's life.
    /// A sender with no head is exempt (owner question Q3, provisional).
    fn check_lifetime(
        &self,
        from: &WriterKey,
        from_generation: Option<Generation>,
        limits: &Limits,
    ) -> Result<(), Refusal> {
        let Some(generation) = from_generation else {
            return Ok(());
        };
        self.check_lifetime_key(&LifetimeKey::new(from, generation), limits)
    }

    pub(crate) fn check_lifetime_key(
        &self,
        key: &LifetimeKey,
        limits: &Limits,
    ) -> Result<(), Refusal> {
        let attempts = self.lifetime.get(key).copied().unwrap_or(0);
        if attempts > limits.session.lifetime_cap {
            return Err(Refusal::LifetimeCap {
                cap: limits.session.lifetime_cap,
            });
        }
        Ok(())
    }

    /// The parent of a send from `from` to `to` (spec §5.4): the most
    /// recently offered, unanswered message from `to` to `from`'s current
    /// generation, offered no longer than `loop.windowSec` ago. A new
    /// process of the sender inherits no chain, and an old offer starts a
    /// new topic instead of extending a capped chain.
    fn derived_parent(
        &self,
        to: &WriterKey,
        from: &WriterKey,
        from_generation: Option<Generation>,
        now: Timestamp,
        limits: &Limits,
    ) -> Option<usize> {
        self.messages
            .iter()
            .enumerate()
            .filter(|(_, h)| offered_to(h, to, from, from_generation) && !h.answered)
            .filter_map(|(i, h)| match h.state {
                MessageState::Offered { at } if !now.is_past(at, limits.loop_guard.window_sec) => {
                    Some((at, i))
                }
                _ => None,
            })
            .max()
            .map(|(_, i)| i)
    }

    /// Check 9: messages from this account to `to` inside the loop window.
    pub(crate) fn check_loop(
        &self,
        account: &Account,
        to: &WriterKey,
        now: Timestamp,
        limits: &Limits,
    ) -> Result<(), Refusal> {
        let window = limits.loop_guard.window_sec;
        let recent = self
            .messages
            .iter()
            .filter(|h| &h.to == to && !now.is_past(h.recorded_at, window))
            .filter(|h| self.header_is_account(h, account))
            .count();
        if recent >= limits.loop_guard.max_per_window as usize {
            return Err(Refusal::Loop {
                max_per_window: limits.loop_guard.max_per_window,
                window_sec: window,
            });
        }
        Ok(())
    }

    /// Check 10: pending mail to this generation, including the role's
    /// backlog still addressed to a predecessor. Rotation cannot reset caps.
    pub(crate) fn check_queue(
        &self,
        to: &WriterKey,
        generation: Generation,
        role: Option<&str>,
        limits: &Limits,
    ) -> Result<(), Refusal> {
        let queued = self
            .messages
            .iter()
            .filter(|h| {
                pending(h)
                    && ((&h.to == to && h.to_generation == generation)
                        || role.is_some_and(|r| h.to_role.as_deref() == Some(r)))
            })
            .count();
        if queued >= limits.queue.cap as usize {
            return Err(Refusal::QueueFull {
                cap: limits.queue.cap,
            });
        }
        Ok(())
    }

    /// Check 11: this account's share of that queue.
    pub(crate) fn check_share(
        &self,
        account: &Account,
        to: &WriterKey,
        generation: Generation,
        role: Option<&str>,
        limits: &Limits,
    ) -> Result<(), Refusal> {
        let held = self
            .messages
            .iter()
            .filter(|h| {
                pending(h)
                    && ((&h.to == to && h.to_generation == generation)
                        || role.is_some_and(|r| h.to_role.as_deref() == Some(r)))
            })
            .filter(|h| self.header_is_account(h, account))
            .count();
        if held >= limits.queue.per_sender as usize {
            return Err(Refusal::SenderShareFull {
                per_sender: limits.queue.per_sender,
            });
        }
        Ok(())
    }
}

/// Check 0: the sender's key fits the header bound, so no unbounded text
/// reaches a header or the snapshot.
pub(crate) fn check_sender_key(from: &WriterKey, limits: &Limits) -> Result<(), Refusal> {
    let max_chars = limits.frame.max_header_chars;
    if from.as_str().chars().count() > max_chars as usize {
        return Err(Refusal::SenderKeyTooLong { max_chars });
    }
    Ok(())
}

/// Check 3: a head does not mail itself.
fn check_not_self(from: &WriterKey, to: &WriterKey) -> Result<(), Refusal> {
    if from == to {
        return Err(Refusal::SelfSend);
    }
    Ok(())
}

/// Check 5: the body's size in UTF-8 bytes.
fn check_size(req: &SendRequest<'_>, limits: &Limits) -> Result<(), Refusal> {
    if req.body.len() as u64 > limits.max_body_bytes {
        return Err(Refusal::TooLarge {
            max_bytes: limits.max_body_bytes,
        });
    }
    Ok(())
}

/// Check 8: the derived chain depth.
fn check_depth(depth: u32, limits: &Limits) -> Result<(), Refusal> {
    if depth > limits.chain.max_depth {
        return Err(Refusal::TooDeep {
            max_depth: limits.chain.max_depth,
        });
    }
    Ok(())
}
