import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { gable, WOOD, WOOD_DARK, WOOD_PALE } from './lib/assets/homes.ts';

/**
 * The cable car, in metres. A station lies along z, its floor half a metre up, and the cabins glide just above it: up on one side, down on
 * the other. `crates/world/src/lift.rs` knows the same numbers.
 */

const still = { vary: 0, snow: 0 } as const;
const STEEL = '#cfd6dc';
const IRON = '#5a6470';
const RED = '#d8432e';
const YELLOW = '#f3c74d';
const CREAM = '#fff1d6';

const DECK = 0.5;
const DROP = 3.3;
const LANE = 1.75;
/** Half the width and half the length of the floor of a station. */
const [WIDE, LONG] = [4.2, 5.2];

/** A rounded rectangle, `n` points of it, anticlockwise as seen from above. */
const hoop = (y: number, w: number, l: number, n = 28): Vec3[] =>
  Array.from({ length: n + 1 }, (_, k): Vec3 => {
    const a = (k / n) * Math.PI * 2;
    const [s, c] = [Math.sin(a), Math.cos(a)];
    const r = (Math.abs(s) ** 3.4 + Math.abs(c) ** 3.4) ** (-1 / 3.4);
    return [s * r * w, y, c * r * l];
  });

/** An egg from the seventies: a tub, a hat, and nothing in between but the view. */
const liftCabin = (): MeshData => {
  const b = new Builder(1301);
  const [w, l] = [0.8, 1.12];
  const hull: [number, number][] = [[0.0, 0.8], [0.05, 0.9], [0.2, 0.98], [0.45, 1.0], [0.74, 1.0]];
  const shell = (rows: [number, number][], color: string, tint: 0 | 1 = 0, inside = false): void => {
    b.use(color, { ...still, tint });
    const lines = rows.map(([y, s]) => hoop(y, w * s, l * s));
    b.skin(inside ? lines.reverse() : lines, () => color);
  };
  shell(hull, '#ffffff', 1);
  shell([[0.44, 1.008], [0.56, 1.01]], CREAM);
  shell([[0.12, 0.93], [0.45, 0.95], [0.74, 0.95]], '#e9dcc0', 0, true);
  b.use('#b98a58', still).face(hoop(0.12, w * 0.95, l * 0.95).slice(0, -1).reverse().reverse());
  b.use('#3f4750', still).face(hoop(0.0, w * 0.8, l * 0.8).slice(0, -1).reverse());
  b.use(STEEL, still).tube([...hoop(0.755, w * 0.975, l * 0.975)], 0.032, 7);
  // Two benches, knees to knees.
  for (const s of [-1, 1]) {
    b.use('#b98a58', still).move(0, 0.12, s * 0.74, () => b.box(1.08, 0.26, 0.36, { bevel: 0.02 }));
    b.use('#3f8fd0', still).move(0, 0.37, s * 0.73, () => b.box(1.1, 0.09, 0.4, { bevel: 0.035 }));
  }
  // The doors: a line, a handle.
  for (const s of [-1, 1]) {
    b.use('#4a525c', still);
    for (const z of [-0.3, 0.3]) b.move(s * 0.806, 0.12, z, () => b.box(0.012, 0.6, 0.014, { bevel: 0 }));
    b.use(STEEL, still).move(s * 0.825, 0.62, 0.2, () => b.box(0.03, 0.03, 0.12, { bevel: 0.008 }));
  }
  // The posts, and the hat.
  b.use(STEEL, still);
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.tube([[x * 0.66, 0.75, z * 0.94], [x * 0.67, 1.4, z * 0.95], [x * 0.62, 1.96, z * 0.88]], 0.026, 6);
  const hat: [number, number][] = [[1.9, 1.0], [1.96, 1.03], [2.04, 1.0], [2.16, 0.86], [2.26, 0.62], [2.32, 0.3], [2.33, 0.02]];
  shell(hat, '#ffffff', 1);
  shell([[1.955, 1.036], [2.03, 1.012]], CREAM);
  shell([[1.9, 1.0], [2.06, 0.9], [2.2, 0.5], [2.24, 0.02]], '#e9dcc0', 0, true);
  b.use('#ffe9a8', { ...still, glow: 3 }).move(0, 2.17, 0, () => b.ball(0.1, 0.06, 0.1, { detail: 2 }));
  // The arm that holds it all, and the grip on the rope.
  b.use(IRON, still).tube([[0, 2.3, 0], [0, 2.7, 0], [0, 3.18, 0]], [0.06, 0.045, 0.045], 8);
  b.move(0, 3.16, 0, () => b.box(0.1, 0.12, 0.62, { bevel: 0.02 }));
  b.use(RED, still);
  for (const z of [-0.2, 0.2]) b.move(0, 3.31, z, () => b.box(0.13, 0.1, 0.16, { bevel: 0.02, middle: true }));
  return b.build(0.35);
};

