import { clamp, lerp, type Vec3 } from '../engine/math.ts';
import { Builder, mix, type MeshData } from '../engine/mesh.ts';
import { dim, INK, lift, limb, lump, matte, still, wet, write } from './anatomy.ts';
import * as greens from './greens.ts';
import { STRAW, WOOD, WOOD_DARK, WOOD_PALE } from './homes.ts';

/**
 * The stalls of the square, under their striped cloth (tint 1). All three share the same frame: a slope of crates in
 * front, the counter at 0.19, two steps behind. What can be pinched lies on the counter at x ±0.054 and ±0.163,
 * z 0.054 (`scatter` in props.rs): keep those four places flat, and nothing above them below the cloth.
 */

const COUNTER = 0.19;
const [LOW, HIGH] = [0.235, 0.285];
/** What lies in a heap is drawn with fewer triangles. */
export const HEAP = 0.36;
const PLACES = [-0.163, -0.054, 0.054, 0.163] as const;
const plank = { bevel: 0.004 } as const;
const slat = { bevel: 0 } as const;

type Draw = (k: number) => void;

// ------------------------------------------------------------- what holds the goods

/** A crate of thin boards on y = 0, filled with straw up to `full`. */
export const crate = (b: Builder, w: number, d: number, h: number, wood = WOOD_PALE, full = 0.55): void => {
  const t = 0.005;
  b.use(STRAW, { vary: 0.03, snow: 0 }).box(w - t, h * full, d - t, slat);
  for (const s of [1, -1]) for (let q = 0; q < 2; q++) {
    b.use(wood, { vary: 0.09 });
    b.move(0, h * (0.04 + q * 0.5), s * (d / 2), () => b.box(w + t, h * 0.42, t, slat));
    b.move(s * (w / 2), h * (0.04 + q * 0.5), 0, () => b.box(t, h * 0.42, d - t, slat));
  }
  b.use(dim(wood, 0.16), { vary: 0.05 });
  for (const x of [1, -1]) for (const z of [1, -1]) b.move(x * (w / 2 - 0.006), 0, z * (d / 2 - 0.006), () => b.box(0.01, h * 1.04, 0.01, slat));
};
/** Round things side by side in a rectangle, a second layer in the hollows of the first. */
export const heap = (b: Builder, w: number, d: number, r: number, draw: Draw, o: { y?: number; layers?: number } = {}): void => {
  const [nx, nz] = [Math.max(1, Math.round(w / (r * 2.02))), Math.max(1, Math.round(d / (r * 1.95)))];
  let k = 0;
  for (let q = 0; q < (o.layers ?? 2); q++) for (let x = 0; x < nx - q; x++) for (let z = 0; z < nz - q; z++) {
    const at = (n: number, i: number, long: number): number => (i - (n - q - 1) / 2) * (long / n) + (b.random() - 0.5) * r * 0.25;
    b.move(at(nx, x, w), (o.y ?? 0) + r * (0.75 + q * 1.25) + b.random() * r * 0.15, at(nz, z, d), () => b.turn(b.random() * 6.28, () => b.pitch((b.random() - 0.5) * 0.9, () => draw(k++))));
  }
};
/** A basket of osier, its weave painted; `r` at the rim. */
const basket = (b: Builder, r: number, h: number, o: { color?: string; handle?: boolean; full?: number } = {}): void => {
  const { color = '#c08a4e', handle = false, full = 0.7 } = o;
  const around = 18;
  const ring = (q: number, y: number): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const a = (s / around) * Math.PI * 2; return [Math.sin(a) * r * q, y * h, Math.cos(a) * r * q]; });
  const rows = [[0.72, 0], [0.8, 0.2], [0.86, 0.4], [0.91, 0.6], [0.95, 0.8], [0.98, 0.96]] as const;
  b.use('#ffffff', matte).skin(rows.map(([q, y]) => ring(q, y)), (q, s) => ((q + s) % 2 ? dim(color, 0.3) : lift(color, 0.16)));
  b.use(lift(color, 0.1), matte).lathe([[r * 0.93, h * 0.92], [r * 1.04, h * 0.94], [r * 1.04, h * 1.06], [r * 0.93, h * 1.08], [r * 0.9, h * 0.98]], around);
  b.use(STRAW, matte).move(0, h * full, 0, () => b.lathe([[r * 0.92, 0], [0, h * 0.06]], 12));
  if (handle) b.use(color, matte).tube(Array.from({ length: 9 }, (_, k): Vec3 => { const a = (k / 8) * Math.PI; return [Math.cos(a) * r * 0.98, h + Math.sin(a) * r * 1.15, 0]; }), r * 0.07, 5);
};
/** A flat tray lined with straw: the place where one fruit waits for its thief. */
const nest = (b: Builder, x: number, z = 0.054): void => {
  b.move(x, COUNTER, z, () => {
    b.use('#b98246', { vary: 0.05, snow: 0 }).lathe([[0.03, 0], [0.038, 0.011], [0.041, 0.013], [0.037, 0.014], [0.033, 0.006], [0, 0.006]], 14);
    b.use(STRAW, matte).move(0, 0.0065, 0, () => b.lathe([[0.034, 0], [0.024, 0.002], [0, 0.001]], 12));
    for (let k = 0; k < 9; k++) { const a = k * 2.4; b.use(k % 2 ? '#f0d28a' : '#c99f4c', matte).blade([Math.sin(a) * 0.012, 0.009, Math.cos(a) * 0.012], [Math.cos(a), 0.12, Math.sin(a) * 1.2], 0.03, 0.0035, [0, 1, 0], 1, 0); }
  });
};
/** A slate with its price in chalk, on a stick planted at the origin. */
const slate = (b: Builder, text: string, o: { stick?: number; lean?: number; turn?: number } = {}): void => {
  const { stick = 0.03, lean = -0.12, turn = 0 } = o;
  b.turn(turn, () => b.pitch(lean, () => {
    if (stick) b.use(WOOD_PALE, matte).box(0.004, stick + 0.01, 0.003, slat);
    b.move(0, stick + 0.017, 0, () => {
      b.use(WOOD, { vary: 0.04, snow: 0 }).box(0.056, 0.038, 0.004, { bevel: 0.0015, middle: true });
      b.use('#2c3f3b', still).move(0, 0, 0.0014, () => b.box(0.048, 0.03, 0.004, { bevel: 0, middle: true }));
      b.move(0, 0, 0.0038, () => write(b, text, 0.02, 0.0034, '#fbf6e6'));
    });
  }));
};
/** A burlap sack, its collar rolled, `r` wide and `h` high. */
const sack = (b: Builder, rx: number, rz: number, h: number, draw: Draw): void => {
  b.size(rx, h, rz, () => {
    b.use('#ffffff', matte);
    greens.turned(b, [[0, 0], [0.86, 0.0], [1.0, 0.16], [0.98, 0.42], [0.9, 0.66], [0.86, 0.82], [1.0, 0.86], [1.04, 0.95], [0.94, 1.0], [0.8, 0.94], [0.76, 0.84]], (f, a) => mix(mix('#cfa86a', '#a9814a', clamp(0.5 + 0.5 * Math.sin(a * 9 + f * 7) * Math.sin(f * 24), 0, 1) * 0.6), '#e6c78e', f > 0.62 ? 0.5 : 0), 22, 18, (f, a) => 1 + 0.045 * Math.sin(a * 5 + f * 6) * (1 - f));
    b.use('#9a6f3c', matte).move(0, 0.84, 0, () => b.lathe([[0.8, 0], [0, 0.02]], 12));
  });
  // A darn, for a sack that has seen others.
  b.move(rx * 0.3, h * 0.24, rz * 0.99, () => b.roll(0.12, () => {
    b.use('#8fb0c0', matte).box(0.034, 0.03, 0.004, { bevel: 0.001, middle: true });
    b.use('#fff3dd', still);
    for (let k = 0; k < 4; k++) for (const s of [1, -1]) b.move(-0.012 + k * 0.008, s * 0.014, 0.0025, () => b.box(0.0016, 0.007, 0.001, { bevel: 0, middle: true }));
  }));
  b.move(0, h * 0.92, 0, () => { for (let k = 0; k < 8; k++) { const [a, d] = [k * 2.4, k ? 0.58 : 0]; b.move(Math.sin(a) * rx * d, (k ? 0 : 0.016) + b.random() * 0.006, Math.cos(a) * rz * d, () => b.turn(k * 1.3, () => draw(k))); } });
};
/** The scales of an honest shop: two brass pans on an enamel body, one lower than the other. */
const scales = (b: Builder, color: string, goods: () => void): void => {
  b.use(color, { vary: 0, snow: 0, glow: 5 });
  b.box(0.1, 0.012, 0.044, { bevel: 0.004 });
  b.move(0, 0.01, 0, () => b.box(0.084, 0.026, 0.032, { bevel: 0.007, taper: 0.72 }));
  b.use('#fff3dd', still).move(0, 0.022, 0.0165, () => b.pitch(-0.12, () => b.slab([[-0.017, -0.009], [0.017, -0.009], [0.012, 0.009], [-0.012, 0.009]], 0.002)));
  b.use(INK, still).move(0.002, 0.022, 0.0185, () => b.roll(-0.3, () => b.box(0.0016, 0.014, 0.001, { bevel: 0, middle: true })));
  b.use('#d9a441', wet);
  b.move(0, 0.036, 0, () => b.roll(-0.09, () => b.box(0.12, 0.006, 0.01, { bevel: 0.002, middle: true })));
  for (const s of [1, -1]) b.move(s * 0.054, 0.037 - s * 0.005, 0, () => {
    b.use('#c08a2e', wet).cylinder(0.003, 0.003, 0.014, 6);
    b.use('#f0c25a', wet).move(0, 0.013, 0, () => b.lathe([[0, 0], [0.02, 0.001], [0.034, 0.007], [0.036, 0.012], [0.032, 0.0095], [0.018, 0.004], [0, 0.003]], 16));
    b.move(0, 0.017, 0, () => {
      if (s > 0) return goods();
      for (const [x, z, r, h] of [[-0.009, 0.004, 0.008, 0.016], [0.009, 0.006, 0.006, 0.011], [0.002, -0.01, 0.0045, 0.008]] as const) b.use('#b9802c', wet).move(x, 0, z, () => b.lathe([[0, 0], [r, 0], [r, h * 0.7], [r * 0.4, h * 0.78], [r * 0.5, h], [0, h]], 9));
    });
  });
};
/** Whatever hangs along a rope, evenly, `n` times. */
const string = (b: Builder, from: Vec3, to: Vec3, sag: number, n: number, draw: (k: number) => void, color = '#8a6a44'): void => {
  const at = (f: number): Vec3 => [lerp(from[0], to[0], f), lerp(from[1], to[1], f) - sag * 4 * f * (1 - f), lerp(from[2], to[2], f)];
  b.use(color, matte).tube(Array.from({ length: 11 }, (_, k) => at(k / 10)), 0.0022, 4);
  for (let k = 0; k < n; k++) { const p = at((k + 0.5) / n); b.move(p[0], p[1], p[2], () => draw(k)); }
};
const bulb = (b: Builder): void => {
  b.use('#4a4048', still).cylinder(0.0045, 0.0045, -0.008, 6);
  b.use('#ffd27a', { glow: 3, snow: 0 }).move(0, -0.018, 0, () => lump(b, [0.0095, 0.012, 0.0095], '#ffd98a', { rows: 5, around: 8 }));
};

