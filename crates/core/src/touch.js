"use strict";
// What the fingers mean (design 03, rows Z1 to Z6). Nothing here knows the
// page or the clock: places, times and the picture's box are handed in, and
// the messages to send are handed back. That is what lets this file be run
// and tested without a browser.
//
// An event is { kind, id, x, y, now, box, alone }: kind is "down", "move",
// "up", "cancel", "lost" (every finger at once) or "time"; x and y are in
// the view; alone says the finger is the only one on the glass; now is in
// milliseconds; box is the picture's, as view.js describes it.

function newTouch() {
  return {
    fingers: new Map(),
    // idle, beside, waiting, pressed, two, zoom, scroll, moving, spent
    mode: "idle",
    first: null, // the finger that moves the pointer
    start: null, // where it landed
    dragging: false, // whether it has gone far enough to be a drag
    pressAt: 0,
    pair: null, // the two fingers of a zoom or a scroll
    began: null,
    last: null,
    moveTo: null, // the newest place not yet sent
    owed: { x: 0, y: 0 }, // scroll not yet sent, in shares
    seenAt: null,
    zoom: { scale: 1, x: 0, y: 0 },
    viewing: false, // the mode for zooming and moving, not the pointer
    peak: 0, // the most this pinch has had the picture zoomed
    asked: [0, 0, WHOLE, WHOLE], // the part of the screen last asked for
    askedAt: -Infinity,
  };
}

function resetZoom(t) {
  t.zoom = { scale: 1, x: 0, y: 0 };
}
function measure(t) {
  const [a, b] = t.pair.map((id) => t.fingers.get(id));
  return {
    middle: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 },
    apart: Math.max(1, Math.hypot(a.x - b.x, a.y - b.y)),
  };
}

function press(t, e, out) {
  out.push(place(2, t.start, t.zoom, e.box));
  t.moveTo = null;
  t.mode = "pressed";
}

function release(t, at, e, out) {
  out.push(place(3, at, t.zoom, e.box));
  t.moveTo = null;
}

const TWO = ["two", "zoom", "scroll"];

function down(t, e, out) {
  // A finger alone on the glass while others are still held here means
  // their lifting was never told: they are let go first.
  if (e.alone && t.fingers.size > 0) lost(t, e, out);
  const at = { x: e.x, y: e.y };
  t.fingers.set(e.id, at);
  if (t.viewing) return downViewing(t, e);
  if (t.mode === "idle" && t.fingers.size === 1 && inside(at, t.zoom, e.box)) {
    t.mode = "waiting";
    t.first = e.id;
    t.start = { x: e.x, y: e.y };
    t.pressAt = e.now + TOUCH.pressWait;
    t.dragging = false;
    t.moveTo = at; // the finger's own place, so the newest is what is sent
  } else if (t.mode === "idle") {
    // Beside the picture a finger moves and clicks nothing, but a second
    // one can still join it to zoom or to scroll.
    t.mode = "beside";
    t.first = e.id;
  } else if (["waiting", "pressed", "beside"].includes(t.mode) && t.fingers.size === 2) {
    // Row Z3: two fingers never click. The pointer is still put under a
    // first finger on the picture, for that is where a scroll will land.
    if (t.mode === "pressed") release(t, t.fingers.get(t.first), e, out);
    if (t.mode === "waiting") out.push(place(1, t.fingers.get(t.first), t.zoom, e.box));
    if (t.mode === "beside" && inside(e, t.zoom, e.box)) out.push(place(1, e, t.zoom, e.box));
    t.moveTo = null;
    t.mode = "two";
    t.pair = [t.first, e.id];
    t.began = measure(t);
    t.last = t.began;
  }
}

// Rows M1 and M2: in the mode for zooming and moving, the first finger
// moves the picture and a second makes it a zoom at once. Nothing is sent.
function downViewing(t, e) {
  if (t.mode === "idle") {
    t.mode = "moving";
    t.first = e.id;
  } else if (t.mode === "moving" && t.fingers.size === 2) {
    t.mode = "zoom";
    t.pair = [t.first, e.id];
    t.last = measure(t);
  }
}

