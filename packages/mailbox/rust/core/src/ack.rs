//! Acknowledgement requests (`send --need-ack`): the sender's watch on a
//! flagged message. Acknowledged is the recipient having replied: the reply
//! (derived, or naming the message with `--reply-to`) marks the watch.
//!
//! Two stages, one reply-by. A recipient session sees mail only when it next
//! runs a tool, so a deadline counted from the send alone would blame a
//! recipient that was never offered the message. The watch is therefore due
//! at `sent + reply-by`; when the message was not offered by then the sender
//! is told so (`ack-not-offered`). Once it is offered, the watch restarts at
//! `offered + reply-by`, and a message still unacknowledged then is reported
//! as offered but not acknowledged (`ack-overdue`). When an earlier watch
//! from the same sender to the same recipient already fired, the notice asks
//! the sender to ask its user instead (`ack-overdue-again`).
use crate::envelope::MessageState;
use crate::ids::{Generation, IdSource, MessageId, WriterKey};
use crate::limits::Limits;
use crate::notices::{NoticeAbout, NoticeReason};
use crate::state::MailboxState;
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How far a watch got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AckStage {
    /// Nothing fired yet.
    Waiting,
    /// The sender was told the message was not offered in time; the watch
    /// waits for the offer and then restarts.
    NotOffered,
    /// The sender was told the offered message is not acknowledged: final.
    Overdue,
}

/// The sender's watch on one flagged message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AckWatch {
    /// The flagged message.
    pub id: MessageId,
    pub from: WriterKey,
    /// The sender generation that is told; `None` for a sender with no head.
    pub from_generation: Option<Generation>,
    /// The recipient's key.
    pub to: WriterKey,
    /// The recipient's machine when it is not this one; such a watch is
    /// judged only by the sync that fetched the events it depends on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_machine: Option<String>,
    /// How the sender names the recipient (`name@machine`) when it is on
    /// another machine; a record written without it reads as `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_label: Option<String>,
    pub reply_by_sec: u64,
    /// When the watch next turns overdue: `sent + reply-by`, then
    /// `offered + reply-by` once the message is offered.
    pub due: Timestamp,
    /// When the recipient was first offered the message.
    pub offered_at: Option<Timestamp>,
    pub stage: AckStage,
    /// Whether the recipient replied, even after the deadline.
    pub acked: bool,
    /// The time of the last change of this watch.
    pub changed_at: Timestamp,
}

impl AckWatch {
    fn finished(&self) -> bool {
        self.acked || self.stage == AckStage::Overdue
    }

    /// Whether the deadline `now` is past owes the sender a notice. The
    /// first deadline fires once while the message is unoffered; the
    /// restarted one fires once.
    fn overdue(&self, now: Timestamp) -> bool {
        !self.finished()
            && now > self.due
            && (self.offered_at.is_some() || self.stage == AckStage::Waiting)
    }

    /// Whether the watch counts as late at `now` for a status read, which
    /// never judges: a watch on a message to another machine is late only
    /// once a sync said so, never by the clock alone.
    pub fn late(&self, now: Timestamp) -> bool {
        match self.stage {
            AckStage::Overdue => true,
            AckStage::NotOffered => self.offered_at.is_none() || now > self.due,
            AckStage::Waiting => self.to_machine.is_none() && now > self.due,
        }
    }

    /// Whether the sweep owes the sender a notice now: only a message to a
    /// session of this machine, whose offer this record saw itself.
    fn firing(&self, now: Timestamp) -> bool {
        self.to_machine.is_none() && self.overdue(now)
    }
}

/// That the recipient's machine told the sender it offered the message `id`
/// (a settlement it signed), at the time it gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteOffer {
    pub id: MessageId,
    pub machine: String,
    pub at: Timestamp,
}

/// That the recipient's machine signed a refusal of the message `id`: it was
/// never, or no longer, going to be read there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteRefusedAck {
    pub id: MessageId,
    pub machine: String,
}

/// What a sync that fetched the other machines' events knows about the
/// watches on mail sent to them.
#[derive(Debug, Clone, Copy)]
pub struct RemoteAckFacts<'a> {
    /// When the fetch began; the sync's last fetch ran to its end. A
    /// watch is judged only from a fetch that began after its deadline plus
    /// `skew_sec`, so a stale fetch never blames a recipient whose answer it
    /// could not yet carry.
    pub fetch_started: Timestamp,
    /// The clock difference between machines the deadline allows for.
    pub skew_sec: u64,
    pub offers: &'a [RemoteOffer],
    /// Refusals the recipients' machines signed; such a watch is dropped
    /// without a notice, as a local watch on a refused message is.
    pub refusals: &'a [RemoteRefusedAck],
    /// Machines whose latest mail was held unread by this sync (a body not
    /// yet fetched): a reply from one may be among it, so none of their
    /// watches is judged now.
    pub unread: &'a [String],
}

impl MailboxState {
    /// Every acknowledgement watch, oldest first.
    pub fn ack_watches(&self) -> impl Iterator<Item = &AckWatch> {
        self.ack_watch.iter()
    }

    /// Starts watching the flagged message `id` sent at `now`.
    pub(crate) fn watch_ack(&mut self, watch: AckWatch, limits: &Limits) {
        self.ack_watch.push(watch);
        while self.ack_watch.len() > limits.counters.max_keys as usize {
            let victim = self
                .ack_watch
                .iter()
                .position(AckWatch::finished)
                .unwrap_or(0);
            self.ack_watch.remove(victim);
        }
    }

