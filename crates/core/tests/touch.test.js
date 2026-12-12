"use strict";
// Tests of the phone's fingers (design 03). Run by touch_js.rs, one case at
// a time: node touch.test.js <case>.
const assert = require("node:assert/strict");
const { TOUCH, newTouch, resetZoom, touch } = require("../src/touch.js");

// A phone held upright: a view of 400 by 800 with a 16:9 picture across
// its middle, so x 100 is a quarter across and y 400 is half way down it.
const BOX = { viewWidth: 400, viewHeight: 800, left: 0, top: 287.5, width: 400, height: 225 };
const PLAIN = { ...BOX, border: 0 };

function phone(box = PLAIN) {
  const t = newTouch();
  const did = (kind, id, x, y, now) => touch(t, { kind, id, x, y, now, box });
  return {
    t,
    down: (id, x, y, now) => did("down", id, x, y, now),
    move: (id, x, y, now) => did("move", id, x, y, now),
    up: (id, x, y, now) => did("up", id, x, y, now),
    cancel: (id, x, y, now) => did("cancel", id, x, y, now),
    time: (now) => did("time", undefined, undefined, undefined, now),
  };
}

// Everything sent while two fingers land, move as told and lift.
function twoFingers(p, moves) {
  const sent = [...p.down(1, 150, 400, 0), ...p.down(2, 250, 400, 10)];
  let now = 20;
  for (const [id, x, y] of moves) {
    sent.push(...p.move(id, x, y, now), ...p.time(now + 1));
    now += 16;
  }
  return sent;
}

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
    assert.deepEqual(p.cancel(1, 108, 400, 20), [[3, 2700, 5000]]);
  },

  // Row Z3: a second finger before the button is down means no click, not
  // then and not when the fingers lift, however long they stay.
  a_second_finger_before_the_press_never_clicks() {
    const p = phone();
    const sent = twoFingers(p, [[1, 150, 445], [2, 250, 445], [1, 100, 445]]);
    sent.push(...p.time(500), ...p.up(1, 100, 445, 510), ...p.time(600));
    sent.push(...p.move(2, 300, 300, 610), ...p.up(2, 300, 300, 620), ...p.time(700));
    assert.deepEqual(sent.filter(([kind]) => kind === 2 || kind === 3), []);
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
  // middle stays under it. Nothing is sent to the computer.
  a_pinch_zooms_about_the_middle_of_the_fingers() {
    const p = phone();
    const sent = twoFingers(p, [[1, 100, 400], [2, 300, 400]]);
    assert.deepEqual(sent, []);
    assert.deepEqual(p.t.zoom, { scale: 2, x: -200, y: -112.5 });
    p.up(1, 100, 400, 200);
    p.up(2, 300, 400, 210);
    // The middle of the picture is still under the middle of the view,
    // and the left edge of the view now shows a quarter of the way in.
    p.down(3, 200, 400, 300);
    assert.deepEqual(p.up(3, 0, 400, 310), [[2, 5000, 5000], [3, 2500, 5000]]);
  },

  // Rows Z4 and S1: fingers moving together scroll: their movement as
  // shares of the picture, whole shares only, the rest kept for later.
  a_two_finger_drag_scrolls() {
    const p = phone();
    assert.deepEqual(twoFingers(p, [[1, 150, 445]]), [[4, 0, 1000]]);
    p.move(2, 250, 445, 60);
    p.move(1, 150, 445.5, 61);
    assert.deepEqual(p.time(70), [[4, 0, 1011]]);
    p.move(1, 150, 446, 71);
    assert.deepEqual(p.time(80), [[4, 0, 11]]);
    p.move(1, 114, 446, 81);
    p.move(2, 214, 445, 82);
    assert.deepEqual(p.up(1, 114, 446, 90), [[4, -900, 0]]);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
  },

  // Row Z4: decided once. Fingers that began scrolling do not zoom when
  // they then move apart; a finger left behind does nothing; a further
  // finger coming and going does not end the scroll.
  zoom_or_scroll_is_decided_once() {
    const p = phone();
    twoFingers(p, [[1, 150, 445], [2, 250, 445], [2, 380, 445]]);
    assert.equal(p.t.zoom.scale, 1);
    p.down(3, 50, 300, 200);
    p.up(3, 50, 300, 210);
    p.move(1, 150, 490, 220);
    assert.deepEqual(p.time(230), [[4, 0, 1000]]);
    p.up(2, 380, 445, 240);
    const left = [...p.move(1, 10, 400, 250), ...p.time(400), ...p.up(1, 10, 400, 410)];
    assert.deepEqual(left, []);
    p.down(4, 100, 400, 500);
    assert.deepEqual(p.up(4, 100, 400, 510), [[2, 2500, 5000], [3, 2500, 5000]]);
  },

  // Row Z5: the zoom stays between 1 and 8 and the picture never leaves
  // the view.
  the_zoom_has_limits_and_the_picture_stays_in_view() {
    const p = phone();
    twoFingers(p, [[1, 0, 400], [2, 400, 400], [1, 0, 0], [2, 400, 800]]);
    assert.equal(p.t.zoom.scale, TOUCH.zoomMost);
    p.up(1, 0, 0, 300);
    p.up(2, 400, 800, 310);
    // Dragged far to one side by a pinch that also moves: the picture's
    // edges stop at the view's edges.
    p.down(1, 100, 100, 400);
    p.down(2, 200, 100, 410);
    p.move(1, 111, 100, 420);
    p.move(1, 4111, 4100, 430);
    assert.equal(p.t.zoom.x, 0);
    assert.equal(p.t.zoom.y, -PLAIN.top);
    p.up(1, 0, 0, 450);
    p.up(2, 0, 0, 460);
    twoFingers(p, [[1, 199, 400], [2, 201, 400]]);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    p.t.zoom.scale = 3;
    resetZoom(p.t);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    // Not zoomed, the picture is left exactly where the page put it, even
    // where the page's own middle is half a point off.
    const q = phone({ ...PLAIN, top: 287 });
    q.time(0);
    assert.deepEqual(q.t.zoom, { scale: 1, x: 0, y: 0 });
  },

  // Row Z6: zoomed, a finger near an edge slides the view that way at 0.9
  // views a second, the pointer follows over the moving picture, and the
  // view stops at the picture's edge.
  a_finger_near_the_edge_slides_the_view() {
    const p = phone();
    p.t.zoom = { scale: 2, x: -200, y: -112.5 };
    p.down(1, 390, 400, 0);
    assert.deepEqual(p.time(0), [[1, 7375, 5000]]);
    assert.deepEqual(p.time(16), [[1, 7447, 5000]]);
    assert.equal(p.t.zoom.x, -205.76);
    assert.deepEqual(p.time(66), [[2, 7447, 5000], [1, 7672, 5000]]);
    for (let now = 82; now < 2000; now += 16) p.time(now);
    assert.equal(p.t.zoom.x, -400);
    assert.deepEqual(p.time(2000), []);
    // Away from the edges nothing slides, and not zoomed nothing slides.
    p.move(1, 200, 400, 2010);
    p.time(2020);
    p.time(2036);
    assert.equal(p.t.zoom.x, -400);
    p.up(1, 200, 400, 2040);
    resetZoom(p.t);
    p.down(2, 5, 400, 3000);
    p.time(3016);
    p.time(3032);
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
  },
};

const run = cases[process.argv[2]];
assert.ok(run, "no such case: " + process.argv[2]);
run();
