//! One integration-test binary for this crate: every file under `tests/` that shares no process-global state
//! is loaded here as a module (`autotests = false`; the files that keep their own target are declared in
//! `Cargo.toml`). `test/scripts/rust-test-targets.test.mjs` fails when a new file is in neither place.
//!
//! Module names are the file names, so `cargo test -p <crate> <file name>` still selects one file's tests.
//!
//! `shared` is the OS-neutral half (`portable` and `support` both use it); `portable` loads on every OS the
//! crate builds for, and `support` is the Unix gate half, so it is declared under the same gate as the files
//! that use it.

mod portable;
mod shared;
#[cfg(unix)]
mod support;

#[path = "adopt_concurrency.rs"]
mod adopt_concurrency;
#[path = "adopt_matrix.rs"]
mod adopt_matrix;
#[path = "adopt_scan_perf.rs"]
mod adopt_scan_perf;
#[path = "controller_cancel.rs"]
mod controller_cancel;
#[path = "controller_config.rs"]
mod controller_config;
#[path = "controller_cwd_lock.rs"]
mod controller_cwd_lock;
#[path = "controller_launch.rs"]
mod controller_launch;
#[path = "controller_runtime_dir.rs"]
mod controller_runtime_dir;
#[path = "controller_sweep.rs"]
mod controller_sweep;
#[path = "envelope_digest_vectors.rs"]
mod envelope_digest_vectors;
#[path = "gate_ceiling.rs"]
mod gate_ceiling;
#[path = "gate_go.rs"]
mod gate_go;
#[path = "gate_orphan.rs"]
mod gate_orphan;
#[path = "gate_pid1.rs"]
mod gate_pid1;
#[path = "gate_portable.rs"]
mod gate_portable;
#[path = "gate_terminal_socket.rs"]
mod gate_terminal_socket;
#[path = "head_relay.rs"]
mod head_relay;
#[path = "head_request.rs"]
mod head_request;
#[path = "head_role_binding.rs"]
mod head_role_binding;
#[path = "lanes.rs"]
mod lanes;
#[path = "machine_capacity.rs"]
mod machine_capacity;
#[path = "supervise_crash.rs"]
mod supervise_crash;
#[path = "supervise_guard.rs"]
mod supervise_guard;
#[path = "supervise_lifecycle.rs"]
mod supervise_lifecycle;
#[path = "supervise_portable.rs"]
mod supervise_portable;
#[path = "supervise_terminal_fake_herdr.rs"]
mod supervise_terminal_fake_herdr;
#[path = "unix_lease_record.rs"]
mod unix_lease_record;
