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
document.getElementById("micro").textContent = (location.host + " ").repeat(90);
let live = false;
let over = false;
let shownUrl = null;
let loadingUrl = null;
let waitingMove = null;
let triesLeft = 3;
let channel = null;

function say(text) {
  says.textContent = text;
  pass.hidden = false;
  picture.hidden = true;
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

function share(part, whole) {
  return Math.round(Math.min(1, Math.max(0, part / whole)) * 10000);
}

// Positions are shares of the picture itself, inside its foil border.
function send(kind, event) {
  if (!live || channel.readyState !== 1) return;
  const box = picture.getBoundingClientRect();
  const message = new DataView(new ArrayBuffer(5));
  message.setUint8(0, kind);
  message.setUint16(1, share(event.clientX - box.left - picture.clientLeft, picture.clientWidth));
  message.setUint16(3, share(event.clientY - box.top - picture.clientTop, picture.clientHeight));
  channel.send(message.buffer);
}

// Moves are sent once per drawn frame at most. A press or a release throws
// away the move still waiting, so an older position never lands after it.
picture.addEventListener("pointerdown", (event) => {
  if (!event.isPrimary) return;
  event.preventDefault();
  picture.setPointerCapture(event.pointerId);
  waitingMove = null;
  send(1, event);
  send(2, event);
});
picture.addEventListener("pointermove", (event) => {
  if (!event.isPrimary) return;
  event.preventDefault();
  if (waitingMove === null) {
    requestAnimationFrame(() => {
      if (waitingMove !== null) send(1, waitingMove);
      waitingMove = null;
    });
  }
  waitingMove = event;
});
picture.addEventListener("pointerup", (event) => {
  if (!event.isPrimary) return;
  waitingMove = null;
  send(1, event);
  send(3, event);
});
picture.addEventListener("pointercancel", (event) => {
  if (!event.isPrimary) return;
  waitingMove = null;
  send(3, event);
});
picture.addEventListener("contextmenu", (event) => event.preventDefault());