// Row M2: when a finger lifts, one that is left goes on moving the
// picture, and two that are left go on zooming it.
function stillViewing(t) {
  const left = [...t.fingers.keys()];
  if (left.length === 0 || left.length > 2) return;
  t.first = left[0];
  t.mode = left.length === 1 ? "moving" : "zoom";
  if (left.length === 2) {
    t.pair = left;
    t.last = measure(t);
  }
}

function move(t, e, out) {
  const at = t.fingers.get(e.id);
  if (!at) return;
  if (t.mode === "moving" && e.id === t.first) {
    t.zoom.x += e.x - at.x;
    t.zoom.y += e.y - at.y;
  }
  at.x = e.x;
  at.y = e.y;
  if (t.viewing) return;
  // Two fingers are measured once a frame, in time(), when both have
  // moved; one at a time, any scroll would look like a pinch.
  if (e.id !== t.first || !["waiting", "pressed"].includes(t.mode)) return;
  const far = Math.hypot(e.x - t.start.x, e.y - t.start.y) >= TOUCH.drag;
  // Row Z2: the button goes down where the finger landed, then follows.
  if (t.mode === "waiting" && far) press(t, e, out);
  if (t.mode !== "pressed") return;
  // A finger that only rolls a little where it lies is a tap, not a
  // drag: the pointer stays where the button went down.
  t.dragging = t.dragging || far;
  if (t.dragging) t.moveTo = at;
}

// Row Z4: zoom or scroll, decided once. What the fingers moved before it
// was decided is not made up for, so nothing jumps.
function two(t, e) {
  const now = measure(t);
  if (t.mode === "two") {
    // Whichever the fingers have done more of: a quick flick may pass
    // both marks within one frame.
    const moved = Math.hypot(now.middle.x - t.began.middle.x, now.middle.y - t.began.middle.y);
    const spread = Math.abs(now.apart - t.began.apart);
    if (spread >= TOUCH.decide && spread >= moved) t.mode = "zoom";
    else if (moved >= TOUCH.decide) t.mode = "scroll";
  } else if (t.mode === "zoom") {
    // Row M5: pinched all the way out from a real zoom, the picture goes
    // back to its place and stays there while it is not zoomed again.
    // Fingers that only waver at the whole size send it nowhere.
    t.peak = Math.max(t.peak, t.zoom.scale);
    zoomBy(t.zoom, t.last, now, e.box);
    if (t.peak > TOUCH.homeFrom && t.zoom.scale === 1) Object.assign(t.zoom, { x: 0, y: 0 });
  } else {
    // A picture of no size, as when it is hidden, has no shares to count.
    const s = shown(t.zoom, e.box);
    const sized = s.width > 0 && s.height > 0;
    if (sized) t.owed.x += ((now.middle.x - t.last.middle.x) / s.width) * WHOLE;
    if (sized) t.owed.y += ((now.middle.y - t.last.middle.y) / s.height) * WHOLE;
  }
  if (t.mode !== "two") t.last = now;
}

// Where the button is let up: where the finger lifted if it dragged, and
// where it went down if it only rolled a little, as a tapping finger does.
function lifted(t, at) {
  const far = Math.hypot(at.x - t.start.x, at.y - t.start.y) >= TOUCH.drag;
  return t.dragging || far ? at : t.start;
}

function up(t, e, out) {
  const at = t.fingers.get(e.id);
  if (!at) return;
  // A lifting finger says where it lifted; one taken away does not, and
  // is let go where it was last seen.
  if (e.kind === "up") Object.assign(at, { x: e.x, y: e.y });
  const paired = TWO.includes(t.mode) && t.pair.includes(e.id);
  if (paired) two(t, e);
  t.peak = 0;
  t.fingers.delete(e.id);
  // A further finger that came and went during a zoom or a scroll.
  if (TWO.includes(t.mode) && !paired) return;
  if (e.id === t.first && t.mode === "waiting") {
    t.moveTo = null;
    if (e.kind === "up") {
      press(t, e, out);
      release(t, lifted(t, at), e, out);
    }
  } else if (e.id === t.first && t.mode === "pressed") {
    release(t, lifted(t, at), e, out);
  } else if (t.mode === "scroll") {
    owedScroll(t, out);
  }
  t.mode = t.fingers.size === 0 ? "idle" : "spent";
  if (t.viewing) stillViewing(t);
  if (t.mode === "idle") {
    t.first = null;
    t.pair = null;
    t.owed = { x: 0, y: 0 };
  }
}

