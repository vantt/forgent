//! The services of message-bus: the channel table, the item and the outbox. Senders write a file through
//! [`outbox::submit`]; nothing here opens a socket. The contract is `packages/message-bus/contracts/channels.v1.json`.

pub mod item;
pub mod outbox;