// ------------------------------------------------------------- the frame

/** Posts, counter and steps. `panel` is the colour of the front boards, `gap` leaves room on the left for something tall. */
const frame = (b: Builder, panel: string, gap: boolean): void => {
  for (const x of [-0.27, 0.27]) {
    for (const z of [-0.17, 0.17]) {
      b.use(WOOD, { vary: 0.04 }).move(x, -0.05, z, () => b.box(0.034, z > 0 ? 0.535 : 0.622, 0.034, { bevel: 0.006 }));
      b.use(WOOD_DARK).move(x, -0.05, z, () => b.box(0.035, 0.085, 0.035, { bevel: 0.006 }));
    }
    // Rails and braces up in the cloth.
    b.use(WOOD_DARK, { vary: 0.04 });
    b.move(x, 0.528, 0, () => b.pitch(0.28, () => b.box(0.016, 0.018, 0.38, { bevel: 0.004, middle: true })));
    b.move(x - Math.sign(x) * 0.036, 0.448, 0.17, () => b.roll(-Math.sign(x) * 0.78, () => b.box(0.014, 0.085, 0.014, { bevel: 0.003, middle: true })));
    // The cheeks of the counter: boards and a batten.
    b.move(x - Math.sign(x) * 0.006, 0, 0, () => b.turn(-Math.PI / 2, () => {
      b.use(WOOD_PALE, { vary: 0.05 }).slab([[-0.152, -0.04], [0.16, -0.04], [0.16, 0.088], [0.085, 0.172], [-0.152, 0.172]], 0.012);
    }));
    for (const y of [0.03, 0.1]) b.use(WOOD, { vary: 0.05 }).move(x + Math.sign(x) * 0.002, y, 0, () => b.box(0.01, 0.018, 0.304, plank));
  }
  b.use(WOOD, { vary: 0.04 });
  b.move(0, 0.468, 0.17, () => b.box(0.52, 0.026, 0.024, { bevel: 0.005, middle: true }));
  b.move(0, 0.568, -0.17, () => b.box(0.52, 0.026, 0.024, { bevel: 0.005, middle: true }));
  b.move(0, 0.44, -0.17, () => b.box(0.52, 0.016, 0.016, { bevel: 0.003, middle: true }));
  // Front boards, under the slope; back boards.
  const left = gap ? -0.125 : -0.254;
  const n = gap ? 7 : 9;
  const wide = (0.254 - left) / n;
  for (let k = 0; k < n; k++) b.use(panel, { vary: 0.06 }).move(left + (k + 0.5) * wide, -0.04, 0.16, () => b.box(wide * 0.96, 0.134, 0.01, plank));
  b.use(dim(panel, 0.5), matte).move((left + 0.254) / 2, -0.03, 0.15, () => b.box(0.25 - left, 0.12, 0.008, slat));
  b.use(WOOD, { vary: 0.03 }).move((left + 0.254) / 2, 0.088, 0.162, () => b.box(0.254 - left, 0.014, 0.018, plank));
  if (gap) {
    b.use(WOOD_PALE, { vary: 0.05 }).move(left, -0.04, 0.12, () => b.box(0.01, 0.17, 0.08, plank));
    b.use(dim(WOOD_PALE, 0.25), { vary: 0.05 }).move(-0.19, -0.04, 0.08, () => b.box(0.125, 0.212, 0.008, slat));
  }
  for (let k = 0; k < 6; k++) b.use(WOOD_PALE, { vary: 0.07 }).move(-0.2125 + k * 0.085, -0.04, -0.15, () => b.box(0.083, 0.225 + (k % 2) * 0.004, 0.01, slat));
  // The counter, then the steps.
  for (let k = 0; k < 3; k++) b.use(WOOD_PALE, { vary: 0.05 }).move(0, COUNTER - 0.018, 0.0725 - k * 0.0785, () => b.box(0.56, 0.018, 0.077, plank));
  b.use(WOOD, { vary: 0.03 }).move(0, COUNTER - 0.034, 0.105, () => b.box(0.5, 0.032, 0.012, plank));
  for (const [y, z, d] of [[LOW, -0.034, 0.074], [HIGH, -0.111, 0.08]] as const) {
    b.use(dim(WOOD_PALE, 0.08), { vary: 0.04 }).move(0, COUNTER, z, () => b.box(0.5, y - COUNTER - 0.009, d - 0.01, slat));
    b.use(WOOD_PALE, { vary: 0.05 }).move(0, y - 0.01, z, () => b.box(0.515, 0.01, d, { bevel: 0.003 }));
  }
};
/**
 * A cloth stretched between two rails, `w` wide and `d` deep, front edge down: it sags in between, and every stripe
 * ends in a scallop with its braid. `stripe` gives a colour, and a tint for those that take the one of the stall.
 */
