//! What an older release wrote is read here, and what is written here is read by it.
mod support;

use fgos_store::{
    append::{append_masked, AppendRequest, EventInput, Positions},
    cursor::Cursor,
    identity::StoreIdentity,
    layout::{Layout, StreamId},
    read::{read, ReadRequest},
    registry::Registry,
    seal::{seal, SealRequest},
    sync::{sync, SyncRequest},
};
use fgos_store_core::{
    envelope::{Envelope, Scope},
    ledger::writer_key,
    ports::durable::{Batch, DurablePlace},
};
use support::{git, Clone, World};

struct Old {
    layout: Layout,
    machine: String,
}

impl Old {
    fn new(clone: &Clone) -> Self {
        // A test harness serves no holder-lock helper roles; the old crate's Git children borrow its locks.
        let (_, repo) = clone.open_repo();
        let layout = Layout::from_common_dir(Some(repo.common_dir())).unwrap();
        fgos_store::locks::prepare_directories(&layout.root).unwrap();
        Self {
            layout,
            machine: clone.machine.clone(),
        }
    }

    /// One batch of `n` events on the project ledger.
    fn append(&self, n: usize) {
        let mut registry = Registry::default();
        registry
            .register(
                serde_json::from_value(serde_json::json!({"v":1,"types":[
                    {"type":"work.add","domain":"work","scope":"project","schemaVersion":1,"sealOnWrite":false}
                ]}))
                .unwrap(),
            )
            .unwrap();
        let events: Vec<_> = (0..n)
            .map(|i| EventInput {
                event_type: "work.add".into(),
                schema_version: 1,
                payload: serde_json::json!({"id": i, "text": "🦀"}),
                ts: format!("2026-02-28T23:59:{:02}.000Z", i % 60),
            })
            .collect();
        append_masked(
            &self.layout,
            &registry,
            AppendRequest {
                stream: &StreamId::parse("project").unwrap(),
                events: &events,
                cursor: &Positions::new(),
                writer: "compat",
                machine: &self.machine,
                held_ranks: &[],
            },
            &Default::default(),
        )
        .unwrap();
    }

    fn id(&self) -> String {
        StoreIdentity::open(&self.layout, &self.machine)
            .unwrap()
            .store_id
    }

    fn seal(&self, clone: &Clone) {
        let (driver, repo) = clone.open_repo();
        seal(
            &driver,
            &repo,
            SealRequest {
                layout: &self.layout,
                machine: &self.machine,
                stream: &StreamId::parse("project").unwrap(),
                held_ranks: &[],
                hot_lock_depth: 0,
                opportunistic: false,
            },
        )
        .unwrap();
    }

    fn sync(&self, clone: &Clone) {
        let (driver, repo) = clone.open_repo();
        let synced = sync(
            &driver,
            &repo,
            SyncRequest {
                layout: &self.layout,
                machine: &self.machine,
                remote: "origin",
                no_push: false,
                opportunistic: false,
                held_ranks: &[],
                hot_lock_depth: 0,
            },
        )
        .unwrap();
        assert!(synced.warnings.is_empty(), "{:?}", synced.warnings);
    }

    fn events(&self, clone: &Clone) -> Vec<Envelope> {
        let (driver, repo) = clone.open_repo();
        let origin = if self.layout.store().exists() {
            self.id()
        } else {
            "0".repeat(32)
        };
        read(
            &driver,
            &repo,
            ReadRequest {
                layout: &self.layout,
                origin: &origin,
                machine: &self.machine,
                streams: &[StreamId::parse("project").unwrap()],
                cursor: &Cursor::default(),
                folded: &[],
                project: true,
            },
        )
        .unwrap()
        .sequence
    }
}

#[test]
fn a_commit_made_here_is_the_commit_an_older_release_makes_and_each_reads_the_other() {
    let world = World::new();
    let old_clone = world.clone("old", "machine-aa", 'a');
    let old = Old::new(&old_clone);
    old.append(3);
    let events = old.events(&old_clone);
    old.seal(&old_clone);
    let reference = "refs/fgos/events/machine-aa";
    let sealed = git(&old_clone.root, &["rev-parse", reference]);

    // The same events taken here give the same commit, byte for byte.
    let mut twin = world.clone("twin", "machine-aa", 'a');
    twin.id = old.id();
    let writer = writer_key(&twin.id, "project");
    let taken = twin
        .place()
        .take(&[Batch {
            writer: writer.clone(),
            events: events.clone(),
        }])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    assert_eq!(git(&world.remote, &["rev-parse", reference]), sealed);

    let reader = world.clone("reader", "machine-bb", 'b');
    let mut place = reader.place();
    place.refresh().unwrap();
    assert_eq!(place.give(&writer, 1, 10).unwrap(), events);
    Old::new(&reader).sync(&reader);
    assert_eq!(Old::new(&reader).events(&reader), events);
}

#[test]
fn what_the_old_release_sealed_and_never_pushed_leaves_with_the_next_take() {
    let world = World::new();
    let clone = world.clone("a", "machine-aa", 'a');
    let old = Old::new(&clone);
    old.append(2);
    old.seal(&clone);
    old.append(1);
    let events = old.events(&clone);
    let mut own = world.clone("same", "machine-aa", 'a');
    own.root = clone.root.clone();
    own.id = old.id();
    let writer = writer_key(&own.id, "project");
    let taken = own
        .place()
        .take(&[Batch {
            writer: writer.clone(),
            events: events.clone(),
        }])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);
    let mut reader = world.clone("reader", "machine-bb", 'b').place();
    reader.refresh().unwrap();
    assert_eq!(reader.give(&writer, 1, 10).unwrap(), events);
}

#[test]
fn carried_and_merged_commits_are_read_by_the_old_release() {
    let world = World::new();
    let owner = world.clone("a", "machine-aa", 'a');
    let carrier = world.clone("b", "machine-bb", 'b');
    let event = |seq: u64| {
        let mut event = fgos_store_core::conformance::event('a', "project", seq, &[], "a");
        event.scope = Scope::Project;
        event
    };
    let writer = writer_key(&"a".repeat(32), "project");
    let batch = |events| Batch {
        writer: writer.clone(),
        events,
    };
    let mut place = owner.place();
    place.take(&[batch(vec![event(1)])]).unwrap();
    let release = world.refuse_updates("refs/fgos/events/machine-aa");
    assert_eq!(
        place.take(&[batch(vec![event(2)])]).unwrap().refused.len(),
        1
    );
    release();
    carrier
        .place()
        .take(&[batch(vec![event(2), event(3)])])
        .unwrap();
    let taken = place
        .take(&[batch(vec![event(2), event(3), event(4)])])
        .unwrap();
    assert!(taken.refused.is_empty(), "{:?}", taken.refused);

    let reader = world.clone("reader", "machine-cc", 'c');
    let old = Old::new(&reader);
    old.sync(&reader);
    assert_eq!(old.events(&reader), (1..=4).map(event).collect::<Vec<_>>());
}
