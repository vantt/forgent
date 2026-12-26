use crate::common::*;
use fgos_terminal_control::core::Core;
use fgos_terminal_control::driver::{Direction, CAPABILITIES};
use fgos_terminal_control::policy::measured_split::MeasuredSplit;
use fgos_terminal_control::policy::{PlaceInput, Placement, PlacementPolicy};
use fgos_terminal_control::port::*;

#[test]
fn same_group_shares_a_tab_and_other_groups_do_not() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("group"));
    let a1 = core.allocate(&request("a1", "g1")).unwrap();
    let a2 = core.allocate(&request("a2", "g1")).unwrap();
    let b1 = core.allocate(&request("b1", "g2")).unwrap();
    assert_eq!(a1.slot.tab_id, a2.slot.tab_id);
    assert_ne!(a1.slot.pane_id, a2.slot.pane_id);
    assert_ne!(a1.slot.tab_id, b1.slot.tab_id);
    assert_eq!(driver.tab_count(), 2);
}

#[test]
fn a_new_tab_uses_its_own_first_pane_and_leaves_no_empty_root() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("root-pane"));
    let slot = core.allocate(&request("a", "g")).unwrap().slot;
    assert_eq!(driver.pane_count(), 1);
    assert_eq!(driver.tab_of(&slot.pane_id), slot.tab_id);
    assert!(driver.calls("pane.split").is_empty());
    assert!(driver.calls("pane.close").is_empty());
}

#[test]
fn a_closed_anchor_continues_the_group_in_a_new_tab_with_the_same_label() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("dead-anchor"));
    let first = core.allocate(&request("a", "g")).unwrap().slot;
    driver.kill_pane(&first.pane_id);
    let next = core.allocate(&request("b", "g")).unwrap().slot;
    assert_ne!(next.tab_id, first.tab_id);
    let labels: Vec<_> = driver.tabs.borrow().iter().map(|t| t.1.clone()).collect();
    assert_eq!(labels, vec!["label-g", "label-g"]);
}

#[test]
fn a_pane_released_while_the_group_is_measured_does_not_stop_the_allocation() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("vanish-while-measured"));
    let a = core.allocate(&request("a", "g")).unwrap().slot;
    let b = core.allocate(&request("b", "g")).unwrap().slot;
    // Another process closes `a` after the group was found live and before its geometry is read.
    *driver.vanish_on_layout.borrow_mut() = Some(a.pane_id.clone());
    let c = core
        .allocate(&request("c", "g"))
        .expect("a vanished pane is no error");
    assert!(driver.panes.borrow().contains_key(&c.slot.pane_id));
    let anchor = driver
        .calls("pane.split")
        .last()
        .cloned()
        .unwrap_or_default();
    assert!(
        !anchor.contains(&a.pane_id),
        "no split starts from the vanished pane: {anchor}"
    );
    assert!(driver.panes.borrow().contains_key(&b.pane_id));
}

#[test]
fn every_pane_of_the_group_vanishing_while_it_is_measured_continues_in_a_new_tab() {
    let driver = MemDriver::new(352, 69);
    let core = core(
        &driver,
        &MeasuredSplit,
        state_dir("all-vanish-while-measured"),
    );
    let a = core.allocate(&request("a", "g")).unwrap().slot;
    *driver.vanish_on_layout.borrow_mut() = Some(a.pane_id.clone());
    let b = core
        .allocate(&request("b", "g"))
        .expect("a vanished pane is no error")
        .slot;
    assert_ne!(b.tab_id, a.tab_id);
    let labels: Vec<_> = driver.tabs.borrow().iter().map(|t| t.1.clone()).collect();
    // The first tab was still live when the group was read, so the new one counts as the second.
    assert_eq!(labels, vec!["label-g", "label-g (2)"]);
}

