//! Delivery against a stand-in release activated in a temporary project.
#![cfg(unix)]

use fgos_message_bus::decide::{End, Project, Run};
use fgos_message_bus::deliver::Deliverer;
use fgos_message_bus::item::Item;
use fgos_process::test_support::{install_script, retry_on_busy, Scratch};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Scene {
    root: Scratch,
}

impl Scene {
    fn new() -> Self {
        let scene = Self {
            root: Scratch::new("mbus-deliver-"),
        };
        std::fs::create_dir_all(scene.root.join("project/.fgos/installation")).unwrap();
        scene
    }

    /// Activates a release whose `fgos` is `script`; `digit` names the release.
    fn activate(&self, digit: char, script: &str) {
        let hex = digit.to_string().repeat(64);
        install_script(
            &self
                .root
                .join(format!("state/releases/sha256-{hex}/bin/fgos")),
            format!("#!/bin/sh\n{script}\n").as_bytes(),
        );
        std::fs::write(
            self.root.join("project/.fgos/installation/activation.json"),
            json!({ "status": "ready", "artifactDigest": format!("sha256:{hex}") }).to_string(),
        )
        .unwrap();
    }

    fn run(&self, channel: &str) -> Run {
        let state = self.root.join("state").to_string_lossy().into_owned();
        Run {
            id: 1,
            channel: channel.to_owned(),
            project: Project {
                dir: self.root.join("project"),
                id: "p".to_owned(),
                env: [
                    ("FGOS_STATE_ROOT".to_owned(), state),
                    ("FROM_ENTRY".to_owned(), "entry".to_owned()),
                ]
                .into(),
                clone: None,
            },
            items: vec![Item {
                name: None,
                level: None,
                v: 1,
                id: "m".to_owned(),
                channel: channel.to_owned(),
                to: None,
                from: Some("b".to_owned()),
                clone: None,
                to_clone: None,
                catch_up: false,
                cancels: None,
                created_at_ms: 0,
                deadline_ms: 1,
                body: json!({}),
            }],
        }
    }

    fn seen(&self, name: &str) -> String {
        std::fs::read_to_string(self.root.join("project").join(name)).unwrap_or_default()
    }
}

fn deliver(deliverer: &Deliverer, run: &Run, limit: Option<Duration>) -> (End, Vec<String>) {
    let mut words = Vec::new();
    // A script just written may still be open in a child another test is starting.
    let end =
        retry_on_busy(|| Ok(deliverer.deliver_within(run, limit, |a| words.push(a.answer.answer))))
            .unwrap();
    (end, words)
}

#[test]
fn the_active_release_gets_the_items_and_answers_while_it_works() {
    let scene = Scene::new();
    // It ends only once the reader has seen `began`.
    scene.activate(
        'a',
        "echo \"$* $FROM_ENTRY\" > argv\ncat > input\necho '{\"id\":\"m\",\"answer\":\"began\"}'\n\
         while [ ! -f go ]; do sleep 0.02; done\necho '{\"id\":\"m\",\"answer\":\"done\"}'",
    );
    let go = scene.root.join("project/go");
    let mut words = Vec::new();
    let end = Deliverer::default().deliver_within(
        &scene.run("broadcast"),
        Some(Duration::from_secs(30)),
        |line| {
            std::fs::write(&go, "").unwrap();
            words.push(line.answer.answer);
        },
    );
    assert_eq!(
        (end, words),
        (End::Done, vec!["began".into(), "done".into()])
    );
    let dir = scene.root.join("project");
    assert_eq!(
        scene.seen("argv"),
        format!(
            "internal message-bus deliver --channel broadcast --dir {} entry\n",
            dir.display()
        )
    );
    let item: Item = serde_json::from_str(scene.seen("input").trim()).unwrap();
    assert_eq!(item.id, "m");
}

#[test]
fn only_a_release_without_the_door_is_not_asked_again() {
    let scene = Scene::new();
    let deliverer = Deliverer::default();
    let run = scene.run("mail");
    assert_eq!(deliver(&deliverer, &run, None).0, End::Failed, "no release");

    scene.activate('b', "echo x >> asked\nexit 1");
    assert_eq!(deliver(&deliverer, &run, None).0, End::Failed);
    assert_eq!(deliver(&deliverer, &run, None).0, End::Failed);
    assert_eq!(scene.seen("asked"), "x\nx\n");

    scene.activate(
        'c',
        "echo y >> old\necho '{\"v\":2,\"result\":\"error\",\"code\":\"host-version-mismatch\"}'\nexit 3",
    );
    assert_eq!(deliver(&deliverer, &run, None).0, End::NoDoor);
    assert_eq!(deliver(&deliverer, &run, None).0, End::NoDoor);
    assert_eq!(scene.seen("old"), "y\n");

    scene.activate('d', "echo '{\"id\":\"m\",\"answer\":\"received\"}'");
    assert_eq!(
        deliver(&deliverer, &run, None),
        (End::Done, vec!["received".to_owned()])
    );
}

#[test]
fn a_delivery_over_its_time_is_ended() {
    let scene = Scene::new();
    scene.activate('e', "sleep 30 & echo $! > child\nwait");
    let started = Instant::now();
    let limit = Some(Duration::from_secs(1));
    assert_eq!(
        deliver(&Deliverer::default(), &scene.run("mail"), limit).0,
        End::Failed
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    // What the delivery started is ended with it; a zombie awaiting its reaper counts as ended.
    let stat = format!("/proc/{}/stat", scene.seen("child").trim());
    let running = || {
        std::fs::read_to_string(&stat).is_ok_and(|text| {
            text.rsplit(')')
                .next()
                .is_some_and(|rest| !rest.trim_start().starts_with('Z'))
        })
    };
    while running() && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!running(), "the delivery's own child outlived it");
}

#[test]
fn a_query_delivery_has_only_the_life_its_call_has_left() {
    let scene = Scene::new();
    scene.activate('f', "sleep 60");
    let mut run = scene.run("fleet-query");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    run.items[0].deadline_ms = u64::try_from(now.as_millis()).unwrap() + 1_000;
    let started = Instant::now();
    let end = Deliverer::default().deliver(&run, &AtomicBool::new(false), |_| {});
    assert_eq!(end, End::Failed);
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_stopped_delivery_ends_its_child_and_is_no_failure() {
    let scene = Scene::new();
    scene.activate(
        'c',
        "cat > input\necho '{\"id\":\"m\",\"answer\":\"part\",\"body\":1}'\nsleep 30",
    );
    let stop = AtomicBool::new(false);
    let started = Instant::now();
    let mut bodies = Vec::new();
    let end = Deliverer::default().deliver(&scene.run("broadcast"), &stop, |line| {
        bodies.push(line.body);
        stop.store(true, Ordering::Relaxed);
    });
    assert_eq!((end, bodies), (End::Done, vec![Some(json!(1))]));
    assert!(started.elapsed() < Duration::from_secs(10));
}
