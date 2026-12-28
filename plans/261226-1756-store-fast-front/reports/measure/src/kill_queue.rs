//! Kill runs of the fair queue: waiters, holders and a guard holder are killed; nobody may stop, pass the holder
//! or get out of order.

use crate::{
    fair::{flock, lock_file, Ticket},
    load, processes,
    queue::now,
    scratch::Scratch,
    Res,
};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::Child,
    sync::mpsc::{channel, Receiver, Sender},
    time::Duration,
};

/// Child: `queue-member <dir> <name> <once|hold|guard|storm>`. Says `queued`, then `in <asked> <entered>` when it
/// holds the turn and no one else does, or `overlap`.
pub fn member(args: &[String]) -> Res<()> {
    let [dir, name, mode] = args else {
        return Err("queue-member <dir> <name> <mode>".into());
    };
    let dir = Path::new(dir);
    let (tickets, guard) = (dir.join("tickets"), dir.join("guard.lock"));
    // Independent of the queue: a second process inside the turn is refused this lock.
    let inside = lock_file(&dir.join("inside.lock"))?;
    let say = |line: String| -> Res<()> {
        println!("{line}");
        Ok(std::io::stdout().flush()?)
    };
    if mode == "guard" {
        let held = lock_file(&guard)?;
        flock(&held, libc::LOCK_EX)?;
        say("queued".into())?;
        std::thread::sleep(Duration::from_secs(600));
    }
    let mut turn = 0u64;
    loop {
        let asked = now();
        let place = Ticket::take(&tickets, &guard)?;
        if mode != "storm" {
            say("queued".into())?;
        }
        place.wait()?;
        if flock(&inside, libc::LOCK_EX | libc::LOCK_NB).is_err() {
            say("overlap".into())?;
            flock(&inside, libc::LOCK_EX)?;
        }
        say(format!("in {asked} {}", now()))?;
        match mode.as_str() {
            "hold" => std::thread::sleep(Duration::from_secs(600)),
            "once" => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                turn += 1;
                std::thread::sleep(Duration::from_micros(
                    200 + (turn * 7 + name.len() as u64 * 311) % 1800,
                ));
            }
        }
        flock(&inside, libc::LOCK_UN)?;
        drop(place);
        if mode == "once" {
            return Ok(());
        }
    }
}

struct Member {
    name: String,
    child: Child,
}

fn start(dir: &Path, name: &str, mode: &str, lines: &Sender<(String, String)>) -> Res<Member> {
    let mut child = processes::spawn(&["queue-member", &dir.display().to_string(), name, mode])?;
    let out = child.stdout.take().ok_or("no stdout")?;
    let (lines, who) = (lines.clone(), name.to_owned());
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if lines.send((who.clone(), line)).is_err() {
                break;
            }
        }
    });
    Ok(Member {
        name: name.to_owned(),
        child,
    })
}

fn expect(lines: &Receiver<(String, String)>, who: &str, word: &str) -> Res<()> {
    let (name, line) = lines.recv_timeout(Duration::from_secs(10))?;
    if name != who || line.split(' ').next() != Some(word) {
        return Err(format!("expected {who} {word}, got {name} {line}").into());
    }
    Ok(())
}

fn quiet(lines: &Receiver<(String, String)>) -> Res<()> {
    match lines.recv_timeout(Duration::from_millis(500)) {
        Err(_) => Ok(()),
        Ok((name, line)) => Err(format!("expected nobody to move, got {name} {line}").into()),
    }
}

fn kill(member: &mut Member) -> Res<()> {
    member.child.kill()?;
    member.child.wait()?;
    Ok(())
}

