//! The rooms port: what this machine can start, measured here and published in its presence record, and what every
//! other machine published in its own.

use std::collections::BTreeMap;

use fgos_identity::presence::{Line, Offer, Verdict};
use fgos_supervision::allocator::ports::{PortError, Rooms};
use fgos_supervision::allocator::snapshot::{Machine, RoomKind};

/// The kinds of room, as a presence record names them.
const KINDS: [(RoomKind, &str); 5] = [
    (RoomKind::Lead, "lead"),
    (RoomKind::FastLead, "fast-lead"),
    (RoomKind::Planner, "planner"),
    (RoomKind::Worker, "worker"),
    (RoomKind::Session, "session"),
];

/// What this machine's limits leave. A machine whose watcher starts nothing measures all zeros. A plan that is
/// paused, or queued behind a heavy step, is counted in none of the loads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Measured {
    pub max_leads: usize,
    pub fast_lane_leads: usize,
    /// Head seats no lead the keeper is about to start takes.
    pub head_seats: usize,
    /// The leads `max_leads` counts now.
    pub lead_load: usize,
    pub running_fast: usize,
    /// The planners the planner cap counts.
    pub planners: usize,
    /// The leads the planner cap counts: `lead_load` without the plans whose unfinished phases are all parked.
    pub planner_cap_leads: usize,
    pub worker_lanes: usize,
    /// Places `supervisor.maxDiscoveries` leaves.
    pub discovery_places: usize,
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

impl Measured {
    /// Free starts by kind. A fast lead's room is its free reserved places only: beyond them it takes a lead's.
    pub fn rooms(&self) -> BTreeMap<RoomKind, u32> {
        let seats = self.head_seats;
        let reserve = self
            .fast_lane_leads
            .saturating_sub(self.running_fast.min(self.fast_lane_leads));
        let together = self.lead_load.saturating_add(self.planners);
        BTreeMap::from([
            (
                RoomKind::Lead,
                count(self.max_leads.saturating_sub(self.lead_load).min(seats)),
            ),
            (RoomKind::FastLead, count(reserve.min(seats))),
            (
                RoomKind::Planner,
                count(self.max_leads.saturating_sub(together).min(seats)),
            ),
            (
                RoomKind::Worker,
                count(self.worker_lanes.min(self.discovery_places)),
            ),
            (RoomKind::Session, count(seats)),
        ])
    }

    pub fn planners_and_leads(&self) -> u32 {
        count(self.planner_cap_leads.saturating_add(self.planners))
    }

    /// The presence fields of this measure, beside the free lead number the record already carries.
    pub fn offer(&self, free_leads: Option<u32>) -> Offer {
        let rooms = self.rooms();
        Offer {
            free_leads,
            rooms: Some(
                KINDS
                    .iter()
                    .filter_map(|(kind, name)| Some(((*name).to_owned(), *rooms.get(kind)?)))
                    .collect(),
            ),
            planners_and_leads: Some(self.planners_and_leads()),
        }
    }
}

/// A machine as its presence line tells it; a retired one is no machine. A kind of room this release does not know
/// is left out.
fn heard(line: &Line) -> Option<Machine> {
    let (fresh, age_secs) = match line.verdict {
        Verdict::Fresh { age_secs } => (true, age_secs),
        Verdict::Stale { age_secs } => (false, age_secs),
        Verdict::Unknown => (false, 0),
        Verdict::Retired { .. } => return None,
    };
    let rooms = line.offer.rooms.as_ref().map(|published| {
        KINDS
            .iter()
            .filter_map(|(kind, name)| Some((*kind, *published.get(*name)?)))
            .collect()
    });
    Some(Machine {
        id: line.machine.clone(),
        name: line.handle.clone(),
        fresh,
        age_secs,
        rooms,
        planners_and_leads: line.offer.planners_and_leads.unwrap_or(0),
    })
}

/// Every known machine: this one as measured now, the others as they last said.
pub struct Surveyed {
    pub machine: String,
    pub name: Option<String>,
    /// `None` when a fact the measure rests on cannot be read, never a guess.
    pub measured: Option<Measured>,
    pub lines: Vec<Line>,
}

impl Rooms for Surveyed {
    fn machines(&self) -> Result<Vec<Machine>, PortError> {
        let mut machines = vec![Machine {
            id: self.machine.clone(),
            name: self.name.clone(),
            fresh: true,
            age_secs: 0,
            rooms: self.measured.map(|m| m.rooms()),
            planners_and_leads: self.measured.map_or(0, |m| m.planners_and_leads()),
        }];
        machines.extend(
            self.lines
                .iter()
                .filter(|line| line.machine != self.machine)
                .filter_map(heard),
        );
        Ok(machines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_keep_the_reserve_apart_count_planners_with_leads_and_travel_by_name() {
        let measured = Measured {
            max_leads: 4,
            fast_lane_leads: 2,
            head_seats: 3,
            lead_load: 2,
            running_fast: 1,
            planners: 1,
            // One of the two leads has only parked phases: the planner cap leaves it out, the rooms do not.
            planner_cap_leads: 1,
            worker_lanes: 6,
            discovery_places: 2,
        };
        let offer = measured.offer(Some(2));
        let rooms = offer.rooms.clone().unwrap();
        assert_eq!(
            ["lead", "fast-lead", "planner", "worker", "session"].map(|k| rooms[k]),
            [2, 1, 1, 2, 3]
        );
        assert_eq!(offer.planners_and_leads, Some(2));
        let other = Line {
            machine: "other".into(),
            verdict: Verdict::Fresh { age_secs: 4 },
            detail: None,
            at: None,
            offer,
            handle: Some("box".into()),
        };
        let surveyed = Surveyed {
            machine: "me".into(),
            name: None,
            measured: None,
            lines: vec![other],
        };
        let machines = surveyed.machines().unwrap();
        assert_eq!(machines[0].rooms, None, "unreadable is not zero");
        assert_eq!(machines[1].rooms, Some(measured.rooms()));
        assert_eq!(machines[1].name.as_deref(), Some("box"));
    }
}