/** Wheels one behind the other, above the rope, on an arm that comes down from `up`. */
const rollers = (b: Builder, x: number, up: number): void => {
  b.use(IRON, still).move(x, 0.3, 0, () => b.box(0.1, up - 0.3, 0.14, { bevel: 0.01 }));
  b.move(x, 0.24, 0, () => b.box(0.07, 0.12, 1.3, { bevel: 0.015 }));
  for (const z of [-0.54, -0.18, 0.18, 0.54]) {
    b.use('#37323a', still).move(x - 0.045, 0.155, z, () => b.roll(-Math.PI / 2, () => b.cylinder(0.12, 0.12, 0.09, 14)));
    b.use(YELLOW, still).move(x - 0.055, 0.155, z, () => b.roll(-Math.PI / 2, () => b.cylinder(0.055, 0.055, 0.11, 10)));
  }
};

/** The top of a pylon, seen from the rope. */
const liftHead = (): MeshData => {
  const b = new Builder(1302);
  b.use('#3f8a7a', { ...still, snow: 0.6 }).move(0, 0.72, 0, () => b.box(LANE * 2 + 0.7, 0.24, 0.3, { bevel: 0.03 }));
  for (const s of [-1, 1]) {
    rollers(b, s * LANE, 0.74);
    b.use('#3f8a7a', still).tube([[s * 0.16, -0.15, 0], [s * 0.95, 0.74, 0]], 0.06, 6);
  }
  b.use(YELLOW, still).move(0, 0.96, 0, () => b.cylinder(0.02, 0.02, 0.5, 6));
  b.use(RED, { ...still, glow: 3 }).move(0, 1.48, 0, () => b.ball(0.07, 0.07, 0.07, { detail: 2 }));
  return b.build(0.3);
};

/** What carries it: 7 metres from its foot to its beam, and a ladder nobody is allowed to climb. */
const liftMast = (): MeshData => {
  const b = new Builder(1303);
  b.use('#a9a49a', { vary: 0.05, snow: 0.7 }).move(0, -1.6, 0, () => b.box(1.3, 1.95, 1.3, { bevel: 0.07, taper: 0.8 }));
  b.use('#3f8a7a', { ...still, snow: 0.1 }).move(0, 0.3, 0, () => b.lathe([[0.3, 0], [0.3, 0.12], [0.24, 0.14], [0.16, 6.75], [0, 6.75]], 12));
  b.use(CREAM, still);
  for (const y of [2.2, 3.0]) b.move(0, y, 0, () => b.lathe([[0.232, 0], [0.226, 0.3]], 12));
  b.use(IRON, still);
  for (const s of [-1, 1]) b.tube([[s * 0.13, 0.5, 0.33], [s * 0.13, 6.6, 0.26]], 0.018, 5);
  for (let k = 0; k < 16; k++) b.tube([[-0.13, 0.8 + k * 0.37, 0.325 - k * 0.0043], [0.13, 0.8 + k * 0.37, 0.325 - k * 0.0043]], 0.013, 4);
  return b.build(0.3);
};

