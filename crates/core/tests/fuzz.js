"use strict";
// Random finger sequences against view.js and touch.js, checked after every
// event against what must always hold. Written by a reviewer in the big
// review of 2026-12-13 and kept as a test.
// Usage: node fuzz.js [runs=200000] [seed=1] [src]. On the first thing that
// does not hold it prints the shortest sequence it can find and exits 1.
//
// Random finger sequences against view.js + touch.js, with the picture's box
// worked out as page.js does (the browser's rectangle with the zoom taken
// back out), so that the rounding of real life is in it.
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");

const RUNS = Number(process.argv[2] || 200000);
const SEED = Number(process.argv[3] || 1);
const SRC = process.argv[4] || path.join(__dirname, "../src");
const read = (name) => fs.readFileSync(path.join(SRC, name), "utf8");
const used =
  "({ TOUCH, WHOLE, newTouch, resetZoom, isZoomed, setViewing, touch, inView, reach, shown })";
const L = vm.runInThisContext(read("view.js") + read("touch.js") + used);
const { TOUCH, WHOLE, newTouch, resetZoom, setViewing, touch, reach } = L;

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// Layouts: the view, and the picture's rectangle before any zoom.
function layout(vw, vh, aspect, how = "shown") {
  if (how === "hidden") return { vw, vh, left: 0, top: 0, width: 0, height: 0, border: 0 };
  if (how === "empty") return {
    vw, vh, left: vw / 2 - 2, top: vh / 2 - 2, width: 4, height: 4, border: 2,
  };
  if (how === "tiny") return {
    vw, vh, left: vw / 2 - 2.5, top: vh / 2 - 2.5, width: 5, height: 5, border: 2,
  };
  let w = vw - 4;
  let h = w / aspect;
  if (h > vh - 4) {
    h = vh - 4;
    w = h * aspect;
  }
  return {
    vw, vh, left: (vw - w - 4) / 2, top: (vh - h - 4) / 2, width: w + 4, height: h + 4, border: 2,
  };
}
const LAYOUTS = [
  layout(390, 844, 16 / 9),
  layout(844, 390, 16 / 9),
  layout(390, 844, 16 / 9, "hidden"),
  layout(390, 844, 16 / 9, "empty"),
  layout(390, 844, 16 / 9, "tiny"),
  layout(390, 664, 16 / 9),
  layout(320, 568, 4 / 3),
  layout(1024, 1366, 9 / 16),
  layout(390, 844, 9 / 19.5),
  layout(844, 340, 32 / 9),
  layout(400, 800.5, 1.7777),
];
// As page.js box(): what the browser shows now with the zoom taken back out.
function pageBox(lay, zoom) {
  const hidden = lay.width === 0;
  const now = hidden
    ? { left: 0, top: 0, width: 0, height: 0 }
    : {
      left: lay.left + zoom.x, top: lay.top + zoom.y, width: lay.width * zoom.scale,
      height: lay.height * zoom.scale,
    };
  return {
    viewWidth: lay.vw,
    viewHeight: lay.vh,
    left: now.left - zoom.x,
    top: now.top - zoom.y,
    width: now.width / zoom.scale,
    height: now.height / zoom.scale,
    border: lay.border,
  };
}

