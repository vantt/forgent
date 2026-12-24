//! The level policy under a fake clock and pressure, and the thresholds learned from runs.

use fgos_supervision::machine_level::{
    learn_thresholds, next_level, Level, LevelInput, LevelReason, StandardRun, Thresholds,
};

const CONFIGURED: Thresholds = Thresholds {
    low: 30.0,
    high: 45.0,
};
const NOW: u64 = 1_000_000;

/// Level `level`, settled long ago, start level 4, a waiter refused by the level.
fn input(level: u64, pressure: Option<f64>) -> LevelInput {
    LevelInput {
        current: Some(Level {
            level,
            changed_at: NOW - 3600,
        }),
        start_level: 4,
        now: NOW,
        disk_avg300: pressure,
        seats_held: level,
        refused_fresh_waiter: true,
        thresholds: CONFIGURED,
    }
}

fn decided(input: LevelInput) -> (Option<u64>, bool, LevelReason) {
    let decision = next_level(&input);
    (decision.level, decision.changed, decision.reason)
}

#[test]
fn each_zone_of_disk_pressure_and_its_edges_raises_keeps_or_lowers() {
    use LevelReason::{Kept, Lowered, Raised};
    for (pressure, expected) in [
        (0.0, (Some(9), true, Raised)),
        (29.9, (Some(9), true, Raised)),
        (30.0, (Some(8), false, Kept)),
        (44.9, (Some(8), false, Kept)),
        (45.0, (Some(6), true, Lowered)),
        (90.0, (Some(6), true, Lowered)),
    ] {
        assert_eq!(decided(input(8, Some(pressure))), expected, "{pressure}");
    }
}

#[test]
fn the_level_moves_at_most_once_in_ten_minutes_up_or_down() {
    for pressure in [10.0, 80.0] {
        let mut recent = input(8, Some(pressure));
        recent.current = Some(Level {
            level: 8,
            changed_at: NOW - 599,
        });
        assert_eq!(decided(recent), (Some(8), false, LevelReason::Settling));
        recent.current = Some(Level {
            level: 8,
            changed_at: NOW - 600,
        });
        assert!(decided(recent).1, "{pressure}");
    }
}

#[test]
fn a_drop_stops_at_the_start_level_and_never_raises_the_level() {
    let mut few = input(8, Some(80.0));
    few.seats_held = 2;
    assert_eq!(decided(few), (Some(4), true, LevelReason::Lowered));
    let mut many = input(6, Some(80.0));
    many.seats_held = 40;
    assert_eq!(decided(many), (Some(6), false, LevelReason::Kept));
}

#[test]
fn unknown_pressure_changes_nothing_and_is_never_read_as_calm() {
    for pressure in [None, Some(f64::NAN)] {
        assert_eq!(
            decided(input(8, pressure)),
            (Some(8), false, LevelReason::Unknown)
        );
    }
    let mut none_yet = input(8, None);
    none_yet.current = None;
    assert_eq!(decided(none_yet), (None, false, LevelReason::Unknown));
    none_yet.disk_avg300 = Some(50.0);
    assert_eq!(decided(none_yet), (Some(4), true, LevelReason::Start));
}

#[test]
fn a_calm_machine_with_no_refused_waiter_keeps_its_level() {
    let mut idle = input(8, Some(5.0));
    idle.refused_fresh_waiter = false;
    assert_eq!(decided(idle), (Some(8), false, LevelReason::Kept));
}

#[test]
fn a_raised_start_level_lifts_the_current_one_at_once_even_with_unknown_pressure() {
    for (pressure, reason) in [
        (Some(80.0), LevelReason::Lifted),
        (None, LevelReason::Unknown),
    ] {
        let mut raised = input(4, pressure);
        raised.start_level = 6;
        raised.current = Some(Level {
            level: 4,
            changed_at: NOW,
        });
        assert_eq!(decided(raised), (Some(6), true, reason));
    }
}

fn run(seconds: f64, pressure: f64) -> StandardRun {
    StandardRun {
        seconds,
        cpu_seconds: 2000.0,
        disk_pressure: Some(pressure),
        standard: true,
    }
}

/// The discussion's table: 39 runs, medians 714, 793, 890 and 1221 s by pressure.
fn table_runs() -> Vec<StandardRun> {
    let mut runs = Vec::new();
    runs.extend((0..11).map(|i| run(714.0, 5.0 + f64::from(i))));
    runs.extend((0..10).map(|i| run(793.0, 20.0 + f64::from(i))));
    runs.extend((0..10).map(|i| run(890.0, 30.0 + 1.5 * f64::from(i))));
    runs.extend((0..8).map(|i| run(1221.0, 45.0 + f64::from(i))));
    runs
}

const OTHER: Thresholds = Thresholds {
    low: 45.0,
    high: 60.0,
};

#[test]
fn thresholds_are_learned_where_the_median_run_passes_one_and_a_half_idle_times() {
    let mut runs = table_runs();
    assert_eq!(runs.len(), 39);
    assert_eq!(learn_thresholds(&runs, OTHER), CONFIGURED);
    // Other work and runs that are not standard change nothing.
    runs.extend((0..50).map(|_| StandardRun {
        standard: false,
        ..run(5000.0, 25.0)
    }));
    runs.extend((0..20).map(|_| StandardRun {
        cpu_seconds: 200.0,
        ..run(5000.0, 25.0)
    }));
    assert_eq!(learn_thresholds(&runs, OTHER), CONFIGURED);
}

#[test]
fn too_few_runs_or_idle_runs_keep_the_configured_thresholds() {
    assert_eq!(learn_thresholds(&table_runs()[..29], OTHER), OTHER);
    let busy: Vec<StandardRun> = table_runs().into_iter().skip(7).collect();
    assert_eq!(busy.len(), 32);
    assert_eq!(learn_thresholds(&busy, OTHER), OTHER);
    // The largest job has no known pressure: a smaller one is not learned from in its place.
    let mut unknown: Vec<StandardRun> = table_runs()
        .into_iter()
        .map(|run| StandardRun {
            cpu_seconds: 200.0,
            ..run
        })
        .collect();
    unknown.extend((0..40).map(|_| StandardRun {
        disk_pressure: None,
        ..run(714.0, 0.0)
    }));
    assert_eq!(learn_thresholds(&unknown, OTHER), OTHER);
}

#[test]
fn one_slow_run_far_above_a_fast_machine_changes_nothing() {
    let mut runs: Vec<StandardRun> = (0..38).map(|i| run(700.0, f64::from(i))).collect();
    runs.push(run(9000.0, 80.0));
    assert_eq!(learn_thresholds(&runs, OTHER), OTHER);
}
