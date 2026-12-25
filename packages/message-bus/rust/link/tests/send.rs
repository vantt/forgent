//! One frame, one confirmation, and the bounds on what a peer can make this program hold.

mod common;

use std::time::Duration;

use common::{until, Node};
use fgos_message_bus_link::{SendError, MAX_FRAME_BYTES};

const SOON: Duration = Duration::from_secs(5);

#[tokio::test(flavor = "multi_thread")]
async fn a_frame_arrives_whole_from_the_machine_its_key_names() {
    let (a, mut b) = (Node::new("a"), Node::new("b"));
    a.trusts(&[("b", &b.key, Some(b.address()))]);
    b.trusts(&[("a", &a.key, None)]);
    until("a link", SOON, || a.connected_to("b")).await;
    assert_eq!(
        a.link.peers()["b"].hello.as_deref(),
        Some(&b"hello from b"[..])
    );

    let largest = vec![7u8; MAX_FRAME_BYTES];
    a.link.send("b", &largest).await.unwrap();
    let got = b.inbox.recv().await.unwrap();
    assert_eq!((got.machine.as_str(), got.bytes), ("a", largest));

    let over = vec![0u8; MAX_FRAME_BYTES + 1];
    assert_eq!(a.link.send("b", &over).await, Err(SendError::TooLarge));
    assert!(a.connected_to("b"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_receiver_that_does_not_read_fills_the_queue_and_keeps_the_link() {
    let (a, mut b) = (Node::new("a"), Node::new("b"));
    a.trusts(&[("b", &b.key, Some(b.address()))]);
    b.trusts(&[("a", &a.key, None)]);
    until("a link", SOON, || a.connected_to("b")).await;

    let mut taken = 0;
    let refusal = loop {
        match a.link.send("b", b"x").await {
            Ok(()) => taken += 1,
            Err(refusal) => break refusal,
        }
        assert!(taken <= 1000, "the queue has no bound");
    };
    assert_eq!(refusal, SendError::QueueFull);
    assert!(a.connected_to("b"));

    for _ in 0..taken {
        b.inbox.recv().await.unwrap();
    }
    a.link.send("b", b"after").await.unwrap();
}