#[test]
fn release_close_closes_only_its_own_pane_and_never_a_tab() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("release"));
    let a = core.allocate(&request("a", "g")).unwrap().slot;
    let b = core.allocate(&request("b", "g")).unwrap().slot;
    let out = core.release("a", Disposition::Close, None).unwrap();
    assert_eq!(
        out,
        ReleaseOutcome::Released {
            disposition: Disposition::Close
        }
    );
    assert_eq!(
        driver.calls("pane.close"),
        vec![format!("pane.close {}", a.pane_id)]
    );
    assert!(driver.panes.borrow().contains_key(&b.pane_id));
    assert!(driver.log.borrow().iter().all(|l| !l.contains("tab.close")));
    // releasing again is idempotent and closes nothing more
    core.release("a", Disposition::Close, None).unwrap();
    assert_eq!(driver.calls("pane.close").len(), 1);
}

#[test]
fn allocate_is_idempotent_per_key() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("idempotent"));
    core.allocate(&request("a", "g")).unwrap();
    let first = core.allocate(&request("b", "g")).unwrap();
    let again = core.allocate(&request("b", "g")).unwrap();
    assert_eq!(first, again);
    assert_eq!(driver.pane_count(), 2);
    assert_eq!(driver.calls("pane.split").len(), 1);
}

#[test]
fn the_policy_opens_a_new_tab_when_no_split_keeps_the_minimum() {
    // 100x20: any split is below 60x15, so measured-split chooses a new tab.
    let driver = MemDriver::new(100, 20);
    let core = core(&driver, &MeasuredSplit, state_dir("below-min-policy"));
    let first = core.allocate(&request("a", "g")).unwrap().slot;
    let second = core.allocate(&request("b", "g")).unwrap().slot;
    assert_ne!(first.tab_id, second.tab_id);
    assert!(driver.calls("pane.split").is_empty());
    assert!(driver.calls("pane.close").is_empty());
    // Each overflow tab of the group is numbered, so no two tabs share a name.
    core.allocate(&request("c", "g")).unwrap();
    let labels: Vec<_> = driver.tabs.borrow().iter().map(|t| t.1.clone()).collect();
    assert_eq!(labels, vec!["label-g", "label-g (2)", "label-g (3)"]);
}

#[test]
fn an_allocated_pane_carries_its_display_label_in_a_new_tab_and_after_a_split() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("pane-label"));
    let first = core.allocate(&request("a", "g")).unwrap().slot;
    let second = core.allocate(&request("b", "g")).unwrap().slot;
    assert_eq!(driver.calls("pane.split").len(), 1);
    assert_eq!(
        driver.calls("label.pane"),
        vec![
            format!("label.pane {} label-g", first.pane_id),
            format!("label.pane {} label-g", second.pane_id)
        ]
    );
}

fn display(id: Option<&str>, title: Option<&str>) -> Display {
    Display {
        id: id.map(Into::into),
        title: title.map(Into::into),
        ..Display::default()
    }
}

