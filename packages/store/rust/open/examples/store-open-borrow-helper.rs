//! The helper roles of the holder-lock port for this crate's tests. On Windows a borrowed Git child needs a second
//! program to keep its job, and a test harness serves no role; `cargo test` builds this one beside the tests.

fn main() {
    // `internal holder-lock-helper <role> ...`
    let args: Vec<_> = std::env::args_os().skip(3).collect();
    std::process::exit(fgos_holder_lock::helper::main(&args));
}
