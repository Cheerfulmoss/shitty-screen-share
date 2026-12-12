"use strict";
// Message kinds and status codes mirror crates/core/src/outgoing.rs.
const SAYS = {
  1: "Waiting for approval on the computer",
  2: "Approved. Waiting for the computer to share its screen",
  3: "",
  10: "The computer said no",
  11: "Nobody answered on the computer",
  12: "Stopped on the computer",
  13: "The computer did not share its screen",
  14: "The computer stopped sharing",
  15: "Another phone is already connected",
  16: "Stopped: the computer did not understand this phone",
  17: "The program on the computer was closed",
  18: "Too many requests just now. Wait a minute, then connect again",
};
const pass = document.getElementById("pass");
const says = document.getElementById("says");
const picture = document.getElementById("screen");
const whole = document.getElementById("whole");
const part = document.getElementById("part");
const fitMark = document.getElementById("fit");
const againMark = document.getElementById("again");
const modeMark = document.getElementById("mode");
document.getElementById("micro").textContent = (location.host + " ").repeat(90);
// In open mode the page's own address carries the passphrase (design 05,
// row O8). It is kept here for the channel and taken out of the address
// bar, where it would stay on show and be noted down.
const passage = location.pathname.replace(/\/$/, "");
if (passage) history.replaceState(null, "", "/");
let live = false;
let over = false;
let triesLeft = 3;
let channel = null;

// Shows the pass with words on it; with `ended`, also the way to connect
// again without loading the page anew.
function say(text, ended = false) {
  says.textContent = text;
  pass.hidden = false;
  picture.hidden = true;
  fitMark.hidden = true;
  modeMark.hidden = true;
  againMark.hidden = !ended;
}

// With the asking come four figures: typed at the computer after `allow`,
// they say that it is this phone that is being let in, and no other.
function status(code, figures) {
  // An ending is the last word of a channel.
  if (over) return;
  live = code === 3;
  if (code >= 10) over = true;
  let words = SAYS[code] || "The computer sent something this page does not know";
  if (code === 1 && figures.length === 2) {
    const four = String(figures[0] * 256 + figures[1]).padStart(4, "0");
    words = "At the computer, type: allow " + four;
    // The figures are good for a minute, as the asking is at the
    // computer. A phone cut off from it would not hear that they have
    // run out, so the page lets them go by its own clock.
    const asking = channel;
    setTimeout(() => {
      if (channel !== asking || says.textContent !== words) return;
      over = true;
      say("Nobody answered at the computer", true);
      asking.close();
    }, 60000);
  }
  if (!live) say(words, over);
}

// Each picture is a blob with an address of its own, which must be given
// back or the phone keeps every picture it was ever sent. Two are held at
// most for each of the two pictures: the one on show and the one loading.
// Gives the way to paint a picture; `painted` is told what was painted.
// A picture that comes while another is still loading waits its turn, and
// only the newest waits: one given up half loaded would never be shown,
// and a quick run of them would show nothing at all.
function painter(image, painted) {
  let shownUrl = null;
  let loading = null;
  let waiting = null;
  const start = (next) => {
    const url = URL.createObjectURL(new Blob([next.jpeg], { type: "image/jpeg" }));
    loading = { url, edges: next.edges, count: next.count };
    image.src = url;
  };
  const loaded = (well) => {
    if (!loading) return;
    if (well && shownUrl) URL.revokeObjectURL(shownUrl);
    if (well) shownUrl = loading.url;
    else URL.revokeObjectURL(loading.url);
    if (well) painted(loading);
    loading = null;
    if (waiting) start(waiting);
    waiting = null;
  };
  image.onload = () => loaded(true);
  image.onerror = () => loaded(false);
  return (jpeg, edges, count) => {
    if (loading) waiting = { jpeg, edges, count };
    else start({ jpeg, edges, count });
  };
}

// Design 04, row V7. A picture of the whole screen is the picture; a part
// is laid over it, where its edges say. Pictures are counted as they come,
// because they finish loading in any order: whichever of the newest whole
// and the newest part came later decides whether a part is on show.
let pictures = 0;
let wholeCount = 0;
let partCount = 0;
const paintWhole = painter(whole, ({ count }) => {
  wholeCount = count;
  if (count > partCount) part.hidden = true;
  if (live) {
    pass.hidden = true;
    picture.hidden = false;
  }
});
const paintPart = painter(part, ({ edges, count }) => {
  const [left, top, right, bottom] = edges;
  part.style.left = left / 100 + "%";
  part.style.top = top / 100 + "%";
  part.style.width = (right - left) / 100 + "%";
  part.style.height = (bottom - top) / 100 + "%";
  partCount = count;
  part.hidden = count < wholeCount;
});

// A picture comes as its four edges, in ten-thousandths of the screen, and
// then the JPEG.
function show(bytes) {
  if (bytes.length < 9) return;
  const numbers = new DataView(bytes.buffer, bytes.byteOffset, 8);
  const edges = [0, 2, 4, 6].map((at) => numbers.getUint16(at));
  pictures += 1;
  const isWhole = String(edges) === "0,0,10000,10000";
  (isWhole ? paintWhole : paintPart)(bytes.subarray(8), edges, pictures);
}