#[test]
fn labels_are_built_from_short_ids_and_titles_of_at_most_24_characters_in_one_place() {
    // Tab label: `<first 8 of the id>: <title cut at 24>`, one part alone when the other is missing, the group key when both are.
    let work = display(Some("tsk-1lvxq7m2h9"), Some("fix terminal layout"));
    assert_eq!(work.tab_label("g"), "tsk-1lvx: fix terminal layout");
    let long = display(
        Some("tsk-1lvxq7m2h9"),
        Some("  a very long title\nthat runs past the limit "),
    );
    assert_eq!(long.tab_label("g"), "tsk-1lvx: a very long title that r");
    assert_eq!(
        display(
            Some("run-9f3a"),
            Some("tới lượt người dùng soạn thảo văn bản dài")
        )
        .tab_label("g"),
        "run-9f3a: tới lượt người dùng soạn"
    );
    assert_eq!(
        display(Some("tsk-1lvxq7m2h9"), None).tab_label("g"),
        "tsk-1lvx"
    );
    assert_eq!(
        display(None, Some("only a title")).tab_label("g"),
        "only a title"
    );
    assert_eq!(display(None, Some("   ")).tab_label("unit-g"), "unit-g");
    // A head names a role and a subject and no id: the whole role leads, never cut like an id.
    let head = |role: &str, subject: &str| Display {
        role: Some(role.into()),
        title: Some(subject.into()),
        ..Display::default()
    };
    assert_eq!(head("secretary", "miu").tab_label("g"), "secretary: miu");
    assert_eq!(
        head("lead", "work-data-model").tab_label("g"),
        "lead: work-data-model"
    );
    assert_eq!(
        Display {
            title: None,
            ..head("supervisor", "")
        }
        .tab_label("g"),
        "supervisor"
    );
    // Worker pane: `<role> · <model>`, the agent when no model is known, the role alone, else the tab label.
    let worker = Display {
        role: Some("producer".into()),
        model: Some("claude-sonnet".into()),
        agent: Some("claude".into()),
        ..work.clone()
    };
    assert_eq!(worker.pane_label("g"), "producer · claude-sonnet");
    assert_eq!(
        Display {
            model: None,
            ..worker.clone()
        }
        .pane_label("g"),
        "producer · claude"
    );
    assert_eq!(
        Display {
            model: None,
            agent: None,
            ..worker.clone()
        }
        .pane_label("g"),
        "producer"
    );
    assert_eq!(work.pane_label("g"), "tsk-1lvx: fix terminal layout");
    // A person's own pane names its session by the first 8 characters, after the tab label.
    let own = Display {
        session: Some("0123456789abcdef".into()),
        ..work.clone()
    };
    assert_eq!(
        own.pane_label("g"),
        "tsk-1lvx: fix terminal layout | fg.ssid:01234567"
    );
    assert_eq!(
        Display { title: None, ..own }.pane_label("g"),
        "tsk-1lvx | fg.ssid:01234567"
    );
}

#[test]
fn the_tab_and_the_worker_pane_take_their_labels_from_the_display_and_an_overflow_tab_is_numbered()
{
    // 100x20 keeps every pane in a tab of its own, so the group overflows.
    let driver = MemDriver::new(100, 20);
    let core = core(&driver, &MeasuredSplit, state_dir("label-format"));
    let mut a = request("a", "g");
    a.display = Display {
        role: Some("producer".into()),
        model: Some("claude-sonnet".into()),
        ..display(Some("tsk-1lvxq7m2h9"), Some("fix terminal layout"))
    };
    core.allocate(&a).unwrap();
    let mut b = request("b", "g");
    b.display = Display {
        role: Some("judge".into()),
        model: Some("gpt-5".into()),
        ..a.display.clone()
    };
    core.allocate(&b).unwrap();
    let tabs: Vec<_> = driver.tabs.borrow().iter().map(|t| t.1.clone()).collect();
    assert_eq!(
        tabs,
        vec![
            "tsk-1lvx: fix terminal layout",
            "tsk-1lvx: fix terminal layout (2)"
        ]
    );
    let panes: Vec<_> = driver
        .calls("label.pane")
        .iter()
        .map(|c| {
            c.split_once(' ')
                .and_then(|(_, rest)| rest.split_once(' '))
                .map(|(_, l)| l.to_string())
                .unwrap()
        })
        .collect();
    assert_eq!(panes, vec!["producer · claude-sonnet", "judge · gpt-5"]);
}

/// A policy that always splits, so the core's own re-measure is what protects
/// the minimum.
struct AlwaysSplit;
impl PlacementPolicy for AlwaysSplit {
    fn name(&self) -> &'static str {
        "always-split"
    }
    fn place(&self, input: &PlaceInput) -> Placement {
        Placement::Split {
            anchor_key: input.group_panes[0].key.clone(),
            direction: Direction::Right,
            ratio: 0.5,
        }
    }
}

