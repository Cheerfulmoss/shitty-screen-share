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
        let base = match (std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME")) {
            (Some(config), _) if !config.is_empty() => PathBuf::from(config),
            (_, Some(home)) if !home.is_empty() => PathBuf::from(home).join(".config"),
            _ => return Err(io::Error::other("neither XDG_CONFIG_HOME nor HOME is set")),
        };
        OwnFolder::at(base.join("shitty-screen-share"))
    }

    /// The folder at a given place. Makes it if missing.
    pub fn at(dir: PathBuf) -> io::Result<OwnFolder> {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
        Ok(OwnFolder { dir })
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// The certificate for serving at `addr`. Makes a new one, with the
    /// `openssl` command, when there is none or the one there is for
    /// another address or about to run out.
    pub fn certificate(&self, addr: Ipv4Addr) -> io::Result<Certificate> {
        self.certificate_made_by(addr, "openssl")
    }

    /// The same, naming the command that stands in for `openssl`.
    pub fn certificate_made_by(&self, addr: Ipv4Addr, openssl: &str) -> io::Result<Certificate> {
        let (certificate, key) = (self.dir.join(CERTIFICATE), self.dir.join(KEY));
        // Whatever an earlier making left half done is cleared away first.
        clear_half_made(&certificate, &key)?;
        // A key that is missing or empty (a making that failed half way)
        // is made again, like a certificate for another address.
        let key_is_whole = fs::metadata(&key).is_ok_and(|key| key.len() > 0);
        if !key_is_whole || !still_good(&certificate, addr, openssl)? {
            let made = make_certificate(&certificate, &key, addr, openssl);
            clear_half_made(&certificate, &key)?;
            made?;
        }
        let mode = fs::metadata(&key)?.permissions().mode();
        if mode & 0o077 != 0 {
            let text = format!("{} can be read by others (mode {mode:o})", key.display());
            return Err(io::Error::other(text));
        }
        Ok(Certificate { certificate: fs::read(&certificate)?, key: fs::read(&key)? })
    }

    /// Adds one line to the record, with the time in front. Takes only a
    /// record line, so nothing else can be written here.
    pub fn record(&self, line: &Line) -> io::Result<()> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let mut file =
            OpenOptions::new().append(true).create(true).mode(0o600).open(self.dir.join(RECORD))?;
        writeln!(file, "{} {line}", stamp(now))
    }
}

/// Whether the certificate is for `addr` and lasts at least another day.
/// An error if that cannot be found out because `openssl` will not run:
/// a good certificate must not be thrown away for that, since the phone
/// would then be shown a warning for a new one.
fn still_good(certificate: &Path, addr: Ipv4Addr, openssl: &str) -> io::Result<bool> {
    if !certificate.exists() {
        return Ok(false);
    }
    let output = Command::new(openssl)
        .args(["x509", "-noout", "-checkend", "86400", "-ext", "subjectAltName", "-in"])
        .arg(certificate)
        .output()
        .map_err(|e| io::Error::other(format!("could not run the openssl command: {e}")))?;
    let said = String::from_utf8_lossy(&output.stdout);
    // Without its verdict on the dates, the command did not do what was
    // asked: that is not the same as a certificate that is no good.
    if !said.contains("Certificate will") {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("openssl could not read the certificate: {why}")));
    }
    let wanted = format!("IP Address:{addr}");
    let names_addr = said.lines().any(|line| line.trim().split(", ").any(|name| name == wanted));
    Ok(output.status.success() && names_addr)
}

/// Makes a key and its certificate under other names first, and puts them
/// in place only when both are made. The old certificate goes before the
/// new pair comes, so that stopping half way leaves no certificate, never
/// a certificate beside a key that is not its own.
fn make_certificate(
    certificate: &Path,
    key: &Path,
    addr: Ipv4Addr,
    openssl: &str,
) -> io::Result<()> {
    let (new_certificate, new_key) = (certificate.with_extension("new"), key.with_extension("new"));
    make_pair(&new_certificate, &new_key, addr, openssl)?;
    match fs::remove_file(certificate) {
        Err(why) if why.kind() != io::ErrorKind::NotFound => return Err(why),
        _ => {}
    }
    fs::rename(&new_key, key)?;
    fs::rename(&new_certificate, certificate)
}

/// Removes the files a making writes before they are put in place. There
/// may be none.
fn clear_half_made(certificate: &Path, key: &Path) -> io::Result<()> {
    for half_made in [certificate.with_extension("new"), key.with_extension("new")] {
        match fs::remove_file(half_made) {
            Err(why) if why.kind() != io::ErrorKind::NotFound => return Err(why),
            _ => {}
        }
    }
    Ok(())
}

fn make_pair(certificate: &Path, key: &Path, addr: Ipv4Addr, openssl: &str) -> io::Result<()> {
    // The key file exists, closed to others, before openssl writes into
    // it; and it is made new, never opened through a name already there.
    OpenOptions::new().write(true).create_new(true).mode(0o600).open(key)?;
    fs::set_permissions(key, fs::Permissions::from_mode(0o600))?;
    let name = format!("subjectAltName=IP:{addr}");
    let output = Command::new(openssl)
        .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"])
        .args(["-nodes", "-days", CERTIFICATE_DAYS, "-subj", "/CN=shitty-screen-share"])
        .args(["-addext", &name, "-addext", "extendedKeyUsage=serverAuth", "-keyout"])
        .arg(key)
        .arg("-out")
        .arg(certificate)
        .output()
        .map_err(|e| io::Error::other(format!("could not run the openssl command: {e}")))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("openssl could not make a certificate: {said}")));
    }
    fs::set_permissions(key, fs::Permissions::from_mode(0o600))
}