// The browser may have used up this phone's places at the computer's door
// with requests of its own, so a channel that closes before the computer
// has said anything is tried again a few times.
function open() {
  let heard = false;
  channel = new WebSocket("wss://" + location.host + passage + "/channel");
  channel.binaryType = "arraybuffer";
  channel.onmessage = (message) => {
    heard = true;
    messages += 1;
    const bytes = new Uint8Array(message.data);
    if (bytes[0] === 1) show(bytes.subarray(1));
    else if (bytes[0] === 2) status(bytes[1], bytes.subarray(2));
  };
  channel.onclose = () => {
    live = false;
    if (over) return;
    if (!heard && triesLeft > 0) {
      triesLeft -= 1;
      setTimeout(open, 1500);
    } else {
      say("The connection to the computer closed", true);
    }
  };
}
open();

// A phone that was asleep or elsewhere may come back to a channel that has
// died without a word, and a picture that will never change. So on coming
// back the computer is asked for a part a hair short of the whole, which
// it answers even of a still screen; three seconds without any message
// then mean the channel is gone. (What is really in view is asked for
// again by the fingers' script at its next turn.)
let messages = 0;
document.addEventListener("visibilitychange", () => {
  // A page put away is told of no finger lifting, so all are let go.
  if (document.hidden) happened("lost", {});
  if (document.hidden || !live || channel.readyState !== 1) return;
  const [before, asked] = [messages, channel];
  asked.send(new Uint8Array([5, 0, 0, 0, 0, 0x27, 0x0f, 0x27, 0x10]).buffer);
  fingers.asked = null;
  setTimeout(() => {
    if (messages !== before || channel !== asked || !live) return;
    live = false;
    over = true;
    say("The connection to the computer closed", true);
    asked.close();
  }, 3000);
});

// A session that has ended can be asked for again from here. In open mode
// this matters: the passphrase is in this page's memory and nowhere else
// on the phone, so loading the page anew would need it typed again.
againMark.addEventListener("click", () => {
  // An old channel not yet closed is dropped: what it says no longer counts.
  channel.onmessage = null;
  channel.onclose = null;
  channel.close();
  over = false;
  live = false;
  triesLeft = 3;
  resetZoom(fingers);
  say("Connecting to the computer");
  open();
});

// What the fingers mean is worked out in touch.js and view.js; this only hands it what
// happened and sends what it says. Fingers are followed over the whole
// page, so that the second finger of a pinch may land beside the picture.
const fingers = newTouch();

// The picture's box as laid out, before any zoom: what the browser shows
// now, with the zoom now on it taken back out. Asked this way because the
// browser gives it in fractions of a point; the laid-out sizes it also
// offers are rounded.
function box() {
  const now = picture.getBoundingClientRect();
  const { x, y, scale } = fingers.zoom;
  return {
    viewWidth: window.innerWidth,
    viewHeight: window.innerHeight,
    left: now.left - x,
    top: now.top - y,
    width: now.width / scale,
    height: now.height / scale,
    border: picture.clientLeft,
  };
}

// Sends what the fingers' script says to send, while the session is live,
// and puts the picture where that script now has it.
let shownAs = "";
function deliver(messages) {
  const usable = live && !picture.hidden && channel.readyState === 1;
  for (const [sort, ...numbers] of messages) {
    const message = new DataView(new ArrayBuffer(1 + 2 * numbers.length));
    message.setUint8(0, sort);
    numbers.forEach((number, nth) => message.setInt16(1 + 2 * nth, number));
    if (usable) channel.send(message.buffer);
  }
  const { x, y, scale } = fingers.zoom;
  const showAs = "translate(" + x + "px," + y + "px) scale(" + scale + ")";
  if (showAs !== shownAs) picture.style.transform = showAs;
  shownAs = showAs;
  fitMark.hidden = !isZoomed(fingers) || picture.hidden;
  modeMark.hidden = picture.hidden;
}

// The fingers are followed whatever the session's state, so that none is
// ever lost track of; what they mean is sent only while it is live.
function happened(kind, event) {
  const what = {
    kind,
    id: event.pointerId,
    x: event.clientX,
    y: event.clientY,
    alone: event.isPrimary,
    now: performance.now(),
    box: box(),
  };
  deliver(touch(fingers, what));
}

const MARKS = [fitMark, againMark, modeMark];
for (const kind of ["down", "move", "up", "cancel"]) {
  document.addEventListener("pointer" + kind, (event) => {
    // A touch that starts on one of the page's own marks is the mark's.
    if (kind === "down" && MARKS.includes(event.target)) return;
    event.preventDefault();
    happened(kind, event);
  });
}
// Design 06: the fingers either use the computer's pointer or, in the
// mode this mark switches, only zoom and move the picture.
modeMark.addEventListener("click", () => {
  const now = { now: performance.now(), box: box() };
  deliver(setViewing(fingers, !fingers.viewing, now));
  modeMark.setAttribute("aria-pressed", String(fingers.viewing));
});
function everyFrame() {
  happened("time", {});
  requestAnimationFrame(everyFrame);
}
requestAnimationFrame(everyFrame);
fitMark.addEventListener("click", () => {
  resetZoom(fingers);
  deliver([]);
});
// Safari would otherwise zoom the page itself, whatever the page asks.
document.addEventListener("gesturestart", (event) => event.preventDefault());
document.addEventListener("contextmenu", (event) => event.preventDefault());