#[test]
fn a_split_measured_below_the_minimum_is_closed_and_a_new_tab_opens() {
    let driver = MemDriver::new(100, 20);
    let core = Core::new(
        &driver,
        &AlwaysSplit,
        config(state_dir("below-min-remeasure")),
    );
    let first = core.allocate(&request("a", "g")).unwrap().slot;
    let second = core.allocate(&request("b", "g")).unwrap().slot;
    assert_ne!(first.tab_id, second.tab_id);
    assert_eq!(
        driver.pane_count(),
        2,
        "the empty pane the split made is gone"
    );
    assert_eq!(driver.tab_count(), 2);
    assert_eq!(driver.calls("pane.split").len(), 1);
    assert_eq!(driver.calls("pane.close").len(), 1);
    assert!(driver.log.borrow().iter().all(|l| !l.contains("tab.close")));
    for pane in driver.panes.borrow().values() {
        assert!(
            pane.rect.width >= 60 && pane.rect.height >= 15,
            "{:?}",
            pane.rect
        );
    }
}

#[test]
fn without_geometry_the_newest_pane_splits_down_and_the_tab_fills_by_count() {
    let caps: Vec<_> = CAPABILITIES
        .iter()
        .copied()
        .filter(|c| *c != "layout.geometry")
        .collect();
    let driver = MemDriver::with_caps(352, 69, caps);
    let core = core(&driver, &MeasuredSplit, state_dir("no-geometry"));
    let mut tabs = std::collections::BTreeSet::new();
    for i in 0..5 {
        tabs.insert(
            core.allocate(&request(&format!("k{i}"), "g"))
                .unwrap()
                .slot
                .tab_id,
        );
    }
    // maxPanesPerTab is 4: the fifth pane opens a second tab.
    assert_eq!(tabs.len(), 2);
    let splits = driver.calls("pane.split");
    assert_eq!(splits.len(), 3);
    assert!(splits.iter().all(|s| s.contains("Down 0.3")), "{splits:?}");
}

#[test]
fn a_driver_without_the_capability_is_unsupported() {
    let driver = MemDriver::with_caps(352, 69, vec![]);
    let core = core(&driver, &MeasuredSplit, state_dir("unsupported"));
    assert!(matches!(
        core.allocate(&request("a", "g")),
        Err(Refusal::Unsupported { .. })
    ));
}

#[test]
fn focus_fronts_only_the_pane_of_a_key_the_store_holds() {
    let driver = MemDriver::new(352, 69);
    let held = core(&driver, &MeasuredSplit, state_dir("focus"));
    let pane = held.allocate(&request("a", "g")).unwrap().slot.pane_id;
    held.focus("a").unwrap();
    assert_eq!(
        driver.log.borrow().last().unwrap(),
        &format!("focus {pane}")
    );
    let before = driver.log.borrow().len();
    assert!(matches!(
        held.focus("never-held"),
        Err(Refusal::Unknown { .. })
    ));
    assert_eq!(driver.log.borrow().len(), before, "no pane was touched");
    let bare = MemDriver::with_caps(352, 69, vec![]);
    let bare_core = core(&bare, &MeasuredSplit, state_dir("focus-bare"));
    assert!(matches!(
        bare_core.focus("a"),
        Err(Refusal::Unsupported { .. })
    ));
}

#[test]
fn invalid_keys_are_refused() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("keys"));
    for key in ["", "../x", "a/b", "a.launched", "-a"] {
        assert!(core.allocate(&request(key, "g")).is_err(), "{key}");
    }
}

#[test]
fn the_core_never_reads_labels_or_lists_to_decide() {
    let source = include_str!("../src/core.rs");
    for forbidden in [
        "pane list",
        "tab list",
        "tab_list",
        "pane_list",
        "list_panes",
        ".display.label ==",
        "label ==",
    ] {
        assert!(
            !source.contains(forbidden),
            "core.rs must not use `{forbidden}`"
        );
    }
    assert!(!source.contains("cfg(target_os"), "core has no OS branches");
}

#[test]
fn attach_records_the_pane_and_release_never_closes_it() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("attach"));
    let own = core.allocate(&request("own", "g")).unwrap().slot;
    run_caller_in(&driver, &own.pane_id);
    let attached = core.attach("att", &own.pane_id, None, None).unwrap();
    assert_eq!(attached.origin, Origin::Attached);
    let out = core.release("att", Disposition::Close, None).unwrap();
    assert_eq!(
        out,
        ReleaseOutcome::Released {
            disposition: Disposition::Close
        }
    );
    assert!(driver.calls("pane.close").is_empty());
    assert!(driver.panes.borrow().contains_key(&own.pane_id));
}

