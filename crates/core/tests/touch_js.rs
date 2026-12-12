//! Runs the tests of the phone's fingers (design 03, rows Z1 to Z6), which
//! are in touch.test.js because what they test is the page's script. Node
//! runs them. It is a tool for testing only: on a computer without it these
//! tests say so and pass, unless SSS_NEED_NODE is set, as it is on GitHub.

use std::process::Command;

fn case(name: &str) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/touch.test.js");
    match Command::new("node").args([script, name]).output() {
        Ok(ran) => {
            let said = String::from_utf8_lossy(&ran.stderr);
            assert!(ran.status.success(), "{name}:\n{said}");
        }
        Err(why) if std::env::var_os("SSS_NEED_NODE").is_none() => {
            eprintln!("NOT RUN, no Node here ({why}): {name}");
        }
        Err(why) => panic!("Node is needed and could not be run: {why}"),
    }
}

// Every case in the script is run from here, and no other.
#[test]
fn every_case_is_run() {
    let script = include_str!("touch.test.js");
    let here = include_str!("touch_js.rs");
    let named = script.lines().filter(|line| line.starts_with("  ") && line.ends_with("() {"));
    let named: Vec<&str> = named.filter(|line| !line.starts_with("   ")).collect();
    assert_eq!(named.len(), 16);
    for line in named {
        let name = line.trim().trim_end_matches("() {");
        assert!(here.contains(&format!("fn {name}() {{\n    case(\"{name}\");")), "{name}");
    }
}

#[test]
fn a_tap_presses_and_lets_up_when_the_finger_lifts() {
    case("a_tap_presses_and_lets_up_when_the_finger_lifts");
}

#[test]
fn a_finger_that_stays_presses_after_the_wait() {
    case("a_finger_that_stays_presses_after_the_wait");
}

#[test]
fn a_drag_presses_where_the_finger_landed() {
    case("a_drag_presses_where_the_finger_landed");
}

#[test]
fn a_finger_taken_away_never_clicks_and_never_holds() {
    case("a_finger_taken_away_never_clicks_and_never_holds");
}

#[test]
fn fingers_whose_lifting_went_untold_are_let_go() {
    case("fingers_whose_lifting_went_untold_are_let_go");
}

#[test]
fn a_second_finger_before_the_press_never_clicks() {
    case("a_second_finger_before_the_press_never_clicks");
}

#[test]
fn a_second_finger_after_the_press_lets_the_button_up() {
    case("a_second_finger_after_the_press_lets_the_button_up");
}

#[test]
fn a_pinch_zooms_about_the_middle_of_the_fingers() {
    case("a_pinch_zooms_about_the_middle_of_the_fingers");
}

#[test]
fn a_two_finger_drag_scrolls() {
    case("a_two_finger_drag_scrolls");
}

#[test]
fn a_scroll_along_the_line_of_the_fingers_is_not_a_pinch() {
    case("a_scroll_along_the_line_of_the_fingers_is_not_a_pinch");
}

#[test]
fn zoom_or_scroll_is_decided_once() {
    case("zoom_or_scroll_is_decided_once");
}

#[test]
fn the_zoom_has_limits_and_the_picture_stays_in_view() {
    case("the_zoom_has_limits_and_the_picture_stays_in_view");
}

#[test]
fn a_drag_near_the_edge_slides_the_view() {
    case("a_drag_near_the_edge_slides_the_view");
}

#[test]
fn a_tap_near_the_edge_slides_nothing() {
    case("a_tap_near_the_edge_slides_nothing");
}

#[test]
fn a_touch_on_the_zoomed_picture_lands_where_it_shows() {
    case("a_touch_on_the_zoomed_picture_lands_where_it_shows");
}

#[test]
fn a_finger_beside_the_picture_does_nothing() {
    case("a_finger_beside_the_picture_does_nothing");
}