// Every finger is let go: the page was put away, or liftings went untold.
function lost(t, e, out) {
  for (const [id, at] of [...t.fingers]) {
    up(t, { kind: "cancel", id, x: at.x, y: at.y, now: e.now, box: e.box }, out);
  }
}

// Whole shares only are sent; the rest is kept for the next time.
function owedScroll(t, out) {
  const x = clamp(Math.trunc(t.owed.x), -WHOLE, WHOLE);
  const y = clamp(Math.trunc(t.owed.y), -WHOLE, WHOLE);
  if (x === 0 && y === 0) return;
  t.owed = { x: t.owed.x - x, y: t.owed.y - y };
  out.push([4, x, y]);
}

// Row Z6: while a drag is held near an edge, the view slides that way
// under the finger. Only a drag: a tap near an edge must stay a tap.
function slide(t, e) {
  const passed = t.seenAt === null ? 0 : Math.min(TOUCH.stepMost, e.now - t.seenAt);
  const at = t.fingers.get(t.first);
  // A picture neither zoomed nor moved stays where the page put it.
  if (t.mode !== "pressed" || !t.dragging || !isZoomed(t)) return;
  const pull = (where, view) => {
    const step = (TOUCH.edgeSpeed * view * passed) / 1000;
    if (where < TOUCH.edge * view) return step;
    return where > (1 - TOUCH.edge) * view ? -step : 0;
  };
  // The view slides as far as the picture's own edge and no further: the
  // empty room past it is for the fingers to pull into view, not this.
  const [left, right, up, down] = reach(t.zoom, e.box, 0);
  const slid = (was, by, least, most) => {
    if (by > 0) return Math.min(was + by, Math.max(was, most));
    return by < 0 ? Math.max(was + by, Math.min(was, least)) : was;
  };
  const before = { x: t.zoom.x, y: t.zoom.y };
  t.zoom.x = slid(before.x, pull(at.x, e.box.viewWidth), left, right);
  t.zoom.y = slid(before.y, pull(at.y, e.box.viewHeight), up, down);
  if (t.zoom.x !== before.x || t.zoom.y !== before.y) t.moveTo = at;
}

// Once per drawn picture of the page: what waited is sent, at most one move
// and one scroll, so the computer is never sent more than it will take.
function time(t, e, out) {
  if (t.mode === "waiting" && e.now >= t.pressAt) press(t, e, out);
  if (TWO.includes(t.mode)) two(t, e);
  slide(t, e);
  if (t.moveTo) out.push(place(1, t.moveTo, t.zoom, e.box));
  t.moveTo = null;
  if (t.mode === "scroll") owedScroll(t, out);
  t.seenAt = e.now;
}

// Row V6: the computer is asked for the part of the screen in view, when
// that has changed, and not too often.
function ask(t, e, out) {
  const part = inView(t.zoom, e.box);
  if (String(part) === String(t.asked) || e.now - t.askedAt < TOUCH.askEvery) return;
  t.asked = part;
  t.askedAt = e.now;
  out.push([5, ...part]);
}

// Whether the picture is zoomed or moved enough to offer the way back.
function isZoomed(t) {
  const moved = Math.max(Math.abs(t.zoom.x), Math.abs(t.zoom.y)) > TOUCH.movedFrom;
  return t.zoom.scale > TOUCH.zoomedFrom || moved;
}

// Row M3: switches between using the pointer and zooming and moving. Every
// finger is let go first, so none carries over from one meaning to the
// other; gives the messages that takes, as `touch` does.
function setViewing(t, viewing, e) {
  const out = [];
  lost(t, e, out);
  t.viewing = viewing;
  return out;
}

// Takes one event; gives the messages to send, each a kind and its numbers.
function touch(t, e) {
  const out = [];
  if (e.kind === "down") down(t, e, out);
  else if (e.kind === "move") move(t, e, out);
  else if (e.kind === "up" || e.kind === "cancel") up(t, e, out);
  else if (e.kind === "lost") lost(t, e, out);
  else if (e.kind === "time") time(t, e, out);
  fit(t.zoom, e.box);
  if (e.kind === "time") ask(t, e, out);
  return out;
}
