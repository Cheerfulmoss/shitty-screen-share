//! A stand-in for the phone's browser, for tests: it speaks HTTPS and the
//! message channel the way a browser does, and trusts one certificate.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned};

pub type Phone = StreamOwned<ClientConnection, TcpStream>;

/// How long the stand-in waits for anything before the test fails.
const PATIENCE: Duration = Duration::from_secs(8);

/// A plain connection to `host`, with no HTTPS.
pub fn tcp(host: &str) -> TcpStream {
    let stream = TcpStream::connect(host).unwrap();
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    stream
}

/// Connects to `host` as a phone that trusts exactly `certificate` (PEM).
pub fn phone(host: &str, certificate: &[u8]) -> Phone {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let wanted = CertificateDer::from_pem_slice(certificate).unwrap();
    let verifier = Arc::new(OnlyThis { wanted, provider: provider.clone() });
    let config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    let address = host.rsplit_once(':').unwrap().0.to_owned();
    let name = ServerName::try_from(address).unwrap();
    let session = ClientConnection::new(Arc::new(config), name).unwrap();
    StreamOwned::new(session, tcp(host))
}

/// Sends one request head and gives back everything answered until the
/// other side closes the connection.
pub fn ask(host: &str, certificate: &[u8], head: &str) -> String {
    let mut phone = phone(host, certificate);
    // A head the door will not read to its end may be cut off while it
    // is still being sent: that is an answer too, and what follows reads it.
    let _ = phone.write_all(head.as_bytes());
    read_to_close(&mut phone)
}

pub fn page_request(host: &str) -> String {
    format!("GET / HTTP/1.1\r\nHost: {host}\r\n\r\n")
}

/// The request that asks to open the channel, at a path.
pub fn channel_request(host: &str, path: &str) -> String {
    format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\n\
         Connection: Upgrade\r\nSec-WebSocket-Version: 13\r\nOrigin: https://{host}\r\n\
         Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
    )
}

/// Opens the channel and gives the phone once the other side has agreed.
pub fn channel(host: &str, certificate: &[u8]) -> Phone {
    channel_at(host, certificate, "/channel")
}

/// As `channel`, at a path of the caller's choosing.
pub fn channel_at(host: &str, certificate: &[u8], path: &str) -> Phone {
    let head = channel_request(host, path);
    let mut phone = phone(host, certificate);
    phone.write_all(head.as_bytes()).unwrap();
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") {
        let mut byte = [0u8];
        phone.read_exact(&mut byte).expect("the other side closed before agreeing");
        answer.push(byte[0]);
    }
    let answer = String::from_utf8(answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 101 "), "{answer}");
    // The accept value for this key is given in RFC 6455, section 1.3.
    assert!(answer.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"));
    phone
}

pub fn read_to_close(stream: &mut impl Read) -> String {
    let mut all = Vec::new();
    let _ = stream.read_to_end(&mut all);
    String::from_utf8_lossy(&all).into_owned()
}

/// Sends one masked binary message, as a browser does.
pub fn send_message(phone: &mut Phone, payload: &[u8]) {
    let mask = [0x11, 0x22, 0x33, 0x44];
    let mut frame = vec![0x82, 0x80 | payload.len() as u8];
    frame.extend_from_slice(&mask);
    frame.extend(payload.iter().zip(mask.iter().cycle()).map(|(b, m)| b ^ m));
    phone.write_all(&frame).unwrap();
}

/// Reads one frame from the door: its kind and its payload. Answers the
/// door's pings on the way, as a browser does, without showing them.
pub fn read_frame(phone: &mut Phone) -> (u8, Vec<u8>) {
    // The pings keep coming, so the wait for something else needs its
    // own end.
    let give_up = Instant::now() + PATIENCE;
    while Instant::now() < give_up {
        let (kind, payload) = read_any_frame(phone);
        if kind != 0x9 {
            return (kind, payload);
        }
        // The answer carries what the ping carried, behind a mask of
        // noughts, which leaves it as it is.
        let mut pong = vec![0x8A, 0x80 | payload.len() as u8, 0, 0, 0, 0];
        pong.extend_from_slice(&payload);
        phone.write_all(&pong).unwrap();
    }
    panic!("no frame came but pings");
}

/// Reads one frame from the door, pings too, and answers nothing.
pub fn read_any_frame(phone: &mut Phone) -> (u8, Vec<u8>) {
    let mut start = [0u8; 2];
    phone.read_exact(&mut start).expect("no frame came");
    assert_eq!(start[1] & 0x80, 0, "the door must not mask its frames");
    let length = match start[1] {
        126 => {
            let mut more = [0u8; 2];
            phone.read_exact(&mut more).unwrap();
            usize::from(u16::from_be_bytes(more))
        }
        127 => {
            let mut more = [0u8; 8];
            phone.read_exact(&mut more).unwrap();
            u64::from_be_bytes(more) as usize
        }
        short => usize::from(short),
    };
    let mut payload = vec![0u8; length];
    phone.read_exact(&mut payload).unwrap();
    (start[0] & 0x0F, payload)
}

/// Trusts one certificate and no other.
#[derive(Debug)]
struct OnlyThis {
    wanted: CertificateDer<'static>,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for OnlyThis {
    fn verify_server_cert(
        &self,
        shown: &CertificateDer<'_>,
        _others: &[CertificateDer<'_>],
        _name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if shown.as_ref() == self.wanted.as_ref() {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("not the door's certificate".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("TLS 1.2 is not spoken here".into()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

/// Reads the answer to the asking, and gives what is to be typed at the
/// computer to let this phone in: `allow` and the four figures it was
/// sent.
pub fn read_asked(phone: &mut Phone) -> String {
    let (kind, payload) = read_frame(phone);
    assert_eq!((kind, &payload[..2], payload.len()), (2, &[2u8, 1][..], 4), "expected the asking");
    format!("allow {:04}", u16::from_be_bytes([payload[2], payload[3]]))
}
