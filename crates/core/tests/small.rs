//! Frames, the newest-only slot, the record and console words.

use std::net::Ipv4Addr;

use sss_core::code::Code;
use sss_core::console::Word;
use sss_core::frame::{BadFrame, Frame, Jpeg, Layout, Part, fit_within};
use sss_core::newest::Newest;
use sss_core::peer::{LanPeer, Net};
use sss_core::record::{Ending, Line, stamp};
use sss_core::turns::Turns;

const WHOLE: Part = Part::WHOLE;

// Row F1: a frame is refused unless its bytes match its size.
// BREAK: the length check is dropped.
#[test]
fn a_frame_must_match_its_size() {
    assert!(Frame::new(2, 2, Layout::Rgbx, vec![0; 16]).is_ok());
    assert_eq!(Frame::new(2, 2, Layout::Rgbx, vec![0; 15]), Err(BadFrame::WrongLength));
    assert_eq!(Frame::new(0, 2, Layout::Rgbx, vec![]), Err(BadFrame::Empty));
    assert_eq!(Frame::new(65_536, 1, Layout::Rgbx, vec![0; 262_144]), Err(BadFrame::TooLarge));
}

// "Numbers": the longest side sent. 1920 x 1080 into 1600:
//   width 1920 * 1600 / 1920 = 1600, height 1080 * 1600 / 1920 = 900.
// A tall 1080 x 1920 gives 900 x 1600. A small frame is left alone.
// 10000 x 1 into 100: height 1 * 100 / 10000 = 0, held up to 1.
// BREAK: the shorter side is not scaled, or a small frame is enlarged.
#[test]
fn a_frame_is_fitted_within_the_longest_side() {
    assert_eq!(fit_within(1920, 1080, 1600), (1600, 900));
    assert_eq!(fit_within(1080, 1920, 1600), (900, 1600));
    assert_eq!(fit_within(800, 600, 1600), (800, 600));
    assert_eq!(fit_within(10_000, 1, 100), (100, 1));
}

// A 4 x 2 frame shrunk to a longest side of 2 becomes 2 x 1. Each pixel
// is the mean of four, rounded: 0, 1, 4 and 5 make 3 (two and a half
// rounded up); 2, 3, 6 and 7 make 5.
// BREAK: the shrunk frame samples the wrong pixels.
#[test]
fn a_frame_shrunk_to_half_is_the_mean_of_four_pixels() {
    let pixels: Vec<u8> = (0..8u8).flat_map(|n| [n, n, n, 255]).collect();
    let whole = Frame::new(4, 2, Layout::Bgrx, pixels).unwrap();
    let small = whole.shrunk_to(2);
    assert_eq!((small.width(), small.height(), small.layout()), (2, 1, Layout::Bgrx));
    assert_eq!(small.pixels(), [3, 3, 3, 255, 5, 5, 5, 255]);
}

// Law L5: nothing that prints a frame prints the picture.
// BREAK: Debug prints the pixel bytes.
#[test]
fn printing_a_frame_never_prints_the_picture() {
    let frame = Frame::new(1, 1, Layout::Rgbx, vec![201, 202, 203, 204]).unwrap();
    assert_eq!(format!("{frame:?}"), "Frame(1x1)");
    let jpeg = Jpeg::new(vec![0xFF, 0xD8, 201, 202]).unwrap();
    assert_eq!(format!("{jpeg:?}"), "Jpeg(4 bytes)");
}

// BREAK: bytes that are not a JPEG are accepted as one.
#[test]
fn a_jpeg_must_start_as_a_jpeg_does() {
    assert!(Jpeg::new(vec![0xFF, 0xD8, 0xFF]).is_some());
    assert!(Jpeg::new(vec![0x89, b'P', b'N', b'G']).is_none());
    assert!(Jpeg::new(vec![]).is_none());
}

// Rows F1, F2.
// BREAK: the slot keeps the older value, or keeps a value after it is taken.
#[test]
fn only_the_newest_is_kept() {
    let mut slot = Newest::empty();
    assert_eq!(slot.take(), None::<u8>);
    assert!(slot.put(1), "the place was empty");
    assert!(!slot.put(2), "the place was not empty");
    assert_eq!(slot.take(), Some(2));
    assert_eq!(slot.take(), None);
    assert!(slot.put(3));
}