// One random sequence of ops; every op is concrete, so it replays the same.
function make(r, long) {
  const ops = [];
  const pick = (list) => list[Math.floor(r() * list.length)];
  let lay = r() < 0.7 ? 0 : Math.floor(r() * LAYOUTS.length);
  if (lay !== 0) ops.push({ op: "box", lay });
  const down = new Map(); // physical fingers, as the generator believes
  const where = () => {
    const l = LAYOUTS[lay];
    const s = r();
    if (s < 0.5) return {
      x: l.left + r() * Math.max(l.width, 1), y: l.top + r() * Math.max(l.height, 1),
    };
    if (s < 0.75) return { x: r() * l.vw, y: r() * l.vh };
    if (s < 0.9) return {
      x: pick([0, 1, 5, l.vw * 0.1, l.vw * 0.9, l.vw - 1, l.vw]),
      y: pick([0, 3, l.vh * 0.11, l.vh / 2, l.vh * 0.89, l.vh]),
    };
    return { x: (r() - 0.25) * 2 * l.vw, y: (r() - 0.25) * 2 * l.vh };
  };
  const n = (long ? 30 : 6) + Math.floor(r() * (long ? 150 : 40));
  let nextId = 1;
  for (let i = 0; i < n; i++) {
    const s = r();
    const ids = [...down.keys()];
    if (s < 0.16 && down.size < 5) {
      const id = r() < 0.03 && ids.length ? pick(ids) : nextId++;
      const at = where();
      let alone = down.size === 0;
      if (r() < 0.04) alone = !alone;
      down.set(id, at);
      ops.push(
        { op: "down", id, ...at, alone, dt: pick([0, 0, 1, 3, 8, 16, 30, 49, 50, 51, 80, 300]) },
      );
    } else if (s < 0.5 && ids.length) {
      const id = pick(ids);
      const was = down.get(id);
      const step = pick([0.3, 1, 2, 4, 7.9, 8, 10, 12, 30, 120, 500]);
      const at = r() < 0.05 ? where() : {
        x: was.x + (r() * 2 - 1) * step, y: was.y + (r() * 2 - 1) * step,
      };
      down.set(id, at);
      ops.push({ op: "move", id, ...at, dt: pick([0, 0, 1, 4, 8, 16]) });
    } else if (s < 0.62 && ids.length) {
      const id = pick(ids);
      const was = down.get(id);
      const at = r() < 0.8 ? was : { x: was.x + (r() * 2 - 1) * 20, y: was.y + (r() * 2 - 1) * 20 };
      down.delete(id);
      ops.push({ op: r() < 0.85 ? "up" : "cancel", id, ...at, dt: pick([0, 1, 8, 16, 29, 60]) });
    } else if (s < 0.84) {
      ops.push(
        { op: "time", dt: pick([0, 1, 8, 16, 16, 16, 17, 33, 50, 119, 120, 121, 1000, 1e7]) },
      );
    } else if (s < 0.87) {
      ops.push({ op: "viewing" });
    } else if (s < 0.895) {
      ops.push({ op: "fit" });
    } else if (s < 0.92) {
      lay = Math.floor(r() * LAYOUTS.length);
      ops.push({ op: "box", lay });
    } else if (s < 0.93) {
      down.clear();
      ops.push({ op: "lost", dt: pick([0, 16, 5000]) });
    } else if (s < 0.95) {
      // An event for a finger never told of, as one that landed on a mark.
      ops.push(
        { op: pick(["move", "up", "cancel"]), id: 900 + Math.floor(r() * 3), ...where(), dt: 1 },
      );
    } else if (s < 0.955) {
      ops.push({ op: "time", dt: -pick([1, 16, 1000]) }); // a clock that steps back
    } else if (s < 0.985 && ids.length >= 2) {
      // Fingers moving together, a frame at a time: a scroll, or a drift.
      const dx = (r() * 2 - 1) * 14;
      const dy = (r() * 2 - 1) * 14;
      for (let frame = 1 + Math.floor(r() * 6); frame > 0; frame--) {
        for (const id of ids) {
          const was = down.get(id);
          const at = { x: was.x + dx + (r() - 0.5), y: was.y + dy + (r() - 0.5) };
          down.set(id, at);
          ops.push({ op: "move", id, ...at, dt: 1 });
        }
        ops.push({ op: "time", dt: 14 });
      }
    } else if (ids.length === 1) {
      // One finger dragged to an edge of the view and held there.
      const l = LAYOUTS[lay];
      const was = down.get(ids[0]);
      const at = pick(
        [
          { x: 3, y: was.y }, { x: l.vw - 3, y: was.y }, { x: was.x, y: 3 },
          { x: was.x, y: l.vh - 3 },
        ],
      );
      down.set(ids[0], at);
      ops.push({ op: "move", id: ids[0], ...at, dt: 60 });
      for (let frame = Math.floor(r() * 8); frame > 0; frame--) ops.push({ op: "time", dt: 16 });
    }
  }
  // The end of every sequence: all fingers lift, then a frame.
  for (const [id, at] of down) ops.push({ op: "up", id, ...at, dt: 5 });
  ops.push({ op: "time", dt: 16 });
  return ops;
}

class Broken extends Error {
  constructor(name, detail) {
    super(name + ": " + detail);
    this.invariant = name;
  }
}

