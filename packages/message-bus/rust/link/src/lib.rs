//! The link between two machines: keys, connections and the bytes they carry. It knows no service, no channel and no
//! receiver: the hello and the frames are opaque bytes.

mod connect;
mod keys;

use std::time::Duration;

pub use connect::{Link, LinkError, Peer, PeerState, Received, SendError};
pub use keys::{KeyError, LinkKey, PublicKey};

/// The frame limits of `message-bus/channels.v1`.
pub const MAX_FRAME_BYTES: usize = 65536;
pub const MAX_HELLO_BYTES: usize = 4096;
pub const MAX_STREAMS_PER_CONNECTION: u32 = 64;
pub const MAX_UNFINISHED_HANDSHAKES: usize = 16;

/// A handshake with its hello, and the confirmation of one frame, each get this long.
const PASSED: Duration = Duration::from_secs(2);
const KEEP_ALIVE: Duration = Duration::from_secs(5);
/// A silent connection is given up after three missed keep-alives.
const IDLE: Duration = Duration::from_secs(15);
/// The pause between a failed or closed connection and the next dial.
const REDIAL: Duration = Duration::from_millis(500);
/// Connections kept with one machine; over it the oldest is closed.
const CONNECTIONS_PER_MACHINE: usize = 4;
/// Frames taken from peers and not yet read by the program.
const INBOX: usize = 128;
/// What unfinished handshakes may hold, each and together.
const HANDSHAKE_BUFFER: u64 = 64 * 1024;

#[cfg(test)]
mod tests {
    /// The limits are the contract's, not this crate's own.
    #[test]
    fn frame_limits_are_the_contract_ones() {
        let contract: serde_json::Value =
            serde_json::from_str(include_str!("../../../contracts/channels.v1.json")).unwrap();
        let frame = &contract["frame"];
        assert_eq!(
            frame["alpn"].as_str().unwrap().as_bytes(),
            super::keys::ALPN
        );
        assert_eq!(frame["maxFrameBytes"], super::MAX_FRAME_BYTES);
        assert_eq!(frame["maxHelloBytes"], super::MAX_HELLO_BYTES);
        assert_eq!(
            frame["maxStreamsPerConnection"],
            super::MAX_STREAMS_PER_CONNECTION
        );
        assert_eq!(
            frame["maxUnfinishedHandshakes"],
            super::MAX_UNFINISHED_HANDSHAKES
        );
    }
}
