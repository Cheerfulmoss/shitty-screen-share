//! The address as a QR code for the terminal (design 06, row Q1). A thin
//! shell over the `qrcodegen` library, which works out the squares.

use qrcodegen::{QrCode, QrCodeEcc};
use sss_core::qr::lines;

/// The lines that draw `text` as a QR code. `None` only if the text is
/// too long for any code, which an address never is.
pub fn code_of(text: &str) -> Option<Vec<String>> {
    let code = QrCode::encode_text(text, QrCodeEcc::Low).ok()?;
    let size = usize::try_from(code.size()).ok()?;
    Some(lines(size, |x, y| code.get_module(x as i32, y as i32)))
}