// Runs ops; throws Broken at the first invariant that does not hold.
function run(ops) {
  const t = newTouch();
  // The twin is given a fresh state each time all fingers are up, keeping
  // only what is meant to last: it must send what `t` sends, or state leaks.
  let twin = newTouch();
  let lay = LAYOUTS[0];
  let now = 1000;
  let pressed = false;
  let lastAsk = -Infinity;
  const phys = new Set();
  const fail = (name, detail) => {
    throw new Broken(name, detail);
  };
  const lasting = (from) => {
    const fresh = newTouch();
    Object.assign(
      fresh,
      {
        zoom: { ...from.zoom }, viewing: from.viewing, asked: [...from.asked],
        askedAt: from.askedAt, seenAt: from.seenAt,
      },
    );
    return fresh;
  };
  const check = (o, out, before) => {
    let moves = 0;
    let scrolls = 0;
    for (const m of out) {
      const [kind, ...nums] = m;
      if (![1, 2, 3, 4, 5].includes(kind)) fail("kind", JSON.stringify(m));
      if (!nums.every(Number.isInteger)) fail("not-integer", JSON.stringify(m));
      if (before.viewing && t.viewing && kind !== 5) fail("viewing-sends", JSON.stringify(m));
      if (kind <= 3) {
        if (nums.length !== 2 || nums.some((v) => v < 0 || v > WHOLE)) {
          fail("place-range", JSON.stringify(m));
        }
      }
      if (kind === 1) moves += 1;
      if (kind === 2) {
        if (pressed) fail("press-twice", JSON.stringify(out));
        pressed = true;
      }
      if (kind === 3) {
        if (!pressed) fail("release-without-press", JSON.stringify(out));
        pressed = false;
      }
      if (kind === 4) {
        scrolls += 1;
        if (nums.length !== 2 || nums.some((v) => v < -WHOLE || v > WHOLE)) {
          fail("scroll-range", JSON.stringify(m));
        }
        if (nums[0] === 0 && nums[1] === 0) fail("scroll-of-nothing", JSON.stringify(m));
        if (before.mode !== "scroll" && t.mode !== "scroll") {
          fail("scroll-outside-scroll", before.mode + ">" + t.mode);
        }
      }
      if (kind === 5) {
        const [l, tp, rt, b] = nums;
        if (nums.length !== 4 || nums.some((v) => v < 0 || v > WHOLE)) {
          fail("part-range", JSON.stringify(m));
        }
        if (rt - l < TOUCH.partLeast || b - tp < TOUCH.partLeast) {
          fail("part-thin", JSON.stringify(m));
        }
        if (o.op !== "time") fail("part-outside-frame", o.op);
        if (now - lastAsk < TOUCH.askEvery && now >= lastAsk) {
          fail("part-too-often", String(now - lastAsk));
        }
        lastAsk = now;
      }
    }
    if (o.op === "time" && (moves > 1 || scrolls > 1)) {
      fail("more-than-one-a-frame", JSON.stringify(out));
    }
    if (pressed && t.fingers.size !== 1) fail("pressed-with-fingers", String(t.fingers.size));
    if (pressed && t.mode !== "pressed") fail("pressed-in-mode", t.mode);
    if (!pressed && t.mode === "pressed") fail("mode-pressed-unsent", "");
    if (pressed && (o.op === "lost" || o.op === "viewing")) fail("held-after-" + o.op, "");
    if (pressed && phys.size === 0) fail("held-with-no-finger", "");
    const z = t.zoom;
    if (!(z.scale >= 1 && z.scale <= TOUCH.zoomMost)) fail("scale", String(z.scale));
    if (!Number.isFinite(z.x) || !Number.isFinite(z.y)) fail("zoom-not-finite", JSON.stringify(z));
    if (!Number.isFinite(t.owed.x) || !Number.isFinite(t.owed.y)) {
      fail("owed-not-finite", JSON.stringify(t.owed));
    }
    // Not after a change of box, "Whole screen" or the mode switch: none of
    // those runs fit(); the next frame does.
    if (!["fit", "box", "viewing"].includes(o.op)) {
      // The bound: with the box of this event, the shift is inside
      // reach(zoom, box, 0.5): a picture larger than the view has its near
      // edge at most half the view inside the view's near edge, each side;
      // a smaller one has its middle within half the view of the view's.
      const [a, b, c, d] = reach(z, pageBox(lay, z), TOUCH.room);
      const slack = 1e-6 * Math.max(1, lay.vw, lay.vh) * z.scale;
      if (z.x < a - slack || z.x > b + slack || z.y < c - slack || z.y > d + slack) {
        fail("out-of-reach", JSON.stringify({ z, a, b, c, d }));
      }
    }
    if (t.fingers.size === 0) {
      if (t.mode !== "idle") fail("not-idle", t.mode);
      if (t.home) fail("leak-home", "");
      if (t.pair !== null) fail("leak-pair", "");
      if (t.first !== null) fail("leak-first", "");
      if (t.owed.x !== 0 || t.owed.y !== 0) fail("leak-owed", JSON.stringify(t.owed));
      if (t.moveTo !== null && o.op !== "fit" && o.op !== "box") fail("leak-moveTo", "");
    } else if (t.mode === "idle") fail("idle-with-fingers", String(t.fingers.size));
    if (TWO.includes(t.mode) && !(t.pair && t.pair.every((id) => t.fingers.has(id)))) {
      fail("pair-missing", t.mode);
    }
    if (["waiting", "pressed", "moving", "beside"].includes(t.mode) && !t.fingers.has(t.first)) {
      fail("first-missing", t.mode);
    }
  };
  const TWO = ["two", "zoom", "scroll"];
  for (const o of ops) {
    const before = { viewing: t.viewing, mode: t.mode };
    let out = [];
    let out2 = [];
    if (o.dt) now += o.dt;
    try {
      if (o.op === "box") lay = LAYOUTS[o.lay];
      else if (o.op === "fit") {
        resetZoom(t);
        resetZoom(twin);
      } else if (o.op === "viewing") {
        const e = (z) => ({ now, box: pageBox(lay, z) });
        out = setViewing(t, !t.viewing, e(t.zoom));
        out2 = setViewing(twin, !twin.viewing, e(twin.zoom));
      } else {
        const kind = o.op;
        if (kind === "down") phys.add(o.id);
        if (kind === "up" || kind === "cancel") phys.delete(o.id);
        if (kind === "lost") phys.clear();
        const e = (z) => ({
          kind, id: o.id, x: o.x, y: o.y, alone: o.alone, now, box: pageBox(lay, z),
        });
        out = touch(t, e(t.zoom));
        out2 = touch(twin, e(twin.zoom));
      }
    } catch (error) {
      if (error instanceof Broken) throw error;
      fail("exception", String(error && error.stack));
    }
    check(o, out, before);
    const same = JSON.stringify(out) === JSON.stringify(out2);
    if (!same || JSON.stringify(t.zoom) !== JSON.stringify(twin.zoom)) {
      fail("leak-differs", JSON.stringify(out) + " vs fresh " + JSON.stringify(out2));
    }
    if (twin.fingers.size === 0) twin = lasting(twin);
  }
  return true;
}