// Row G3: the time on a record line. Known moments:
//   0             -> 1970-01-01 00:00:00
//   951,782,400   -> 2000-02-29 00:00:00 (a leap day)
//   1,000,000,000 -> 2001-09-09 01:46:40
//   1,797,039,487 -> 2026-12-12 01:38:07
// BREAK: the leap-year sum is wrong, or hours and minutes are swapped.
#[test]
fn a_record_time_is_the_right_date() {
    assert_eq!(stamp(0), "1970-01-01 00:00:00Z");
    assert_eq!(stamp(951_782_400), "2000-02-29 00:00:00Z");
    assert_eq!(stamp(1_000_000_000), "2001-09-09 01:46:40Z");
    assert_eq!(stamp(1_797_039_487), "2026-12-12 01:38:07Z");
}

// Row G3: a line names the phone and what happened.
// BREAK: the ended line leaves out the counts or the reason.
#[test]
fn record_lines_say_who_and_what() {
    let nets = [Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()];
    let peer = LanPeer::admit("192.168.20.198".parse().unwrap(), &nets).unwrap();
    assert_eq!(Line::Asked { peer }.to_string(), "ASKED 192.168.20.198");
    let ended = Line::Ended { peer, why: Ending::Denied, early_inputs: 3, dropped_inputs: 4 };
    assert_eq!(
        ended.to_string(),
        "ENDED 192.168.20.198 (Denied; inputs before live: 3; inputs over the limit: 4)"
    );
}

// Row B2: only the exact words mean anything.
// BREAK: a line that merely contains "allow" counts as allow.
#[test]
fn only_the_exact_words_are_understood() {
    assert_eq!(Word::typed("allow"), Word::Allow(None));
    assert_eq!(Word::typed("  ALLOW \n"), Word::Allow(None));
    // With `allow` go the four figures the phone shows, and nothing else.
    assert_eq!(Word::typed(" Allow  0427 "), Word::Allow(Code::typed("0427")));
    assert_eq!(Code::typed("0427").map(Code::figures), Some("0427".to_owned()));
    for not_figures in ["427", "04270", "04 27", "-427", "o427", "+427", ""] {
        assert_eq!(Code::typed(not_figures), None, "{not_figures:?}");
        let typed = Word::typed(&format!("allow {not_figures}"));
        let wanted = if not_figures.contains(' ') { Word::Unknown } else { Word::Allow(None) };
        assert_eq!(typed, wanted, "{not_figures:?}");
    }
    assert_eq!(Word::typed("open"), Word::Open);
    assert_eq!(Word::typed("deny"), Word::Deny);
    assert_eq!(Word::typed("stop"), Word::Stop);
    assert_eq!(Word::typed("quit"), Word::Quit);
    for other in ["", "allow 0427 now", "do not allow", "y", "yes", "allowed", "stop it"] {
        assert_eq!(Word::typed(other), Word::Unknown, "{other:?}");
    }
}

// A frame that already fits is handed on as it is, not copied: on a real
// screen a copy would be megabytes, fifteen times a second.
// BREAK: a frame that needs no shrinking is copied anyway.
#[test]
fn a_frame_that_fits_is_not_copied() {
    use std::borrow::Cow;
    let whole = Frame::new(4, 2, Layout::Bgrx, vec![7; 32]).unwrap();
    assert!(matches!(whole.shrunk_to(4), Cow::Borrowed(_)));
    assert!(matches!(whole.shrunk_to(2), Cow::Owned(_)));
}

// "Page": the page's table of status codes mirrors the desk's.
// BREAK: the desk sends a status code the page has no words for.
#[test]
fn the_page_has_words_for_every_status_the_desk_sends() {
    use sss_core::outgoing::Status;
    let endings = [
        Ending::Denied,
        Ending::NoAnswer,
        Ending::StoppedOnComputer,
        Ending::DesktopDeclined,
        Ending::DesktopEnded,
        Ending::PhoneLeft,
        Ending::BadMessage,
        Ending::Quit,
    ];
    let mut all = vec![Status::Asked, Status::Approved, Status::Live, Status::Busy];
    all.extend(endings.map(Status::Ended));
    for status in all {
        let code = status.code();
        let entry = format!("\n  {code}: \"");
        assert!(sss_core::page::SCRIPT.contains(&entry), "the page has no words for {code}");
        // Every ending, and only an ending or "busy", is 10 or more: that
        // is how the page knows the session is over.
        let is_over = matches!(status, Status::Ended(_) | Status::Busy);
        assert_eq!(code >= 10, is_over, "{status:?} has code {code}");
    }
}

