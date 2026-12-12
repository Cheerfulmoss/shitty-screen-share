"use strict";
// Tests of the page itself (design 03 and design 04, row V7), run against a
// stand-in for the browser: just enough of a page, a channel and a clock
// for the script to run as it is served. Run by touch_js.rs, one case at a
// time: node page.test.js <case>.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");

const read = (name) => fs.readFileSync(path.join(__dirname, "../src", name), "utf8");
const SCRIPT = read("view.js") + read("touch.js") + read("page.js");

// A page with the script run in it. The picture is laid out as on a phone
// held upright: 400 wide and 229 high with its border of 2, at 0, 285.
function browser(pathname = "/") {
  const heard = {};
  const listen = (kind, heed) => (heard[kind] = heed);
  const start = { screen: true, part: true, fit: true, again: true, mode: true };
  const made = (id) => {
    const box = { left: 0, top: 285, width: 400, height: 229 };
    const hidden = start[id] === true;
    const style = {};
    const measured = () => box;
    const own = {};
    const set = {};
    const looks = { id, hidden, style, clientLeft: 2, heard: own, set };
    looks.setAttribute = (name, value) => (set[name] = value);
    const hears = (kind, heed) => (own[kind] = heed);
    return { ...looks, addEventListener: hears, getBoundingClientRect: measured };
  };
  const names = ["pass", "says", "screen", "whole", "part", "fit", "again", "mode", "micro"];
  const parts = Object.fromEntries(names.map((id) => [id, made(id)]));
  const b = { parts, heard, sent: [], given: [], back: [], frames: [], replaced: [], now: 0 };
  b.channels = [];
  b.timers = [];
  const world = {
    document: { getElementById: (id) => parts[id], addEventListener: listen, hidden: false },
    location: { host: "computer:8443", pathname },
    history: { replaceState: (...put) => b.replaced.push(put) },
    window: { innerWidth: 400, innerHeight: 800 },
    WebSocket: function (address) {
      Object.assign(this, { address, readyState: 1, send: (bytes) => b.sent.push(bytes) });
      this.close = () => (this.readyState = 2);
      b.channel = this;
      b.channels.push(this);
    },
    URL: {
      createObjectURL: () => b.given[b.given.push("blob:" + b.given.length) - 1],
      revokeObjectURL: (address) => b.back.push(address),
    },
    Blob: function () {},
    requestAnimationFrame: (frame) => b.frames.push(frame),
    performance: { now: () => b.now },
    setTimeout: (what, after) => b.timers.push([what, after]),
  };
  vm.runInNewContext(SCRIPT, world);
  // One drawn frame of the page, at a time in milliseconds.
  b.frame = (now) => {
    b.now = now;
    b.frames.shift()(now);
  };
  b.told = (...bytes) => b.channel.onmessage({ data: new Uint8Array(bytes).buffer });
  // A picture of a part of the screen arrives; its image has yet to load.
  b.picture = (left, top, right, bottom) => {
    const edges = [left, top, right, bottom].flatMap((edge) => [edge >> 8, edge & 255]);
    b.told(1, ...edges, 0xff, 0xd8, 7);
  };
  b.finger = (kind, x, y, id = 1, target = undefined) => {
    const at = { pointerId: id, clientX: x, clientY: y, isPrimary: true };
    const event = { ...at, target, preventDefault() {} };
    heard["pointer" + kind](event);
  };
  b.bytes = () => b.sent.splice(0).map((message) => [...new Uint8Array(message)]);
  return b;
}

// A page whose session is live and whose first whole picture is showing.
function live() {
  const b = browser();
  b.told(2, 3);
  b.picture(0, 0, 10000, 10000);
  b.parts.whole.onload();
  return b;
}

