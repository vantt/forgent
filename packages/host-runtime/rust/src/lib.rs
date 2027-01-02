//! `fgos-host-runtime` crate.
//!
//! Kernel types, pure router, authority gate, and invocation pipeline.

pub mod activation;
pub mod authority_gate;
pub mod catalog;
pub mod child_env;
pub mod civil_time;
pub mod cli_args;
pub mod contracts;
pub mod envelope;
pub mod exit_codes;
pub mod invocation_service;
pub mod operation_provider_router;
pub mod packs;
pub mod providers;
pub mod registry;
pub mod verify_contract;

pub use authority_gate::{AdmissionRefused, CallerAdmission, GrantRefused, ProviderGrant};
pub use catalog::CATALOG;
pub use contracts::*;
pub use invocation_service::{
    EventSink, InMemoryEventSink, InvocationControl, InvocationLifecycleRecord, InvocationService,
    InvocationTerminalState, NoopEventSink, OperationProvider,
};
pub use operation_provider_router::{select, SelectionInput, SelectionRefused};
pub use providers::external_process::*;
pub use registry::build_snapshot;

#[cfg(test)]
extern crate self as fgos_host_runtime;
#[cfg(test)]
#[path = "../tests/support/echo_operation.rs"]
pub(crate) mod echo_operation;