// "Numbers": 60 noisy lines a minute are written; the rest of that minute
// are counted, and the count is written when the next minute starts.
// BREAK: the ration is not enforced, or what was left out is not counted.
#[test]
fn noisy_lines_are_rationed_and_the_rest_counted() {
    use std::time::Duration;

    use sss_core::ration::Ration;
    use sss_core::signal::Moment;
    use sss_core::tuning::RECORD_NOISE_PER_MINUTE;

    assert_eq!(RECORD_NOISE_PER_MINUTE, 60);
    let at = |seconds: u64| Moment(Duration::from_secs(seconds));
    let noise = || Line::TurnedAway {
        addr: "8.8.8.8".parse().unwrap(),
        why: sss_core::peer::TurnedAway::NotPrivate,
    };
    let mut ration = Ration::default();
    for n in 0..60 {
        assert_eq!(ration.noise(noise(), at(1)), [noise()], "line {n}");
    }
    for _ in 0..7 {
        assert_eq!(ration.noise(noise(), at(59)), []);
    }
    assert_eq!(ration.roll(at(59)), None);
    assert_eq!(ration.noise(noise(), at(60)), [Line::HeldBack { count: 7 }, noise()]);
    assert_eq!(ration.roll(at(119)), None);
    assert_eq!(ration.roll(at(120)), None, "nothing was left out of the second minute");
    assert_eq!(Line::HeldBack { count: 7 }.to_string().split(' ').next(), Some("HELD-BACK"));
}

// Row K5: a screen hands its picture over in rows that may be longer than
// the picture is wide. A 2 x 2 frame in rows of 12 bytes: 8 bytes of
// pixels, then 4 unused. The last row may stop after its pixels, or be
// whole. The layout is the one said.
// BREAK: the unused bytes at the end of each row are taken for pixels.
#[test]
fn a_frame_is_cut_out_of_rows_with_unused_ends() {
    let rows = [1, 1, 1, 1, 2, 2, 2, 2, 9, 9, 9, 9, 3, 3, 3, 3, 4, 4, 4, 4, 8, 8, 8, 8];
    for given in [&rows[..20], &rows[..24]] {
        let frame = Frame::from_rows((2, 2), Layout::Bgrx, 12, given).unwrap();
        assert_eq!((frame.width(), frame.height(), frame.layout()), (2, 2, Layout::Bgrx));
        assert_eq!(frame.pixels(), [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4]);
    }
    let exact = Frame::from_rows((2, 1), Layout::Rgbx, 8, &[5; 8]).unwrap();
    assert_eq!((exact.pixels(), exact.layout()), (&[5u8; 8][..], Layout::Rgbx));
}

// Row K5: bytes that cannot hold the frame are refused, never padded out or
// guessed at. Needed for 2 x 2 in rows of 12: 12 + 8 = 20 bytes.
// BREAK: a frame is made from too few bytes, or from rows narrower than it.
#[test]
fn rows_too_short_for_the_frame_are_refused() {
    let short = Err(BadFrame::RowsTooShort);
    assert_eq!(Frame::from_rows((2, 2), Layout::Bgrx, 12, &[0; 19]), short);
    assert!(Frame::from_rows((2, 2), Layout::Bgrx, 12, &[0; 20]).is_ok());
    // Rows of 7 bytes cannot hold 2 pixels, however many bytes there are.
    assert_eq!(Frame::from_rows((2, 2), Layout::Bgrx, 7, &[0; 15]), short);
    assert_eq!(Frame::from_rows((2, 2), Layout::Bgrx, 0, &[]), short);
    // Sums that do not fit in a number at all are too short, not wrapped:
    // three rows of more than half of everything.
    let half = usize::MAX / 2 + 1;
    assert_eq!(Frame::from_rows((2, 3), Layout::Bgrx, half, &[0; 64]), short);
    assert_eq!(Frame::from_rows((2, 2), Layout::Bgrx, usize::MAX, &[0; 64]), short);
}

