"use strict";
// What the fingers mean (design 03, rows Z1 to Z6). Nothing here knows the
// page or the clock: places, times and the picture's box are handed in, and
// the messages to send are handed back. That is what lets this file be run
// and tested without a browser.
//
// An event is { kind, id, x, y, now, box, alone }: kind is "down", "move",
// "up", "cancel", "lost" (every finger at once) or "time"; x and y are in
// the view; alone says the finger is the only one on the glass; now is in
// milliseconds; box
// is the picture as laid out before any zoom: { viewWidth, viewHeight,
// left, top, width, height, border }.
// Waits in milliseconds, distances in points of the view. stepMost is the
// longest time one slide step may stand for, should the page have stalled;
// room is the share of the view that may be left empty past a zoomed
// picture's edge.
const TOUCH = {
  pressWait: 50,
  drag: 8,
  decide: 10,
  zoomMost: 8,
  zoomedFrom: 1.01,
  edge: 0.12,
  edgeSpeed: 0.9,
  room: 0.4,
  stepMost: 50,
};
const WHOLE = 10000;

function newTouch() {
  return {
    fingers: new Map(),
    mode: "idle", // idle, waiting, pressed, two, zoom, scroll, spent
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
  };
}

function resetZoom(t) {
  t.zoom = { scale: 1, x: 0, y: 0 };
}

function clamp(value, least, most) {
  return Math.min(most, Math.max(least, value));
}

// The picture itself, inside its border, as it shows with the zoom.
function shown(zoom, box) {
  return {
    left: box.left + zoom.x + box.border * zoom.scale,
    top: box.top + zoom.y + box.border * zoom.scale,
    width: (box.width - 2 * box.border) * zoom.scale,
    height: (box.height - 2 * box.border) * zoom.scale,
  };
}

// Row Z1: a place in the view as shares of the picture under it.
function place(kind, at, zoom, box) {
  const s = shown(zoom, box);
  const share = (part, whole) => Math.round(clamp(part / whole, 0, 1) * WHOLE);
  return [kind, share(at.x - s.left, s.width), share(at.y - s.top, s.height)];
}

// A picture of no size, as before the first one has come, has no inside.
function inside(at, zoom, box) {
  const s = shown(zoom, box);
  if (!(s.width > 0 && s.height > 0)) return false;
  return at.x >= s.left && at.x <= s.left + s.width && at.y >= s.top && at.y <= s.top + s.height;
}

// Row Z5: how far the zoomed picture may be shifted, along each side: [x
// least, x most, y least, y most]. Zoomed in, it may leave `room` of the
// view empty past each of its edges, so that its corners can be brought
// in from under a thumb; where it is smaller than the view it may stray as
// far from the middle. The room grows with the zoom and is whole at twice
// the size. Not zoomed, the picture sits exactly where the page laid it out.
function reach(zoom, box, room) {
  const along = (start, size, view) => {
    if (zoom.scale === 1) return [0, 0];
    const sized = size * zoom.scale;
    const free = room * view * Math.min(1, zoom.scale - 1);
    const middle = (view - sized) / 2 - start;
    if (sized <= view) return [middle - free, middle + free];
    return [view - sized - start - free, free - start];
  };
  const across = along(box.left, box.width, box.viewWidth);
  return [...across, ...along(box.top, box.height, box.viewHeight)];
}

function fit(zoom, box) {
  zoom.scale = clamp(zoom.scale, 1, TOUCH.zoomMost);
  const [left, right, up, down] = reach(zoom, box, TOUCH.room);
  // Adding 0 keeps a "minus nothing" from being told apart from nothing.
  zoom.x = clamp(zoom.x, left, right) + 0;
  zoom.y = clamp(zoom.y, up, down) + 0;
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
  if (t.mode === "idle" && t.fingers.size === 1 && inside(at, t.zoom, e.box)) {
    t.mode = "waiting";
    t.first = e.id;
    t.start = { x: e.x, y: e.y };
    t.pressAt = e.now + TOUCH.pressWait;
    t.dragging = false;
    t.moveTo = at; // the finger's own place, so the newest is what is sent
  } else if (t.mode === "idle") {
    t.mode = "spent";
  } else if ((t.mode === "waiting" || t.mode === "pressed") && t.fingers.size === 2) {
    // Row Z3: two fingers never click. The pointer is still put under the
    // first finger, for that is where a scroll will land.
    if (t.mode === "pressed") release(t, t.fingers.get(t.first), e, out);
    else out.push(place(1, t.fingers.get(t.first), t.zoom, e.box));
    t.moveTo = null;
    t.mode = "two";
    t.pair = [t.first, e.id];
    t.began = measure(t);
    t.last = t.began;
  }
}