/** The slope at each way in: where it starts, which way it goes down, and how wide it is. */
const RAMPS: [number, number, number, number][] = [[0, -LONG, Math.PI, 1.6], [WIDE, 1.2, Math.PI / 2, 2.8], [-WIDE, 1.2, -Math.PI / 2, 2.8]];
const POSTS: [number, number][] = [-1, 1].flatMap((s) => [-4.7, 4.7].map((z): [number, number] => [s * 3.95, z]));

const liftStation = (): MeshData => {
  const b = new Builder(1304);
  // The floor.
  b.use('#a9a49a', { vary: 0.05 }).move(0, -0.9, 0, () => b.box(WIDE * 2 - 0.2, 0.9 + DECK - 0.08, LONG * 2 - 0.2, { bevel: 0.03 }));
  const planks = 26;
  for (let k = 0; k < planks; k++) {
    const d = (LONG * 2) / planks;
    b.use(k % 3 ? WOOD_PALE : '#bd8f5c', { vary: 0.06, snow: 0.12 }).move((b.random() - 0.5) * 0.05, DECK - 0.09, -LONG + (k + 0.5) * d, () => b.box(WIDE * 2 + 0.06, 0.09, d * 0.95, { bevel: 0.012 }));
  }
  // Where not to stand.
  for (const s of [-1, 1]) for (const x of [0.86, 2.66]) {
    for (let k = 0; k < 14; k++) b.use(k % 2 ? YELLOW : '#3b3944', still).move(s * x, DECK - 0.004, -3.2 + ((k + 0.5) * 8.3) / 14, () => b.box(0.09, 0.012, 8.3 / 14, { bevel: 0 }));
  }
  for (const [x, z, yaw, w] of RAMPS) b.move(x, 0, z, () => b.turn(yaw, () => {
    for (let k = 0; k < 6; k++) {
      const at = 0.02 + (k + 0.5) * 0.3;
      b.use(WOOD_PALE, { vary: 0.07, snow: 0.3 }).move(0, DECK - 0.035 - at * 0.31, at, () => b.pitch(0.3, () => b.box(w, 0.07, 0.29, { bevel: 0.01, middle: true })));
    }
    for (const s of [-1, 1]) {
      b.use(WOOD_DARK, { snow: 0.4 }).tube([[s * (w / 2), DECK, 0], [s * (w / 2), DECK + 0.85, 0]], 0.05, 7);
      b.tube([[s * (w / 2), -0.15, 1.7], [s * (w / 2), 0.85, 1.7]], 0.05, 7);
      b.use(WOOD, { snow: 0.4 }).tube([[s * (w / 2), DECK + 0.78, 0], [s * (w / 2), 0.8, 1.7]], 0.036, 6);
    }
  }));
  // The frame.
  for (const [x, z] of POSTS) {
    b.use('#a9a49a', { vary: 0.05 }).move(x, DECK, z, () => b.box(0.52, 0.42, 0.52, { bevel: 0.04, taper: 0.9 }));
    b.use(WOOD, { vary: 0.05, snow: 0.1 }).move(x, DECK, z, () => b.box(0.3, 4.5, 0.3, { bevel: 0.03 }));
    for (const d of [-1, 1]) if (Math.abs(z + d * 0.9) < 4.7) b.use(WOOD_DARK, still).tube([[x, 4.0, z], [x, 4.85, z + d * 0.95]], 0.075, 5);
    b.use(WOOD_DARK, still).tube([[x, 4.0, z], [x - Math.sign(x) * 0.95, 4.85, z]], 0.075, 5);
  }
  for (const s of [-1, 1]) b.use(WOOD, { vary: 0.05, snow: 0.1 }).move(s * 3.95, 4.9, 0, () => b.box(0.32, 0.3, 11, { bevel: 0.03 }));
  for (const z of [-4.7, 0, 4.7]) b.use(WOOD, { vary: 0.05, snow: 0.1 }).move(0, 4.86, z, () => b.box(8.7, 0.32, 0.3, { bevel: 0.03 }));
  b.move(0, DECK + DROP, 0, () => { for (const s of [-1, 1]) for (const z of [-0.0, 4.4]) b.move(0, 0, z, () => rollers(b, s * LANE, 1.1)); });
  // The roof, a snowflake on both ends.
  b.move(0, 5.18, 0, () => b.turn(Math.PI / 2, () => b.size(5, 5, 5, () => gable(b, 2.16, 1.8, 0.36, 0.1, { cover: '#ffffff', tint: 1, cols: 15, rows: 6, loft: '#efe0c0' }))));
  for (const s of [-1, 1]) b.move(0, 5.85, s * 5.43, () => {
    b.use('#3f8fd0', still).turn(s > 0 ? 0 : Math.PI, () => { b.pitch(Math.PI / 2, () => b.cylinder(0.56, 0.56, 0.05, 24)); });
    b.use('#ffffff', still).move(0, 0, s * 0.055, () => {
      for (let k = 0; k < 6; k++) b.roll((k * Math.PI) / 3, () => {
        b.move(0, 0.21, 0, () => b.box(0.075, 0.42, 0.03, { bevel: 0, middle: true }));
        for (const d of [-1, 1]) b.move(d * 0.06, 0.32, 0, () => b.roll(-d * 0.9, () => b.box(0.05, 0.16, 0.028, { bevel: 0, middle: true })));
      });
    });
  });
  // Lanterns, a clock that has stopped, and skis somebody will come back for.
  for (const z of [-2.6, 2.6]) for (const s of [-1, 1]) b.move(s * 3.3, 4.2, z, () => {
    b.use(IRON, still).tube([[0, 0.7, 0], [0, 0.22, 0]], 0.014, 4).move(0, 0.17, 0, () => b.cylinder(0.15, 0.02, 0.12, 8));
    b.use('#ffd98a', { ...still, glow: 3 }).move(0, 0.06, 0, () => b.ball(0.1, 0.13, 0.1, { detail: 2 }));
  });
  b.move(3.76, 2.6, -4.7, () => b.turn(-Math.PI / 2, () => b.pitch(Math.PI / 2, () => {
    b.use(WOOD_DARK, still).cylinder(0.36, 0.36, 0.07, 20);
    b.use(CREAM, still).move(0, 0.071, 0, () => b.cylinder(0.31, 0.31, 0.01, 20));
    b.use('#3b3944', still).move(0, 0.085, -0.1, () => b.box(0.035, 0.01, 0.22, { bevel: 0 })).move(0.06, 0.085, 0.03, () => b.turn(1.1, () => b.box(0.045, 0.01, 0.17, { bevel: 0 })));
  })));
  [RED, '#3f8fd0'].forEach((c, k) => b.move(-3.62, DECK, -4.62 + k * 0.24, () => b.roll(0.1 + k * 0.03, () => {
    b.use(c, still).box(0.03, 1.75, 0.1, { bevel: 0.008 });
    b.move(0, 1.74, 0, () => b.roll(-0.5, () => b.box(0.028, 0.22, 0.09, { bevel: 0.01, taper: 0.4 })));
    b.use('#3b3944', still).move(0.03, 0.8, 0, () => b.box(0.05, 0.22, 0.08, { bevel: 0.01 }));
  })));
  for (const [x, z] of [[-3.75, 3.6], [3.75, 3.6]]) b.move(x, DECK, z, () => {
    b.use(WOOD, { vary: 0.06 }).box(0.42, 0.34, 1.3, { bevel: 0.02 });
    for (let k = 0; k < 9; k++) b.use(['#ff6a5a', '#ffd24a', '#ffffff'][k % 3], { ...still, snow: 0.6 }).move((b.random() - 0.5) * 0.24, 0.4 + b.random() * 0.08, -0.52 + k * 0.13, () => b.ball(0.085, 0.07, 0.085, { detail: 1 }));
    b.use('#57a645', { ...still, snow: 0.5 }).move(0, 0.33, 0, () => b.box(0.36, 0.06, 1.22, { bevel: 0.02 }));
  });
  return b.build(0.5);
};

