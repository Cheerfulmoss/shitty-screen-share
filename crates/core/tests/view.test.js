"use strict";
// Tests of where the picture may be and what part of it shows (designs 03,
// 04 and 06). Run by touch_js.rs, one case at a time.
const assert = require("node:assert/strict");
const {
  TOUCH,
  resetZoom,
  isZoomed,
  setViewing,
  inView,
  PLAIN,
  phone,
  twoFingers,
  run,
} = require("./common/fingers.js");

const cases = {
  // Rows Z5 and M4: the zoom stays between 1 and 8, and the picture can
  // be moved until half the view is empty past any of its edges, at any
  // zoom, and no further.
  the_zoom_has_limits_and_the_picture_stays_in_view() {
    const p = phone();
    twoFingers(p, [[[1, 190, 400], [2, 210, 400]], [[1, 0, 400], [2, 400, 400]]]);
    // At the limit too, what was under the fingers' middle stays there.
    assert.deepEqual(p.t.zoom, { scale: TOUCH.zoomMost, x: -1400, y: -787.5 });
    p.up(1, 0, 400, 300);
    p.up(2, 400, 400, 310);
    // Dragged far to one side by a pinch that also moves: the picture's
    // left and top edges stop 200 and 400 points into the view, which is
    // half of 400 and of 800; and the same at the other two edges.
    const far = [[[1, 111, 100]], [[1, 4111, 4100], [2, 4200, 4100]]];
    twoFingers(p, far, [100, 100], [200, 100]);
    assert.deepEqual(p.t.zoom, { scale: 8, x: 200, y: 400 - PLAIN.top });
    p.up(1, 0, 0, 450);
    p.up(2, 0, 0, 460);
    const back = [[[1, 111, 100]], [[1, -8889, -8900], [2, -8800, -8900]]];
    twoFingers(p, back, [100, 100], [200, 100]);
    assert.deepEqual(p.t.zoom, { scale: 8, x: 400 - 3200 - 200, y: 800 - 1800 - 400 - PLAIN.top });
    p.up(1, 0, 0, 470);
    p.up(2, 0, 0, 480);
    // The room is the same at every zoom: 200 across. Down, where the
    // picture at one and a half times is smaller than the view, it may
    // stray 400 either side of the middle, which is at -56.25.
    p.t.zoom = { scale: 1.5, x: 999, y: 999 };
    p.time(490);
    assert.deepEqual(p.t.zoom, { scale: 1.5, x: 200, y: 343.75 });
    p.t.zoom = { scale: 1.5, x: -999, y: -999 };
    p.time(500);
    assert.deepEqual(p.t.zoom, { scale: 1.5, x: -400, y: -456.25 });
    for (const scale of [1, 2, 3]) {
      p.t.zoom = { scale, x: 999, y: 0 };
      p.time(510 + scale);
      assert.equal(p.t.zoom.x, 200);
    }
    // Pinched all the way out, the picture is back where it belongs, even
    // if the fingers' middle was off to one side.
    p.t.zoom = { scale: 1.5, x: 150, y: 20 };
    const out = [
      [[1, 195, 400], [2, 205, 400]],
      [[1, 239, 400], [2, 241, 400]],
      [[1, 279, 400], [2, 280, 400]],
    ];
    twoFingers(p, out, [190, 400], [210, 400]);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    p.t.zoom.scale = 3;
    resetZoom(p.t);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    // Not zoomed and not moved, the picture is left exactly where the
    // page put it, even where the page's own middle is half a point off;
    // and the way back is offered once it is zoomed or moved.
    const q = phone({ ...PLAIN, top: 287 });
    q.time(0);
    assert.deepEqual(q.t.zoom, { scale: 1, x: 0, y: 0 });
    assert.equal(isZoomed(q.t), false);
    q.t.zoom.scale = 1.5;
    assert.equal(isZoomed(q.t), true);
    q.t.zoom = { scale: 1, x: 0, y: -30 };
    assert.equal(isZoomed(q.t), true);
  },

  // Design 06, rows M1 and M2: in the mode for zooming and moving, one
  // finger moves the picture by as much as it moves, at any zoom, and two
  // zoom it from the moment the second lands; when one lifts, the other
  // goes on moving it. Nothing is sent to the pointer: no move, no press,
  // no release, no scroll, however long a finger stays.
  in_the_mode_for_moving_fingers_move_the_picture_and_send_nothing() {
    const p = phone();
    const sent = setViewing(p.t, true, { now: 0, box: PLAIN });
    sent.push(...p.down(1, 100, 400, 0), ...p.time(100), ...p.move(1, 130, 410, 110));
    assert.deepEqual(p.t.zoom, { scale: 1, x: 30, y: 10 });
    sent.push(...p.move(1, 120, 400, 120), ...p.time(130));
    assert.deepEqual(p.t.zoom, { scale: 1, x: 20, y: 0 });
    // A second finger: a zoom at once, with nothing to decide, and the
    // picture stays where it was moved to until the fingers move. From
    // 100 apart to 225 is 3.375 times the size, about their middle at 170,
    // which was 150 into the picture.
    sent.push(...p.down(2, 220, 400, 140), ...p.time(150));
    assert.deepEqual(p.t.zoom, { scale: 1, x: 20, y: 0 });
    sent.push(...p.move(1, 57.5, 400, 160), ...p.move(2, 282.5, 400, 161), ...p.time(170));
    assert.deepEqual(p.t.zoom, { scale: 3.375, x: 170 - 150 * 3.375, y: -267.1875 });
    // One lifts; the other moves the picture on.
    sent.push(...p.up(1, 57.5, 400, 180), ...p.move(2, 292.5, 395, 190), ...p.time(200));
    assert.deepEqual(p.t.zoom, { scale: 3.375, x: -326.25, y: -272.1875 });
    sent.push(...p.up(2, 292.5, 395, 210), ...p.time(300));
    assert.deepEqual(sent, []);
    assert.deepEqual(p.asked.map(([kind]) => kind), [5, 5]);
    // A finger landing beside the picture moves it all the same.
    p.down(3, 5, 5, 400);
    p.move(3, 5, 25, 410);
    assert.equal(p.t.zoom.y, -252.1875);
    // Of three fingers, the two that stay go on zooming, whichever they
    // are: brought close together they are back past the whole size, and
    // the picture is back in its place.
    p.down(4, 105, 25, 420);
    p.down(5, 300, 300, 430);
    sent.push(...p.up(3, 5, 25, 440), ...p.move(5, 106, 26, 450), ...p.time(460));
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    assert.deepEqual(sent, []);
  },

  // Row M3: switching the mode lets every finger go first. A button the
  // pointer held is let up; a finger that was down when the mode changed
  // means nothing in the new one until it has lifted; and back with the
  // pointer, a tap is a tap again.
  switching_the_mode_lets_every_finger_go() {
    const p = phone();
    p.down(1, 100, 400, 0);
    assert.deepEqual(p.time(60), [[2, 2500, 5000]]);
    assert.deepEqual(setViewing(p.t, true, { now: 70, box: PLAIN }), [[3, 2500, 5000]]);
    assert.deepEqual([...p.move(1, 200, 400, 80), ...p.up(1, 200, 400, 90)], []);
    assert.deepEqual(p.t.zoom, { scale: 1, x: 0, y: 0 });
    p.down(2, 100, 400, 100);
    p.move(2, 150, 400, 110);
    assert.equal(p.t.zoom.x, 50);
    // Moved but not zoomed, two fingers that close a little as they go do
    // not send the picture home: only a pinch out from a zoom does.
    p.down(7, 250, 400, 111);
    p.move(2, 151, 400, 112);
    p.time(113);
    assert.equal(p.t.zoom.x, 50.5);
    p.up(7, 250, 400, 114);
    p.move(2, 150.5, 400, 115);
    assert.deepEqual(setViewing(p.t, false, { now: 120, box: PLAIN }), []);
    assert.deepEqual([...p.move(2, 300, 400, 130), ...p.up(2, 300, 400, 140)], []);
    assert.equal(p.t.zoom.x, 50);
    // The picture is 50 to the right now, so a tap at 150 is its quarter.
    p.down(3, 150, 400, 200);
    assert.deepEqual(p.up(3, 150, 400, 210), [[2, 2500, 5000], [3, 2500, 5000]]);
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
    // pulled: zoomed twice and thrown far left, it stops 600 to the left,
    // its right edge at the middle of the view, and the view and its
    // tenth more begin 560 into its 800: shares 7000 and on.
    p.t.zoom = { scale: 2, x: -300, y: -112.5 };
    p.down(1, 200, 400, 600);
    p.move(1, 200, 401, 610);
    assert.equal(p.asked.length, 4);
    p.t.zoom = { scale: 2, x: -5000, y: -112.5 };
    p.time(620);
    assert.deepEqual(p.asked[4], [5, 7000, 0, 10000, 10000]);
  },
};

run(cases);
