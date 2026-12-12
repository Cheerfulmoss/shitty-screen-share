"use strict";
// What the tests of the phone's fingers and of its view share: the script,
// loaded as the browser gets it, and a phone to try it on.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");

// The script is loaded as the browser gets it: its files one after another,
// as one. The last line hands over what the tests use.
const read = (name) => fs.readFileSync(path.join(__dirname, "../../src", name), "utf8");
const used = "({ TOUCH, newTouch, resetZoom, isZoomed, setViewing, touch, inView })";
const fingers = read("view.js") + read("touch.js");
const loaded = vm.runInThisContext(fingers + used);
const { TOUCH, newTouch, resetZoom, isZoomed, setViewing, touch, inView } = loaded;

// A phone held upright: a view of 400 by 800 with a 16:9 picture across
// its middle, so x 100 is a quarter across and y 400 is half way down it.
const BOX = { viewWidth: 400, viewHeight: 800, left: 0, top: 287.5, width: 400, height: 225 };
const PLAIN = { ...BOX, border: 0 };

// What the phone sends, without its askings for a part of the screen
// (kind 5), which are kept apart in `asked`: most tests are not about them.
function phone(box = PLAIN) {
  const t = newTouch();
  const asked = [];
  const did = (kind, id, x, y, now, alone) => {
    const sent = touch(t, { kind, id, x, y, now, box, alone });
    asked.push(...sent.filter(([sort]) => sort === 5));
    return sent.filter(([sort]) => sort !== 5);
  };
  return {
    t,
    asked,
    down: (id, x, y, now, alone = false) => did("down", id, x, y, now, alone),
    move: (id, x, y, now) => did("move", id, x, y, now),
    up: (id, x, y, now) => did("up", id, x, y, now),
    cancel: (id, x, y, now) => did("cancel", id, x, y, now),
    lost: (now) => did("lost", undefined, undefined, undefined, now),
    time: (now) => did("time", undefined, undefined, undefined, now),
  };
}

// Everything sent while two fingers land at (150, 400) and (250, 400) in
// the same drawn frame and then move as told: one list of moves a frame.
function twoFingers(p, frames, first = [150, 400], second = [250, 400]) {
  const sent = [...p.down(1, ...first, 0), ...p.down(2, ...second, 3)];
  let now = 16;
  for (const frame of frames) {
    for (const [id, x, y] of frame) sent.push(...p.move(id, x, y, now - 5));
    sent.push(...p.time(now));
    now += 16;
  }
  return sent;
}
const buttons = (sent) => sent.filter(([kind]) => kind === 2 || kind === 3);


// Runs the case named on the command line; "--names" lists the cases, for
// the runner to check that it runs them all.
function run(cases) {
  const asked = process.argv[2];
  if (asked === "--names") {
    console.log(Object.keys(cases).join("\n"));
  } else {
    assert.ok(Object.hasOwn(cases, asked), "no such case: " + asked);
    cases[asked]();
  }
}

module.exports = { ...loaded, read, fingers, BOX, PLAIN, phone, twoFingers, buttons, run };
