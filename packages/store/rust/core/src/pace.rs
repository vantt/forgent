//! The rules of pace: when data that sits on one disk only is due for a durable place, and when a durable place is
//! asked for news. Pure: the caller gives the clock and what it knows.
//!
//! - A push happens only when the place lacks something.
//! - With a copy of it confirmed by another machine, pushes keep the configured spacing. While some clone cannot be
//!   reached, the shorter link-down spacing applies, because the place is how that one is served.
//! - With no copy (no other machine can be reached, or none confirmed in time) the spacing is short.
//! - A clone that is closing with no copy pushes at once.

/// The spacings of a paced clone, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// Between pushes while another machine holds a copy; 0 turns publishing off.
    pub copied_sec: u64,
    /// Between pushes while no other machine does.
    pub alone_sec: u64,
    /// Between pushes and fetches while some clone is not reachable.
    pub apart_sec: u64,
}

/// What the store knows now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Facts {
    pub now_sec: u64,
    /// The last push that carried something.
    pub last_push_sec: Option<u64>,
    /// The last attempt to reach the place, whatever came of it.
    pub last_look_sec: Option<u64>,
    /// Whether the place lacks events it should have.
    pub unpushed: bool,
    /// The age of the oldest of those no other machine confirmed it holds; `None` when all are confirmed.
    pub uncopied_age_sec: Option<u64>,
    /// Whether some other machine is reachable over the link.
    pub linked: bool,
    /// Whether some clone that shares the place is not reachable over the link.
    pub apart: bool,
    /// Whether any other clone is known at all.
    pub others: bool,
}

impl Facts {
    /// No copy elsewhere: unconfirmed data that nobody can confirm, or that waited half the short spacing already,
    /// so that it is in the place within the whole of it.
    fn alone(&self, pace: &Pace) -> bool {
        self.uncopied_age_sec
            .is_some_and(|age| !self.linked || age >= pace.alone_sec / 2)
    }
}

fn spaced(last: Option<u64>, now: u64, spacing: u64) -> bool {
    last.is_none_or(|last| now >= last.saturating_add(spacing))
}

/// Whether to push now.
pub fn push_due(pace: &Pace, facts: &Facts, closing: bool) -> bool {
    if pace.copied_sec == 0 || !facts.unpushed {
        return false;
    }
    if closing && facts.uncopied_age_sec.is_some() {
        return true;
    }
    let spacing = if facts.alone(pace) {
        pace.alone_sec
    } else if facts.apart {
        pace.apart_sec
    } else {
        pace.copied_sec
    };
    // A look that did not end in a push, at a place that does not answer above all, is not repeated at every command.
    spaced(facts.last_push_sec, facts.now_sec, spacing)
        && spaced(facts.last_look_sec, facts.now_sec, pace.alone_sec)
}

/// Whether to ask the place for news with nothing to push. The timer stops only while other clones are known and
/// every one of them is reachable.
pub fn fetch_due(pace: &Pace, facts: &Facts) -> bool {
    if pace.copied_sec == 0 || (facts.others && !facts.apart) {
        return false;
    }
    let spacing = if facts.apart {
        pace.apart_sec
    } else {
        pace.copied_sec
    };
    spaced(facts.last_look_sec, facts.now_sec, spacing)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACE: Pace = Pace {
        copied_sec: 1800,
        alone_sec: 120,
        apart_sec: 300,
    };

    fn facts(now_sec: u64, last: u64) -> Facts {
        Facts {
            now_sec,
            last_push_sec: Some(last),
            last_look_sec: Some(last),
            unpushed: true,
            linked: true,
            others: true,
            ..Facts::default()
        }
    }

    #[test]
    fn a_confirmed_copy_waits_the_configured_spacing_also_when_closing() {
        assert!(!push_due(&PACE, &facts(10_000, 9_000), false));
        assert!(!push_due(&PACE, &facts(10_000, 9_000), true));
        assert!(push_due(&PACE, &facts(10_800, 9_000), false));
    }

    #[test]
    fn data_on_one_disk_goes_within_the_short_spacing_and_at_once_when_closing() {
        let young = Facts {
            uncopied_age_sec: Some(10),
            ..facts(10_000, 9_950)
        };
        assert!(!push_due(&PACE, &young, false), "a confirmation may come");
        assert!(push_due(&PACE, &young, true));
        let old = Facts {
            uncopied_age_sec: Some(60),
            ..facts(10_100, 9_950)
        };
        assert!(push_due(&PACE, &old, false));
        let unlinked = Facts {
            linked: false,
            ..young
        };
        assert!(!push_due(&PACE, &unlinked, false), "inside the spacing");
        assert!(push_due(
            &PACE,
            &Facts {
                now_sec: 10_070,
                ..unlinked
            },
            false
        ));
    }

    #[test]
    fn nothing_new_pushes_nothing_and_fetching_stops_only_while_every_clone_is_reachable() {
        let idle = Facts {
            unpushed: false,
            ..facts(100_000, 0)
        };
        assert!(!push_due(&PACE, &idle, true));
        assert!(!fetch_due(&PACE, &idle));
        assert!(fetch_due(
            &PACE,
            &Facts {
                apart: true,
                ..idle
            }
        ));
        assert!(fetch_due(
            &PACE,
            &Facts {
                others: false,
                ..idle
            }
        ));
    }
}