const cases = {
  // Until the computer says the session is live and a picture has loaded,
  // the screen is not shown, and nothing a finger does is sent.
  nothing_is_shown_or_sent_until_the_session_is_live() {
    const b = browser();
    assert.equal(b.channel.address, "wss://computer:8443/channel");
    b.told(2, 1);
    assert.equal(b.parts.says.textContent, "Waiting for approval on the computer");
    // With the asking come the figures to type at the computer: 0x01AB
    // is 427, shown as four figures.
    b.told(2, 1, 0x01, 0xab);
    assert.equal(b.parts.says.textContent, "At the computer, type: allow 0427");
    assert.equal(b.timers.at(-1)[1], 60000);
    b.finger("down", 100, 400);
    b.finger("up", 100, 400);
    b.frame(16);
    assert.deepEqual([b.parts.screen.hidden, b.parts.pass.hidden, b.bytes()], [true, false, []]);
    b.told(2, 3);
    b.picture(0, 0, 10000, 10000);
    assert.equal(b.parts.screen.hidden, true);
    b.parts.whole.onload();
    assert.deepEqual([b.parts.screen.hidden, b.parts.pass.hidden], [false, true]);
    assert.equal(b.parts.part.hidden, true);
  },

  // Design 05, row O8: in open mode the page's address carries the
  // passphrase. The channel is opened under it, and it is taken out of
  // the address bar. With no passphrase, the address is left alone.
  the_passphrase_goes_to_the_channel_and_out_of_the_address() {
    const b = browser("/apple-river-stone-cloud-green-seven");
    const under = "wss://computer:8443/apple-river-stone-cloud-green-seven/channel";
    assert.equal(b.channel.address, under);
    assert.deepEqual(b.replaced, [[null, "", "/"]]);
    assert.deepEqual(browser().replaced, []);
    assert.equal(browser().channel.address, "wss://computer:8443/channel");
    // An address typed with a stroke at its end is the same address.
    const stroked = browser("/apple-river-stone/").channel.address;
    assert.equal(stroked, "wss://computer:8443/apple-river-stone/channel");
  },

  // A session that has ended can be asked for again without loading the
  // page anew, which in open mode would need the passphrase typed again:
  // the way to do so shows only then, and opens the channel where it was.
  an_ended_session_can_be_asked_for_again() {
    const b = browser("/apple-river-stone-cloud-green-seven");
    b.told(2, 3);
    b.picture(0, 0, 10000, 10000);
    b.parts.whole.onload();
    assert.equal(b.parts.again.hidden, true);
    b.told(2, 14);
    assert.deepEqual([b.parts.again.hidden, b.parts.screen.hidden], [false, true]);
    // At once, even if the old channel has not closed yet: it is closed
    // from here, and whatever it still says or does counts for nothing.
    b.parts.again.heard.click();
    assert.equal(b.channels.length, 2);
    const old = b.channels[0];
    assert.deepEqual([old.readyState, old.onmessage, old.onclose], [2, null, null]);
    assert.equal(b.channel.address, b.channels[0].address);
    const says = b.parts.says.textContent;
    assert.deepEqual([b.parts.again.hidden, says], [true, "Connecting to the computer"]);
    // The new asking is a session like any other: if its channel closes,
    // that is said, and it can be asked for once more.
    b.told(2, 1);
    b.channel.onclose();
    assert.equal(b.parts.says.textContent, "The connection to the computer closed");
    assert.equal(b.parts.again.hidden, false);
    // And a channel that closed by itself offers the same.
    const c = browser();
    c.told(2, 1);
    c.channel.onclose();
    assert.equal(c.parts.again.hidden, false);
  },

  // What the fingers mean is sent as bytes: the kind, then each number as
  // two bytes, the greater first. A tap a quarter across and half way down
  // the picture is a press and a release at 2500 (09 C4), 5000 (13 88).
  // The picture is 396 by 225 inside its border, from 2, 287.
  a_tap_is_sent_as_a_press_and_a_release() {
    const b = live();
    b.finger("down", 101, 399.5);
    b.finger("up", 101, 399.5);
    const at = [0x09, 0xc4, 0x13, 0x88];
    assert.deepEqual(b.bytes(), [[2, ...at], [3, ...at]]);
    // When the session has ended, nothing more is sent: neither the
    // letting go of a finger that was down when it ended, nor a new tap.
    b.finger("down", 101, 399.5);
    b.frame(60);
    assert.deepEqual(b.bytes(), [[2, ...at]]);
    b.told(2, 12);
    b.finger("up", 101, 399.5);
    b.finger("down", 101, 399.5, 2);
    b.finger("up", 101, 399.5, 2);
    b.frame(200);
    assert.deepEqual([b.bytes(), b.parts.screen.hidden], [[], true]);
  },

  // The figures are shown for a minute and no longer, by the page's own
  // clock: a phone cut off from the computer must not go on showing
  // figures that the computer has long since let go. Figures that have
  // been answered, or replaced by a newer asking, are left alone.
  figures_nobody_answers_are_taken_down_after_a_minute() {
    const b = browser();
    b.told(2, 1, 0x01, 0xab);
    const [expire] = b.timers.at(-1);
    expire();
    assert.equal(b.parts.says.textContent, "Nobody answered at the computer");
    assert.deepEqual([b.parts.again.hidden, b.channel.readyState], [false, 2]);
    // Whatever the old channel says after that counts for nothing.
    b.told(2, 3);
    assert.equal(b.parts.says.textContent, "Nobody answered at the computer");
    const c = browser();
    c.told(2, 1, 0x01, 0xab);
    const [late] = c.timers.at(-1);
    c.told(2, 2);
    const approved = c.parts.says.textContent;
    late();
    assert.deepEqual([c.parts.says.textContent, c.channel.readyState], [approved, 1]);
  },

  // Back from the background, the page asks the computer for a part a
  // hair short of the whole, which is answered even of a still screen. If
  // nothing at all comes within three seconds the channel is taken for
  // dead and the page says so; if anything comes, nothing happens.
  back_from_the_background_a_dead_channel_is_noticed() {
    const b = live();
    b.bytes();
    b.heard.visibilitychange();
    assert.deepEqual(b.bytes(), [[5, 0, 0, 0, 0, 0x27, 0x0f, 0x27, 0x10]]);
    const [[silent, after]] = b.timers.slice(-1);
    assert.equal(after, 3000);
    b.picture(0, 0, 9999, 10000);
    silent();
    assert.equal(b.parts.again.hidden, true);
    b.heard.visibilitychange();
    b.timers.at(-1)[0]();
    assert.equal(b.parts.says.textContent, "The connection to the computer closed");
    assert.deepEqual([b.parts.again.hidden, b.channel.readyState], [false, 2]);
    // Nothing is asked while the page is hidden, or before a session is live.
    const c = browser();
    c.heard.visibilitychange();
    assert.deepEqual(c.bytes(), []);
  },

  // Design 06, rows M1 to M3 and M6: the mark for the mode shows with the
  // screen and shows which mode is on. Pressed while the pointer
  // holds a button, it lets the button up; after that a finger moves the
  // picture and nothing is sent; a touch on the mark itself is never
  // taken for a touch on the screen.
  the_mode_mark_switches_what_the_fingers_do() {
    const b = browser();
    assert.equal(b.parts.mode.hidden, true);
    b.told(2, 3);
    b.picture(0, 0, 10000, 10000);
    b.parts.whole.onload();
    b.frame(0);
    assert.equal(b.parts.mode.hidden, false);
    b.finger("down", 101, 399.5);
    b.frame(60);
    const at = [0x09, 0xc4, 0x13, 0x88];
    assert.deepEqual(b.bytes(), [[2, ...at]]);
    b.finger("down", 30, 770, 2, b.parts.mode);
    assert.deepEqual(b.bytes(), []);
    b.parts.mode.heard.click();
    assert.deepEqual(b.bytes(), [[3, ...at]]);
    assert.equal(b.parts.mode.set["aria-pressed"], "true");
    b.finger("up", 101, 399.5);
    b.finger("down", 200, 400, 3);
    b.finger("move", 240, 430, 3);
    b.frame(100);
    b.finger("up", 240, 430, 3);
    b.frame(400);
    assert.equal(b.parts.screen.style.transform, "translate(40px,30px) scale(1)");
    assert.equal(b.parts.fit.hidden, false);
    assert.deepEqual(b.bytes(), []);
    b.parts.mode.heard.click();
    assert.equal(b.parts.mode.set["aria-pressed"], "false");
    // With the pointer again. (This stand-in for a browser measures the
    // picture where it first was, moved or not, so the tap is there.)
    b.finger("down", 101, 399.5, 4);
    b.finger("up", 101, 399.5, 4);
    assert.deepEqual(b.bytes(), [[2, ...at], [3, ...at]]);
    b.told(2, 12);
    assert.equal(b.parts.mode.hidden, true);
  },

  // Design 04, row V7: a part is laid over the whole picture where its
  // edges say, in hundredths of a percent, and a whole picture arriving
  // later takes it away.
  a_part_is_laid_over_the_whole_where_its_edges_say() {
    const b = live();
    b.picture(2000, 500, 8000, 10000);
    assert.equal(b.parts.part.hidden, true);
    b.parts.part.onload();
    const { left, top, width, height } = b.parts.part.style;
    assert.deepEqual([left, top, width, height], ["20%", "5%", "60%", "95%"]);
    assert.equal(b.parts.part.hidden, false);
    b.picture(0, 0, 10000, 10000);
    b.parts.whole.onload();
    assert.equal(b.parts.part.hidden, true);
  },

  // Row V7: pictures finish loading in any order. A part that was sent
  // before a whole picture but loads after it is not laid over it; a part
  // sent after a whole picture is shown even if the whole loads last.
  the_picture_sent_later_decides_whatever_loads_first() {
    const b = live();
    b.picture(2000, 0, 8000, 10000);
    b.picture(0, 0, 10000, 10000);
    b.parts.whole.onload();
    b.parts.part.onload();
    assert.equal(b.parts.part.hidden, true);
    b.picture(0, 0, 10000, 10000);
    b.picture(1000, 0, 9000, 10000);
    b.parts.part.onload();
    b.parts.whole.onload();
    assert.equal(b.parts.part.hidden, false);
    assert.equal(b.parts.part.style.left, "10%");
  },

  // A picture that comes while another is loading waits, and only the
  // newest waits: of four in a row the first loads, then the fourth, and
  // the two between are never made into pictures at all. Each address is
  // given back once a newer picture has loaded, or its own has failed to;
  // in the end the two on show are all that is still held.
  the_newest_picture_waits_and_old_addresses_are_given_back() {
    const b = live();
    for (let n = 0; n < 4; n += 1) b.picture(0, 0, 10000, 10000);
    assert.equal(b.given.length, 2);
    b.parts.whole.onload();
    assert.deepEqual([b.given.length, b.parts.whole.src], [3, "blob:2"]);
    b.parts.whole.onload();
    b.parts.whole.onload();
    assert.equal(b.given.length, 3);
    // One that cannot be loaded is given back, and the next takes its turn.
    b.picture(0, 0, 5000, 5000);
    b.picture(0, 0, 6000, 6000);
    b.parts.part.onerror();
    b.parts.part.onload();
    assert.equal(b.parts.part.style.width, "60%");
    assert.deepEqual(b.given.filter((address) => !b.back.includes(address)), ["blob:2", "blob:4"]);
  },
};

const asked = process.argv[2];
if (asked === "--names") {
  console.log(Object.keys(cases).join("\n"));
} else {
  assert.ok(Object.hasOwn(cases, asked), "no such case: " + asked);
  cases[asked]();
}