export const awning = (b: Builder, w: number, d: number, stripes: number, stripe: (s: number) => readonly [string, 0 | 1], o: { sag?: number; drop?: number } = {}): void => {
  const { sag = 0.016, drop = 0.056 } = o;
  const rows = 6;
  const wide = w / stripes;
  const braid = { vary: 0, sway: 0.005, snow: 0 } as const;
  b.pitch(0.28, () => {
    for (let s = 0; s < stripes; s++) {
      const x0 = -w / 2 + s * wide;
      const [color, tint] = stripe(s);
      const stuff = { tint, vary: 0, sway: 0.005 } as const;
      const sheet = (down: number): Vec3[][] => Array.from({ length: rows + 1 }, (_, r) => Array.from({ length: 5 }, (_, c) => [x0 + (c / 4) * wide, wide * 0.04 * Math.sin((c / 4) * Math.PI) - sag * Math.sin((r / rows) * Math.PI) - down, d * (0.5 - r / rows)]));
      const tone = (r: number): string => mix(color, dim(color, 0.12), Math.sin((r / rows) * Math.PI) * 0.6);
      b.use('#ffffff', stuff).skin(sheet(0), tone);
      b.skin(sheet(0.006).map((r) => [...r].reverse()), (r) => dim(tone(r), 0.12));
      b.skin([0.006, 0].map((down) => [...sheet(down)[rows]].reverse()), () => dim(color, 0.08));
      b.use(color, stuff).move(x0 + wide / 2, 0, d / 2, () => b.pitch(-0.28, () => {
        const round = Array.from({ length: 9 }, (_, k): readonly [number, number] => { const a = Math.PI + (k / 8) * Math.PI; return [Math.cos(a) * wide * 0.49, -drop * 0.36 + Math.sin(a) * drop * 0.64]; });
        b.slab([[wide / 2, 0.003], [-wide / 2, 0.003], ...round], 0.005);
        b.use('#f2c14e', braid).tube(round.map(([x, y]): Vec3 => [x, y, 0.001]), 0.0036, 4);
      }));
    }
    for (const x of [-w / 2, w / 2]) b.use('#f2c14e', braid).tube(Array.from({ length: rows + 1 }, (_, r): Vec3 => [x, -0.003 - sag * Math.sin((r / rows) * Math.PI), d * (0.5 - r / rows)]), 0.0045, 4);
  });
};
/** A crate laid on the slope, at the front of the stall. */
const slope = (b: Builder, x: number, w: number, draw: () => void, wood?: string): void => {
  b.move(x, 0.125, 0.128, () => b.pitch(0.61, () => { crate(b, w, 0.098, 0.03, wood); b.move(0, 0.016, 0, draw); }));
};
/** A crate on the upper step, tilted towards the street. */
const shelf = (b: Builder, x: number, w: number, draw: () => void, wood?: string): void => {
  b.move(x, HIGH + 0.012, -0.112, () => b.pitch(0.36, () => { crate(b, w, 0.078, 0.03, wood); b.move(0, 0.017, 0, draw); }));
};
/** Long things laid side by side, heads to the street. */
const row = (b: Builder, w: number, n: number, r: number, draw: Draw, o: { layers?: number; turn?: number } = {}): void => {
  for (let q = 0; q < (o.layers ?? 1); q++) for (let k = 0; k < n - q; k++) b.move((k - (n - q - 1) / 2) * (w / n), r * (1 + q * 1.6), 0, () => b.turn((o.turn ?? 0) + (b.random() - 0.5) * 0.28, () => draw(k + q * n)));
};
/** An emblem painted on the front boards. */
const sign = (b: Builder, x: number, back: string, draw: () => void): void => {
  b.move(x, 0.046, 0.166, () => b.size(0.84, 0.84, 1, () => {
    b.use(back, matte).pitch(Math.PI / 2, () => b.lathe([[0.043, -0.004], [0.043, 0.002], [0.038, 0.004], [0, 0.004]], 20));
    b.use('#f2c14e', wet).pitch(Math.PI / 2, () => b.lathe([[0.038, 0.003], [0.041, 0.006], [0.045, 0.003], [0.045, -0.003]], 20));
    b.move(0, 0, 0.004, () => b.size(1, 1, 0.3, draw));
  }));
};