/// Holder h, waiters w1 w2 w3: kill w2 (nothing may move), then h, then check w1, w3 in order.
fn ordered(dir: &Path) -> Res<()> {
    let (send, lines) = channel();
    let mut h = start(dir, "h", "hold", &send)?;
    expect(&lines, "h", "queued")?;
    expect(&lines, "h", "in")?;
    let mut waiters = Vec::new();
    for name in ["w1", "w2", "w3"] {
        waiters.push(start(dir, name, "once", &send)?);
        expect(&lines, name, "queued")?;
    }
    kill(&mut waiters[1])?;
    quiet(&lines)?;
    println!("  waiter in the middle killed: nobody entered while the holder held");
    let killed = now();
    kill(&mut h)?;
    expect(&lines, "w1", "in")?;
    expect(&lines, "w3", "in")?;
    println!(
        "  holder killed: w1 then w3 entered (w3 passed the dead w2), within {:.0} ms including w1's 20 ms turn",
        (now() - killed) as f64 / 1e6
    );
    for w in &mut waiters {
        w.child.wait()?;
    }
    // A killed last waiter leaves a ticket that the next arrival clears.
    let mut h = start(dir, "h", "hold", &send)?;
    expect(&lines, "h", "queued")?;
    expect(&lines, "h", "in")?;
    let mut last = start(dir, "last", "once", &send)?;
    expect(&lines, "last", "queued")?;
    kill(&mut last)?;
    kill(&mut h)?;
    let mut next = start(dir, "next", "once", &send)?;
    expect(&lines, "next", "queued")?;
    expect(&lines, "next", "in")?;
    next.child.wait()?;
    println!("  holder and last waiter killed with nobody behind: a later arrival entered");
    // A process killed while it holds the guard.
    let mut g = start(dir, "g", "guard", &send)?;
    expect(&lines, "g", "queued")?;
    let mut blocked = start(dir, "b", "once", &send)?;
    quiet(&lines)?;
    kill(&mut g)?;
    expect(&lines, "b", "queued")?;
    expect(&lines, "b", "in")?;
    blocked.child.wait()?;
    println!("  guard holder killed: the blocked arrival took its ticket and entered");
    Ok(())
}

/// Eight members taking turns without pause; `kills` of them are killed at changing moments and replaced.
fn storm(dir: &Path, kills: usize) -> Res<()> {
    let (send, lines) = channel();
    let mut members = (0..8)
        .map(|n| start(dir, &format!("s{n}"), "storm", &send))
        .collect::<Res<Vec<_>>>()?;
    let (mut turns, mut overlaps) = (Vec::new(), 0usize);
    let mut random = now() | 1;
    let mut next = move |limit: u64| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random % limit
    };
    let take = |wait: Duration, turns: &mut Vec<(u64, u64)>, overlaps: &mut usize| {
        let end = std::time::Instant::now() + wait;
        while let Some(left) = end.checked_duration_since(std::time::Instant::now()) {
            let Ok((_, line)) = lines.recv_timeout(left) else {
                break;
            };
            let mut words = line.split(' ');
            match (words.next(), words.next(), words.next()) {
                (Some("overlap"), ..) => *overlaps += 1,
                (Some("in"), Some(a), Some(e)) => {
                    if let (Ok(a), Ok(e)) = (a.parse(), e.parse()) {
                        turns.push((a, e));
                    }
                }
                _ => {}
            }
        }
    };
    take(Duration::from_secs(1), &mut turns, &mut overlaps);
    for k in 0..kills {
        take(Duration::from_millis(5 + next(20)), &mut turns, &mut overlaps);
        let victim = next(members.len() as u64) as usize;
        kill(&mut members[victim])?;
        members[victim] = start(dir, &format!("r{k}"), "storm", &send)?;
    }
    take(Duration::from_secs(1), &mut turns, &mut overlaps);
    let last_turn = turns.iter().map(|t| t.1).max().unwrap_or(0);
    let idle_at_end = (now() - last_turn) as f64 / 1e6;
    for m in &mut members {
        println_if_dead(m)?;
        kill(m)?;
    }
    turns.sort_by_key(|t| t.1);
    let gap = turns
        .windows(2)
        .map(|w| (w[1].1 - w[0].1) as f64 / 1e6)
        .fold(0.0, f64::max);
    let inversions = turns.windows(2).filter(|w| w[1].0 < w[0].0).count();
    println!(
        "  storm: {kills} kills, {} turns, {overlaps} overlaps, {inversions} turns out of arrival order, longest \
         gap between turns {gap:.0} ms, last turn {idle_at_end:.0} ms before the check, load {}",
        turns.len(),
        load()
    );
    // An arrival is stamped before it queues for the guard, which keeps no order: inversions are reported, not judged.
    if overlaps > 0 || gap > 5000.0 || idle_at_end > 2000.0 {
        return Err("the fair queue overlapped or stopped".into());
    }
    Ok(())
}

fn println_if_dead(member: &mut Member) -> Res<()> {
    if let Some(status) = member.child.try_wait()? {
        return Err(format!("{} stopped on its own: {status}", member.name).into());
    }
    Ok(())
}

pub fn run() -> Res<()> {
    let scratch = Scratch::create()?;
    for (name, step) in [("ordered", 0), ("storm", 1)] {
        let dir = scratch.dir(name)?;
        std::fs::create_dir_all(dir.join("tickets"))?;
        if step == 0 {
            ordered(&dir)?;
        } else {
            storm(&dir, 1000)?;
        }
    }
    Ok(())
}
