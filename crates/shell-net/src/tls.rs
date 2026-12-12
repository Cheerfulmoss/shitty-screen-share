//! HTTPS settings. TLS 1.3 only: every phone browser of the last years
//! speaks it, and it leaves the fewest choices to get wrong.

use std::io;
use std::sync::Arc;

use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

pub fn config(certificate: &[u8], key: &[u8]) -> io::Result<Arc<ServerConfig>> {
    let certificates = CertificateDer::pem_slice_iter(certificate)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| io::Error::other(format!("the certificate cannot be read: {e}")))?;
    let key = PrivateKeyDer::from_pem_slice(key)
        .map_err(|e| io::Error::other(format!("the certificate's key cannot be read: {e}")))?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .and_then(|builder| {
            builder
                .with_no_client_auth()
                .with_single_cert(certificates, key)
        })
        .map_err(|e| io::Error::other(format!("HTTPS could not be set up: {e}")))?;
    Ok(Arc::new(config))
}
