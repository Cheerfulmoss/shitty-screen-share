//! A QR code as lines of text for a terminal (design 06, row Q1). Pure.
//! Which squares are dark is worked out elsewhere; this only draws them.

/// The light border a QR code must have to be read, in squares.
const QUIET: usize = 4;

/// Dark on light, whatever the terminal's own colours are: black on bright
/// white is asked for at the start of each line and given up at its end.
const DARK_ON_LIGHT: &str = "\x1b[30;107m";
const AS_BEFORE: &str = "\x1b[0m";

/// The lines that draw a code `size` squares each way, where `dark` says
/// whether the square at a place, across and down, is dark. Each line of
/// text draws two rows of squares, the upper and the lower half of each
/// character, so that the squares come out square.
pub fn lines(size: usize, dark: impl Fn(usize, usize) -> bool) -> Vec<String> {
    let whole = size + 2 * QUIET;
    let is_dark = |x: usize, y: usize| {
        let inside = (QUIET..QUIET + size).contains(&x) && (QUIET..QUIET + size).contains(&y);
        inside && dark(x - QUIET, y - QUIET)
    };
    let mut lines = Vec::new();
    for upper in (0..whole).step_by(2) {
        let squares = (0..whole).map(|x| match (is_dark(x, upper), is_dark(x, upper + 1)) {
            (true, true) => '\u{2588}',
            (true, false) => '\u{2580}',
            (false, true) => '\u{2584}',
            (false, false) => ' ',
        });
        lines.push(format!("{DARK_ON_LIGHT}{}{AS_BEFORE}", squares.collect::<String>()));
    }
    lines
}
