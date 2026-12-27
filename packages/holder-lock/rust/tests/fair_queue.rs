//! Fair mode against real processes: places are served in the order they were taken, a deadline leaves no ticket,
//! and killed waiters or holders block nobody and let nobody pass the holder.
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{channel, Receiver, Sender},
    time::{Duration, Instant},
};

use fgos_holder_lock::fair::{FairError, FairQueue};
use fgos_holder_lock::{acquire, release, Acquire, Mode, Resource, Wait};

use crate::common::{serial, temp_dir};

const ROLE: &str = "FAIR_QUEUE_MEMBER";
const LONG: Duration = Duration::from_secs(30);

fn say(line: &str) {
    // On a line of its own, even after a partial line of the test runner.
    println!("\nmember {line}");
    std::io::stdout().flush().unwrap();
}

/// The child process of the tests below; it does nothing unless one of them spawned it.
#[test]
fn member_entry() {
    let Ok(spec) = std::env::var(ROLE) else {
        return;
    };
    let (mode, dir) = spec.split_once('=').expect("mode=dir");
    let dir = Path::new(dir);
    let queue = FairQueue::new(dir);
    // A lock independent of the queue: a second process inside the turn is refused it.
    let inside = Resource::new("inside", dir.join("inside.lock"));
    loop {
        let place = queue.acquire(LONG).expect("a place");
        let Acquire::Acquired(turn) = acquire(&inside, Mode::Ex, Wait::Try, 2000) else {
            say("overlap");
            return;
        };
        say("in");
        std::thread::sleep(match mode {
            "hold" => Duration::from_secs(600),
            "once" => Duration::from_millis(20),
            _ => Duration::from_micros(500),
        });
        release(turn);
        drop(place);
        if mode == "once" {
            return;
        }
    }
}

struct Member(Child);

impl Member {
    fn kill(&mut self) {
        self.0.kill().unwrap();
        self.0.wait().unwrap();
    }
}

impl Drop for Member {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

type Line = (&'static str, String);

fn start(dir: &Path, name: &'static str, mode: &str, lines: &Sender<Line>) -> Member {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "fair_queue::member_entry", "--nocapture"])
        .stdout(Stdio::piped());
    command.env(ROLE, format!("{mode}={}", dir.display()));
    let mut child = command.spawn().unwrap();
    let out = child.stdout.take().unwrap();
    let lines = lines.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(word) = line.strip_prefix("member ") {
                if lines.send((name, word.to_owned())).is_err() {
                    break;
                }
            }
        }
    });
    Member(child)
}

fn tickets(dir: &Path) -> Vec<u64> {
    let mut found: Vec<u64> = fs::read_dir(dir.join("tickets"))
        .map(|entries| {
            entries
                .map(|e| e.unwrap().file_name().to_str().unwrap().parse().unwrap())
                .collect()
        })
        .unwrap_or_default();
    found.sort_unstable();
    found
}

fn wait_for_tickets(dir: &Path, count: usize) {
    let end = Instant::now() + Duration::from_secs(20);
    while tickets(dir).len() < count {
        assert!(
            Instant::now() < end,
            "no {count} tickets: {:?}",
            tickets(dir)
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn entered(lines: &Receiver<Line>, who: &str) {
    let (name, line) = lines.recv_timeout(Duration::from_secs(20)).expect(who);
    assert_eq!((name, line.as_str()), (who, "in"));
}

fn nobody_moves(lines: &Receiver<Line>) {
    let moved = lines.recv_timeout(Duration::from_millis(500));
    assert!(moved.is_err(), "{moved:?}");
}

fn scratch(name: &str) -> PathBuf {
    temp_dir(name)
}

#[test]
fn places_are_served_in_order_and_a_killed_waiter_or_holder_blocks_nobody() {
    let _serial = serial();
    let dir = scratch("fair-order");
    let (send, lines) = channel();
    let mut holder = start(&dir, "h", "hold", &send);
    entered(&lines, "h");
    let mut waiters = Vec::new();
    for (count, name) in ["w1", "w2", "w3"].into_iter().enumerate() {
        waiters.push(start(&dir, name, "once", &send));
        wait_for_tickets(&dir, count + 2);
    }
    waiters[1].kill();
    nobody_moves(&lines);
    holder.kill();
    entered(&lines, "w1");
    entered(&lines, "w3");
    for waiter in &mut waiters {
        waiter.0.wait().unwrap();
    }

    // A killed holder and a killed last waiter with nobody behind them: a later arrival clears both.
    let mut holder = start(&dir, "h", "hold", &send);
    entered(&lines, "h");
    let mut last = start(&dir, "last", "once", &send);
    wait_for_tickets(&dir, 2);
    last.kill();
    holder.kill();
    drop(
        FairQueue::new(&dir)
            .acquire(LONG)
            .expect("the queue is free"),
    );
    assert!(tickets(&dir).is_empty(), "{:?}", tickets(&dir));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_deadline_removes_the_ticket_and_keeps_the_place_of_those_behind() {
    let _serial = serial();
    let dir = scratch("fair-deadline");
    let queue = FairQueue::new(&dir);
    let holder = queue.acquire(LONG).unwrap();
    let (send, lines) = channel();
    std::thread::scope(|scope| {
        let impatient = scope.spawn(|| queue.acquire(Duration::from_millis(1500)));
        wait_for_tickets(&dir, 2);
        let mut behind = start(&dir, "behind", "once", &send);
        wait_for_tickets(&dir, 3);
        match impatient.join().unwrap() {
            Err(FairError::Timeout { waited_ms }) => assert!(waited_ms >= 1500),
            other => panic!("expected a timeout, got {other:?}"),
        }
        assert_eq!(tickets(&dir), [1, 3]);
        nobody_moves(&lines);
        drop(holder);
        entered(&lines, "behind");
        behind.0.wait().unwrap();
    });
    assert!(tickets(&dir).is_empty(), "{:?}", tickets(&dir));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn killing_members_at_changing_moments_never_overlaps_or_stops_the_queue() {
    let _serial = serial();
    let dir = scratch("fair-storm");
    let (send, lines) = channel();
    let mut members: Vec<Member> = (0..6).map(|_| start(&dir, "s", "storm", &send)).collect();
    let turns = |wait: Duration| {
        let end = Instant::now() + wait;
        let mut count = 0usize;
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            let Ok((_, line)) = lines.recv_timeout(left) else {
                break;
            };
            assert_eq!(line, "in", "two processes were inside at once");
            count += 1;
        }
        count
    };
    assert!(turns(Duration::from_secs(1)) > 0, "the queue never started");
    for kill in 0..150u64 {
        turns(Duration::from_millis(5 + kill % 17));
        let victim = (kill * 5 % members.len() as u64) as usize;
        members[victim].kill();
        members[victim] = start(&dir, "s", "storm", &send);
    }
    turns(Duration::from_millis(500));
    assert!(
        turns(Duration::from_millis(500)) > 0,
        "the queue stopped after the kills"
    );
    for member in &mut members {
        assert!(
            member.0.try_wait().unwrap().is_none(),
            "a member stopped on its own"
        );
    }
    drop(members);
    drop(
        FairQueue::new(&dir)
            .acquire(LONG)
            .expect("the queue is free"),
    );
    let _ = fs::remove_dir_all(&dir);
}
