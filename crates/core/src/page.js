"use strict";
// Message kinds and status codes mirror crates/core/src/desk.rs.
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
const screen = document.getElementById("screen");
document.getElementById("micro").textContent = (location.host + " ").repeat(90);
let live = false;
let over = false;
let shownUrl = null;
let waitingMove = null;

function say(text) {
  says.textContent = text;
  pass.hidden = false;
  screen.hidden = true;
}

function status(code) {
  live = code === 3;
  if (code >= 10) over = true;
  if (live) {
    pass.hidden = true;
    screen.hidden = false;
  } else {
    say(SAYS[code] || "The computer sent something this page does not know");
  }
}

function show(jpeg) {
  const url = URL.createObjectURL(new Blob([jpeg], { type: "image/jpeg" }));
  const before = shownUrl;
  screen.onload = () => { if (before) URL.revokeObjectURL(before); };
  shownUrl = url;
  screen.src = url;
}

const channel = new WebSocket("wss://" + location.host + "/channel");
channel.binaryType = "arraybuffer";
channel.onmessage = (message) => {
  const bytes = new Uint8Array(message.data);
  if (bytes[0] === 1) show(bytes.subarray(1));
  else if (bytes[0] === 2) status(bytes[1]);
};
channel.onclose = () => {
  live = false;
  if (!over) say("The connection to the computer closed");
};

function share(part, whole) {
  return Math.round(Math.min(1, Math.max(0, part / whole)) * 10000);
}

function send(kind, event) {
  if (!live || channel.readyState !== 1) return;
  const box = screen.getBoundingClientRect();
  const message = new DataView(new ArrayBuffer(5));
  message.setUint8(0, kind);
  message.setUint16(1, share(event.clientX - box.left, box.width));
  message.setUint16(3, share(event.clientY - box.top, box.height));
  channel.send(message.buffer);
}

screen.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  screen.setPointerCapture(event.pointerId);
  send(1, event);
  send(2, event);
});
screen.addEventListener("pointermove", (event) => {
  event.preventDefault();
  if (waitingMove === null) {
    requestAnimationFrame(() => { send(1, waitingMove); waitingMove = null; });
  }
  waitingMove = event;
});
screen.addEventListener("pointerup", (event) => { send(1, event); send(3, event); });
screen.addEventListener("pointercancel", (event) => send(3, event));
screen.addEventListener("contextmenu", (event) => event.preventDefault());
