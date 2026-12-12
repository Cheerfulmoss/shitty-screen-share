//! The program's own folder and the only three files it ever touches: its
//! certificate, the key for it, and the record (law L4, rows G1 to G3).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::Ipv4Addr;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use sss_core::record::{Line, stamp};

const CERTIFICATE: &str = "certificate.pem";
const KEY: &str = "key.pem";
const RECORD: &str = "record.log";

/// How many days a new certificate lasts. Phones refuse longer-lived ones.
const CERTIFICATE_DAYS: &str = "820";

/// The program's own folder.
#[derive(Debug, Clone)]
pub struct OwnFolder {
    dir: PathBuf,
}

/// A certificate and its key, as PEM text.
pub struct Certificate {
    pub certificate: Vec<u8>,
    pub key: Vec<u8>,
}

impl OwnFolder {
    /// The folder under the user's settings folder. Makes it if missing,
    /// closed to everyone but the user.
    pub fn open() -> io::Result<OwnFolder> {
        let base = match (
            std::env::var_os("XDG_CONFIG_HOME"),
            std::env::var_os("HOME"),
        ) {
            (Some(config), _) if !config.is_empty() => PathBuf::from(config),
            (_, Some(home)) if !home.is_empty() => PathBuf::from(home).join(".config"),
            _ => return Err(io::Error::other("neither XDG_CONFIG_HOME nor HOME is set")),
        };
        OwnFolder::at(base.join("shitty-screen-share"))
    }

    /// The folder at a given place. Makes it if missing.
    pub fn at(dir: PathBuf) -> io::Result<OwnFolder> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        Ok(OwnFolder { dir })
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// The certificate for serving at `addr`. Makes a new one, with the
    /// `openssl` command, when there is none or the one there is for
    /// another address or about to run out.
    pub fn certificate(&self, addr: Ipv4Addr) -> io::Result<Certificate> {
        let (certificate, key) = (self.dir.join(CERTIFICATE), self.dir.join(KEY));
        if !key.exists() || !still_good(&certificate, addr) {
            make_certificate(&certificate, &key, addr)?;
        }
        let mode = fs::metadata(&key)?.permissions().mode();
        if mode & 0o077 != 0 {
            let text = format!("{} can be read by others (mode {mode:o})", key.display());
            return Err(io::Error::other(text));
        }
        Ok(Certificate {
            certificate: fs::read(&certificate)?,
            key: fs::read(&key)?,
        })
    }

    /// Adds one line to the record, with the time in front. Takes only a
    /// record line, so nothing else can be written here.
    pub fn record(&self, line: &Line) -> io::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .open(self.dir.join(RECORD))?;
        writeln!(file, "{} {line}", stamp(now))
    }
}

/// Whether the certificate is for `addr` and lasts at least another day.
fn still_good(certificate: &Path, addr: Ipv4Addr) -> bool {
    let output = Command::new("openssl")
        .args([
            "x509",
            "-noout",
            "-checkend",
            "86400",
            "-ext",
            "subjectAltName",
            "-in",
        ])
        .arg(certificate)
        .output();
    let Ok(output) = output else { return false };
    let said = String::from_utf8_lossy(&output.stdout);
    let wanted = format!("IP Address:{addr}");
    let names_addr = said
        .lines()
        .any(|line| line.trim().split(", ").any(|name| name == wanted));
    output.status.success() && names_addr
}

fn make_certificate(certificate: &Path, key: &Path, addr: Ipv4Addr) -> io::Result<()> {
    // The key file exists, closed to others, before openssl writes into it.
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(key)?;
    fs::set_permissions(key, fs::Permissions::from_mode(0o600))?;
    let output = Command::new("openssl")
        .args([
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:prime256v1",
        ])
        .args([
            "-nodes",
            "-days",
            CERTIFICATE_DAYS,
            "-subj",
            "/CN=shitty-screen-share",
        ])
        .args(["-addext", &format!("subjectAltName=IP:{addr}")])
        .args(["-addext", "extendedKeyUsage=serverAuth"])
        .arg("-keyout")
        .arg(key)
        .arg("-out")
        .arg(certificate)
        .output()
        .map_err(|e| io::Error::other(format!("could not run the openssl command: {e}")))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!(
            "openssl could not make a certificate: {said}"
        )));
    }
    fs::set_permissions(key, fs::Permissions::from_mode(0o600))
}
