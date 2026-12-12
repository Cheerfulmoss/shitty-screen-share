"use strict";
// Tests of the phone's fingers (design 03). Run by touch_js.rs, one case at
// a time: node touch.test.js <case>.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");

// The script is loaded as the browser gets it: its files one after another,
// as one. The last line hands over what the tests use.
const read = (name) => fs.readFileSync(path.join(__dirname, "../src", name), "utf8");
const used = "({ TOUCH, newTouch, resetZoom, isZoomed, touch, inView })";
const fingers = read("view.js") + read("touch.js");
const loaded = vm.runInThisContext(fingers + used);
const { TOUCH, newTouch, resetZoom, isZoomed, touch, inView } = loaded;

// A phone held upright: a view of 400 by 800 with a 16:9 picture across
// its middle, so x 100 is a quarter across and y 400 is half way down it.
const BOX = { viewWidth: 400, viewHeight: 800, left: 0, top: 287.5, width: 400, height: 225 };
const PLAIN = { ...BOX, border: 0 };

// What the phone sends, without its askings for a part of the screen
// (kind 5), which are kept apart in `asked`: most tests are not about them.
function phone(box = PLAIN) {
  const t = newTouch();
  const asked = [];
  const did = (kind, id, x, y, now, alone) => {
    const sent = touch(t, { kind, id, x, y, now, box, alone });
    asked.push(...sent.filter(([sort]) => sort === 5));
    return sent.filter(([sort]) => sort !== 5);
  };
  return {
    t,
    asked,
    down: (id, x, y, now, alone = false) => did("down", id, x, y, now, alone),
    move: (id, x, y, now) => did("move", id, x, y, now),
    up: (id, x, y, now) => did("up", id, x, y, now),
    cancel: (id, x, y, now) => did("cancel", id, x, y, now),
    lost: (now) => did("lost", undefined, undefined, undefined, now),
    time: (now) => did("time", undefined, undefined, undefined, now),
  };
}

// Everything sent while two fingers land at (150, 400) and (250, 400) in
// the same drawn frame and then move as told: one list of moves a frame.
function twoFingers(p, frames, first = [150, 400], second = [250, 400]) {
  const sent = [...p.down(1, ...first, 0), ...p.down(2, ...second, 3)];
  let now = 16;
  for (const frame of frames) {
    for (const [id, x, y] of frame) sent.push(...p.move(id, x, y, now - 5));
    sent.push(...p.time(now));
    now += 16;
  }
  return sent;
}
const buttons = (sent) => sent.filter(([kind]) => kind === 2 || kind === 3);