function move(t, e, out) {
  const at = t.fingers.get(e.id);
  if (!at) return;
  at.x = e.x;
  at.y = e.y;
  // Two fingers are measured once a frame, in time(), when both have
  // moved; one at a time, any scroll would look like a pinch.
  if (e.id !== t.first || TWO.includes(t.mode)) return;
  const far = Math.hypot(e.x - t.start.x, e.y - t.start.y) >= TOUCH.drag;
  // Row Z2: the button goes down where the finger landed, then follows.
  if (t.mode === "waiting" && far) press(t, e, out);
  if (t.mode !== "pressed") return;
  t.dragging = t.dragging || far;
  t.moveTo = at;
}

// Row Z4: zoom or scroll, decided once. What the fingers moved before it
// was decided is not made up for, so nothing jumps.
function two(t, e) {
  const now = measure(t);
  if (t.mode === "two") {
    const moved = Math.hypot(now.middle.x - t.began.middle.x, now.middle.y - t.began.middle.y);
    if (Math.abs(now.apart - t.began.apart) >= TOUCH.decide) t.mode = "zoom";
    else if (moved >= TOUCH.decide) t.mode = "scroll";
  } else if (t.mode === "zoom") {
    zoomBy(t.zoom, t.last, now, e.box);
  } else {
    const s = shown(t.zoom, e.box);
    t.owed.x += ((now.middle.x - t.last.middle.x) / s.width) * WHOLE;
    t.owed.y += ((now.middle.y - t.last.middle.y) / s.height) * WHOLE;
  }
  if (t.mode !== "two") t.last = now;
}

// What was under the fingers' middle stays under it.
function zoomBy(zoom, from, to, box) {
  const scale = clamp((zoom.scale * to.apart) / from.apart, 1, TOUCH.zoomMost);
  const by = scale / zoom.scale;
  zoom.x = to.middle.x - box.left - (from.middle.x - box.left - zoom.x) * by;
  zoom.y = to.middle.y - box.top - (from.middle.y - box.top - zoom.y) * by;
  zoom.scale = scale;
}

function up(t, e, out) {
  const at = t.fingers.get(e.id);
  if (!at) return;
  // A lifting finger says where it lifted; one taken away does not, and
  // is let go where it was last seen.
  if (e.kind === "up") Object.assign(at, { x: e.x, y: e.y });
  const paired = TWO.includes(t.mode) && t.pair.includes(e.id);
  if (paired) two(t, e);
  t.fingers.delete(e.id);
  // A further finger that came and went during a zoom or a scroll.
  if (TWO.includes(t.mode) && !paired) return;
  if (e.id === t.first && t.mode === "waiting") {
    t.moveTo = null;
    if (e.kind === "up") {
      press(t, e, out);
      release(t, at, e, out);
    }
  } else if (e.id === t.first && t.mode === "pressed") {
    release(t, at, e, out);
  } else if (t.mode === "scroll") {
    owedScroll(t, out);
  }
  t.mode = t.fingers.size === 0 ? "idle" : "spent";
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
  // Not zoomed, nothing slides either: fit() then holds the picture still.
  if (t.mode !== "pressed" || !t.dragging) return;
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

// Whether the picture is zoomed enough to offer the way back.
function isZoomed(t) {
  return t.zoom.scale > TOUCH.zoomedFrom;
}

// Takes one event; gives the messages to send, each [kind, a, b].
function touch(t, e) {
  const out = [];
  if (e.kind === "down") down(t, e, out);
  else if (e.kind === "move") move(t, e, out);
  else if (e.kind === "up" || e.kind === "cancel") up(t, e, out);
  else if (e.kind === "lost") lost(t, e, out);
  else if (e.kind === "time") time(t, e, out);
  fit(t.zoom, e.box);
  return out;
}

if (typeof module === "object") module.exports = { TOUCH, newTouch, resetZoom, isZoomed, touch };
