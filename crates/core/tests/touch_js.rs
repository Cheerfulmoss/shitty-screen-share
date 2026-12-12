//! Runs the tests of the phone's fingers (design 03, rows Z1 to Z6), which
//! are in touch.test.js because what they test is the page's script. Node
//! runs them. It is a tool for testing only: on a computer without it these
//! tests say so and pass, unless SSS_NEED_NODE is set, as it is on GitHub.

use std::process::Command;

/// Runs the script with one word; gives what it printed, or `None` where
/// there is no Node and none is needed.
fn node(word: &str) -> Option<String> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/touch.test.js");
    match Command::new("node").args([script, word]).output() {
        Ok(ran) => {
            let said = String::from_utf8_lossy(&ran.stderr);
            assert!(ran.status.success(), "{word}:\n{said}");
            Some(String::from_utf8_lossy(&ran.stdout).into_owned())
        }
        Err(why) if std::env::var_os("SSS_NEED_NODE").is_none() => {
            eprintln!("NOT RUN, no Node here ({why}): {word}");
            None
        }
        Err(why) => panic!("Node is needed and could not be run: {why}"),
    }
}

fn case(name: &str) {
    node(name);
}

// Every case the script itself says it has is run from here.
#[test]
fn every_case_is_run() {
    let Some(names) = node("--names") else { return };
    let here = include_str!("touch_js.rs");
    assert_eq!(names.lines().count(), 19);
    for name in names.lines() {
        assert!(here.contains(&format!("fn {name}() {{\n    case(\"{name}\");")), "{name}");
    }
}

// The script that is served is the view's file, the fingers', then the page's.
#[test]
fn the_served_script_holds_the_fingers_and_then_the_page() {
    let script = sss_core::page::SCRIPT;
    let view = script.find("function inView(zoom, box) {").expect("the view is not served");
    let fingers = script.find("function touch(t, e) {").expect("the fingers are not served");
    let page = script.find("function happened(kind, event) {").expect("the page is not served");
    assert!(view < fingers && fingers < page);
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

#[test]
fn the_files_make_one_script() {
    case("the_files_make_one_script");
}

#[test]
fn the_part_in_view_is_what_shows_and_a_little_more() {
    case("the_part_in_view_is_what_shows_and_a_little_more");
}

#[test]
fn the_part_in_view_is_asked_for_when_it_changes() {
    case("the_part_in_view_is_asked_for_when_it_changes");
}