    /// Marks the watch on `id` (a message to `machine`, `None` for this
    /// machine) acknowledged, also after its deadline. Returns whether
    /// anything changed.
    pub fn mark_acked(&mut self, id: &MessageId, machine: Option<&str>) -> bool {
        let at = self.last_now;
        let Some(watch) = self
            .ack_watch
            .iter_mut()
            .find(|w| &w.id == id && w.to_machine.as_deref() == machine)
        else {
            return false;
        };
        if watch.acked {
            return false;
        }
        watch.acked = true;
        watch.changed_at = at;
        true
    }

    /// Records that the recipient of `id` was first offered it at `at`: the
    /// watch restarts and is due `reply-by` after that.
    pub(crate) fn mark_ack_offered(
        &mut self,
        id: &MessageId,
        machine: Option<&str>,
        at: Timestamp,
    ) {
        if let Some(watch) = self
            .ack_watch
            .iter_mut()
            .find(|w| &w.id == id && w.to_machine.as_deref() == machine)
        {
            if watch.offered_at.is_none() {
                watch.offered_at = Some(at);
                watch.due = at.plus_secs(watch.reply_by_sec);
                watch.changed_at = at;
            }
        }
    }

    /// Whether some watch of this machine's mail is due for a notice, or
    /// retiring, as of `now`.
    pub(crate) fn ack_rule_due(&self, now: Timestamp, limits: &Limits) -> bool {
        self.ack_watch
            .iter()
            .any(|w| w.firing(now) || self.ack_watch_retires(w, now, limits))
    }

    /// Tells senders of flagged mail whose acknowledgement is overdue.
    pub(crate) fn judge_ack_watches(
        &mut self,
        now: Timestamp,
        limits: &Limits,
        ids: &mut dyn IdSource,
    ) {
        self.notify_overdue(now, limits, ids, |w| w.firing(now));
    }

    /// Takes what a sync learned about mail sent to other machines, then
    /// tells the senders whose acknowledgement is overdue by that fetch's
    /// reckoning. The only judge of a watch on a message to another machine.
    pub fn judge_remote_ack_watches(
        &mut self,
        facts: &RemoteAckFacts<'_>,
        now: Timestamp,
        limits: &Limits,
        ids: &mut dyn IdSource,
    ) {
        self.sweep(now, limits, ids);
        let now = self.last_now;
        for offer in facts.offers {
            self.mark_ack_offered(&offer.id, Some(&offer.machine), offer.at.min(now));
        }
        self.ack_watch.retain(|w| {
            !facts
                .refusals
                .iter()
                .any(|r| r.id == w.id && w.to_machine.as_deref() == Some(r.machine.as_str()))
        });
        let fetched = facts.fetch_started.min(now);
        self.notify_overdue(now, limits, ids, |w| {
            w.to_machine
                .as_ref()
                .is_some_and(|machine| !facts.unread.contains(machine))
                && fetched > w.due.plus_secs(facts.skew_sec)
                && w.overdue(fetched)
        });
    }

    fn notify_overdue(
        &mut self,
        now: Timestamp,
        limits: &Limits,
        ids: &mut dyn IdSource,
        fires: impl Fn(&AckWatch) -> bool,
    ) {
        for i in 0..self.ack_watch.len() {
            if !fires(&self.ack_watch[i]) {
                continue;
            }
            let (from, from_generation, to, to_label, id) = {
                let w = &self.ack_watch[i];
                (
                    w.from.clone(),
                    w.from_generation,
                    w.to.clone(),
                    w.to_label.clone(),
                    w.id.clone(),
                )
            };
            let offered = self.ack_watch[i].offered_at.is_some();
            let earlier = self.ack_watch.iter().enumerate().any(|(j, w)| {
                j != i
                    && w.from == from
                    && w.to == to
                    && w.to_machine == self.ack_watch[i].to_machine
                    && w.stage != AckStage::Waiting
            });
            let reason = match (earlier, offered) {
                (true, _) => NoticeReason::AckOverdueAgain,
                (false, true) => NoticeReason::AckOverdue,
                (false, false) => NoticeReason::AckNotOffered,
            };
            let watch = &mut self.ack_watch[i];
            watch.stage = if offered {
                AckStage::Overdue
            } else {
                AckStage::NotOffered
            };
            watch.changed_at = now;
            self.notify(
                NoticeAbout {
                    from,
                    from_generation,
                    to,
                    to_label,
                    about: id,
                    reason,
                },
                now,
                limits,
                ids,
            );
        }
    }

    /// Whether `watch` is no longer needed: finished and past the header
    /// horizon (kept that long so a later watch to the same recipient can
    /// tell an earlier one fired), or still open but its message is gone or
    /// refused, which its own notice already told the sender.
    fn ack_watch_retires(&self, watch: &AckWatch, now: Timestamp, limits: &Limits) -> bool {
        if watch.finished() {
            return now.is_past(watch.changed_at, limits.header_horizon_sec());
        }
        if watch.to_machine.is_some() {
            // No header here to say it is gone: an open watch the sync never
            // judged within the horizon is let go.
            return now.is_past(watch.due, limits.header_horizon_sec());
        }
        !matches!(
            self.message(&watch.id).map(|h| &h.state),
            Some(
                MessageState::Recorded
                    | MessageState::InFlight { .. }
                    | MessageState::Offered { .. }
            )
        )
    }

    /// Drops the watches [`MailboxState::ack_watch_retires`] names.
    pub(crate) fn retire_ack_watches(&mut self, now: Timestamp, limits: &Limits) {
        let retiring: Vec<bool> = self
            .ack_watch
            .iter()
            .map(|w| self.ack_watch_retires(w, now, limits))
            .collect();
        let mut flags = retiring.into_iter();
        self.ack_watch.retain(|_| !flags.next().unwrap_or(false));
    }
}