/** What one bumps into there. */
export const stationBody = (): MeshData => {
  const b = new Builder(1);
  b.use('#ffffff').move(0, -0.9, 0, () => b.box(WIDE * 2, 0.9 + DECK, LONG * 2, { bevel: 0 }));
  for (const [x, z, yaw, w] of RAMPS) b.move(x, 0, z, () => b.turn(yaw, () => {
    const [h, l] = [w / 2, 1.75];
    b.face([[-h, DECK, 0], [-h, -0.05, l], [h, -0.05, l], [h, DECK, 0]]);
    for (const s of [-1, 1]) b.move(s * (w / 2), 0, 0.85, () => b.box(0.1, 1.2, 1.7, { bevel: 0 }));
  }));
  for (const [x, z] of POSTS) b.move(x, DECK, z, () => b.box(0.4, 4.5, 0.4, { bevel: 0 }));
  for (const x of [-3.75, 3.75]) b.move(x, DECK, 3.6, () => b.box(0.42, 0.4, 1.3, { bevel: 0 }));
  const [e, r] = [4.95, 1.98];
  for (const s of [-1, 1]) {
    const roof: Vec3[] = [[s * e, 5.0, -5.9], [0, 5.15 + r, -5.9], [0, 5.15 + r, 5.9], [s * e, 5.0, 5.9]];
    b.face(roof).face([...roof].reverse());
  }
  return b.build(0);
};