// ------------------------------------------------------------- the three trades

/** Everything green, and what is red to go with it. */
const kitchenGarden = (b: Builder): void => {
  frame(b, '#5f9a6a', true);
  b.move(-0.19, -0.006, 0.133, () => sack(b, 0.056, 0.05, 0.172, (k) => greens.potato(b, 0.021, HEAP, k)));
  slope(b, -0.061, 0.118, () => heap(b, 0.108, 0.088, 0.0195, () => greens.tomato(b, 0.0195, HEAP)));
  slope(b, 0.066, 0.118, () => row(b, 0.112, 6, 0.0125, (k) => b.move(0, 0, -0.004, () => greens.carrot(b, 0.105, HEAP, k % 4 === 3 ? '#f0a03a' : undefined)), { layers: 2 }));
  slope(b, 0.193, 0.118, () => {
    for (const x of [-0.036, 0, 0.036]) b.move(x, 0.012, 0.012, () => {
      for (let k = 0; k < 4; k++) b.move((k - 1.5) * 0.008, (k % 2) * 0.011, 0, () => b.turn((k - 1.5) * 0.16 + Math.PI, () => greens.radish(b, 0.07, HEAP)));
      b.use('#e8c86a', matte).move(0, 0.007, -0.004, () => b.pitch(Math.PI / 2, () => b.lathe([[0.012, -0.0015], [0.0135, 0], [0.012, 0.0015]], 9)));
    });
  }, '#d9b27a');
  for (const x of PLACES) nest(b, x);
  // Lower step: cabbages and salads.
  b.move(-0.215, LOW + 0.03, -0.034, () => greens.cabbage(b, 0.04, 0.5));
  b.move(-0.128, LOW + 0.03, -0.036, () => b.turn(1.1, () => greens.cabbage(b, 0.038, 0.5, '#9a5a9e')));
  b.move(-0.042, LOW + 0.024, -0.034, () => greens.lettuce(b, 0.042, 0.4));
  b.move(0.046, LOW + 0.026, -0.036, () => b.turn(0.6, () => greens.cauliflower(b, 0.04, 0.4)));
  b.move(0.185, LOW, -0.034, () => b.turn(-0.12, () => scales(b, '#d8402f', () => b.move(0, 0.013, 0, () => greens.tomato(b, 0.015, HEAP)))));
  // Upper step.
  shelf(b, -0.17, 0.15, () => row(b, 0.142, 6, 0.012, () => b.move(0, 0, 0.012, () => greens.leek(b, 0.15, HEAP)), { layers: 2, turn: Math.PI }));
  shelf(b, 0, 0.15, () => row(b, 0.145, 4, 0.0165, () => greens.eggplant(b, 0.1, HEAP), { layers: 2, turn: Math.PI }));
  shelf(b, 0.17, 0.15, () => heap(b, 0.14, 0.072, 0.0185, (k) => greens.pepper(b, 0.02, HEAP, ['#e8352c', '#ffc22e', '#5da83c'][k % 3])));
  for (const [x, text] of [[-0.09, '2o'], [0.09, '3o']] as const) b.move(x, HIGH + 0.03, -0.085, () => slate(b, text, { stick: 0.034 }));
  b.move(-0.001, 0.142, 0.158, () => slate(b, '1o', { stick: 0.004, lean: -0.3 }));
  b.move(0.128, 0.142, 0.158, () => slate(b, '2o', { stick: 0.004, lean: -0.3 }));
  b.move(-0.2, 0.088, 0.183, () => slate(b, '5o', { stick: 0, lean: -0.05 }));
  sign(b, 0.066, '#fff3dd', () => b.roll(-0.7, () => b.pitch(Math.PI / 2, () => greens.carrot(b, 0.066, HEAP))));
  // What hangs: onions and garlic.
  b.move(-0.232, 0.468, 0.168, () => greens.plait(b, 0.17, 0.0165, 9, HEAP));
  b.move(0.234, 0.468, 0.168, () => { for (let k = 0; k < 6; k++) b.move((k % 2 ? 1 : -1) * 0.009, -0.03 - k * 0.018, 0.004, () => b.roll((k % 2 ? -1 : 1) * 0.5, () => greens.garlic(b, 0.0135, HEAP))); b.use('#d8bd78', matte).tube([[0, 0, 0], [0, -0.13, 0]], 0.004, 4); });
  string(b, [-0.25, 0.474, 0.186], [0.25, 0.474, 0.186], 0.03, 8, () => bulb(b));
};

