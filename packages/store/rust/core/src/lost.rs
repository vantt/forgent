//! A writer whose machine is gone for good can be declared lost, so that what waits for its numbers goes on. The store
//! records that as an event of its own, under a type no component can declare.

pub const WRITER_LOST: &str = "store.writer-lost";
