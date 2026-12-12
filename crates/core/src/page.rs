//! The one page the phone gets. Its script is kept apart so that the answer
//! can name the script's fingerprint and the browser will run no other.

/// The page's script, exactly as it stands between the script tags: where
/// the picture is, what the fingers mean, then the page that uses both.
pub const SCRIPT: &str =
    concat!(include_str!("view.js"), include_str!("touch.js"), include_str!("page.js"));

const HEAD: &str = include_str!("page_head.html");
const TAIL: &str = include_str!("page_tail.html");

/// The whole page. Pure.
pub fn html() -> String {
    format!("{HEAD}<script>{SCRIPT}</script>{TAIL}")
}