#[test]
fn attach_takes_only_a_pane_whose_shell_is_the_caller_or_one_of_its_ancestors() {
    let driver = MemDriver::new(352, 69);
    let root = state_dir("attach-owner");
    let core = core(&driver, &MeasuredSplit, root.clone());
    let pane = core.allocate(&request("own", "g")).unwrap().slot.pane_id;
    let not_owned = |outcome: Result<Allocation, Refusal>| match outcome {
        Err(Refusal::Unknown { reason }) if reason.starts_with("pane-not-owned:") => reason,
        other => panic!("expected pane-not-owned, got {other:?}"),
    };

    // A live process that is not an ancestor of the caller: it descends from the caller, not the other way round.
    let mut stranger = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("spawn sleep");
    driver.set_foreground(&pane, stranger.id(), vec![], stranger.id());
    let reason = not_owned(core.attach("a-stranger", &pane, None, None));
    assert!(
        reason.contains(&stranger.id().to_string())
            && reason.contains(&std::process::id().to_string()),
        "the refusal names both: {reason}"
    );
    let _ = stranger.kill();
    let _ = stranger.wait();

    // The caller's own shell is the pane's shell.
    run_caller_in(&driver, &pane);
    assert_eq!(
        core.attach("a-own", &pane, None, None).unwrap().origin,
        Origin::Attached
    );

    // An ancestor's shell counts: the caller runs inside it (a pane's shell starts the agent that starts the caller).
    #[cfg(target_os = "linux")]
    {
        let parent = fgos_terminal_control::identity::parent_of_this_process()
            .filter(|p| *p > 1)
            .expect("a test process has a parent");
        driver.set_foreground(&pane, parent, vec![], parent);
        assert_eq!(
            core.attach("a-ancestor", &pane, None, None).unwrap().origin,
            Origin::Attached
        );
    }
}

#[test]
fn a_caller_the_os_does_not_name_never_takes_a_pane_even_through_a_key_already_bound_to_it() {
    let driver = MemDriver::new(352, 69);
    let root = state_dir("attach-unnamed-caller");
    let pane = core(&driver, &MeasuredSplit, root.clone())
        .allocate(&request("own", "g"))
        .unwrap()
        .slot
        .pane_id;
    run_caller_in(&driver, &pane);
    core(&driver, &MeasuredSplit, root.clone())
        .attach("bound", &pane, None, None)
        .unwrap();

    for caller in [None, Some(u32::MAX - 1), Some(1)] {
        let outcome = core(&driver, &MeasuredSplit, root.clone())
            .with_caller(caller)
            .attach("bound", &pane, None, None);
        assert!(
            matches!(&outcome, Err(Refusal::Unknown { reason }) if reason.starts_with("pane-not-owned:")),
            "caller {caller:?}: {outcome:?}"
        );
    }
}

#[test]
fn a_caller_closes_its_own_attached_pane_and_no_other() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("attach-close-own"));
    let mine = core.allocate(&request("mine", "g")).unwrap().slot;
    let other = core.allocate(&request("other", "g")).unwrap().slot;
    run_caller_in(&driver, &mine.pane_id);
    run_caller_in(&driver, &other.pane_id);
    core.attach("att-mine", &mine.pane_id, None, None).unwrap();
    core.attach("att-other", &other.pane_id, None, None)
        .unwrap();

    // Naming a different pane as the caller's own, or none, never closes.
    core.release_as("att-other", Disposition::Close, None, Some(&mine.pane_id))
        .unwrap();
    assert!(driver.calls("pane.close").is_empty());

    let out = core
        .release_as("att-mine", Disposition::Close, None, Some(&mine.pane_id))
        .unwrap();
    assert_eq!(
        out,
        ReleaseOutcome::Released {
            disposition: Disposition::Close
        }
    );
    assert_eq!(driver.calls("pane.close").len(), 1);
    assert!(!driver.panes.borrow().contains_key(&mine.pane_id));
    assert!(driver.panes.borrow().contains_key(&other.pane_id));
}

