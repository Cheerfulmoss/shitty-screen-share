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
};
const pass = document.getElementById("pass");
const says = document.getElementById("says");
const picture = document.getElementById("screen");
const fitMark = document.getElementById("fit");
document.getElementById("micro").textContent = (location.host + " ").repeat(90);
let live = false;
let over = false;
let shownUrl = null;
let loadingUrl = null;
let triesLeft = 3;
let channel = null;

function say(text) {
  says.textContent = text;
  pass.hidden = false;
  picture.hidden = true;
  fitMark.hidden = true;
}

function status(code) {
  live = code === 3;
  if (code >= 10) over = true;
  if (!live) say(SAYS[code] || "The computer sent something this page does not know");
}

// Each picture is a blob with an address of its own, which must be given
// back or the phone keeps every picture it was ever sent. Two are held at
// most: the one on show and the one still loading.
function show(jpeg) {
  if (loadingUrl) URL.revokeObjectURL(loadingUrl);
  loadingUrl = URL.createObjectURL(new Blob([jpeg], { type: "image/jpeg" }));
  picture.src = loadingUrl;
}
picture.onload = () => {
  if (shownUrl) URL.revokeObjectURL(shownUrl);
  shownUrl = loadingUrl;
  loadingUrl = null;
  if (live) {
    pass.hidden = true;
    picture.hidden = false;
  }
};
picture.onerror = () => {
  if (loadingUrl) URL.revokeObjectURL(loadingUrl);
  loadingUrl = null;
};

// The browser may have used up this phone's places at the computer's door
// with requests of its own, so a channel that closes before the computer
// has said anything is tried again a few times.
function open() {
  let heard = false;
  channel = new WebSocket("wss://" + location.host + "/channel");
  channel.binaryType = "arraybuffer";
  channel.onmessage = (message) => {
    heard = true;
    const bytes = new Uint8Array(message.data);
    if (bytes[0] === 1) show(bytes.subarray(1));
    else if (bytes[0] === 2) status(bytes[1]);
  };
  channel.onclose = () => {
    live = false;
    if (over) return;
    if (!heard && triesLeft > 0) {
      triesLeft -= 1;
      setTimeout(open, 1500);
    } else {
      say("The connection to the computer closed");
    }
  };
}
open();

// What the fingers mean is worked out in touch.js; this only hands it what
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

let shownAs = "";
function happened(kind, event) {
  const usable = live && !picture.hidden && channel.readyState === 1;
  if (!usable && (kind === "down" || kind === "time")) return;
  const what = {
    kind,
    id: event.pointerId,
    x: event.clientX,
    y: event.clientY,
    alone: event.isPrimary,
    now: performance.now(),
    box: box(),
  };
  for (const [sort, a, b] of touch(fingers, what)) {
    const message = new DataView(new ArrayBuffer(5));
    message.setUint8(0, sort);
    message.setInt16(1, a);
    message.setInt16(3, b);
    if (usable) channel.send(message.buffer);
  }
  const { x, y, scale } = fingers.zoom;
  const showAs = "translate(" + x + "px," + y + "px) scale(" + scale + ")";
  if (showAs !== shownAs) picture.style.transform = showAs;
  shownAs = showAs;
  fitMark.hidden = !isZoomed(fingers) || picture.hidden;
}

for (const kind of ["down", "move", "up", "cancel"]) {
  document.addEventListener("pointer" + kind, (event) => {
    // A touch that starts on the way-back mark is the mark's own.
    if (kind === "down" && event.target === fitMark) return;
    event.preventDefault();
    happened(kind, event);
  });
}
function everyFrame() {
  happened("time", {});
  requestAnimationFrame(everyFrame);
}
requestAnimationFrame(everyFrame);
fitMark.addEventListener("click", () => resetZoom(fingers));
// A page put away is told of no finger lifting, so all are let go.
document.addEventListener("visibilitychange", () => {
  if (document.hidden) happened("lost", {});
});
// Safari would otherwise zoom the page itself, whatever the page asks.
document.addEventListener("gesturestart", (event) => event.preventDefault());
document.addEventListener("contextmenu", (event) => event.preventDefault());
