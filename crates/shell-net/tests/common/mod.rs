//! A door on the loopback address and a small phone to knock on it.
//! Needs the core's `test-peers` feature, which this crate's tests turn on.

#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned};
use sss_core::peer::Net;
use sss_core::signal::Event;
use sss_shell_net::{Door, Opening};

pub type Phone = StreamOwned<ClientConnection, TcpStream>;

pub struct Fixture {
    pub door: Door,
    pub events: Receiver<Event>,
    certificate: Vec<u8>,
}

pub fn loopback() -> Net {
    Net::new(Ipv4Addr::LOCALHOST, 8).unwrap()
}

/// Opens a door on a free loopback port, admitting peers inside `nets`.
pub fn open(nets: Vec<Net>) -> Fixture {
    let dir = std::env::temp_dir().join(format!("sss-net-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (certificate, key) = (dir.join("certificate.pem"), dir.join("key.pem"));
    if !certificate.exists() {
        let made = Command::new("openssl")
            .args([
                "req",
                "-x509",
                "-newkey",
                "ec",
                "-pkeyopt",
                "ec_paramgen_curve:prime256v1",
            ])
            .args(["-nodes", "-days", "2", "-subj", "/CN=test"])
            .args(["-addext", "subjectAltName=IP:127.0.0.1", "-keyout"])
            .arg(&key)
            .arg("-out")
            .arg(&certificate)
            .output()
            .unwrap();
        assert!(made.status.success(), "openssl failed");
    }
    let certificate = std::fs::read(certificate).unwrap();
    let opening = Opening {
        listen_on: loopback(),
        nets,
        port: 0,
        certificate: certificate.clone(),
        key: std::fs::read(key).unwrap(),
    };
    let (send, events) = mpsc::channel();
    let door = Door::open(opening, move |event| drop(send.send(event))).unwrap();
    Fixture {
        door,
        events,
        certificate,
    }
}

impl Fixture {
    pub fn next_event(&self) -> Event {
        self.events
            .recv_timeout(Duration::from_secs(8))
            .expect("no event came")
    }

    pub fn no_event_for(&self, wait: Duration) {
        if let Ok(event) = self.events.recv_timeout(wait) {
            panic!("an event came that should not have: {event:?}");
        }
    }

    pub fn tcp(&self) -> TcpStream {
        let stream = TcpStream::connect(self.door.host()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(8)))
            .unwrap();
        stream
    }

    /// Connects as a phone that trusts exactly this door's certificate.
    pub fn phone(&self) -> Phone {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let wanted = CertificateDer::from_pem_slice(&self.certificate).unwrap();
        let verifier = Arc::new(OnlyThis {
            wanted,
            provider: provider.clone(),
        });
        let config = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth();
        let name = ServerName::try_from("127.0.0.1").unwrap();
        let session = ClientConnection::new(Arc::new(config), name).unwrap();
        StreamOwned::new(session, self.tcp())
    }

    /// Sends one request head and gives back everything answered until
    /// the door closes the connection.
    pub fn ask(&self, head: &str) -> String {
        let mut phone = self.phone();
        phone.write_all(head.as_bytes()).unwrap();
        read_to_close(&mut phone)
    }

    pub fn page_request(&self) -> String {
        format!("GET / HTTP/1.1\r\nHost: {}\r\n\r\n", self.door.host())
    }

    /// Opens the channel and gives the phone once the door has agreed.
    pub fn channel(&self) -> Phone {
        let host = self.door.host();
        let head = format!(
            "GET /channel HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\n\
             Connection: Upgrade\r\nSec-WebSocket-Version: 13\r\nOrigin: https://{host}\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
        );
        let mut phone = self.phone();
        phone.write_all(head.as_bytes()).unwrap();
        let mut answer = Vec::new();
        while !answer.ends_with(b"\r\n\r\n") {
            let mut byte = [0u8];
            phone
                .read_exact(&mut byte)
                .expect("the door closed before agreeing");
            answer.push(byte[0]);
        }
        let answer = String::from_utf8(answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 101 "), "{answer}");
        // The accept value for this key is given in RFC 6455, section 1.3.
        assert!(answer.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"));
        phone
    }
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

/// Reads one frame from the door: its kind and its payload.
pub fn read_frame(phone: &mut Phone) -> (u8, Vec<u8>) {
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
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}