/** A flower: a ring of petals around a heart, facing +y, on a stem that goes down from it. */
const flower = (b: Builder, r: number, petal: string, heart: string, down: number, n = 7): void => {
  b.use('#5a9a48', matte).tube([[0, -down, 0], [0, 0, 0]], 0.0018, 3);
  for (let k = 0; k < n; k++) { const a = (k / n) * Math.PI * 2; b.use(k % 2 ? petal : lift(petal, 0.16), { ...matte, sway: 0.003 }).blade([0, 0, 0], [Math.sin(a), 0.4, Math.cos(a)], r, r * 0.85, [0, 1, 0], 1, 0.003, r * 0.16); }
  b.use('#ffffff', matte);
  lump(b, [r * 0.36, r * 0.24, r * 0.36], heart, { rows: 4, around: 7 });
};
const bouquet = (b: Builder, tin: string, colors: ReadonlyArray<readonly [string, string]>): void => {
  b.use(tin, { vary: 0, snow: 0, glow: 5 }).lathe([[0, 0], [0.022, 0], [0.027, 0.045], [0.03, 0.05], [0.026, 0.05], [0, 0.044]], 14);
  for (let k = 0; k < 9; k++) {
    const [a, d] = [k * 2.4, k ? 0.012 + (k % 3) * 0.008 : 0];
    const [petal, heart] = colors[k % colors.length];
    b.move(Math.sin(a) * d, 0.05, Math.cos(a) * d, () => b.pitch(Math.cos(a) * d * 22, () => b.roll(-Math.sin(a) * d * 22, () => b.move(0, 0.045 - d * 0.5 + (k % 2) * 0.008, 0, () => flower(b, 0.0155, petal, heart, 0.045)))));
  }
  for (let k = 0; k < 6; k++) { const a = k * 1.05; b.use(k % 2 ? '#6aa84a' : '#4f8f42', matte).blade([Math.sin(a) * 0.012, 0.05, Math.cos(a) * 0.012], [Math.sin(a), 0.75, Math.cos(a)], 0.045, 0.016, [0, 1, 0.1], 1, 0.003, 0.006); }
};
/** Hats waiting for a head, each on its stand of height `h`. */
const stand = (b: Builder, h: number, draw: () => void): void => {
  b.use(WOOD_DARK, matte).lathe([[0, 0], [0.024, 0], [0.022, 0.005], [0.005, 0.008], [0.004, h], [0, h]], 12);
  b.move(0, h - 0.012, 0, draw);
};
const topHat = (b: Builder, felt: string, band: string): void => {
  b.use(felt, { vary: 0, snow: 0, glow: 5 }).lathe([[0.026, 0.002], [0.046, 0.003], [0.052, 0.009], [0.047, 0.011], [0.029, 0.007], [0.0265, 0.034], [0.031, 0.058], [0.029, 0.061], [0, 0.06]], 20);
  b.use(band, still).lathe([[0.0288, 0.009], [0.0302, 0.01], [0.0278, 0.022], [0.0268, 0.022]], 20);
};
const boater = (b: Builder): void => {
  b.use('#f0d38a', matte).lathe([[0.028, 0.001], [0.052, 0.002], [0.053, 0.005], [0.03, 0.007], [0.029, 0.026], [0.027, 0.028], [0, 0.028]], 20);
  b.use('#d8402f', still).lathe([[0.0298, 0.007], [0.0312, 0.008], [0.0305, 0.018], [0.0293, 0.019]], 20);
  b.move(0.03, 0.013, 0.006, () => { b.use('#d8402f', still); for (const s of [1, -1]) b.blade([0, 0, 0], [0.4, s * 0.6, 0.6], 0.02, 0.01, [1, 0, 0], 1, 0); });
};
const feathered = (b: Builder): void => {
  b.use('#3f7f5a', matte).lathe([[0.026, 0], [0.042, -0.001], [0.05, 0.007], [0.046, 0.008], [0.03, 0.007], [0.024, 0.03], [0.014, 0.042], [0, 0.04]], 18);
  b.use('#f2c14e', still).lathe([[0.0295, 0.008], [0.031, 0.009], [0.0286, 0.016], [0.0275, 0.016]], 18);
  b.use('#ffffff', matte);
  limb(b, [[0.026, 0.012, 0.012], [0.034, 0.04, 0], [0.028, 0.07, -0.02], [0.012, 0.084, -0.036]], [0.001, 0.007, 0.006, 0.001], (f) => mix('#e4442e', '#ffd86a', f), { around: 5, n: 9, flat: 0.25, up: [1, 0, 0] });
};
/** Fruit and flowers in front; behind, the hats of the man who shares the rent. */
const orchard = (b: Builder): void => {
  frame(b, '#6f8fc0', false);
  slope(b, -0.193, 0.118, () => heap(b, 0.108, 0.088, 0.019, (k) => greens.apple(b, 0.019, HEAP, k % 3 === 1 ? ['#b8cf42', '#e8e07a'] : undefined)), '#c79a66');
  slope(b, -0.0645, 0.118, () => heap(b, 0.108, 0.088, 0.017, () => greens.lemon(b, 0.0165, HEAP)), '#d9b27a');
  slope(b, 0.0645, 0.118, () => heap(b, 0.108, 0.088, 0.013, () => b.pitch(1.3, () => greens.strawberry(b, 0.0145, HEAP)), { layers: 1 }), '#c79a66');
  slope(b, 0.193, 0.118, () => heap(b, 0.108, 0.088, 0.0195, () => greens.orange(b, 0.0195, HEAP)), '#d9b27a');
  // On the counter: melon, grapes, bananas, plums.
  b.move(-0.18, COUNTER, 0.044, () => { b.use(STRAW, matte).lathe([[0.034, 0], [0.036, 0.007], [0.028, 0.012], [0.02, 0.006]], 12); b.move(0, 0.047, 0, () => b.pitch(0.35, () => greens.melon(b, 0.046, 0.6))); });
  b.move(-0.075, COUNTER, 0.05, () => { basket(b, 0.04, 0.026); b.move(0, 0.022, 0, () => heap(b, 0.056, 0.056, 0.0135, () => greens.plum(b, 0.0135, HEAP))); });
  b.move(0.03, COUNTER + 0.012, 0.05, () => b.turn(0.5, () => greens.bananas(b, 0.062, 0.45)));
  b.move(0.125, COUNTER, 0.05, () => { basket(b, 0.042, 0.026, { color: '#a9743e' }); for (const [x, z, c] of [[-0.014, 0.006, '#7a3f9a'], [0.014, -0.004, '#a8c64a']] as const) b.move(x, 0.05, z - 0.016, () => b.pitch(-1.15, () => greens.grapes(b, 0.026, HEAP, c))); });
  b.move(0.215, COUNTER, 0.04, () => bouquet(b, '#8fb4c8', [['#ff7aa8', '#ffd95a'], ['#fff3dd', '#f0a53a']]));
  // Lower step: pears one by one, the scales, more flowers.
  b.move(-0.205, LOW, -0.036, () => bouquet(b, '#d98a5a', [['#ffd23e', '#8a4a24'], ['#ff8a3a', '#7a3a24']]));
  b.move(-0.11, LOW, -0.034, () => { for (const [x, z, y] of [[-0.03, 0.014, 0], [0, 0.016, 0], [0.03, 0.014, 0], [-0.015, -0.012, 0], [0.016, -0.012, 0], [0, 0.002, 0.03]] as const) b.move(x, y + 0.016, z, () => b.turn(x * 60 + 1, () => greens.pear(b, 0.0155, HEAP))); });
  b.move(0.025, LOW, -0.034, () => b.turn(0.1, () => scales(b, '#3f7fa8', () => b.move(0, 0.013, 0, () => greens.apple(b, 0.0145, HEAP)))));
  b.move(0.14, LOW, -0.036, () => bouquet(b, '#9aa8b4', [['#c89aec', '#fff0a8'], ['#7a8af0', '#fff0a8']]));
  // The hatter's end of the shelf.
  b.move(-0.18, HIGH, -0.112, () => stand(b, 0.07, () => b.turn(0.3, () => boater(b))));
  b.move(-0.062, HIGH, -0.112, () => stand(b, 0.055, () => b.roll(0.08, () => topHat(b, '#3b3350', '#e4482e'))));
  b.move(0.06, HIGH, -0.112, () => stand(b, 0.07, () => b.turn(-0.4, () => feathered(b))));
  b.move(0.18, HIGH, -0.112, () => stand(b, 0.055, () => b.roll(-0.1, () => topHat(b, '#8a3f5c', '#f2c14e'))));
  b.move(0.222, LOW, -0.024, () => slate(b, '9o', { stick: 0.012, turn: -0.15 }));
  for (const [x, text] of [[-0.129, '1o'], [0, '2o'], [0.129, '4o']] as const) b.move(x, 0.142, 0.158, () => slate(b, text, { stick: 0.004, lean: -0.3 }));
  sign(b, 0, '#fff3dd', () => b.move(0, -0.004, 0, () => greens.apple(b, 0.024, 0.5)));
  // Flowers along the beam, two baskets of petunias at the ends.
  const petals = [['#ff7aa8', '#ffd95a'], ['#fff3dd', '#f0a53a'], ['#ffb03a', '#a8501e'], ['#b98af0', '#fff0a8']] as const;
  string(b, [-0.25, 0.474, 0.188], [0.25, 0.474, 0.188], 0.034, 13, (k) => { b.pitch(1.35, () => flower(b, 0.0145, petals[k % 4][0], petals[k % 4][1], 0.001, 6)); for (const s of [1, -1]) b.use('#5fa04a', matte).blade([0, 0, 0], [s, -0.3, 0.2], 0.022, 0.011, [0, 0, 1], 1, 0.003); });
  for (const s of [1, -1]) b.move(s * 0.226, 0.375, 0.165, () => {
    for (const a of [0, 2.1, 4.2]) b.use('#8a6a44', matte).tube([[Math.sin(a) * 0.026, 0.02, Math.cos(a) * 0.018], [0, 0.096, 0]], 0.0012, 3);
    b.size(1, 1, 0.75, () => basket(b, 0.028, 0.024, { color: '#a9743e', full: 0.8 }));
    for (let k = 0; k < 6; k++) { const a = k * 1.05; b.move(Math.sin(a) * 0.018, 0.034 + (k % 2) * 0.006, Math.cos(a) * 0.012, () => b.pitch(Math.cos(a) * 0.7, () => b.roll(-Math.sin(a) * 0.7, () => flower(b, 0.0125, petals[(k + (s > 0 ? 1 : 3)) % 4][0], petals[(k + (s > 0 ? 1 : 3)) % 4][1], 0.012, 6)))); }
    for (let k = 0; k < 5; k++) { const a = k * 1.3 + 0.5; b.use('#5fa04a', matte).blade([Math.sin(a) * 0.022, 0.024, Math.cos(a) * 0.016], [Math.sin(a), -0.25, Math.cos(a)], 0.036, 0.012, [0, 1, 0.2], 1, 0.004, 0.022); }
  });
};

