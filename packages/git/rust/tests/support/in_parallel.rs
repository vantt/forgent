// Crash points are independent: each builds its own repository and its own child process. Most of a point is
// waiting on `git` and `fsync`, not computing, so a few run at the same time.
const CRASH_POINT_WORKERS: usize = 4;

/// Runs `case` once for every index below `count`; a failed assertion in any of them fails the test.
fn in_parallel(count: usize, case: impl Fn(usize) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..CRASH_POINT_WORKERS.min(count) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if at >= count {
                    break;
                }
                case(at);
            });
        }
    });
}