#[test]
fn cwd_and_merged_quiet_env_reach_the_driver_for_a_new_tab_and_for_a_split() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("spawn-env"));
    let mut first = request("a", "g");
    first.cwd = Some("/work".into());
    first.env.insert("K".into(), "v".into());
    core.allocate(&first).unwrap();
    let mut second = request("b", "g");
    second.cwd = Some("/other".into());
    core.allocate(&second).unwrap();
    assert!(driver.calls("tab.create")[0].contains("cwd=/work env=2"));
    assert!(driver.calls("pane.split")[0].contains("cwd=/other env=1"));
}

#[test]
fn an_attached_pane_joins_the_group_it_names_and_the_next_pane_opens_beside_it() {
    let driver = MemDriver::new(352, 69);
    let core = core(&driver, &MeasuredSplit, state_dir("attach-group"));
    let own = core.allocate(&request("own", "other")).unwrap().slot;
    run_caller_in(&driver, &own.pane_id);
    let attached = core
        .attach("anchor", &own.pane_id, Some("batch"), None)
        .unwrap();
    assert_eq!(attached.origin, Origin::Attached);
    let next = core.allocate(&request("seat", "batch")).unwrap().slot;
    assert_eq!(
        next.tab_id, own.tab_id,
        "the batch continues in the tab of its attached pane"
    );
    assert_eq!(driver.tab_count(), 1);
    assert_eq!(driver.calls("pane.split").len(), 1);
}

/// The proof a pane nobody allocated needs before `send`, `read` or `inspect` take its pane id.
#[cfg(target_os = "linux")]
#[test]
fn a_pane_with_no_record_is_reached_only_by_the_process_proven_to_run_in_it() {
    use fgos_process::facts::self_identity;
    use fgos_terminal_control::core::Want;
    use fgos_terminal_control::driver::{ForegroundProcess, Rect};

    let driver = MemDriver::new(352, 69);
    let pane = "wK:pPT";
    let (me, shell) = (std::process::id(), std::os::unix::process::parent_id());
    let start = self_identity().unwrap().start_time;
    let head = ForegroundProcess {
        pid: me,
        argv: vec!["claude".into()],
    };
    let area = Rect {
        x: 0,
        y: 0,
        width: 80,
        height: 24,
    };
    driver.panes.borrow_mut().insert(
        pane.into(),
        MemPane::new(pane, "t1".into(), area, bare(shell), vec![]),
    );
    driver.set_foreground(pane, shell, vec![head.clone()], me);
    let root = state_dir("owned-pane");
    let reach = |start: &str| {
        let owned = core(&driver, &MeasuredSplit, root.clone()).with_owned_pane(pane, me, start);
        let sent = owned.send(pane, Some("hi"), None, false);
        let live = owned.inspect_parts(pane, Want::default()).pane;
        (sent, live)
    };

    assert_eq!(reach(&start), (Ok(SendOutcome::Sent), PaneState::Live));
    let refused = |start: &str| {
        let (sent, live) = reach(start);
        assert!(
            matches!(&sent, Err(Refusal::Unknown { reason }) if reason.starts_with("pane-not-owned")),
            "{sent:?}"
        );
        assert_eq!(live, PaneState::Unknown);
    };
    // Another start time: the pid was reused.
    refused("1");
    // Under the shell, but not in the foreground.
    driver.set_foreground(pane, shell, vec![], shell);
    refused(&start);
    // In the list, under another pane's shell.
    driver.set_foreground(pane, u32::MAX - 1, vec![head], me);
    refused(&start);
    // No proof asked for, no way in.
    let plain = core(&driver, &MeasuredSplit, root);
    assert!(plain.send(pane, Some("hi"), None, false).is_err());
}
