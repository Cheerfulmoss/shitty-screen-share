"use strict";
// What the fingers mean (design 03, rows Z1 to Z6). Nothing here knows the
// page or the clock: places, times and the picture's box are handed in, and
// the messages to send are handed back. That is what lets this file be run
// and tested without a browser.
//
// An event is { kind, id, x, y, now, box }: kind is "down", "move", "up",
// "cancel" or "time"; x and y are in the view; now is in milliseconds; box
// is the picture as laid out before any zoom: { viewWidth, viewHeight,
// left, top, width, height, border }.
const TOUCH = { pressWait: 50, drag: 8, decide: 10, zoomMost: 8, edge: 0.12, edgeSpeed: 0.9 };
const WHOLE = 10000;

function newTouch() {
  return {
    fingers: new Map(),
    mode: "idle", // idle, waiting, pressed, two, zoom, scroll, spent
    first: null, // the finger that moves the pointer
    start: null, // where it landed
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

function inside(at, zoom, box) {
  const s = shown(zoom, box);
  return at.x >= s.left && at.x <= s.left + s.width && at.y >= s.top && at.y <= s.top + s.height;
}

// Row Z5: zoomed in, the picture covers the view; where it is smaller than
// the view it sits in the middle; not zoomed, it sits exactly where the
// page laid it out.
function fit(zoom, box) {
  zoom.scale = clamp(zoom.scale, 1, TOUCH.zoomMost);
  const along = (shift, start, size, view) => {
    if (zoom.scale === 1) return 0;
    const sized = size * zoom.scale;
    if (sized <= view) return (view - sized) / 2 - start;
    // Adding 0 keeps a "minus nothing" from being told apart from nothing.
    return clamp(shift, view - sized - start, -start) + 0;
  };
  zoom.x = along(zoom.x, box.left, box.width, box.viewWidth);
  zoom.y = along(zoom.y, box.top, box.height, box.viewHeight);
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

function down(t, e, out) {
  const at = { x: e.x, y: e.y };
  t.fingers.set(e.id, at);
  if (t.mode === "idle" && t.fingers.size === 1 && inside(at, t.zoom, e.box)) {
    t.mode = "waiting";
    t.first = e.id;
    t.start = { x: e.x, y: e.y };
    t.pressAt = e.now + TOUCH.pressWait;
    t.moveTo = at;
  } else if (t.mode === "idle") {
    t.mode = "spent";
  } else if ((t.mode === "waiting" || t.mode === "pressed") && t.fingers.size === 2) {
    // Row Z3: two fingers never click.
    if (t.mode === "pressed") release(t, t.fingers.get(t.first), e, out);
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
  if (e.id === t.first && t.mode === "waiting") {
    // Row Z2: the button goes down where the finger landed, then follows.
    if (Math.hypot(e.x - t.start.x, e.y - t.start.y) < TOUCH.drag) return;
    press(t, e, out);
    t.moveTo = at;
  } else if (e.id === t.first && t.mode === "pressed") {
    t.moveTo = at;
  } else if (t.pair && t.pair.includes(e.id)) {
    two(t, e);
  }
}

// Row Z4: zoom or scroll, decided once.
function two(t, e) {
  if (!["two", "zoom", "scroll"].includes(t.mode)) return;
  const now = measure(t);
  if (t.mode === "two") {
    const moved = Math.hypot(now.middle.x - t.began.middle.x, now.middle.y - t.began.middle.y);
    if (Math.abs(now.apart - t.began.apart) >= TOUCH.decide) t.mode = "zoom";
    else if (moved >= TOUCH.decide) t.mode = "scroll";
    else return;
  }
  if (t.mode === "zoom") {
    zoomBy(t.zoom, t.last, now, e.box);
  } else {
    const s = shown(t.zoom, e.box);
    t.owed.x += ((now.middle.x - t.last.middle.x) / s.width) * WHOLE;
    t.owed.y += ((now.middle.y - t.last.middle.y) / s.height) * WHOLE;
  }
  t.last = now;
}

// What was under the fingers' middle stays under it.
function zoomBy(zoom, from, to, box) {
  const scale = clamp((zoom.scale * to.apart) / from.apart, 1, TOUCH.zoomMost);
  const by = scale / zoom.scale;
  zoom.x = to.middle.x - box.left - (from.middle.x - box.left - zoom.x) * by;
  zoom.y = to.middle.y - box.top - (from.middle.y - box.top - zoom.y) * by;
  zoom.scale = scale;
  fit(zoom, box);
}

function up(t, e, out) {
  if (!t.fingers.delete(e.id)) return;
  // A further finger that came and went during a zoom or a scroll.
  if (["two", "zoom", "scroll"].includes(t.mode) && !t.pair.includes(e.id)) return;
  const at = { x: e.x, y: e.y };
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

// Whole shares only are sent; the rest is kept for the next time.
function owedScroll(t, out) {
  const x = clamp(Math.trunc(t.owed.x), -WHOLE, WHOLE);
  const y = clamp(Math.trunc(t.owed.y), -WHOLE, WHOLE);
  if (x === 0 && y === 0) return;
  t.owed = { x: t.owed.x - x, y: t.owed.y - y };
  out.push([4, x, y]);
}

// Row Z6: near an edge, the view slides that way under the finger.
function slide(t, e) {
  const passed = t.seenAt === null ? 0 : Math.min(50, e.now - t.seenAt);
  const at = t.fingers.get(t.first);
  if (t.zoom.scale <= 1 || !at || !["waiting", "pressed"].includes(t.mode)) return;
  const pull = (where, view) => {
    const step = (TOUCH.edgeSpeed * view * passed) / 1000;
    if (where < TOUCH.edge * view) return step;
    return where > (1 - TOUCH.edge) * view ? -step : 0;
  };
  const before = { x: t.zoom.x, y: t.zoom.y };
  t.zoom.x += pull(at.x, e.box.viewWidth);
  t.zoom.y += pull(at.y, e.box.viewHeight);
  fit(t.zoom, e.box);
  if (t.zoom.x !== before.x || t.zoom.y !== before.y) t.moveTo = at;
}

// Once per drawn picture of the page: what waited is sent, at most one move
// and one scroll, so the computer is never sent more than it will take.
function time(t, e, out) {
  if (t.mode === "waiting" && e.now >= t.pressAt) press(t, e, out);
  slide(t, e);
  if (t.moveTo) out.push(place(1, t.moveTo, t.zoom, e.box));
  t.moveTo = null;
  if (t.mode === "scroll") owedScroll(t, out);
  t.seenAt = e.now;
}

// Takes one event; gives the messages to send, each [kind, a, b].
function touch(t, e) {
  const out = [];
  if (e.kind === "down") down(t, e, out);
  else if (e.kind === "move") move(t, e, out);
  else if (e.kind === "up" || e.kind === "cancel") up(t, e, out);
  else if (e.kind === "time") time(t, e, out);
  fit(t.zoom, e.box);
  return out;
}

if (typeof module === "object") module.exports = { TOUCH, newTouch, resetZoom, touch };
