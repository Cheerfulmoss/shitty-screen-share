"use strict";
// Where the picture is and how far it may go (design 03, rows Z1 and Z5;
// design 04, row V6). Sums only: nothing here knows the page, the clock or
// the fingers. A zoom is { scale, x, y }: the picture enlarged about its
// top left corner and then shifted. A box is the picture as laid out
// before any zoom: { viewWidth, viewHeight, left, top, width, height,
// border }.
//
// Waits in milliseconds, distances in points of the view. stepMost is the
// longest time one slide step may stand for, should the page have stalled;
// room is the share of the view that may be left empty past a zoomed
// picture's edge; partMore is how much more than is in view is asked for,
// as a share of the view; partLeast is the thinnest part ever asked for, in
// shares of the screen; askEvery is the least time between two askings.
const TOUCH = {
  pressWait: 50,
  drag: 8,
  decide: 10,
  zoomMost: 8,
  zoomedFrom: 1.01,
  movedFrom: 0.5,
  edge: 0.12,
  edgeSpeed: 0.9,
  room: 0.5,
  zoomGain: 1.5,
  stepMost: 50,
  partMore: 0.1,
  partLeast: 100,
  askEvery: 120,
};
const WHOLE = 10000;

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

// Rows Z5 and M4: how far the picture may be shifted, along each side: [x
// least, x most, y least, y most]. It may leave `room` of the view empty
// past each of its edges, so that what is at an edge can be brought to
// the middle of the phone; where it is smaller than the view it may stray
// as far from the middle.
function reach(zoom, box, room) {
  const along = (start, size, view) => {
    const sized = size * zoom.scale;
    const free = room * view;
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

// What was under the fingers' middle stays under it.
// Row M5: the zoom changes by more than the fingers' distance does, so
// that a short pinch goes a long way.
function zoomBy(zoom, from, to, box) {
  const change = Math.pow(to.apart / from.apart, TOUCH.zoomGain);
  const scale = clamp(zoom.scale * change, 1, TOUCH.zoomMost);
  const by = scale / zoom.scale;
  zoom.x = to.middle.x - box.left - (from.middle.x - box.left - zoom.x) * by;
  zoom.y = to.middle.y - box.top - (from.middle.y - box.top - zoom.y) * by;
  // Pinched all the way out, the picture goes back to where it belongs,
  // and stays there while the fingers go on closing.
  if (scale === 1 && change < 1) Object.assign(zoom, { x: 0, y: 0 });
  zoom.scale = scale;
}

// Row V6: the part of the picture that is in view, and a little more each
// side, as [left, top, right, bottom] in shares of the picture, rounded
// outwards. Not zoomed, or with no picture to speak of, the whole of it.
function inView(zoom, box) {
  const s = shown(zoom, box);
  if (zoom.scale === 1 || !(s.width > 0 && s.height > 0)) return [0, 0, WHOLE, WHOLE];
  const along = (start, size, view) => {
    const more = TOUCH.partMore * view;
    const near = Math.floor(clamp((-more - start) / size, 0, 1) * WHOLE);
    const far = Math.ceil(clamp((view + more - start) / size, 0, 1) * WHOLE);
    // A picture slid almost out of view still has a part to ask for.
    const from = Math.min(near, WHOLE - TOUCH.partLeast);
    return [from, Math.max(far, from + TOUCH.partLeast)];
  };
  const [left, right] = along(s.left, s.width, box.viewWidth);
  const [top, bottom] = along(s.top, s.height, box.viewHeight);
  return [left, top, right, bottom];
}