const cases = {
  // Row Z2: the pointer goes to the finger at once; a tap is down and up
  // together, where the finger landed and where it lifted.
  a_tap_presses_and_lets_up_when_the_finger_lifts() {
    const p = phone();
    assert.deepEqual(p.down(1, 100, 400, 0), []);
    assert.deepEqual(p.time(16), [[1, 2500, 5000]]);
    assert.deepEqual(p.move(1, 103, 400, 20), []);
    assert.deepEqual(p.up(1, 104, 400, 30), [[2, 2500, 5000], [3, 2600, 5000]]);
    assert.deepEqual(p.time(100), []);
  },

  // Row Z2: a finger that stays is pressed after 50 ms, not before.
  a_finger_that_stays_presses_after_the_wait() {
    const p = phone();
    p.down(1, 100, 400, 0);
    assert.deepEqual(p.time(49), [[1, 2500, 5000]]);
    assert.deepEqual(p.time(50), [[2, 2500, 5000]]);
    assert.deepEqual(p.move(1, 200, 400, 60), []);
    assert.deepEqual(p.time(66), [[1, 5000, 5000]]);
    assert.deepEqual(p.up(1, 200, 400, 70), [[3, 5000, 5000]]);
  },

  // Row Z2: a finger that moves 8 points presses at once, where it landed,
  // and only then moves; less than 8 points is not yet a drag.
  a_drag_presses_where_the_finger_landed() {
    const p = phone();
    p.down(1, 100, 400, 0);
    assert.deepEqual(p.move(1, 107, 400, 5), []);
    assert.deepEqual(p.move(1, 108, 400, 10), [[2, 2500, 5000]]);
    assert.deepEqual(p.time(16), [[1, 2700, 5000]]);
    assert.deepEqual(p.up(1, 108, 400, 20), [[3, 2700, 5000]]);
  },

  // A finger the phone takes away (a system gesture, a call) does not
  // click if the button was not yet down, and lets it up, where the finger
  // was last seen, if it was. What the phone says of where is not used.
  a_finger_taken_away_never_clicks_and_never_holds() {
    const p = phone();
    p.down(1, 100, 400, 0);
    assert.deepEqual([...p.cancel(1, 0, 0, 20), ...p.time(100)], []);
    p.down(2, 100, 400, 200);
    assert.deepEqual(p.time(260), [[2, 2500, 5000]]);
    p.move(2, 200, 400, 270);
    assert.deepEqual(p.cancel(2, 0, 0, 280), [[3, 5000, 5000]]);
  },

  // A finger whose lifting was never told must not leave the button down
  // or the page deaf: the next finger alone on the glass, or the page
  // being put away, lets every finger go.
  fingers_whose_lifting_went_untold_are_let_go() {
    const p = phone();
    p.down(1, 100, 400, 0);
    assert.deepEqual(p.time(60), [[2, 2500, 5000]]);
    assert.deepEqual(p.down(2, 300, 400, 5000, true), [[3, 2500, 5000]]);
    assert.deepEqual(p.up(2, 300, 400, 5010), [[2, 7500, 5000], [3, 7500, 5000]]);
    p.down(3, 100, 400, 6000);
    p.time(6060);
    assert.deepEqual(p.lost(6100), [[3, 2500, 5000]]);
    p.down(4, 100, 400, 7000);
    assert.deepEqual(p.up(4, 100, 400, 7010), [[2, 2500, 5000], [3, 2500, 5000]]);
  },

  // Row Z3: a second finger before the button is down means no click, not
  // then and not when the fingers lift, however long they stay. The
  // pointer is still put under the first finger, whether or not a frame
  // was drawn between the two landing: that is where a scroll will land.
  a_second_finger_before_the_press_never_clicks() {
    const p = phone();
    const sent = twoFingers(p, [[[1, 150, 445], [2, 250, 445]], [[1, 100, 445]]]);
    assert.deepEqual(sent[0], [1, 3750, 5000]);
    sent.push(...p.time(500), ...p.up(1, 100, 445, 510), ...p.time(600));
    sent.push(...p.move(2, 300, 300, 610), ...p.up(2, 300, 300, 620), ...p.time(700));
    assert.deepEqual(buttons(sent), []);
    const q = phone();
    q.down(1, 150, 400, 0);
    assert.deepEqual(q.time(16), [[1, 3750, 5000]]);
    assert.deepEqual(q.down(2, 250, 400, 20), [[1, 3750, 5000]]);
  },

  // Row Z3: a second finger after the button is down lets it up first,
  // where the first finger is, and the fingers lifting adds nothing.
  a_second_finger_after_the_press_lets_the_button_up() {
    const p = phone();
    p.down(1, 100, 400, 0);
    assert.deepEqual(p.time(60), [[2, 2500, 5000]]);
    p.move(1, 200, 400, 70);
    assert.deepEqual(p.down(2, 300, 400, 80), [[3, 5000, 5000]]);
    const after = [...p.time(90), ...p.up(1, 200, 400, 100), ...p.up(2, 300, 400, 110)];
    assert.deepEqual(after, []);
  },

  // Rows Z1 and Z4: fingers moving apart zoom, and what was under their
  // middle stays under it. Apart from putting the pointer under the first
  // finger, nothing is sent to the computer. It is a zoom once the
  // fingers are 10 points further apart: 8 is not enough, 18 is. What they
  // moved before that is not made up for: from 118 apart to 236 is twice.
  a_pinch_zooms_about_the_middle_of_the_fingers() {
    const p = phone();
    const frames = [
      [[1, 146, 400], [2, 254, 400]],
      [[1, 141, 400], [2, 259, 400]],
      [[1, 82, 400], [2, 318, 400]],
    ];
    assert.deepEqual(twoFingers(p, frames), [[1, 3750, 5000]]);
    assert.deepEqual(p.t.zoom, { scale: 2, x: -200, y: -112.5 });
    p.up(1, 82, 400, 200);
    p.up(2, 318, 400, 210);
    // Up and down too: on a picture that fills the view, what was under
    // the fingers' middle a fifth of the way down stays there.
    const wide = { viewWidth: 400, viewHeight: 225, left: 0, top: 0, width: 400, height: 225 };
    const q = phone({ ...wide, border: 0 });
    const pinch = [[[1, 141, 45], [2, 259, 45]], [[1, 82, 45], [2, 318, 45]]];
    twoFingers(q, pinch, [150, 45], [250, 45]);
    assert.deepEqual(q.t.zoom, { scale: 2, x: -200, y: -45 });
    // The middle of the picture is still under the middle of the view,
    // and the left edge of the view now shows a quarter of the way in.
    p.down(3, 200, 400, 300);
    assert.deepEqual(p.up(3, 0, 400, 310), [[2, 5000, 5000], [3, 2500, 5000]]);
  },

  // Rows Z4 and S1: fingers moving together scroll: their movement as
  // shares of the picture as it shows, whole shares only, the rest kept
  // for the next message and dropped when the fingers have lifted.
  a_two_finger_drag_scrolls() {
    const p = phone();
    // It is a scroll once the fingers' middle has moved 10 points: 9 is
    // not enough, 19 is, and what they moved before that is not sent.
    const frames = [
      [[1, 150, 409], [2, 250, 409]],
      [[1, 150, 419], [2, 250, 419]],
      [[1, 150, 464], [2, 250, 464]],
    ];
    assert.deepEqual(twoFingers(p, frames), [[1, 3750, 5000], [4, 0, 2000]]);
    // Ten steps of a quarter point are 11.1 shares each: 11 is sent each
    // time and once 12, a hundred and eleven in all, none lost.
    let slow = 0;
    for (let step = 1; step <= 10; step += 1) {
      p.move(1, 150, 464 + step / 2, 60 + step * 16);
      const [[kind, x, y]] = p.time(70 + step * 16);
      assert.deepEqual([kind, x, y === 11 || y === 12], [4, 0, true]);
      slow += y;
    }
    assert.equal(slow, 111);
    p.move(1, 114, 469, 300);
    p.move(2, 214, 464, 301);
    assert.deepEqual(p.up(1, 114, 469, 310), [[4, -900, 0]]);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    p.up(2, 214, 464, 320);
    assert.deepEqual(p.t.owed, { x: 0, y: 0 });
    // On a picture zoomed to twice the size the same fingers move half the
    // share; and no message says more than the whole picture.
    const q = phone();
    q.t.zoom = { scale: 2, x: -200, y: -112.5 };
    assert.deepEqual(twoFingers(q, frames).pop(), [4, 0, 1000]);
    q.move(1, 150, 9464, 100);
    q.move(2, 250, 9464, 101);
    assert.deepEqual(q.time(110), [[4, 0, 10000]]);
  },

  // Row Z4: fingers scrolling along the line between them are not taken
  // for a pinch, though each moves in its own turn: they are measured
  // once a frame, when both have moved.
  a_scroll_along_the_line_of_the_fingers_is_not_a_pinch() {
    const p = phone();
    const frames = [[[1, 180, 400], [2, 280, 400]], [[1, 220, 400], [2, 320, 400]]];
    assert.deepEqual(twoFingers(p, frames), [[1, 3750, 5000], [4, 1000, 0]]);
    assert.equal(p.t.zoom.scale, 1);
  },

  // Row Z4: decided once. Fingers that began scrolling do not zoom when
  // they then move apart; a finger left behind does nothing; a further
  // finger coming and going does not end the scroll.
  zoom_or_scroll_is_decided_once() {
    const p = phone();
    twoFingers(p, [[[1, 150, 415], [2, 250, 415]], [[2, 380, 415]]]);
    assert.equal(p.t.zoom.scale, 1);
    p.down(3, 50, 300, 200);
    p.up(3, 50, 300, 210);
    p.move(1, 150, 460, 220);
    assert.deepEqual(p.time(230), [[4, 0, 1000]]);
    p.up(2, 380, 415, 240);
    const left = [...p.move(1, 10, 400, 250), ...p.time(400), ...p.up(1, 10, 400, 410)];
    assert.deepEqual(left, []);
    p.down(4, 100, 400, 500);
    assert.deepEqual(p.up(4, 100, 400, 510), [[2, 2500, 5000], [3, 2500, 5000]]);
  },

  // Row Z5: the zoom stays between 1 and 8, and the zoomed picture can be
  // pulled past its edges only so far: 40 percent of the view at twice
  // the size or more, less below that, nothing when not zoomed.
  the_zoom_has_limits_and_the_picture_stays_in_view() {
    const p = phone();
    twoFingers(p, [[[1, 190, 400], [2, 210, 400]], [[1, 0, 400], [2, 400, 400]]]);
    // At the limit too, what was under the fingers' middle stays there.
    assert.deepEqual(p.t.zoom, { scale: TOUCH.zoomMost, x: -1400, y: -787.5 });
    p.up(1, 0, 400, 300);
    p.up(2, 400, 400, 310);
    // Dragged far to one side by a pinch that also moves: the picture's
    // left and top edges stop 160 and 320 points into the view, which is
    // 40 percent of 400 and of 800; and the same at the other two edges.
    const far = [[[1, 111, 100]], [[1, 4111, 4100], [2, 4200, 4100]]];
    twoFingers(p, far, [100, 100], [200, 100]);
    assert.deepEqual(p.t.zoom, { scale: 8, x: 160, y: 320 - PLAIN.top });
    p.up(1, 0, 0, 450);
    p.up(2, 0, 0, 460);
    const back = [[[1, 111, 100]], [[1, -8889, -8900], [2, -8800, -8900]]];
    twoFingers(p, back, [100, 100], [200, 100]);
    assert.deepEqual(p.t.zoom, { scale: 8, x: 400 - 3200 - 160, y: 800 - 1800 - 320 - PLAIN.top });
    p.up(1, 0, 0, 470);
    p.up(2, 0, 0, 480);
    // At one and a half times the size there is half the room: 80 points
    // across; and down, where the picture is smaller than the view, 160
    // either side of the middle, which is at -56.25.
    p.t.zoom = { scale: 1.5, x: 999, y: 999 };
    p.time(490);
    assert.deepEqual(p.t.zoom, { scale: 1.5, x: 80, y: 103.75 });
    p.t.zoom = { scale: 1.5, x: -999, y: -999 };
    p.time(500);
    assert.deepEqual(p.t.zoom, { scale: 1.5, x: -280, y: -216.25 });
    // The room is whole at twice the size, and no more beyond: 160 across.
    for (const scale of [2, 3]) {
      p.t.zoom = { scale, x: 999, y: 0 };
      p.time(510 + scale);
      assert.equal(p.t.zoom.x, 160);
    }
    p.t.zoom = { scale: 1.5, x: 0, y: 0 };
    twoFingers(p, [[[1, 190, 400], [2, 210, 400]], [[1, 199, 400], [2, 201, 400]]]);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    p.t.zoom.scale = 3;
    resetZoom(p.t);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    // Not zoomed, the picture is left exactly where the page put it, even
    // where the page's own middle is half a point off.
    const q = phone({ ...PLAIN, top: 287 });
    q.time(0);
    assert.deepEqual(q.t.zoom, { scale: 1, x: 0, y: 0 });
    assert.equal(isZoomed(q.t), false);
    q.t.zoom.scale = 1.5;
    assert.equal(isZoomed(q.t), true);
  },

  // Row Z6: zoomed, a drag held near an edge slides the view that way at
  // 0.9 views a second, the pointer follows over the moving picture, and
  // the view stops at the picture's edge.
  a_drag_near_the_edge_slides_the_view() {
    const p = phone();
    p.t.zoom = { scale: 2, x: -200, y: -112.5 };
    p.down(1, 300, 400, 0);
    assert.deepEqual(p.time(0), [[1, 6250, 5000]]);
    // The edge is the outer 12 percent: beyond 352 of a view 400 wide.
    assert.deepEqual(p.move(1, 351, 400, 10), [[2, 6250, 5000]]);
    assert.deepEqual(p.time(16), [[1, 6888, 5000]]);
    assert.equal(p.t.zoom.x, -200);
    p.move(1, 390, 400, 20);
    assert.deepEqual(p.time(32), [[1, 7447, 5000]]);
    assert.equal(p.t.zoom.x, -205.76);
    assert.deepEqual(p.time(82), [[1, 7672, 5000]]);
    // A page that stalled a whole second slides one step of 50 ms, no more.
    p.time(1082);
    assert.equal(p.t.zoom.x, -241.76);
    for (let now = 1098; now < 3000; now += 16) p.time(now);
    assert.equal(p.t.zoom.x, -400);
    assert.deepEqual(p.time(3000), []);
    // Away from the edges nothing slides; at the left edge it slides back.
    p.move(1, 200, 400, 3010);
    p.time(3016);
    p.time(3032);
    assert.equal(p.t.zoom.x, -400);
    p.move(1, 5, 400, 3040);
    p.time(3048);
    assert.equal(p.t.zoom.x, -394.24);
    p.up(1, 5, 400, 3050);
    // Up and down too, on a picture zoomed taller than the view.
    p.t.zoom = { scale: 8, x: -1400, y: -1000 };
    p.down(2, 200, 400, 4000);
    p.time(4000);
    p.move(2, 200, 790, 4010);
    p.time(4016);
    assert.deepEqual(p.t.zoom, { scale: 8, x: -1400, y: -1011.52 });
    p.move(2, 200, 10, 4020);
    p.time(4032);
    p.time(4048);
    assert.deepEqual(p.t.zoom, { scale: 8, x: -1400, y: -988.48 });
  },

  // Row Z6 from the other side: a tap or a still finger near an edge is
  // not a drag and slides nothing, and not zoomed nothing slides at all.
  a_tap_near_the_edge_slides_nothing() {
    const p = phone();
    p.t.zoom = { scale: 2, x: -200, y: -112.5 };
    p.down(1, 390, 400, 0);
    for (let now = 0; now < 500; now += 16) p.time(now);
    assert.deepEqual(p.up(1, 392, 400, 500), [[3, 7400, 5000]]);
    assert.deepEqual(p.t.zoom, { scale: 2, x: -200, y: -112.5 });
    resetZoom(p.t);
    p.down(2, 200, 400, 1000);
    p.move(2, 395, 400, 1010);
    p.time(1016);
    p.time(1032);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
  },

  // Row Z1: a touch on the zoomed picture lands on the place it shows,
  // counted inside the picture's border, which grows with the zoom.
  a_touch_on_the_zoomed_picture_lands_where_it_shows() {
    const p = phone({ ...BOX, border: 2 });
    p.t.zoom = { scale: 2, x: -200, y: -112.5 };
    p.down(1, 200, 400, 0);
    assert.deepEqual(p.up(1, 2, 181, 10), [[2, 5000, 5000], [3, 2500, 45]]);
  },

  // A finger that lands beside the picture does nothing at all.
  a_finger_beside_the_picture_does_nothing() {
    const p = phone();
    const sent = [...p.down(1, 100, 100, 0), ...p.time(100), ...p.move(1, 100, 400, 110)];
    sent.push(...p.time(200), ...p.up(1, 100, 400, 210));
    assert.deepEqual(sent, []);
    p.down(2, 100, 400, 300);
    assert.deepEqual(p.up(2, 100, 400, 310), [[2, 2500, 5000], [3, 2500, 5000]]);
    // Below it, left of it and right of it are beside it too, and a
    // picture of no size has no inside at all.
    const narrow = phone({ ...PLAIN, left: 50, width: 300 });
    const none = phone({ ...PLAIN, height: 0 });
    const beside = [narrow.down(1, 200, 600, 0), narrow.up(1, 200, 600, 5)];
    beside.push(narrow.down(2, 20, 400, 10), narrow.up(2, 20, 400, 15));
    beside.push(narrow.down(3, 380, 400, 20), narrow.up(3, 380, 400, 25));
    beside.push(none.down(1, 100, 287.5, 0), none.up(1, 100, 287.5, 5));
    assert.deepEqual(beside.flat(), []);
  },

  // The page's whole script is the fingers' file and then the page's, as
  // one. They must make one script a browser will take: a name used in
  // both, or the fingers left out, is caught here and nowhere else.
  the_files_make_one_script() {
    assert.doesNotThrow(() => new vm.Script(fingers + read("page.js")));
    const uses = ["newTouch()", "touch(fingers,", "resetZoom(fingers)", "isZoomed(fingers)"];
    for (const one of uses) assert.ok(read("page.js").includes(one), one);
  },

  // Design 04, row V6: the part of the picture in view, and a tenth of
  // the view more each side, rounded outwards and kept inside the
  // picture; the whole of it when not zoomed.
  //   Zoomed twice with the picture's middle in the middle of the view,
  //   the picture shows 800 wide from -200: the view's 400 and 40 more
  //   each side are 240 to 760 of those 800, shares 2000 to 8000. Down, it
  //   is 450 high and all in view: the whole height.
  //   Zoomed 8 times at the top left corner, 440 of 3200 across is 1375,
  //   and 880 less the 287.5 the picture starts at, 592.5 of 1800 down,
  //   is 3291.7, rounded outwards to 3292.
  the_part_in_view_is_what_shows_and_a_little_more() {
    assert.deepEqual(inView({ scale: 1, x: 0, y: 0 }, PLAIN), [0, 0, 10000, 10000]);
    assert.deepEqual(inView({ scale: 2, x: -200, y: -112.5 }, PLAIN), [2000, 0, 8000, 10000]);
    assert.deepEqual(inView({ scale: 8, x: 0, y: 0 }, PLAIN), [0, 0, 1375, 3292]);
    // Slid almost out of view, there is still a part to ask for; and a
    // picture of no size is asked for whole.
    assert.deepEqual(inView({ scale: 8, x: 439, y: 0 }, PLAIN), [0, 0, 100, 3292]);
    assert.deepEqual(inView({ scale: 8, x: -3239, y: 0 }, PLAIN), [9900, 0, 10000, 3292]);
    const none = { ...PLAIN, left: -40, width: 0 };
    assert.deepEqual(inView({ scale: 2, x: 0, y: 0 }, none), [0, 0, 10000, 10000]);
    // The near edges are rounded down as the far ones are up. Zoomed three
    // times from the corner, with the picture pulled 100 left and up: the
    // view and its tenth more reach from 60 to 540 of 1200 across, shares
    // 500 to 4500; down from 20 to 980 of 675, less the 287.5 the picture
    // starts at, which is 0 (kept inside) to 10000.
    assert.deepEqual(inView({ scale: 3, x: -100, y: -100 }, PLAIN), [500, 0, 4500, 10000]);
    assert.deepEqual(inView({ scale: 3, x: -101, y: -100 }, PLAIN), [508, 0, 4509, 10000]);
  },

  // Design 04, row V6: the computer is asked for the part in view when
  // that has changed, once a drawn frame at most and not within 120 ms of
  // the last asking; what changed meanwhile is asked for then.
  the_part_in_view_is_asked_for_when_it_changes() {
    const p = phone();
    p.time(0);
    p.time(16);
    assert.deepEqual(p.asked, []);
    p.t.zoom = { scale: 2, x: -200, y: -112.5 };
    p.time(32);
    assert.deepEqual(p.asked, [[5, 2000, 0, 8000, 10000]]);
    p.time(48);
    p.t.zoom = { scale: 8, x: 0, y: 0 };
    p.time(64);
    p.time(151);
    assert.equal(p.asked.length, 1);
    p.time(152);
    assert.deepEqual(p.asked[1], [5, 0, 0, 1375, 3292]);
    resetZoom(p.t);
    p.time(300);
    assert.deepEqual(p.asked[2], [5, 0, 0, 10000, 10000]);
    p.time(500);
    assert.equal(p.asked.length, 3);
    // The 120 ms are counted from the last asking, whichever it was.
    p.t.zoom = { scale: 2, x: -200, y: -112.5 };
    p.time(419);
    assert.equal(p.asked.length, 3);
    p.time(420);
    assert.equal(p.asked.length, 4);
    // Only a drawn frame asks, never a finger moving; and the part asked
    // for is of the picture as it is put back in bounds, not as it was
    // pulled: zoomed twice and thrown far left, it stops 560 to the left,
    // its right edge 160 short of the view's, and the view and its tenth
    // more begin 520 into its 800: shares 6500 and on.
    p.t.zoom = { scale: 2, x: -300, y: -112.5 };
    p.down(1, 200, 400, 600);
    p.move(1, 200, 401, 610);
    assert.equal(p.asked.length, 4);
    p.t.zoom = { scale: 2, x: -5000, y: -112.5 };
    p.time(620);
    assert.deepEqual(p.asked[4], [5, 6500, 0, 10000, 10000]);
  },
};

// "--names" lists the cases, for the runner to check that it runs them all.
const asked = process.argv[2];
if (asked === "--names") {
  console.log(Object.keys(cases).join("\n"));
} else {
  assert.ok(Object.hasOwn(cases, asked), "no such case: " + asked);
  cases[asked]();
}