/** The same for a pylon, whose foot grows with it. */
export const mastBody = (): MeshData => {
  const b = new Builder(1);
  b.use('#ffffff').move(0, -1.6, 0, () => b.box(1.3, 1.95, 1.3, { bevel: 0, taper: 0.8 }));
  b.move(0, 0.3, 0, () => b.box(0.44, 6.7, 0.44, { bevel: 0 }));
  return b.build(0);
};

/** At both ends: the motor under the big wheel. */
const liftDrive = (): MeshData => {
  const b = new Builder(1305);
  b.use('#a9a49a', { vary: 0.05, snow: 0.1 }).box(1.1, 0.3, 1.1, { bevel: 0.04 });
  b.use('#3f8a7a', still).move(0, 0.3, 0, () => b.box(0.86, 0.9, 0.86, { bevel: 0.06 }));
  b.use(YELLOW, still).move(0, 0.56, 0, () => b.box(0.88, 0.16, 0.88, { bevel: 0.02 }));
  b.use(IRON, still).move(0, 1.2, 0, () => b.lathe([[0.26, 0], [0.2, 0.12], [0.16, 2.1], [0, 2.1]], 12));
  b.use(RED, { ...still, glow: 3 }).move(0.3, 1.2, 0.3, () => b.ball(0.07, 0.09, 0.07, { detail: 2 }));
  b.use(IRON, still);
  for (let k = 0; k < 4; k++) b.move(0, 0.84 + k * 0.08, 0.435, () => b.box(0.5, 0.03, 0.01, { bevel: 0 }));
  return b.build(0.4);
};

/** The wheel that turns the whole line round, lying flat at the height of the rope. */
const liftWheel = (): MeshData => {
  const b = new Builder(1306);
  const r = LANE - 0.06;
  b.use(RED, still).lathe([[r - 0.14, -0.07], [r + 0.03, -0.09], [r, 0], [r + 0.03, 0.09], [r - 0.14, 0.07], [r - 0.14, -0.07]], 40);
  b.use(YELLOW, still);
  for (let k = 0; k < 6; k++) b.turn((k / 6) * Math.PI * 2, () => b.move(0, -0.04, r / 2, () => b.box(0.12, 0.08, r - 0.1, { bevel: 0.015 })));
  b.use(IRON, still).move(0, -0.13, 0, () => b.cylinder(0.3, 0.26, 0.26, 14));
  return b.build(0.2);
};

/** One metre of rope, stretched as far as it goes. */
const liftRope = (): MeshData => new Builder(1307).use('#4a4d55', still).tube([[0, 0, -0.5], [0, 0, 0.5]], 0.035, 6).build(0);

export const LIFTS: Record<string, () => MeshData> = { liftCabin, liftHead, liftMast, liftStation, liftDrive, liftWheel, liftRope };