/** A jar with its bonnet of gingham, and what floats inside. */
const jar = (b: Builder, inside: string, bonnet: string): void => {
  b.use(inside, wet).lathe([[0, 0], [0.018, 0], [0.021, 0.006], [0.021, 0.03], [0.016, 0.037]], 14);
  b.use(lift(inside, 0.6), still).move(0, 0.013, 0.0205, () => b.box(0.02, 0.012, 0.002, { bevel: 0, middle: true }));
  const around = 16;
  const ring = (r: number, y: number): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const a = (s / around) * Math.PI * 2; const w = r * (1 + (r > 0.02 ? 0.09 * Math.cos(a * 8) : 0)); return [Math.sin(a) * w, y, Math.cos(a) * w]; });
  b.use('#ffffff', matte).skin([ring(0.0165, 0.032), ring(0.0245, 0.029), ring(0.017, 0.037), ring(0.0165, 0.042), ring(0.009, 0.046), ring(0, 0.0465)], (q, s) => ((q + (s >> 1)) % 2 ? bonnet : '#fff6e3'));
  b.use('#e0b85a', still).lathe([[0.017, 0.0355], [0.019, 0.037], [0.017, 0.0385]], 12);
};
/** A whole cheese, on y = 0. */
export const wheel = (b: Builder, r: number, h: number, rind: string): void => { b.use(rind, matte).lathe([[0, 0], [r * 0.94, 0], [r, h * 0.15], [r, h * 0.85], [r * 0.94, h], [0, h]], 18); };
/** For the winter: roots, squashes, cheeses, jars, and the catch of the day. */
const cellar = (b: Builder): void => {
  frame(b, '#c8743c', true);
  // A squash too heavy for the shelves, one on its back.
  b.move(-0.19, 0.036, 0.134, () => b.size(1.08, 1, 0.92, () => greens.pumpkin(b, 0.052, 0.8)));
  b.move(-0.186, 0.102, 0.132, () => b.turn(0.8, () => b.roll(0.12, () => greens.pumpkin(b, 0.041, 0.6, ['#5f8f5a', '#33603f'], 8))));
  b.move(-0.192, 0.15, 0.135, () => b.turn(2, () => greens.pumpkin(b, 0.027, 0.5, ['#fff0c8', '#e0b878'], 8)));
  slope(b, -0.061, 0.118, () => heap(b, 0.108, 0.088, 0.0185, (k) => greens.onion(b, 0.0178, HEAP, k % 3 === 1 ? ['#a8406a', '#7a2850'] : undefined)));
  slope(b, 0.066, 0.118, () => row(b, 0.11, 4, 0.0165, () => b.move(0, 0, 0.008, () => greens.beet(b, 0.088, HEAP)), { layers: 2, turn: Math.PI }), '#d9b27a');
  slope(b, 0.193, 0.118, () => row(b, 0.112, 4, 0.0135, () => greens.corn(b, 0.1, HEAP), { layers: 2 }));
  // The counter: three nests, and a zinc tray of crushed ice for the fish.
  for (const x of [PLACES[0], PLACES[2], PLACES[3]]) nest(b, x + (x === PLACES[2] ? 0.006 : 0));
  b.move(-0.057, COUNTER, 0.045, () => {
    b.use('#a9b8c4', { vary: 0, snow: 0, glow: 5 }).box(0.124, 0.004, 0.088, { bevel: 0 });
    for (const s of [1, -1]) { b.move(0, 0, s * 0.043, () => b.box(0.124, 0.011, 0.004, { bevel: 0.001 })); b.move(s * 0.061, 0, 0, () => b.box(0.004, 0.011, 0.084, { bevel: 0.001 })); }
    b.use('#e4f4fa', wet).box(0.118, 0.008, 0.082, { bevel: 0.002 });
    for (let k = 0; k < 26; k++) b.use(k % 3 ? '#f4fcff' : '#bfe2f2', wet).move(-0.052 + b.random() * 0.104, 0.008, -0.034 + b.random() * 0.068, () => b.turn(b.random() * 3, () => b.roll(0.5, () => b.box(0.009, 0.007, 0.008, { bevel: 0, middle: true }))));
    for (const [x, z] of [[-0.052, -0.034], [0.05, 0.034]] as const) for (const s of [0.4, 1.2, 2]) b.use('#4f9a3a', matte).blade([x, 0.01, z], [Math.cos(s) * -Math.sign(x), 0.6, Math.sin(s) * -Math.sign(z)], 0.022, 0.01, [0, 1, 0], 1, 0);
  });
  // Lower step: cheeses, scales, mushrooms.
  b.move(-0.205, LOW, -0.034, () => { wheel(b, 0.036, 0.022, '#e0b25a'); b.move(0.002, 0.022, 0, () => wheel(b, 0.031, 0.018, '#f4e6c4')); b.move(-0.002, 0.04, 0.002, () => wheel(b, 0.02, 0.014, '#d8742e')); });
  b.move(-0.115, LOW, -0.034, () => b.turn(-0.9, () => greens.cheese(b, 0.04, 0.7)));
  b.move(-0.005, LOW, -0.034, () => scales(b, '#3f8f6a', () => b.move(0, 0.011, 0, () => greens.onion(b, 0.0125, HEAP))));
  b.move(0.108, LOW, -0.034, () => { basket(b, 0.042, 0.03, { handle: true }); b.move(0, 0.03, 0, () => heap(b, 0.062, 0.062, 0.0145, () => greens.mushroom(b, 0.0155, HEAP), { y: -0.004 })); });
  b.move(0.205, LOW, -0.034, () => { b.move(-0.022, 0.018, 0.004, () => b.turn(0.5, () => greens.butternut(b, 0.085, 0.5))); b.move(0.022, 0.018, -0.002, () => b.turn(-0.3, () => greens.butternut(b, 0.078, 0.5))); });
  // Upper step: jars in a line, a squash at each end.
  const jars = [['#8fa83c', '#d8402f'], ['#c8323c', '#3f7fa8'], ['#e89a2e', '#5a9a5a'], ['#7a2f5e', '#d8402f'], ['#b8c050', '#3f7fa8'], ['#d8602e', '#5a9a5a']] as const;
  jars.forEach(([inside, bonnet], k) => b.move(-0.125 + k * 0.05, HIGH, -0.112 + (k % 2) * 0.008, () => b.turn(k * 0.7 - 1.7, () => b.size(1.08, 1.08 + (k % 2) * 0.12, 1.08, () => jar(b, inside, bonnet)))));
  b.move(-0.205, HIGH + 0.03, -0.112, () => greens.pumpkin(b, 0.041, 0.5, ['#ffb42e', '#e0701e'], 9));
  b.move(0.208, HIGH + 0.03, -0.112, () => b.turn(1, () => greens.pumpkin(b, 0.04, 0.5, ['#e8602a', '#a83418'], 8)));
  for (const [x, text] of [[-0.001, '2o'], [0.128, '1o']] as const) b.move(x, 0.142, 0.158, () => slate(b, text, { stick: 0.004, lean: -0.3 }));
  b.move(-0.16, LOW, 0.0, () => slate(b, '6o', { stick: 0.004, lean: -0.2, turn: 0.1 }));
  b.move(0.06, LOW, 0.0, () => slate(b, '4o', { stick: 0.004, lean: -0.2, turn: -0.1 }));
  sign(b, 0.066, '#fff3dd', () => b.move(0, -0.004, 0, () => greens.pumpkin(b, 0.029, 0.6)));
  // Dried corn and peppers from one post to the other, plaits at both ends.
  for (const s of [1, -1]) b.move(s * 0.233, 0.468, 0.168, () => greens.plait(b, 0.16, 0.0155, 8, HEAP));
  string(b, [-0.21, 0.474, 0.186], [0.21, 0.474, 0.186], 0.02, 9, (k) => {
    if (k % 2) return bulb(b);
    b.use('#ffffff', wet);
    for (const s of [1, 0, -1]) limb(b, [[0, 0, 0], [s * 0.006, -0.018, 0], [s * 0.012 + 0.003, -0.036, 0.002]], [0.004, 0.0052, 0.0008], (f) => (f < 0.12 ? '#6a9a3c' : '#e0302a'), { around: 5, n: 6 });
  });
};

