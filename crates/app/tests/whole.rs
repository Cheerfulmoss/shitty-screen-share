//! Design 01, "What the owner will see": the whole path, from the phone's
//! first request to the pointer and back, with the practice desktop in
//! place of KDE. Runs over real HTTPS on the loopback address.

mod common;

use std::fs;
use std::time::{Duration, Instant};

use common::{next_picture, settled_picture, start};
use sss_test_phone::{ask, page_request, read_asked, read_frame, send_message};

// "What the owner will see", steps 1 to 7, and rows B2 to B4, C2, G1, G3.
// BREAK: the app applies input or sends pictures without the desk's word,
// or leaves an action of the desk undone.
#[test]
fn a_whole_session_from_request_to_stop() {
    let program = start("session");
    assert!(program.host.starts_with("127.0.0.1:"));
    let page = ask(&program.host, &program.certificate, &page_request(&program.host));
    assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");

    let mut phone = program.channel();
    let allow = read_asked(&mut phone);
    let console = program.shown.wait_for("or deny, then Enter.");
    assert!(console.contains("127.0.0.1 asks to see and control this screen"), "{console}");

    // Input before approval changes nothing and brings no picture.
    send_message(&mut phone, &[2, 0x09, 0xC4, 0x1D, 0x4C]);
    // The press and the typed word travel by different threads. Give the
    // press time to arrive first, so that it is truly an early one.
    std::thread::sleep(Duration::from_millis(150));
    // `allow` alone, or with other figures, lets nobody in: the figures
    // are what say that it is this phone.
    let other = if allow == "allow 0000" { "allow 0001" } else { "allow 0000" };
    for wrong in ["allow", other] {
        program.type_line(wrong);
    }
    program.shown.wait_for_times("Those are not the figures on the phone that is asking", 2);
    program.type_line(&allow);
    assert_eq!(read_frame(&mut phone), (2, vec![2, 2]));
    assert_eq!(read_frame(&mut phone), (2, vec![2, 3]));
    program.shown.wait_for("LIVE");

    // Design 04, row V3: each picture says which part of the screen it is,
    // here the whole, and then is a JPEG.
    let untouched = settled_picture(&mut phone);
    assert_eq!(untouched[..10], [0, 0, 0, 0, 0x27, 0x10, 0x27, 0x10, 0xFF, 0xD8]);
    // Asked for the middle half across, the screen sends that part and
    // says so; asked for the whole again, it sends the whole as before.
    let middle = [0x09, 0xC4, 0, 0, 0x1D, 0x4C, 0x27, 0x10];
    send_message(&mut phone, &[&[5][..], &middle].concat());
    let give_up = Instant::now() + Duration::from_secs(8);
    let mut part = next_picture(&mut phone);
    while part[..8] != middle {
        assert!(Instant::now() < give_up, "the part asked for never came");
        part = next_picture(&mut phone);
    }
    assert_eq!(part[8..10], [0xFF, 0xD8]);
    // Sharper: the whole card is sent 1600 wide, of which its middle half
    // is 800; that half by itself is sent at the card's own 960.
    assert_eq!((jpeg_width(&untouched[8..]), jpeg_width(&part[8..])), (1600, 960));
    send_message(&mut phone, &[5, 0, 0, 0, 0, 0x27, 0x10, 0x27, 0x10]);
    while part != untouched {
        assert!(Instant::now() < give_up, "the whole screen never came back");
        part = next_picture(&mut phone);
    }
    // Press at a quarter across and three quarters down: the dot moves and
    // turns green, so the picture changes and then settles again.
    send_message(&mut phone, &[2, 0x09, 0xC4, 0x1D, 0x4C]);
    let mut pressed = next_picture(&mut phone);
    while pressed == untouched {
        assert!(Instant::now() < give_up, "the press never showed on the screen");
        pressed = next_picture(&mut phone);
    }
    // The early press did not reach the dot: releasing in the middle gives
    // back exactly the picture from before any input.
    send_message(&mut phone, &[3, 0x13, 0x88, 0x13, 0x88]);
    let mut released = next_picture(&mut phone);
    while released != untouched {
        assert!(Instant::now() < give_up, "the release never showed on the screen");
        released = next_picture(&mut phone);
    }

    program.type_line("stop");
    let mut last = read_frame(&mut phone);
    while last.1.first() == Some(&1) {
        last = read_frame(&mut phone);
    }
    assert_eq!(last, (2, vec![2, 12]));
    assert_eq!(read_frame(&mut phone), (8, vec![0x03, 0xE8]));
    program.shown.wait_for("ended. Stopped here.");

    let record = program.record();
    let events: Vec<&str> = record.lines().map(|l| l.split(' ').nth(2).unwrap()).collect();
    assert_eq!(events, ["LISTENING", "PAGE", "ASKED", "ALLOWED", "LIVE", "ENDED"], "{record}");
    assert!(record.contains("inputs before live: 1;"), "{record}");
    let mut names: Vec<_> =
        fs::read_dir(&program.dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["certificate.pem", "key.pem", "record.log"]);
    program.quit();
}

// Rows B5, B6, B7: deny, a second phone, and asking again.
// BREAK: the app lets a second phone in, or reuses an earlier approval.
#[test]
fn deny_busy_and_asking_again() {
    let program = start("again");
    let mut first = program.channel();
    read_asked(&mut first);
    let mut second = program.channel();
    assert_eq!(read_frame(&mut second), (2, vec![2, 15]));
    assert_eq!(read_frame(&mut second), (8, vec![0x03, 0xE8]));
    program.type_line("deny");
    assert_eq!(read_frame(&mut first), (2, vec![2, 10]));
    program.shown.wait_for("denied.");

    let mut third = program.channel();
    read_asked(&mut third);
    let console = program.shown.text();
    assert_eq!(console.matches("asks to see and control").count(), 2, "{console}");
    // Nothing was approved this time: no picture comes, only the question.
    program.type_line("nonsense");
    program.shown.wait_for_times("Words: allow, deny, stop, quit.", 2);
    drop(third);
    program.shown.wait_for("ended. The phone left.");
    let record = program.record();
    assert!(record.contains("BUSY 127.0.0.1"), "{record}");
    assert!(!record.contains("LIVE"), "{record}");
    program.quit();
}

/// How wide a JPEG says it is: the width in its first frame header, which
/// starts FF C0 (or C1, C2), then a length, a precision, the height and
/// the width, each two bytes but the precision.
fn jpeg_width(jpeg: &[u8]) -> u16 {
    let header =
        jpeg.windows(2).position(|pair| pair[0] == 0xFF && (0xC0..=0xC2).contains(&pair[1]));
    let at = header.expect("a JPEG without a frame header") + 7;
    u16::from_be_bytes([jpeg[at], jpeg[at + 1]])
}
