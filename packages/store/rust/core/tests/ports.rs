//! The in-memory adapters pass the suite of their port.
use fgos_store_core::{
    conformance,
    memory::{ManualClock, MemoryLock, MemoryNet, MemoryPlace, MemoryStorage, SeededRandom},
    ports::{durable::DurablePlace, local::LocalStorage, lock::Lock},
};

#[test]
fn memory_storage_passes_the_local_storage_suite() {
    let storage = MemoryStorage::new();
    conformance::local_storage(&mut || Box::new(storage.clone()) as Box<dyn LocalStorage>);
}

#[test]
fn memory_lock_passes_the_lock_suite() {
    let lock = MemoryLock::default();
    conformance::lock(&|| Box::new(lock.clone()) as Box<dyn Lock + Send>);
}

#[test]
fn memory_place_passes_the_durable_place_suite() {
    let place = MemoryPlace::new();
    conformance::durable_place(
        &mut || Box::new(place.client()) as Box<dyn DurablePlace>,
        &|down| place.set_down(down),
    );
}

#[test]
fn memory_net_passes_the_peers_suite() {
    let net = MemoryNet::new();
    net.link("a", "b");
    let (mut a, mut b) = (net.endpoint("a"), net.endpoint("b"));
    conformance::peers("a", &mut a, "b", &mut b, &|cut| {
        if cut {
            net.cut("a", "b")
        } else {
            net.link("a", "b")
        }
    });
}

#[test]
fn memory_clock_and_randomness_pass_their_suites() {
    let clock = ManualClock::default();
    conformance::clock(&clock);
    clock.advance(90_061_001);
    assert_eq!(
        fgos_store_core::ports::clock::Clock::timestamp(&clock),
        "2026-01-02T01:01:01.001Z"
    );
    conformance::randomness(&SeededRandom::new(1));
}