function broken(ops) {
  try {
    run(ops);
    return null;
  } catch (error) {
    if (error instanceof Broken) return error;
    throw error;
  }
}

// Takes ops away, one and then runs of them, while the same invariant breaks.
function minimise(ops, name) {
  let best = ops;
  for (let size = Math.ceil(best.length / 2); size >= 1; size = Math.floor(size / 2)) {
    for (let at = 0; at < best.length; ) {
      const tried = [...best.slice(0, at), ...best.slice(at + size)];
      const b = broken(tried);
      if (b && b.invariant === name) best = tried;
      else at += size;
    }
  }
  return best;
}

if (require.main === module) {
  const r = rng(SEED);
  const seen = new Map();
  for (let i = 0; i < RUNS; i++) {
    const ops = make(r, i % 10 === 0);
    const b = broken(ops);
    if (b && !seen.has(b.invariant)) {
      const least = minimise(ops, b.invariant);
      seen.set(b.invariant, least);
      console.log(
        "BROKEN " + broken(least).message + "\n  run " + i + ", " + least.length + " ops:",
      );
      for (const o of least) console.log("   " + JSON.stringify(o));
    }
  }
  const broke = seen.size + " invariants broken: " + [...seen.keys()].join(", ");
  console.log(
    RUNS + " sequences, seed " + SEED + ": " + (seen.size ? broke : "no invariant broken"),
  );
  process.exit(seen.size ? 1 : 0);
}
module.exports = { L, LAYOUTS, layout, pageBox, run, broken, make, rng, minimise };
