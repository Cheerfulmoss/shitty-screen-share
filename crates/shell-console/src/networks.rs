//! Asks the computer which networks it is on.

use std::io;
use std::process::Command;

use sss_core::peer::{Net, nets_from_ip_output};

/// The home networks this computer is on, from the `ip` command.
pub fn networks() -> io::Result<Vec<Net>> {
    let output = Command::new("ip")
        .args(["-o", "-4", "addr", "show"])
        .output()
        .map_err(|e| io::Error::other(format!("could not run the ip command: {e}")))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("the ip command failed: {said}")));
    }
    Ok(nets_from_ip_output(&String::from_utf8_lossy(
        &output.stdout,
    )))
}
