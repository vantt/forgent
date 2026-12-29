//! The services of message-bus: the channel table, the item, the outbox, the rules of what goes where
//! ([`decide`]) and delivery to the project's release ([`deliver`]). Senders write a file through
//! [`outbox::submit`]; nothing here opens a socket. The contract is `packages/message-bus/contracts/channels.v1.json`.

pub mod decide;
pub mod declare;
pub mod deliver;
pub mod fanout;
pub mod item;
pub mod outbox;
