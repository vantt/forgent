//! Who the link lets in. Each refusal stands beside the same set-up with the right key, which connects.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use common::{loopback, until, Node, SEVERAL_DIALS};
use fgos_message_bus_link::{LinkKey, SendError};
use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::AlwaysResolvesClientRawPublicKeys;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::AlwaysResolvesServerRawPublicKeys;
use rustls::sign::CertifiedKey;
use rustls::{DigitallySignedStruct, DistinguishedName, SignatureScheme};
use tokio::time::sleep;

const SOON: Duration = Duration::from_secs(5);

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_key_calling_is_refused() {
    let (a, b, stranger) = (Node::new("a"), Node::new("b"), Node::new("stranger"));
    a.trusts(&[("b", &b.key, None)]);
    b.trusts(&[("a", &a.key, Some(a.address()))]);
    stranger.trusts(&[("a", &a.key, Some(a.address()))]);
    until("the known machine", SOON, || {
        a.connected_to("b") && b.connected_to("a")
    })
    .await;

    sleep(SEVERAL_DIALS).await;
    assert!(!stranger.connected_to("a"));
    assert!(stranger.dial_error("a").is_some(), "the stranger did dial");
    assert_eq!(
        stranger.link.send("a", b"let me in").await,
        Err(SendError::Unreachable)
    );
    assert_eq!(a.link.peers().keys().collect::<Vec<_>>(), ["b"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_key_listening_is_refused() {
    let (a, b, stranger) = (Node::new("a"), Node::new("b"), Node::new("stranger"));
    stranger.trusts(&[("a", &a.key, None)]);
    // The address recorded for b now belongs to somebody else.
    a.trusts(&[("b", &b.key, Some(stranger.address()))]);

    until("a failed dial", SOON, || a.dial_error("b").is_some()).await;
    sleep(SEVERAL_DIALS).await;
    assert!(!a.connected_to("b"));
    assert!(!stranger.connected_to("a"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_right_key_of_another_machine_is_refused() {
    let (a, b, c) = (Node::new("a"), Node::new("b"), Node::new("c"));
    c.trusts(&[("a", &a.key, None)]);
    // c is accepted as c, and answers at the address a holds for b.
    a.trusts(&[("b", &b.key, Some(c.address())), ("c", &c.key, None)]);

    until("a failed dial", SOON, || a.dial_error("b").is_some()).await;
    sleep(SEVERAL_DIALS).await;
    assert!(!a.connected_to("b") && !a.connected_to("c"));
    assert!(!c.connected_to("a"));

    a.trusts(&[("c", &c.key, Some(c.address()))]);
    until("the same listener dialed as itself", SOON, || {
        a.connected_to("c")
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_key_withdrawn_while_connected_loses_its_connection_and_stays_out() {
    let (a, mut b) = (Node::new("a"), Node::new("b"));
    a.trusts(&[("b", &b.key, Some(b.address()))]);
    b.trusts(&[("a", &a.key, Some(a.address()))]);
    until("a link", SOON, || {
        a.connected_to("b") && b.connected_to("a")
    })
    .await;
    a.link.send("b", b"before").await.unwrap();
    assert_eq!(b.inbox.recv().await.unwrap().machine, "a");

    a.trusts(&[]);
    assert!(
        !a.connected_to("b"),
        "closed by the time the set is replaced"
    );
    assert_eq!(
        a.link.send("b", b"after").await,
        Err(SendError::Unreachable)
    );
    until("b to lose the link", SOON, || !b.connected_to("a")).await;

    // b keeps dialing with the same key, and stays out however often it does.
    sleep(SEVERAL_DIALS).await;
    assert!(!a.connected_to("b") && !b.connected_to("a"));
    assert_eq!(
        b.link.send("a", b"again").await,
        Err(SendError::Unreachable)
    );
    assert!(b.inbox.try_recv().is_err());

    a.trusts(&[("b", &b.key, None)]);
    until("b admitted again", SOON, || a.connected_to("b")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_caller_from_a_host_no_listed_machine_has_gets_no_answer_whatever_its_key() {
    let (a, b) = (Node::new("a"), Node::new("b"));
    // Nothing listens on either port: only b dials.
    a.trusts(&[("b", &b.key, Some(SocketAddr::from(([127, 0, 0, 2], 9))))]);
    b.trusts(&[("a", &a.key, Some(a.address()))]);
    until("a failed dial", SOON, || b.dial_error("a").is_some()).await;
    sleep(SEVERAL_DIALS).await;
    assert!(b.dial_error("a").unwrap().contains("no handshake in time"));
    assert!(!a.connected_to("b"));

    a.trusts(&[("b", &b.key, Some(loopback(9)))]);
    until("the same machine at its own host", SOON, || {
        a.connected_to("b")
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_key_listed_for_two_machines_names_neither() {
    let (a, b) = (Node::new("a"), Node::new("b"));
    a.trusts(&[("b", &b.key, None), ("other", &b.key, None)]);
    b.trusts(&[("a", &a.key, Some(a.address()))]);
    until("a failed dial", SOON, || b.dial_error("a").is_some()).await;
    sleep(SEVERAL_DIALS).await;
    assert!(a.link.peers().is_empty());
}

// A peer built on `quinn` and `rustls` directly, so it can present one key and sign with another.

fn signer(pkcs8: &[u8]) -> Arc<dyn rustls::sign::SigningKey> {
    let der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pkcs8.to_vec()));
    rustls::crypto::ring::default_provider()
        .key_provider
        .load_private_key(der)
        .unwrap()
}

/// Presents the public key of `shown` and signs the handshake with `signing`.
fn presenting(shown: &LinkKey, signing: &[u8]) -> Arc<CertifiedKey> {
    let hex = shown.public().to_string();
    let mut spki = vec![
        0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
    ];
    spki.extend((0..32).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()));
    Arc::new(CertifiedKey::new(
        vec![CertificateDer::from(spki)],
        signer(signing),
    ))
}

/// The rogue's own side accepts anybody: what is judged here is the link.
#[derive(Debug)]
struct Anybody;

impl ServerCertVerifier for Anybody {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }
    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

impl ClientCertVerifier for Anybody {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    fn verify_client_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        Ok(ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }
    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

/// Calls `address` and exchanges hellos. `None` shows no key at all.
async fn rogue_call(
    address: SocketAddr,
    key: Option<Arc<CertifiedKey>>,
    alpn: &[u8],
) -> Result<Vec<u8>, String> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let builder = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Anybody));
    let mut tls = match key {
        Some(key) => {
            builder.with_client_cert_resolver(Arc::new(AlwaysResolvesClientRawPublicKeys::new(key)))
        }
        None => builder.with_no_client_auth(),
    };
    tls.alpn_protocols = vec![alpn.to_vec()];
    let endpoint = quinn::Endpoint::client(loopback(0)).unwrap();
    let config = quinn::ClientConfig::new(Arc::new(QuicClientConfig::try_from(tls).unwrap()));
    let text = |e: &dyn std::fmt::Display| e.to_string();
    let connection = endpoint
        .connect_with(config, address, "fgos")
        .map_err(|e| text(&e))?
        .await
        .map_err(|e| text(&e))?;
    let (mut send, mut recv) = connection.open_bi().await.map_err(|e| text(&e))?;
    send.write_all(b"rogue").await.map_err(|e| text(&e))?;
    send.finish().map_err(|e| text(&e))?;
    recv.read_to_end(4096).await.map_err(|e| text(&e))
}

/// Listens and greets every caller.
fn rogue_listener(key: Arc<CertifiedKey>) -> SocketAddr {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut tls = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_client_cert_verifier(Arc::new(Anybody))
        .with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(key)));
    tls.alpn_protocols = vec![b"fgos-bridge/1".to_vec()];
    let config =
        quinn::ServerConfig::with_crypto(Arc::new(QuicServerConfig::try_from(tls).unwrap()));
    let endpoint = quinn::Endpoint::server(config, loopback(0)).unwrap();
    let address = endpoint.local_addr().unwrap();
    tokio::spawn(async move {
        while let Some(incoming) = endpoint.accept().await {
            tokio::spawn(async move {
                let connection = incoming.await.ok()?;
                let (mut send, mut recv) = connection.accept_bi().await.ok()?;
                recv.read_to_end(4096).await.ok()?;
                send.write_all(b"rogue").await.ok()?;
                send.finish().ok()?;
                connection.closed().await;
                Some(())
            });
        }
    });
    address
}

#[tokio::test(flavor = "multi_thread")]
async fn a_caller_with_a_wrong_handshake_signature_is_refused() {
    let a = Node::new("a");
    let pkcs8 = LinkKey::generate().unwrap();
    let b = LinkKey::from_pkcs8(&pkcs8).unwrap();
    a.trusts(&[("b", &b, None)]);

    let forged = presenting(&b, &LinkKey::generate().unwrap());
    rogue_call(a.address(), Some(forged), b"fgos-bridge/1")
        .await
        .unwrap_err();
    assert!(a.link.peers().is_empty());

    let genuine = presenting(&b, &pkcs8);
    assert_eq!(
        rogue_call(a.address(), Some(genuine), b"fgos-bridge/1")
            .await
            .unwrap(),
        b"hello from a"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listener_with_a_wrong_handshake_signature_is_refused() {
    let a = Node::new("a");
    let pkcs8 = LinkKey::generate().unwrap();
    let b = LinkKey::from_pkcs8(&pkcs8).unwrap();

    let forged = rogue_listener(presenting(&b, &LinkKey::generate().unwrap()));
    a.trusts(&[("b", &b, Some(forged))]);
    until("a failed dial", SOON, || a.dial_error("b").is_some()).await;
    sleep(SEVERAL_DIALS).await;
    assert!(!a.connected_to("b"));

    let genuine = rogue_listener(presenting(&b, &pkcs8));
    a.trusts(&[("b", &b, Some(genuine))]);
    until("the genuine listener", SOON, || a.connected_to("b")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_caller_with_no_key_or_another_protocol_name_is_refused() {
    let a = Node::new("a");
    let pkcs8 = LinkKey::generate().unwrap();
    let b = LinkKey::from_pkcs8(&pkcs8).unwrap();
    a.trusts(&[("b", &b, None)]);

    rogue_call(a.address(), None, b"fgos-bridge/1")
        .await
        .unwrap_err();
    rogue_call(a.address(), Some(presenting(&b, &pkcs8)), b"fgos-bridge/2")
        .await
        .unwrap_err();
    assert!(a.link.peers().is_empty());
}
