//! The `notice` channel's receiver (watcher): another machine says something changed, so this one fetches events and
//! runs the watcher tick now. A tick under way is waited for, never skipped, and the fetch happens for every
//! delivery, so notices the bus merged into one lose nothing. Nothing here sends: two machines cannot keep waking
//! each other.

use crate::wiring::identity_log::{events_remote, sync_events};
use crate::wiring::supervision::{run_tick, take_repo_lock};
use fgos_holder_lock::Wait;
use fgos_message_bus::item::{Answer, Item, Refusal};
use fgos_supervision::watcher::TickLock;
use std::any::Any;
use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The longest wait for a tick under way; past it the sender's usual way carries the notice.
const LOCK_WAIT_MS: u64 = 60 * 60 * 1000;
/// Machines told at one instant start apart by up to this much.
const JITTER_MS: u64 = 1000;

pub(super) fn deliver(project: &Path, items: &[&Item], emit: &mut dyn FnMut(Answer)) {
    if items.is_empty() {
        return;
    }
    let enabled = fgos_config::provider::effective_value(project, "watcher.enabled")
        .ok()
        .flatten()
        == Some(serde_json::Value::Bool(true));
    if !enabled {
        answer_all(items, "done", emit);
        return;
    }
    let spread = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::from(d.subsec_nanos()) % JITTER_MS);
    std::thread::sleep(Duration::from_millis(spread));
    let fetch = || {
        let fetched = events_remote(project)
            .map_err(|r| format!("{}: {}", r.reason, r.detail))
            .and_then(|remote| sync_events(project, &remote, true, false));
        if let Err(why) = fetched {
            eprintln!("fgos internal message-bus deliver: notice: {why}");
        }
    };
    let tick = |lock: &dyn TickLock| {
        if let Err(why) = run_tick(project, crate::active_payload_root, &[], lock) {
            eprintln!("fgos internal message-bus deliver: notice: {}", why.message);
        }
    };
    take(project, items, &fetch, &tick, emit);
}

fn answer_all(items: &[&Item], word: &str, emit: &mut dyn FnMut(Answer)) {
    for item in items {
        emit(Answer {
            id: item.id.clone(),
            answer: word.to_owned(),
            code: None,
        });
    }
}

/// Runs `tick` under the watcher's lock, waited for. Once it is held, `began` is said and `fetch` runs.
fn take(
    project: &Path,
    items: &[&Item],
    fetch: &dyn Fn(),
    tick: &dyn Fn(&dyn TickLock),
    emit: &mut dyn FnMut(Answer),
) {
    let lock = WaitedLock {
        project,
        items,
        fetch,
        emit: RefCell::new(emit),
        began: false.into(),
    };
    tick(&lock);
    let began = lock.began.get();
    let emit = lock.emit.into_inner();
    if began {
        answer_all(items, "done", emit);
    } else {
        for item in items {
            emit(Answer::refusal(&item.id, Refusal::NotReady));
        }
    }
}

/// The tick's lock port that waits for the lock and, holding it, reports and fetches before the tick goes on.
struct WaitedLock<'a> {
    project: &'a Path,
    items: &'a [&'a Item],
    fetch: &'a dyn Fn(),
    emit: RefCell<&'a mut dyn FnMut(Answer)>,
    began: std::cell::Cell<bool>,
}

impl TickLock for WaitedLock<'_> {
    fn try_take(&self) -> Result<Option<Box<dyn Any>>, String> {
        let guard = take_repo_lock(self.project, "watcher", Wait::Ms(LOCK_WAIT_MS))?;
        if guard.is_some() {
            self.began.set(true);
            answer_all(self.items, "began", &mut **self.emit.borrow_mut());
            (self.fetch)();
        }
        Ok(guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn item() -> Item {
        serde_json::from_str(
            r#"{"v":1,"id":"n","channel":"broadcast","createdAtMs":1,"deadlineMs":2,"body":{}}"#,
        )
        .unwrap()
    }

    #[test]
    fn a_notice_waits_for_the_tick_under_way_then_fetches_and_runs_one_under_the_same_lock() {
        let dir = std::env::temp_dir().join(format!("fgos-bus-notice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let running = take_repo_lock(&dir, "watcher", Wait::Try).unwrap().unwrap();
        let (said, heard) = mpsc::channel();
        let project = dir.clone();
        let receiver = std::thread::spawn(move || {
            let item = item();
            let fetch = || said.send("fetch".to_owned()).unwrap();
            let tick = |lock: &dyn TickLock| {
                let held = lock.try_take().unwrap().unwrap();
                // The tick runs under the lock the notice waited for.
                assert!(take_repo_lock(&project, "watcher", Wait::Try)
                    .unwrap()
                    .is_none());
                said.send("tick".to_owned()).unwrap();
                drop(held);
            };
            take(&project, &[&item], &fetch, &tick, &mut |answer| {
                said.send(answer.answer).unwrap()
            });
        });
        assert!(heard.recv_timeout(Duration::from_millis(200)).is_err());
        drop(running);
        receiver.join().unwrap();
        assert_eq!(
            heard.iter().collect::<Vec<_>>(),
            ["began", "fetch", "tick", "done"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