// Row K5: "its size and byte count agree". Bytes beyond the frame's rows
// are refused too: 2 x 2 in rows of 12 is at most 24 bytes.
// BREAK: extra rows are quietly ignored.
#[test]
fn more_rows_than_the_frame_has_are_refused() {
    assert!(Frame::from_rows((2, 2), Layout::Bgrx, 12, &[0; 24]).is_ok());
    assert_eq!(Frame::from_rows((2, 2), Layout::Bgrx, 12, &[0; 25]), Err(BadFrame::TooManyRows));
    assert_eq!(Frame::from_rows((2, 2), Layout::Bgrx, 12, &[0; 1200]), Err(BadFrame::TooManyRows));
}

// Row K5: the same limits on size as any frame, for width and for height.
// BREAK: a frame of no height, or taller than a picture can be, is made.
#[test]
fn a_frame_from_rows_keeps_the_size_limits() {
    assert_eq!(Frame::from_rows((0, 2), Layout::Bgrx, 8, &[0; 16]), Err(BadFrame::Empty));
    assert_eq!(Frame::from_rows((2, 0), Layout::Bgrx, 8, &[]), Err(BadFrame::Empty));
    assert_eq!(Frame::from_rows((70_000, 1), Layout::Bgrx, 8, &[]), Err(BadFrame::TooLarge));
    assert_eq!(Frame::from_rows((1, 70_000), Layout::Bgrx, 4, &[]), Err(BadFrame::TooLarge));
}

// Design 02, row K1: the desktop's yes is used only if the pointer is
// allowed and exactly one screen with a size is shared.
// BREAK: a yes without the pointer, or with no or several screens, is used.
#[test]
fn only_a_yes_with_the_pointer_and_one_sized_screen_is_usable() {
    use sss_core::desktop::{NotUsable, SharedScreen, usable_answer};
    let one = [(77, Some((2560, 1440)))];
    let screen = SharedScreen { stream: 77, width: 2560, height: 1440 };
    assert_eq!(usable_answer(true, &one), Ok(screen));
    assert_eq!(usable_answer(false, &one), Err(NotUsable::PointerNotAllowed));
    assert_eq!(usable_answer(true, &[]), Err(NotUsable::NotOneScreen { shared: 0 }));
    let two = [(1, Some((10, 10))), (2, Some((10, 10)))];
    assert_eq!(usable_answer(true, &two), Err(NotUsable::NotOneScreen { shared: 2 }));
    for size in [None, Some((0, 1440)), Some((2560, 0)), Some((-1, 1440)), Some((2560, -5))] {
        assert_eq!(usable_answer(true, &[(77, size)]), Err(NotUsable::NoUsableSize), "{size:?}");
    }
    assert_eq!(NotUsable::NotOneScreen { shared: 2 }.to_string(), "2 screens were shared, not one");
}

// "Numbers", row K5: a frame is shrunk as it is cut out of the screen's
// rows. A 2 x 4 frame in rows of 12 bytes (8 of pixels, 4 unused), shrunk
// to a longest side of 2, is 1 x 2: the mean of rows 0 and 1 (10, 11, 20
// and 21 make 16) and of rows 2 and 3; the unused bytes take no part.
// BREAK: the shrunk frame is sampled as if the rows had no unused ends.
#[test]
fn a_frame_is_shrunk_as_it_is_cut_out_of_rows() {
    let row = |n: u8| [n, n, n, 255, n + 1, n + 1, n + 1, 255, 9, 9, 9, 9];
    let rows = [row(10), row(20), row(30), row(40)].concat();
    let small = Frame::cut_from_rows((2, 4), Layout::Bgrx, 12, &rows, WHOLE, 2).unwrap();
    assert_eq!((small.width(), small.height()), (1, 2));
    assert_eq!(small.pixels(), [16, 16, 16, 255, 36, 36, 36, 255]);
}

