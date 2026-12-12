//! Runs the tests of the phone's fingers (design 03, rows Z1 to Z6), which
//! are in touch.test.js because what they test is the page's script. Node
//! runs them. It is a tool for testing only: on a computer without it these
//! tests say so and pass, unless SSS_NEED_NODE is set, as it is on GitHub.

use std::process::Command;

/// Runs one of the scripts of tests with one word; gives what it
/// printed, or `None` where there is no Node and none is needed.
fn node(script: &str, word: &str) -> Option<String> {
    let script = format!("{}/tests/{script}", env!("CARGO_MANIFEST_DIR"));
    match Command::new("node").args([&script, word]).output() {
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

/// A case of the fingers' tests.
fn case(name: &str) {
    node("touch.test.js", name);
}

/// A case of the view's tests.
fn view(name: &str) {
    node("view.test.js", name);
}

/// A case of the page's tests.
fn page(name: &str) {
    node("page.test.js", name);
}

// Every case the scripts themselves say they have is run from here.
#[test]
fn every_case_is_run() {
    let here = include_str!("touch_js.rs");
    let scripts =
        [("touch.test.js", "case", 18), ("view.test.js", "view", 5), ("page.test.js", "page", 10)];
    for (script, call, count) in scripts {
        let Some(names) = node(script, "--names") else { return };
        assert_eq!(names.lines().count(), count, "{script}");
        for name in names.lines() {
            let run = format!("fn {name}() {{\n    {call}(\"{name}\");");
            assert!(here.contains(&run), "{script}: {name}");
        }
    }
}

// The script that is served is the view's file, the fingers', then the
// page's, and nothing else: the very text the tests above load and run.
#[test]
fn the_served_script_is_the_three_files_in_their_order() {
    let files = [
        include_str!("../src/view.js"),
        include_str!("../src/touch.js"),
        include_str!("../src/page.js"),
    ];
    assert_eq!(sss_core::page::SCRIPT, files.concat());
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
    view("the_zoom_has_limits_and_the_picture_stays_in_view");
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
    view("the_part_in_view_is_what_shows_and_a_little_more");
}

#[test]
fn the_part_in_view_is_asked_for_when_it_changes() {
    view("the_part_in_view_is_asked_for_when_it_changes");
}

#[test]
fn nothing_is_shown_or_sent_until_the_session_is_live() {
    page("nothing_is_shown_or_sent_until_the_session_is_live");
}

#[test]
fn a_tap_is_sent_as_a_press_and_a_release() {
    page("a_tap_is_sent_as_a_press_and_a_release");
}

#[test]
fn a_part_is_laid_over_the_whole_where_its_edges_say() {
    page("a_part_is_laid_over_the_whole_where_its_edges_say");
}

#[test]
fn the_picture_sent_later_decides_whatever_loads_first() {
    page("the_picture_sent_later_decides_whatever_loads_first");
}

#[test]
fn the_newest_picture_waits_and_old_addresses_are_given_back() {
    page("the_newest_picture_waits_and_old_addresses_are_given_back");
}

#[test]
fn the_passphrase_goes_to_the_channel_and_out_of_the_address() {
    page("the_passphrase_goes_to_the_channel_and_out_of_the_address");
}

#[test]
fn an_ended_session_can_be_asked_for_again() {
    page("an_ended_session_can_be_asked_for_again");
}

#[test]
fn in_the_mode_for_moving_fingers_move_the_picture_and_send_nothing() {
    view("in_the_mode_for_moving_fingers_move_the_picture_and_send_nothing");
}

#[test]
fn switching_the_mode_lets_every_finger_go() {
    view("switching_the_mode_lets_every_finger_go");
}

#[test]
fn the_mode_mark_switches_what_the_fingers_do() {
    page("the_mode_mark_switches_what_the_fingers_do");
}

#[test]
fn two_fingers_work_though_the_first_is_beside_the_picture() {
    case("two_fingers_work_though_the_first_is_beside_the_picture");
}

#[test]
fn a_scroll_over_a_picture_of_no_size_counts_nothing() {
    case("a_scroll_over_a_picture_of_no_size_counts_nothing");
}

#[test]
fn figures_nobody_answers_are_taken_down_after_a_minute() {
    page("figures_nobody_answers_are_taken_down_after_a_minute");
}

#[test]
fn back_from_the_background_a_dead_channel_is_noticed() {
    page("back_from_the_background_a_dead_channel_is_noticed");
}

// Twenty thousand random runs of fingers, checked after every event:
// each press has its one release, nothing but the part in view is sent in
// the mode for moving, no number is out of its range, the zoom and the
// picture's place stay within their bounds, and nothing is thrown.
// BREAK: some order of fingers nobody thought of leaves a button held.
#[test]
fn random_fingers_break_no_rule() {
    let script = format!("{}/tests/fuzz.js", env!("CARGO_MANIFEST_DIR"));
    match Command::new("node").args([&script, "20000", "20261213"]).output() {
        Ok(ran) => {
            let said = String::from_utf8_lossy(&ran.stdout);
            assert!(ran.status.success(), "{said}");
        }
        Err(why) if std::env::var_os("SSS_NEED_NODE").is_none() => eprintln!("NOT RUN: {why}"),
        Err(why) => panic!("Node is needed and could not be run: {why}"),
    }
}
