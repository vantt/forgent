//! The window place: where git keeps a window ledger, as small refs of one ledger, one end day and one machine that
//! each start with a snapshot. It makes the same promises as [`super::durable::DurablePlace`]: no call here is made
//! under the store's lock, and no failure here stops a local write. The rules of what to take in, append and delete
//! are the core's; an adapter only moves refs.
//!
//! A day is a count of days since 1970-01-01. A period of P days ends at a multiple of P, and the end day names the
//! ref, so a changed period or number of days never moves an existing ref.
use crate::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    floor::Floor,
    ledger::{valid_slug, LedgerId},
};

/// The end day of the period that holds `today`; always later than `today`.
pub fn end_day(today: u64, period: u32) -> u64 {
    let period = u64::from(period.max(1));
    (today / period + 1) * period
}

/// Whether a ref of `end_day` is past a ledger's window of `days`.
pub fn deletable(today: u64, end_day: u64, days: u32) -> bool {
    today >= end_day.saturating_add(u64::from(days))
}

/// The day of a timestamp as [`super::clock::Clock::timestamp`] writes it.
pub fn day_of(timestamp: &str) -> Result<u64, Error> {
    let number = |from: usize, to: usize| {
        timestamp
            .get(from..to)
            .filter(|part| part.bytes().all(|c| c.is_ascii_digit()))
            .and_then(|part| part.parse::<u64>().ok())
    };
    let date = (number(0, 4), number(5, 7), number(8, 10));
    let (Some(year @ 1970..), Some(month @ 1..=12), Some(day @ 1..=31)) = date else {
        return Err(invalid(format!("no date in the timestamp {timestamp}")));
    };
    // Counted in years that start in March, so that the leap day is the last one.
    let year = if month <= 2 { year - 1 } else { year };
    let of_era = year % 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    Ok(year / 400 * 146_097 + era_days - 719_468)
}

/// The name of one window ref, the last segment of its full name: `<slug>.<end-day>.<machine-id>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WindowName {
    /// The ledger `project:<slug>`.
    pub slug: String,
    pub end_day: u64,
    pub machine: String,
}

impl WindowName {
    pub fn new(ledger: &LedgerId, end_day: u64, machine: &str) -> Result<Self, Error> {
        let slug = ledger
            .as_str()
            .strip_prefix("project:")
            .ok_or_else(|| invalid("a window ledger is a project:<name> ledger"))?;
        Ok(Self {
            slug: slug.to_owned(),
            end_day,
            machine: machine.to_owned(),
        })
    }

    /// `None` for a name this form does not write. The slug and the day hold no dot; the rest is the machine id.
    pub fn parse(name: &str) -> Option<Self> {
        let (slug, rest) = name.split_once('.')?;
        let (day, machine) = rest.split_once('.')?;
        let end_day: u64 = day.parse().ok()?;
        (valid_slug(slug) && !machine.is_empty() && end_day.to_string() == day).then(|| Self {
            slug: slug.to_owned(),
            end_day,
            machine: machine.to_owned(),
        })
    }
}

impl std::fmt::Display for WindowName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.slug, self.end_day, self.machine)
    }
}

/// A window ref as it was last seen.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowRef {
    pub name: WindowName,
    /// The adapter's own mark of the content seen; a delete holds the far side to it.
    pub tip: String,
}

/// The window refs of one ledger.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Listing {
    pub refs: Vec<WindowRef>,
    /// Refs under the window names that cannot be used. They are left as they are.
    pub refused: Vec<Unusable>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unusable {
    /// The full name of the ref.
    pub reference: String,
    pub code: ErrorCode,
    pub detail: String,
}

/// What one ref holds, in the order it was appended.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowContent {
    /// At least one, the one the ref starts with first; a later one was appended to cover more.
    pub snapshots: Vec<Floor>,
    pub events: Vec<Envelope>,
}

pub trait WindowPlace {
    /// The machine id in the names of the refs this place appends to.
    fn machine(&self) -> &str;
    /// Asks the far side for the window refs of `ledger` and brings the mirrors to it: what is gone there is gone
    /// here. `Err` means nothing could be learnt.
    fn refresh(&mut self, ledger: &LedgerId) -> Result<Listing, Error>;
    /// The window refs of `ledger` as last mirrored; contacts nobody.
    fn mirrored(&self, ledger: &LedgerId) -> Result<Listing, Error>;
    /// The content of a listed ref. `Err` when it cannot be read whole, a ref without a readable snapshot among
    /// them: such a ref is never deleted.
    fn read(&self, reference: &WindowRef) -> Result<WindowContent, Error>;
    /// Appends to this machine's ref of `end_day` and pushes: the snapshot first when one is given, then the events.
    /// A ref that does not exist yet starts with the snapshot, and without one the call is an `Err`. `Ok` means all
    /// of it is on the far side; on `Err` none of it counts as published, and the caller gives it again later. An
    /// unpushed local ref of an earlier end day is never pushed: the caller appends its events here.
    fn append(
        &mut self,
        ledger: &LedgerId,
        end_day: u64,
        snapshot: Option<&Floor>,
        events: &[Envelope],
    ) -> Result<WindowRef, Error>;
    /// Deletes a ref on the far side, only while it still holds `reference.tip`, then locally and its mirror.
    /// `Ok(true)` when it is gone, by this call or before it; `Ok(false)` when it has moved, and it is left.
    fn delete(&mut self, reference: &WindowRef) -> Result<bool, Error>;
}