/**
 * What feet and tomatoes bump into, the same for all three: the fruit is a slope, the steps are boxes. Bumping into
 * every petal would cost fifteen times more, right where everyone jumps.
 */
export const stallBody = (): MeshData => {
  const b = new Builder(1);
  b.turn(-Math.PI / 2, () => b.slab([[-0.155, -0.04], [0.172, -0.04], [0.19, 0.128], [0.114, COUNTER], [-0.155, COUNTER]], 0.56));
  b.move(0, COUNTER, -0.034, () => b.box(0.515, 0.1, 0.074, slat));
  b.move(0, COUNTER, -0.111, () => b.box(0.515, 0.16, 0.08, slat));
  for (const x of [-0.27, 0.27]) for (const z of [-0.17, 0.17]) b.move(x, -0.05, z, () => b.box(0.034, z > 0 ? 0.535 : 0.622, 0.034, slat));
  for (const [y, z] of [[0.468, 0.17], [0.568, -0.17]] as const) b.move(0, y, z, () => b.box(0.52, 0.026, 0.024, { bevel: 0, middle: true }));
  b.move(0, 0.56, 0, () => b.pitch(0.28, () => {
    b.box(0.7, 0.02, 0.49, { bevel: 0, middle: true });
    b.move(0, -0.03, 0.245, () => b.box(0.7, 0.05, 0.01, { bevel: 0, middle: true }));
  }));
  return b.build(0);
};

const TRADES = [kitchenGarden, orchard, cellar] as const;
export const stall = (v: number): MeshData => {
  const b = new Builder(611 + v);
  TRADES[v](b);
  b.move(0, 0.56, 0, () => awning(b, 0.7, 0.49, 7, (s) => ['#fff6e3', s % 2 ? 0 : 1]));
  return b.build(0.6);
};