// Shrinking while cutting gives exactly what cutting and then shrinking
// gives, for every small size and every limit. The frame to compare with
// is cut out here by hand, row by row, not by the function under test.
// BREAK: the two ways of shrinking pick different pixels.
#[test]
fn shrinking_while_cutting_equals_cutting_then_shrinking() {
    for (width, height) in [(1u32, 1u32), (3, 2), (5, 7), (8, 8), (9, 4)] {
        let (in_row, row_length) = (width as usize * 4, width as usize * 4 + 3);
        let rows: Vec<u8> = (0..row_length * height as usize).map(|n| (n % 251) as u8).collect();
        let by_hand: Vec<u8> =
            rows.chunks(row_length).flat_map(|row| &row[..in_row]).copied().collect();
        let whole = Frame::new(width, height, Layout::Rgbx, by_hand).unwrap();
        for longest in 1..=10 {
            let at_once = Frame::cut_from_rows(
                (width, height),
                Layout::Rgbx,
                row_length,
                &rows,
                WHOLE,
                longest,
            );
            assert_eq!(
                at_once.as_ref(),
                Ok(&*whole.shrunk_to(longest)),
                "{width}x{height} to {longest}"
            );
        }
    }
    let too_few = Frame::cut_from_rows((2, 2), Layout::Bgrx, 12, &[0; 19], WHOLE, 1);
    assert_eq!(too_few, Err(BadFrame::RowsTooShort));
}

// Design 02, row K7: whoever asked and the desktop that is waiting hold
// the same withdrawal.
// BREAK: a copy of a withdrawal does not see the original withdrawn.
#[test]
fn a_withdrawal_is_seen_by_every_copy() {
    use sss_core::desktop::Withdrawal;
    let asked = Withdrawal::new();
    let waiting = asked.clone();
    assert!(!waiting.is_withdrawn());
    asked.withdraw();
    assert!(waiting.is_withdrawn() && asked.is_withdrawn());
    assert!(!Withdrawal::new().is_withdrawn());
}

// Law L3: what the person at the computer says is taken before anything a
// phone sent, however much that is; each line keeps its own order; and
// the door's line has only so much room.
// BREAK: a word typed at the computer waits behind what phones sent.
#[test]
fn the_computers_own_words_go_ahead_of_the_doors() {
    let mut line = Turns::new(3);
    assert_eq!(line.take(), None::<&str>);
    assert_eq!(line.put_in_turn("door 1"), Ok(()));
    assert_eq!(line.put_in_turn("door 2"), Ok(()));
    line.put_ahead("stop");
    line.put_ahead("quit");
    assert_eq!(line.put_in_turn("door 3"), Ok(()));
    assert_eq!(line.put_in_turn("door 4"), Err("door 4"));
    line.put_ahead("still room ahead");
    let taken: Vec<_> = std::iter::from_fn(|| line.take()).collect();
    assert_eq!(taken, ["stop", "quit", "still room ahead", "door 1", "door 2", "door 3"]);
    assert_eq!(line.put_in_turn("door 5"), Ok(()));
    assert_eq!(Turns::new(0).put_in_turn("no room at all"), Err("no room at all"));
}

// Design 06, row Q1: a QR code is drawn two rows of squares to a line of
// text, with the light border of four squares it needs to be read, and
// black on white whatever the terminal's colours.
// BREAK: the code on the terminal cannot be read by a phone's camera.
#[test]
fn a_code_is_drawn_dark_on_light_with_its_border() {
    use sss_core::qr::lines;
    let drawn = |size, dark: fn(usize, usize) -> bool| -> Vec<String> {
        let within = |line: String| {
            let inner = line.strip_prefix("\x1b[30;107m").expect("black on white");
            inner.strip_suffix("\x1b[0m").expect("colours given back").to_owned()
        };
        lines(size, dark).into_iter().map(within).collect()
    };
    let empty = " ".repeat(10);
    let slanted = drawn(2, |x, y| x == y);
    assert_eq!(slanted, [&empty, &empty, "    \u{2580}\u{2584}    ", &empty, &empty]);
    assert_eq!(drawn(2, |_, _| true)[2], "    \u{2588}\u{2588}    ");
    // An odd number of rows: the last line draws only upper halves.
    let one = drawn(1, |_, _| true);
    assert_eq!(one.len(), 5);
    assert_eq!(one[2], "    \u{2580}    ");
    assert_eq!(drawn(3, |_, y| y == 2)[3], "    \u{2580}\u{2580}\u{2580}    ");
    assert_eq!(drawn(3, |_, y| y == 2)[5], " ".repeat(11));
}
