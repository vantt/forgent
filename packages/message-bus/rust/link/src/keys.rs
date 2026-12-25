//! The whole key check of the link. A raw public key (RFC 7250) both ways, TLS 1.3 only, one protocol name. A key
//! is accepted only while the caller's current set maps it to a machine; the handshake signature is checked by
//! `rustls`, never here.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::{Arc, RwLock};

use ring::signature::{Ed25519KeyPair, KeyPair};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::{AlwaysResolvesClientRawPublicKeys, Resumption};
use rustls::crypto::{verify_tls13_signature_with_raw_key, CryptoProvider};
use rustls::pki_types::{
    CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, SubjectPublicKeyInfoDer,
    UnixTime,
};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::{AlwaysResolvesServerRawPublicKeys, NoServerSessionStorage};
use rustls::sign::CertifiedKey;
use rustls::{CertificateError, DigitallySignedStruct, DistinguishedName, Error, SignatureScheme};

pub(crate) const ALPN: &[u8] = b"fgos-bridge/1";

/// What precedes the 32 key bytes in the SubjectPublicKeyInfo of an ed25519 key (RFC 8410). No other shape is a key.
const SPKI_PREFIX: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

/// The public half of a link key: the 32 bytes of an ed25519 key, written as 64 hex digits.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PublicKey([u8; 32]);

impl PublicKey {
    pub fn from_hex(text: &str) -> Option<Self> {
        if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let mut bytes = [0u8; 32];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
        }
        Some(Self(bytes))
    }

    fn from_spki(der: &[u8]) -> Option<Self> {
        der.strip_prefix(&SPKI_PREFIX)?.try_into().ok().map(Self)
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PublicKey({self})")
    }
}

/// The link key of this machine, a key of message-bus's own. The caller keeps the bytes of [`LinkKey::generate`] in a
/// private file and reads them back with [`LinkKey::from_pkcs8`].
#[derive(Clone)]
pub struct LinkKey {
    certified: Arc<CertifiedKey>,
    public: PublicKey,
}

impl LinkKey {
    /// A new private key as PKCS#8 bytes.
    pub fn generate() -> Result<Vec<u8>, KeyError> {
        Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new())
            .map(|document| document.as_ref().to_vec())
            .map_err(|_| KeyError)
    }

    pub fn from_pkcs8(pkcs8: &[u8]) -> Result<Self, KeyError> {
        let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(pkcs8).map_err(|_| KeyError)?;
        let public = PublicKey(
            pair.public_key()
                .as_ref()
                .try_into()
                .map_err(|_| KeyError)?,
        );
        let signer = provider()
            .key_provider
            .load_private_key(PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
                pkcs8.to_vec(),
            )))
            .map_err(|_| KeyError)?;
        let spki = [&SPKI_PREFIX[..], &public.0].concat();
        let certified = Arc::new(CertifiedKey::new(vec![CertificateDer::from(spki)], signer));
        Ok(Self { certified, public })
    }

    pub fn public(&self) -> PublicKey {
        self.public
    }
}

#[derive(Debug, thiserror::Error)]
#[error("not a usable ed25519 link key")]
pub struct KeyError;

/// The caller's current set: which machine each accepted key belongs to. Replaced whole while the link runs.
#[derive(Debug, Default)]
pub(crate) struct Trust(RwLock<HashMap<PublicKey, String>>);

impl Trust {
    /// Takes the new set. A key listed for two machines names neither.
    pub(crate) fn replace<'a>(&self, set: impl Iterator<Item = (&'a String, PublicKey)>) {
        let mut machines: BTreeMap<PublicKey, Option<String>> = BTreeMap::new();
        for (machine, key) in set {
            machines
                .entry(key)
                .and_modify(|named| *named = None)
                .or_insert_with(|| Some(machine.clone()));
        }
        let accepted = machines
            .into_iter()
            .filter_map(|(key, machine)| Some((key, machine?)));
        // A poisoned lock is written over: the old set must not outlive its replacement.
        *self
            .0
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = accepted.collect();
    }

    pub(crate) fn machine_of(&self, key: &PublicKey) -> Option<String> {
        self.0.read().ok()?.get(key).cloned()
    }

    /// The machine the current set gives the key this connection proved in its handshake.
    pub(crate) fn machine_of_connection(&self, connection: &quinn::Connection) -> Option<String> {
        let chain = connection
            .peer_identity()?
            .downcast::<Vec<CertificateDer<'static>>>()
            .ok()?;
        self.machine_of(&PublicKey::from_spki(chain.first()?)?)
    }
}

/// Judges the key a peer presents. `expected` is the machine a dialer meant to call; a listener takes any machine of
/// the set.
#[derive(Debug)]
struct Check {
    trust: Arc<Trust>,
    expected: Option<String>,
    provider: Arc<CryptoProvider>,
}

impl Check {
    fn key(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> Result<(), Error> {
        let refused = Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure);
        let key = PublicKey::from_spki(end_entity).filter(|_| intermediates.is_empty());
        match key.and_then(|key| self.trust.machine_of(&key)) {
            Some(machine)
                if self
                    .expected
                    .as_ref()
                    .is_none_or(|expected| *expected == machine) =>
            {
                Ok(())
            }
            _ => Err(refused),
        }
    }

    fn signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify_tls13_signature_with_raw_key(
            message,
            &SubjectPublicKeyInfoDer::from(cert.as_ref()),
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }
}

/// TLS 1.2 is never offered; reaching its signature check is a refusal.
fn no_tls12() -> Result<HandshakeSignatureValid, Error> {
    Err(Error::General("TLS 1.3 only".into()))
}

impl ServerCertVerifier for Check {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        self.key(end_entity, intermediates)
            .map(|()| ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

impl ClientCertVerifier for Check {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        self.key(end_entity, intermediates)
            .map(|()| ClientCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        no_tls12()
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// The TLS side of a listener. No session is resumed: a resumed handshake would skip the key check, leaving only
/// the second look the link takes before it uses a connection.
pub(crate) fn server_tls(key: &LinkKey, trust: Arc<Trust>) -> Result<rustls::ServerConfig, Error> {
    let provider = provider();
    let check = Arc::new(Check {
        trust,
        expected: None,
        provider: provider.clone(),
    });
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(check)
        .with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(
            key.certified.clone(),
        )));
    config.alpn_protocols = vec![ALPN.to_vec()];
    config.send_tls13_tickets = 0;
    config.session_storage = Arc::new(NoServerSessionStorage {});
    Ok(config)
}

/// The TLS side of one dial to `machine`: only that machine's key answers it.
pub(crate) fn client_tls(
    key: &LinkKey,
    trust: Arc<Trust>,
    machine: &str,
) -> Result<rustls::ClientConfig, Error> {
    let provider = provider();
    let check = Arc::new(Check {
        trust,
        expected: Some(machine.to_owned()),
        provider: provider.clone(),
    });
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .dangerous()
        .with_custom_certificate_verifier(check)
        .with_client_cert_resolver(Arc::new(AlwaysResolvesClientRawPublicKeys::new(
            key.certified.clone(),
        )));
    config.alpn_protocols = vec![ALPN.to_vec()];
    config.enable_sni = false;
    config.resumption = Resumption::disabled();
    Ok(config)
}
