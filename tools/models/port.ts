import { lerp, type Vec3 } from './lib/engine/math.ts';
import { Builder, mix, sketching, type MeshData } from './lib/engine/mesh.ts';
import { still, wet } from './lib/assets/anatomy.ts';
import { barrel, WOOD, WOOD_DARK, WOOD_PALE } from './lib/assets/homes.ts';
import { paint } from './requin.ts';

/**
 * The harbour: the jetty, the boat tied to it, the fish hung out to dry and what fishermen leave lying about. All in
 * metres; the jetty and the boat stand on the water, everything else on the ground.
 */

const TAU = Math.PI * 2;
/** Wood the sea has been at: the salt greys it, no two planks alike. */
const PLANKS = ['#c4a27a', '#b8946b', '#cdb18c', '#ab8a66', '#bda184', '#b28d62'] as const;
const PILE = '#7d5f45';
const ROPE = '#d8bf8e';
const IRON = '#4b4652';
const RUBBER = '#37323c';
const WEED = '#4f6b46';
const timber = { vary: 0.06, snow: 0.6 } as const;
const cord = { vary: 0.05, snow: 0.15 } as const;

const ring = (r: number, n: number, y = 0): Vec3[] => Array.from({ length: n + 2 }, (_, k) => [Math.sin((k / n) * TAU) * r, y, Math.cos((k / n) * TAU) * r]);
/** A rope laid down in a spiral, by someone who cares. */
const coil = (b: Builder, r: number, turns: number, thick = 0.022): void => {
  const n = turns * 14;
  b.use(ROPE, cord).tube(Array.from({ length: n + 1 }, (_, k): Vec3 => { const a = (k / 14) * TAU; const q = r * (1 - (k / n) * 0.72); return [Math.sin(a) * q, thick + (k % 2) * 0.002, Math.cos(a) * q]; }), thick, 6);
  b.move(0, thick * 1.9, 0, () => b.tube(ring(r * 0.86, 14), thick, 6)).move(0, thick * 3.6, 0, () => b.tube(ring(r * 0.8, 14), thick, 6));
  b.tube([[r, thick, 0], [r * 1.3, thick, r * 0.3], [r * 1.5, thick, r * 0.95], [r * 1.35, thick, r * 1.5]], thick, 6);
};
/** A rope between two points, as slack as it likes. */
const slack = (b: Builder, from: Vec3, to: Vec3, sag: number, thick = 0.022, n = 9): void => {
  b.tube(Array.from({ length: n + 1 }, (_, k): Vec3 => { const f = k / n; return [lerp(from[0], to[0], f), lerp(from[1], to[1], f) - sag * 4 * f * (1 - f), lerp(from[2], to[2], f)]; }), thick, 6);
};

// ------------------------------------------------------------- the jetty

/** How high the planks are above the water; the game knows it too (`QUAI` in island.rs). */
const DECK = 1.62;
const LONG = 7.95;
const HALF = 1.5;
const EDGE = HALF + 0.11;
/** Where the side landings are: which section, how far along it. All of them look west. */
const LANDING: Record<number, number> = { 1: 0, 3: -1.1 };

/** One plank across the walk, its nails, and now and then a split in its end. */
const plank = (b: Builder, wide: number, deep: number, k: number): void => {
  const long = wide + (b.random() - 0.5) * 0.09;
  const fresh = b.random() > 0.94;
  b.use(fresh ? '#dfb981' : PLANKS[(k * 5 + Math.floor(b.random() * 3)) % 6], { ...timber, vary: 0.05 }).move(0, -0.06, 0, () => b.box(long, 0.06, deep, { bevel: 0.012 }));
  if (sketching()) return;
  b.use('#5d4a3c', still);
  for (const x of [-1, 1]) for (const z of [-0.26, 0.26]) b.move(x * (wide / 2 - 0.14), 0.001, z * deep, () => b.cylinder(0.011, 0.008, 0.004, 5));
  if (b.random() > 0.7) { const s = b.random() > 0.5 ? 1 : -1; b.move(s * (long / 2 - 0.13), 0.002, (b.random() - 0.5) * deep * 0.5, () => b.box(0.22, 0.002, 0.008, { bevel: 0 })); }
};
/** A pile driven in the sand: weed and shells where the tide comes and goes, an iron band, a cap against the rain. */
const pile = (b: Builder, x: number, z: number, top: number): void => void b.move(x, 0, z, () => b.pitch((b.random() - 0.5) * 0.035, () => b.roll((b.random() - 0.5) * 0.035, () => {
  const r = 0.125 + b.random() * 0.02;
  b.use(mix(PILE, '#a08a72', b.random() * 0.4), { ...timber, vary: 0.04 }).lathe([[r * 1.06, -8], [r, 0.3], [r * 0.95, top - 0.05], [r * 0.8, top], [0, top + 0.012]], 11, { rough: 0.025 });
  b.use(WEED, { ...still, vary: 0.08 }).lathe([[r * 1.02, -1.2], [r * 1.14, -0.3], [r * 1.12, 0.12], [r * 1.0, 0.27]], 11, { rough: 0.05 });
  if (!sketching()) for (let k = 0; k < 9; k++) { const a = b.random() * TAU; b.use(k % 3 ? '#e9e2d2' : '#5d6a86', { ...still, vary: 0.06 }).move(Math.sin(a) * r * 1.08, 0.08 + b.random() * 0.26, Math.cos(a) * r * 1.08, () => b.ball(0.022 + b.random() * 0.014, 0.024, 0.022, { detail: 0 })); }
  if (top > DECK + 0.3) b.use(IRON, still).move(0, top - 0.16, 0, () => b.lathe([[r * 0.94, 0], [r * 1.05, 0.004], [r * 1.05, 0.045], [r * 0.93, 0.05]], 11));
})));
/** A rope taken a few times around a pile. */
const lashing = (b: Builder, x: number, y: number, z: number, n = 3): void => {
  b.use(ROPE, cord);
  for (let k = 0; k < n; k++) b.move(x, y + k * 0.042, z, () => b.pitch(0.05 * (k % 2 ? 1 : -1), () => b.tube(ring(0.145, 12), 0.023, 6)));
};
/** An old tyre hung over the side, for boats that come in too fast. */
const tyre = (b: Builder, x: number, z: number): void => {
  b.use(ROPE, cord);
  for (const s of [-1, 1]) b.tube([[x - 0.12, DECK - 0.03, z + s * 0.1], [x, DECK - 0.12, z + s * 0.11], [x + 0.03, DECK - 0.48, z + s * 0.13]], 0.016, 5);
  b.move(x + 0.04, DECK - 0.72, z, () => b.roll(Math.PI / 2, () => {
    b.use(RUBBER, { vary: 0.03, snow: 0.2 }).lathe([[0.19, -0.08], [0.3, -0.095], [0.355, -0.06], [0.355, 0.06], [0.3, 0.095], [0.19, 0.08], [0.21, 0], [0.19, -0.08]], 20);
    if (!sketching()) for (let k = 0; k < 14; k++) b.turn((k / 14) * TAU, () => b.move(0, 0, 0.355, () => b.box(0.06, 0.11, 0.018, { bevel: 0, middle: true })));
  }));
};
/** A lantern on a crooked arm: a tin hat, a cage, a flame. */
const lantern = (b: Builder, x: number, z: number, yaw: number): void => void b.move(x, DECK, z, () => b.turn(yaw, () => {
  b.use(WOOD_DARK, timber).lathe([[0.075, -0.3], [0.06, 1.9], [0.05, 2.35], [0, 2.38]], 9);
  b.tube([[0, 1.72, 0], [0.2, 2.02, 0], [0.42, 2.2, 0]], 0.028, 6).tube([[-0.1, 2.2, 0], [0.6, 2.2, 0]], [0.038, 0.03], 7);
  b.use(IRON, still).tube([[0.52, 2.18, 0], [0.52, 2.08, 0]], 0.012, 5);
  b.move(0.52, 1.72, 0, () => {
    b.use('#ffd27a', { glow: 3, ...still }).lathe([[0, 0.03], [0.085, 0.03], [0.1, 0.14], [0.08, 0.27], [0, 0.27]], 10);
    b.use(IRON, still).lathe([[0, 0], [0.12, 0], [0.12, 0.028], [0.08, 0.034]], 10).lathe([[0.16, 0.265], [0.13, 0.3], [0.05, 0.36], [0.05, 0.385], [0, 0.39]], 10);
    b.lathe([[0, 0.262], [0.16, 0.265]], 10);
    if (!sketching()) for (let k = 0; k < 4; k++) { const [s, c] = [Math.sin(k * 1.571 + 0.78), Math.cos(k * 1.571 + 0.78)]; b.tube([[s * 0.112, 0.02, c * 0.112], [s * 0.118, 0.15, c * 0.118], [s * 0.105, 0.28, c * 0.105]], 0.008, 4); }
  });
}));
const bollard = (b: Builder, x: number, z: number): void => void b.move(x, DECK, z, () => {
  b.use(IRON, { vary: 0.03, snow: 0.5 }).lathe([[0, 0], [0.17, 0], [0.17, 0.03], [0.1, 0.055], [0.085, 0.22], [0.15, 0.27], [0.155, 0.31], [0.1, 0.36], [0, 0.37]], 14);
  b.use(ROPE, cord);
  for (let k = 0; k < 3; k++) b.move(0, 0.085 + k * 0.045, 0, () => b.pitch(k % 2 ? 0.08 : -0.06, () => b.tube(ring(0.115, 12), 0.023, 6)));
});
const ladder = (b: Builder, x: number, z: number, yaw: number): void => void b.move(x, 0, z, () => b.turn(yaw, () => {
  b.use('#8f7455', timber);
  for (const s of [-1, 1]) b.tube([[s * 0.24, -1.2, 0.03], [s * 0.24, DECK + 0.02, 0.03], [s * 0.24, DECK + 0.42, -0.03], [s * 0.24, DECK + 0.4, -0.2]], 0.035, 7);
  for (let k = 0; k < 8; k++) b.use(k < 4 ? mix(WEED, '#8f7455', 0.4) : '#a98a66', timber).move(0, -0.95 + k * 0.33, 0.03, () => b.box(0.5, 0.045, 0.08, { bevel: 0.01, middle: true }));
}));

/** One of the four sections of the jetty, `k` from the beach to the open sea. */
const jetee = (k: number) => (): MeshData => {
  const b = new Builder(1500 + k);
  const land = LANDING[k];
  const n = 39;
  const step = LONG / n;
  for (let q = 0; q < n; q++) b.move((b.random() - 0.5) * 0.03, DECK + (b.random() - 0.5) * 0.012, -LONG / 2 + (q + 0.5) * step, () => b.turn((b.random() - 0.5) * 0.014, () => plank(b, HALF * 2 + 0.06, step - 0.016, q)));
  // What carries them: three long beams, cross-pieces bolted to the piles, braces under water.
  b.use(WOOD_DARK, { ...timber, snow: 0.2 });
  for (const x of [-1.32, 0, 1.32]) b.move(x, DECK - 0.24, 0, () => b.box(0.13, 0.18, LONG, { bevel: 0.015 }));
  const rows = [-LONG / 3, 0, LONG / 3];
  for (const z of rows) {
    for (const s of [-1, 1]) b.use(WOOD_DARK, { ...timber, snow: 0.2 }).move(0, DECK - 0.44, z + s * 0.16, () => b.box(HALF * 2 + 0.6, 0.2, 0.08, { bevel: 0.014 }));
    b.use(mix(WOOD_DARK, WEED, 0.3), still).tube([[-EDGE, DECK - 0.5, z], [EDGE, -0.7, z]], 0.055, 6).tube([[EDGE, DECK - 0.5, z + 0.05], [-EDGE, -0.7, z + 0.05]], 0.055, 6);
    if (!sketching()) for (const x of [-1, 1]) for (const s of [-1, 1]) b.use(IRON, still).move(x * EDGE, DECK - 0.34, z + s * 0.205, () => b.pitch((s * Math.PI) / 2, () => b.cylinder(0.035, 0.028, 0.025, 6)));
  }
  // A kerb on either side, that stops where one steps off.
  const kerb = (x: number, from: number, to: number): void => void b.use('#9c7c58', timber).move(x, DECK, (from + to) / 2, () => b.box(0.1, 0.075, to - from, { bevel: 0.018 }));
  const [z0, z1] = [-LONG / 2 + 0.04, LONG / 2 - 0.04];
  kerb(HALF - 0.04, z0, z1);
  if (land === undefined) kerb(-HALF + 0.04, z0, z1);
  else { kerb(-HALF + 0.04, z0, land - 1.6); kerb(-HALF + 0.04, land + 1.6, z1); }
  // The piles; some of them rise to hold the ropes.
  const tall = DECK + 0.78;
  for (const z of rows) {
    pile(b, EDGE, z, tall);
    const step = land !== undefined && Math.abs(z - land) < 1.7;
    pile(b, -EDGE, z, step ? DECK - 0.1 : tall);
  }
  const rail = (x: number, za: number, zb: number): void => { b.use(ROPE, cord); slack(b, [x, tall - 0.28, za], [x, tall - 0.28, zb], 0.17, 0.026); };
  const quay = k === 1;
  if (!quay) { rail(EDGE, rows[0], rows[1]); rail(EDGE, rows[1], rows[2]); for (const z of rows) lashing(b, EDGE, tall - 0.34, z); }
  if (land === undefined) { rail(-EDGE, rows[0], rows[1]); rail(-EDGE, rows[1], rows[2]); for (const z of rows) lashing(b, -EDGE, tall - 0.34, z); }

  if (land !== undefined) {
    // A landing to the side, planked the other way.
    const [wide, deep] = [2.7, 3.1];
    const mid = -HALF - wide / 2 - 0.02;
    b.move(mid, 0, land, () => {
      const m = 13;
      for (let q = 0; q < m; q++) b.move(-wide / 2 + (q + 0.5) * (wide / m), DECK + (b.random() - 0.5) * 0.012, 0, () => b.turn(Math.PI / 2 + (b.random() - 0.5) * 0.014, () => plank(b, deep, wide / m - 0.016, q + 3)));
      for (const z of [-1.25, 1.25]) b.use(WOOD_DARK, { ...timber, snow: 0.2 }).move(0, DECK - 0.26, z, () => b.box(wide + 0.1, 0.2, 0.14, { bevel: 0.015 }));
      b.move(-wide / 2 + 0.1, DECK - 0.44, 0, () => b.box(0.14, 0.2, deep + 0.2, { bevel: 0.015 }));
      for (const s of [-1, 1]) b.use('#9c7c58', timber).move(0, DECK, s * (deep / 2 - 0.04), () => b.box(wide, 0.075, 0.1, { bevel: 0.018 }));
      pile(b, -wide / 2 - 0.06, -deep / 2 + 0.05, tall);
      pile(b, -wide / 2 - 0.06, deep / 2 - 0.05, tall);
      for (const s of [-1, 1]) lashing(b, -wide / 2 - 0.06, tall - 0.34, s * (deep / 2 - 0.05));
      b.use(ROPE, cord);
      if (k === 1) slack(b, [-wide / 2 - 0.06, tall - 0.28, -deep / 2], [-wide / 2 - 0.06, tall - 0.28, deep / 2], 0.18, 0.026);
      if (k === 1) {
        b.move(-0.72, DECK, 0, () => b.turn(Math.PI / 2, () => rack(b, 2.3, 1.75, 7)));
        b.move(0.72, DECK, 1.15, () => b.turn(0.2, () => fishBox(b, 0)));
      } else {
        b.move(-0.75, DECK, -0.9, () => b.turn(0.3, () => pot(b))).move(-0.82, DECK, 0.02, () => b.turn(-0.2, () => pot(b)));
        b.move(-0.78, DECK + 0.45, -0.45, () => b.turn(1.45, () => pot(b)));
        b.move(-0.6, DECK, 1.0, () => heap(b));
        ladder(b, -wide / 2 - 0.02, 0.15, -Math.PI / 2);
      }
    });
  }
  if (quay) {
    // Where the boat ties up.
    bollard(b, 1.12, rows[2] - 0.55);
    b.move(0.92, DECK, 0.95, () => coil(b, 0.24, 4));
    for (const z of [-1.6, 0.3, 1.75]) tyre(b, HALF + 0.12, z);
    ladder(b, HALF + 0.08, -0.7, Math.PI / 2);
    lashing(b, EDGE, tall - 0.34, rows[0]);
    lashing(b, EDGE, tall - 0.34, rows[2]);
  }
  if (k === 0) lantern(b, -1.3, -3.3, 0);
  if (k === 2) {
    lantern(b, 1.3, 1.2, Math.PI);
    // A ring to throw, on its own board.
    b.move(-EDGE + 0.02, 0, 0, () => {
      b.use('#fbf4e4', timber).move(0.17, DECK + 0.5, 0, () => b.box(0.04, 0.62, 0.62, { bevel: 0.012, middle: true }));
      b.move(0.24, DECK + 0.5, 0, () => b.roll(-Math.PI / 2, () => { for (let q = 0; q < 8; q++) b.use(q % 2 ? '#fbf4e4' : '#e0463a', still).tube(Array.from({ length: 5 }, (_, s): Vec3 => { const a = ((q + s / 4) / 8) * TAU; return [Math.sin(a) * 0.21, 0, Math.cos(a) * 0.21]; }), 0.058, 8); }));
    });
  }
  if (k === 3) {
    lantern(b, 1.3, LONG / 2 - 0.35, Math.PI);
    bollard(b, -1.12, LONG / 2 - 0.5);
    b.use('#9c7c58', timber).move(0, DECK, LONG / 2 - 0.05, () => b.box(HALF * 2 - 0.2, 0.075, 0.1, { bevel: 0.018 }));
    for (const x of [-0.75, 0.75]) tyreEnd(b, x);
  }
  return b.build(0.6);
};
const tyreEnd = (b: Builder, x: number): void => void b.move(x, 0, 0, () => b.turn(-Math.PI / 2, () => tyre(b, LONG / 2 + 0.06, 0)));

/** What stops the feet: a floor without gaps, and the few things worth walking around. */
const jeteeBody = (k: number) => (): MeshData => {
  const b = new Builder(1);
  const box = (x: number, y: number, z: number, w: number, h: number, d: number): void => void b.move(x, y, z, () => b.box(w, h, d, { bevel: 0 }));
  box(0, DECK - 0.4, 0, HALF * 2 + 0.06, 0.4, LONG);
  for (const z of [-LONG / 3, 0, LONG / 3]) for (const s of [-1, 1]) box(s * EDGE, -8, z, 0.24, 8 + DECK - 0.1, 0.24);
  const land = LANDING[k];
  if (land !== undefined) {
    box(-HALF - 1.37, DECK - 0.4, land, 2.74, 0.4, 3.1);
    if (k === 1) box(-HALF - 2.09, DECK, land, 0.5, 1.9, 2.3);
    else box(-HALF - 2.15, DECK, land - 0.45, 0.75, 0.5, 1.6);
  }
  return b.build(0);
};

// --------------------------------------------------------------- the fish

type Catch = readonly [back: string, flank: string, belly: string, stripes: boolean, plump: number];
const CATCH: readonly Catch[] = [
  ['#2f6d9c', '#a9cfdd', '#f6f2e6', false, 1],
  ['#2a7a74', '#a4d2c4', '#f7f1dd', true, 0.86],
  ['#d0604a', '#eda184', '#fbe6cf', false, 1.12],
];
/** A whole fish hung by the tail, its nose down, its flank towards +z; the tail is at the origin. */
const hung = (b: Builder, long: number, kind: number): void => {
  const [back, flank, belly, stripes, plump] = CATCH[kind % 3];
  // From the nose to the root of the tail: how deep, how thick, and how far down the back.
  const shape: ReadonlyArray<readonly [number, number]> = [[0, 0.004], [0.03, 0.036], [0.1, 0.075], [0.2, 0.108], [0.34, 0.124], [0.5, 0.115], [0.66, 0.088], [0.8, 0.056], [0.92, 0.034], [1, 0.03]];
  const n = 14;
  b.use('#ffffff', { ...wet, sway: 0.02 }).skin(
    shape.map(([t, h]) => Array.from({ length: n + 1 }, (_, s): Vec3 => { const a = (s / n) * TAU; return [Math.sin(a) * h * long * plump + 0.012 * long * Math.sin(t * 3), (t - 1) * long, Math.cos(a) * h * long * 0.5]; })),
    (r, s) => {
      const x = Math.sin((s / n) * TAU);
      const t = shape[r][0];
      if (t > 0.2 && t < 0.24) return mix(flank, back, 0.55);
      if (stripes && x > 0.1 && r % 2 && t > 0.2) return mix(back, '#17323a', 0.5);
      return x > 0.45 ? back : x > 0 ? mix(flank, back, 0.35) : x > -0.55 ? flank : belly;
    },
  );
  const fin = (color: string, line: ReadonlyArray<readonly [number, number]>, thick = 0.012): void => void b.use(color, { ...wet, sway: 0.02 }).slab(line.map(([x, y]) => [x * long, y * long] as const), thick * long);
  const dark = mix(back, flank, 0.35);
  fin(dark, [[-0.02, -0.03], [0.02, -0.03], [0.13, 0.15], [0.075, 0.14], [0, 0.07], [-0.075, 0.14], [-0.13, 0.15]]);
  fin(dark, [[0.1 * plump, -0.7], [0.19 * plump, -0.56], [0.15 * plump, -0.5], [0.1 * plump, -0.38]]);
  fin(mix(flank, belly, 0.5), [[-0.07 * plump, -0.36], [-0.13 * plump, -0.24], [-0.05 * plump, -0.22]]);
  if (sketching()) return;
  for (const s of [-1, 1]) {
    b.move(0.012 * long, -0.72 * long, s * 0.058 * long, () => b.pitch(s * 0.25, () => b.size(1, 1, s, () => fin(dark, [[-0.022, 0.005], [-0.055, 0.1], [-0.035, 0.17], [0.006, 0.1], [0.018, 0.005]]))));
    b.use('#fffdf2', still).move(0.02 * long, -0.9 * long, s * 0.034 * long, () => b.ball(0.025 * long, 0.025 * long, 0.012 * long));
    b.use('#2a2230', still).move(0.02 * long, -0.9 * long, s * 0.043 * long, () => b.ball(0.014 * long, 0.014 * long, 0.008 * long));
  }
};
/** A cod split down the middle and opened like a book, a stick across it to keep it so. Its tail is at the origin. */
const split = (b: Builder, long: number): void => {
  const half: ReadonlyArray<readonly [number, number]> = [[0.02, -0.04], [0.06, -0.25], [0.15, -0.5], [0.235, -0.74], [0.22, -0.92], [0.12, -1], [0.035, -0.93]];
  const line = [...[...half].reverse().map(([x, y]) => [-x, y] as const), ...half].reverse().map(([x, y]) => [x * long, y * long] as const);
  const dry = { vary: 0.03, snow: 0.1, sway: 0.02 };
  b.use('#efd9ae', dry).move(0, 0, 0.008, () => b.slab(line, 0.014));
  b.use('#9b8a6c', dry).move(0, 0, -0.006, () => b.slab(line, 0.012));
  b.use('#9b8a6c', dry).slab([[-0.018, -0.06], [0.018, -0.06], [0.1, 0.11], [0, 0.06], [-0.1, 0.11]].map(([x, y]) => [x * long, y * long] as const), 0.014);
  if (!sketching()) {
    b.use('#d9b27c', dry).tube([[0, -0.05 * long, 0.016], [0, -0.92 * long, 0.016]], 0.007, 4);
    for (let k = 0; k < 6; k++) for (const s of [-1, 1]) { const y = -0.32 - k * 0.095; b.tube([[0, y * long, 0.016], [s * (0.07 + k * 0.019) * long, (y - 0.05) * long, 0.0155]], 0.004, 3); }
  }
  b.use(WOOD, dry).tube([[-0.25 * long, -0.66 * long, 0.024], [0.25 * long, -0.69 * long, 0.024]], 0.009, 5);
};
/** Two trestles and the pole between them, `n` fish along it, each on its own loop of twine. */
const rack = (b: Builder, long: number, high: number, n: number): void => {
  b.use('#a98a66', timber);
  for (const s of [-1, 1]) {
    for (const z of [-1, 1]) b.tube([[(s * long) / 2, 0, z * 0.32], [(s * long) / 2, high + 0.14, -z * 0.05]], [0.036, 0.028], 7);
    b.tube([[(s * long) / 2, high * 0.32, -0.27], [(s * long) / 2, high * 0.32, 0.27]], 0.022, 6);
  }
  b.use('#b8946b', timber).tube([[-long / 2 - 0.16, high, 0], [0, high - 0.02, 0], [long / 2 + 0.16, high, 0]], 0.03, 8);
  b.use(ROPE, cord);
  for (const s of [-1, 1]) for (const q of [-1, 0, 1]) b.move((s * long) / 2 + q * 0.03, high, 0, () => b.roll(Math.PI / 2, () => b.tube(ring(0.05, 9), 0.013, 5)));
  for (let k = 0; k < n; k++) {
    const x = ((k + 0.5) / n - 0.5) * (long - 0.2);
    const down = 0.1 + b.random() * 0.05;
    b.use(ROPE, { ...cord, sway: 0.01 }).move(x, high, 0, () => { b.roll(Math.PI / 2, () => b.tube(ring(0.036, 8), 0.008, 4)); b.tube([[0, -0.03, 0], [0, -down, 0]], 0.007, 4); });
    b.move(x, high - down, 0, () => b.turn((b.random() - 0.5) * 0.7, () => b.roll((b.random() - 0.5) * 0.08, () => { if (k % 3 === 1) split(b, 0.62 + b.random() * 0.08); else hung(b, 0.5 + b.random() * 0.14, k + (k > 3 ? 1 : 0)); })));
  }
};
/** A flat box of fish on ice. */
const fishBox = (b: Builder, kind: number): void => {
  const [w, h, d] = [0.72, 0.2, 0.46];
  b.use('#b99467', timber).move(0, 0.015, 0, () => b.box(w - 0.02, 0.03, d - 0.02, { bevel: 0.005 }));
  for (const s of [-1, 1]) for (const y of [0.02, 0.115]) {
    b.use(PLANKS[(kind + (y > 0.1 ? 2 : 0) + s + 1) % 6], timber).move(0, y, (s * d) / 2, () => b.box(w, 0.08, 0.02, { bevel: 0.006 })).move((s * w) / 2, y, 0, () => b.box(0.02, 0.08, d, { bevel: 0.006 }));
  }
  b.use(WOOD_DARK, timber);
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.move(x * (w / 2 - 0.03), 0, z * (d / 2 - 0.03), () => b.box(0.04, h + 0.02, 0.04, { bevel: 0.006 }));
  b.use('#e6f4f8', { ...wet, vary: 0.02 }).move(0, 0.1, 0, () => b.box(w - 0.04, 0.05, d - 0.04, { bevel: 0.01 }));
  if (!sketching()) for (let k = 0; k < 16; k++) b.use(k % 2 ? '#ffffff' : '#d3ebf4', wet).move((b.random() - 0.5) * 0.6, 0.155, (b.random() - 0.5) * 0.36, () => b.turn(b.random() * 3, () => b.pitch(b.random(), () => b.box(0.045, 0.045, 0.045, { bevel: 0.008, middle: true }))));
  // Laid head to tail, one cheek up.
  for (let k = 0; k < 5; k++) {
    const s = k % 2 ? 1 : -1;
    b.move(-0.25 + k * 0.125, 0.185, s * 0.19, () => b.turn(s > 0 ? 0 : Math.PI, () => b.turn((b.random() - 0.5) * 0.2, () => b.pitch(Math.PI / 2, () => hung(b, 0.36, kind)))));
  }
};

// ---------------------------------------------------- what is left about

/** A lobster pot: a floor, three hoops, laths, and a net at both ends. */
const pot = (b: Builder): void => {
  const [w, r] = [0.78, 0.25];
  const arch = (x: number, q = r): Vec3[] => Array.from({ length: 9 }, (_, k): Vec3 => { const a = (k / 8) * Math.PI; return [x, 0.05 + Math.sin(a) * q * 1.45, Math.cos(a) * q]; });
  b.use('#a98a66', timber);
  for (const z of [-0.21, -0.07, 0.07, 0.21]) b.move(0, 0.02, z, () => b.box(w, 0.03, 0.07, { bevel: 0.006 }));
  b.use('#8f6c48', timber);
  for (const x of [-1, 0, 1]) b.tube(arch(x * (w / 2 - 0.03)), 0.018, 6);
  b.use('#c4a27a', timber);
  for (let k = 0; k < 7; k++) { const a = ((k + 0.5) / 7) * Math.PI; b.move(0, 0.05 + Math.sin(a) * r * 1.5, Math.cos(a) * r * 1.03, () => b.pitch(a > Math.PI / 2 ? a - Math.PI / 2 : a - Math.PI / 2, () => b.box(w, 0.045, 0.014, { bevel: 0.003, middle: true }))); }
  b.use('#3f8f8a', cord);
  for (const s of [-1, 1]) {
    const x = s * (w / 2 - 0.03);
    b.tube(ring(0.075, 10).map(([p, , q]): Vec3 => [x, 0.2 + p, q]), 0.012, 5);
    for (let k = 0; k < 9; k++) { const a = (k / 8) * Math.PI; b.tube([[x, 0.05 + Math.sin(a) * r * 1.45, Math.cos(a) * r], [x, 0.2 + Math.sin(a * 2 - Math.PI / 2) * 0.075, Math.cos(a) * 0.075]], 0.005, 3); }
  }
};
/** A net thrown down in a pile, its corks on top. */
const heap = (b: Builder): void => {
  b.use('#2f7f7c', { vary: 0.05, snow: 0.4 }).move(0, 0.02, 0, () => b.ball(0.46, 0.2, 0.36, { detail: 3, rough: 0.02, under: 0.7 }));
  b.use('#6fbdb2', cord);
  // The meshes: a rope over the pile, then another, all lying on it.
  if (!sketching()) for (let k = 0; k < 16; k++) {
    const [a, off] = [k < 8 ? 0.5 : 2.1, ((k % 8) - 3.5) * 0.24];
    b.tube(Array.from({ length: 11 }, (_, s): Vec3 => {
      const t = (s / 10 - 0.5) * 2.7;
      const w = Math.sqrt(1 - off * off);
      const [p, y, q] = [Math.sin(t) * w, Math.cos(t) * w, off];
      return [(p * Math.cos(a) - q * Math.sin(a)) * 0.475, 0.02 + Math.max(0, y) * 0.215, (p * Math.sin(a) + q * Math.cos(a)) * 0.375];
    }), 0.008, 4);
  }
  for (let k = 0; k < 8; k++) { const a = k * 0.62 + 0.4; const q = 0.2 + (k % 3) * 0.07; b.use(k % 3 ? '#e8743b' : '#f3d9a4', { vary: 0.04, snow: 0.3 }).move(Math.sin(a) * q, 0.185 - q * 0.12, Math.cos(a) * q * 0.8, () => b.turn(k, () => b.roll(1.35, () => b.lathe([[0.02, -0.05], [0.05, -0.04], [0.055, 0], [0.05, 0.04], [0.02, 0.05]], 9)))); }
};
/** A crate one can see through: laths, corner posts, a handle of rope at each end. */
const crate = (b: Builder, w: number, h: number, d: number, lid = true): void => {
  b.use(WOOD_DARK, timber);
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.move(x * (w / 2 - 0.045), 0, z * (d / 2 - 0.045), () => b.box(0.07, h, 0.07, { bevel: 0.01 }));
  b.use('#4d392b', still).move(0, 0.03, 0, () => b.box(w - 0.09, h - 0.08, d - 0.09, { bevel: 0 }));
  const rows = Math.max(2, Math.round(h / 0.17));
  for (let k = 0; k < rows; k++) {
    const y = 0.015 + k * (h / rows);
    for (const s of [-1, 1]) {
      b.use(PLANKS[Math.floor(b.random() * 6)], timber).move(0, y, (s * d) / 2, () => b.box(w, h / rows - 0.03, 0.026, { bevel: 0.007 }));
      b.use(PLANKS[Math.floor(b.random() * 6)], timber).move((s * w) / 2, y, 0, () => b.box(0.026, h / rows - 0.03, d, { bevel: 0.007 }));
      if (!sketching()) for (const x of [-1, 1]) b.use('#5d4a3c', still).move(x * (w / 2 - 0.05), y + h / rows / 2 - 0.015, s * (d / 2 + 0.013), () => b.ball(0.01, 0.01, 0.005, { detail: 0 }));
    }
  }
  if (lid) for (let k = 0; k < 4; k++) b.use(PLANKS[Math.floor(b.random() * 6)], timber).move(0, h, ((k + 0.5) / 4 - 0.5) * d, () => b.box(w + 0.03, 0.028, d / 4 - 0.018, { bevel: 0.007 }));
  b.use(ROPE, cord);
  for (const s of [-1, 1]) slack(b, [s * (w / 2 + 0.02), h * 0.72, -0.1], [s * (w / 2 + 0.03), h * 0.72, 0.1], 0.08, 0.014, 6);
};
const sack = (b: Builder): void => {
  b.use('#d8c39a', { vary: 0.04, snow: 0.6 }).lathe([[0, 0], [0.24, 0.01], [0.31, 0.14], [0.27, 0.36], [0.17, 0.5], [0.085, 0.56], [0.13, 0.66], [0.06, 0.64], [0, 0.6]], 14, { rough: 0.05 });
  b.use(ROPE, cord).move(0, 0.56, 0, () => b.tube(ring(0.09, 10), 0.018, 5));
};
/** What waits for the boat: crates, a barrel, a sack. */
const caisses0 = (): MeshData => {
  const b = new Builder(1521);
  b.move(-0.62, 0, -0.1, () => b.turn(0.12, () => crate(b, 0.95, 0.72, 0.78)));
  b.move(-0.52, 0.76, -0.12, () => b.turn(-0.25, () => crate(b, 0.66, 0.48, 0.56)));
  b.move(0.36, 0, -0.32, () => b.turn(-0.16, () => crate(b, 0.8, 0.56, 0.62)));
  b.move(0.4, 0.6, -0.3, () => b.turn(0.4, () => coil(b, 0.2, 4)));
  b.move(0.8, 0, 0.42, () => barrel(b, 4.1));
  b.move(0.06, 0, 0.42, () => sack(b));
  return b.build(0.65);
};
/** What came back with it: boxes of fish, pots, the net to mend. */
const caisses1 = (): MeshData => {
  const b = new Builder(1522);
  b.move(-0.5, 0, -0.25, () => fishBox(b, 1)).move(-0.47, 0.21, -0.23, () => b.turn(0.08, () => fishBox(b, 0)));
  b.move(-0.42, 0, 0.42, () => b.turn(-0.3, () => fishBox(b, 2)));
  b.move(0.5, 0, -0.36, () => b.turn(0.15, () => pot(b))).move(0.52, 0.44, -0.34, () => b.turn(-0.2, () => pot(b)));
  b.move(0.5, 0, 0.46, () => b.turn(0.5, () => heap(b)));
  return b.build(0.65);
};

/** Where the catch dries, on the sand: a long rack, the net on its own poles, the gutting table and its bucket. */
const sechoir = (): MeshData => {
  const b = new Builder(1523);
  b.move(0, -0.06, -0.35, () => rack(b, 3.6, 2.05, 10));
  b.move(0, -0.06, -1.25, () => b.turn(0.05, () => rack(b, 3.2, 1.8, 9)));
  // The net, thrown over a line.
  const [px, pz] = [2.75, -0.8];
  b.use('#a98a66', timber);
  for (const z of [-1, 1]) b.tube([[px, -0.3, pz + z * 1.15], [px, 1.9, pz + z * 1.1]], [0.05, 0.04], 8);
  b.use(ROPE, cord);
  slack(b, [px, 1.8, pz - 1.1], [px, 1.8, pz + 1.1], 0.1, 0.018);
  const web = (u: number, v: number): Vec3 => [px + 0.03 + v * 0.42 + Math.sin(u * 9) * 0.04 * v, 1.78 - 0.4 * u * (1 - u) - v * (1.25 + Math.sin(u * 5 + 1) * 0.14), pz + (u - 0.5) * 2 * (1 - v * 0.1)];
  b.use('#3f8f8a', { vary: 0.04, snow: 0.1, sway: 0.02 });
  const [nu, nv] = sketching() ? [7, 5] : [17, 11];
  for (let k = 0; k <= nu; k++) b.tube(Array.from({ length: 9 }, (_, s) => web(k / nu, s / 8)), 0.007, 3);
  for (let k = 1; k <= nv; k++) b.tube(Array.from({ length: 13 }, (_, s) => web(s / 12, k / nv)), k === nv ? 0.014 : 0.007, 3);
  for (let k = 0; k < 7; k++) { const [x, y, z] = web((k + 0.5) / 7, 1); b.use(k % 2 ? '#f3d9a4' : '#e8743b', { vary: 0.04, snow: 0.3, sway: 0.02 }).move(x, y, z, () => b.pitch(Math.PI / 2, () => b.lathe([[0.02, -0.07], [0.055, -0.055], [0.06, 0], [0.055, 0.055], [0.02, 0.07]], 10))); }
  // The table: a knife, two fish not yet opened, the bucket under it.
  b.move(-0.55, 0, 0.95, () => b.turn(0.08, () => {
    for (let k = 0; k < 4; k++) b.use(PLANKS[k + 1], timber).move(0, 0.78, -0.24 + k * 0.16, () => b.box(1.5, 0.05, 0.15, { bevel: 0.012 }));
    b.use(WOOD_DARK, timber);
    for (const x of [-0.62, 0.62]) { for (const s of [-1, 1]) b.tube([[x, -0.1, s * 0.3], [x, 0.78, -s * 0.24]], 0.035, 7); }
    b.tube([[-0.62, 0.34, 0], [0.62, 0.34, 0]], 0.028, 6);
    b.move(-0.42, 0.865, 0.2, () => b.turn(-0.5, () => b.pitch(Math.PI / 2, () => hung(b, 0.46, 2))));
    b.move(-0.02, 0.865, 0.2, () => b.turn(-0.15, () => b.pitch(Math.PI / 2, () => hung(b, 0.42, 0))));
    b.use('#dfe5ea', wet).move(0.32, 0.838, 0.02, () => b.turn(0.6, () => b.pitch(Math.PI / 2, () => b.slab([[0, -0.018], [0.2, -0.012], [0.25, 0.022], [0, 0.022]], 0.008))));
    b.use('#8a4b32', still).move(0.27, 0.848, 0.052, () => b.turn(0.6, () => b.box(0.13, 0.03, 0.036, { bevel: 0.008, middle: true })));
    b.use('#f4efe2', { vary: 0.02, snow: 0.5 }).move(0.56, 0.83, -0.05, () => b.lathe([[0, 0], [0.1, 0], [0.14, 0.09], [0.125, 0.09], [0.09, 0.02], [0, 0.02]], 14));
    b.use('#ffffff', still).move(0.56, 0.87, -0.05, () => b.ball(0.1, 0.05, 0.1));
  }));
  b.move(0.65, 0, 1.25, () => {
    b.use('#4f86a6', { vary: 0.02, snow: 0.3 }).lathe([[0, 0], [0.15, 0], [0.21, 0.34], [0.225, 0.35], [0.195, 0.35], [0.14, 0.03], [0, 0.03]], 16);
    b.use('#2f6f86', wet).move(0, 0.27, 0, () => b.lathe([[0.18, 0], [0, 0.002]], 16));
    b.use(IRON, still).tube([[-0.215, 0.34, 0], [-0.2, 0.5, 0.05], [0, 0.6, 0.08], [0.2, 0.5, 0.05], [0.215, 0.34, 0]], 0.012, 5);
  });
  b.move(-1.95, 0, 0.75, () => barrel(b, 4.3));
  return b.build(0.6);
};
const sechoirBody = (): MeshData => {
  const b = new Builder(1);
  const box = (x: number, z: number, w: number, h: number, d: number): void => void b.move(x, -0.2, z, () => b.box(w, h + 0.2, d, { bevel: 0 }));
  box(0, -0.35, 3.8, 2.1, 0.3);
  box(0, -1.25, 3.4, 1.85, 0.3);
  box(2.85, -0.8, 0.4, 1.9, 2.3);
  box(-0.55, 0.95, 1.5, 0.83, 0.66);
  box(-1.95, 0.75, 0.6, 0.75, 0.6);
  return b.build(0);
};

// --------------------------------------------------------------- the boat

/** « La Sieste », tied up more often than not. Her bow towards +z, the water at y = 0. */
const barque = (): MeshData => {
  const b = new Builder(1530);
  const long = 2.05;
  const beam = (s: number): number => 0.8 * (s < 0 ? 1 - 0.34 * s * s : Math.max(0, 1 - s ** 2.3) ** 0.72);
  const keel = (s: number): number => -0.26 + (s > 0 ? 0.34 * s ** 5 : 0.09 * s * s);
  const gun = (s: number): number => 0.5 + (s > 0 ? 0.3 * s ** 2.2 : 0.12 * s * s);
  /** Along the hull `s` from stern to bow, up it `u` from the keel to the gunwale, pushed out by `out`. */
  const at = (s: number, u: number, side: number, out = 0): Vec3 => {
    const w = beam(s) * Math.min(1, u ** 0.5 * (0.86 + 0.14 * u));
    return [side * Math.max(0, w + out), lerp(keel(s), gun(s), u) - out * (1 - u) * 0.6, s * long + 0.24 * u * Math.max(0, s) ** 4];
  };
  const level = (s: number, y: number): number => (y - keel(s)) / (gun(s) - keel(s));
  const [strakes, steps] = [7, 16];
  const COAT = ['#a9402f', '#a9402f', '#b8492f', '#f4ead2', '#f4ead2', '#f4ead2', '#2b8a86'] as const;
  const paintwork = { vary: 0.03, snow: 0.2 };
  for (const side of [-1, 1]) for (let r = 0; r < strakes; r++) for (let k = 0; k < steps; k++) {
    const [s0, s1] = [-1 + (k / steps) * 2, -1 + ((k + 1) / steps) * 2];
    const [u0, u1] = [r / strakes, (r + 1) / strakes];
    b.use(COAT[r], { ...paintwork, vary: 0.02 });
    // Each plank laps over the one below it, and shows its edge.
    const lap = 0.026;
    const out = [at(s0, u0, side, lap), at(s1, u0, side, lap), at(s1, u1, side), at(s0, u1, side)];
    b.face(side > 0 ? out.reverse() : out);
    const lip = [at(s0, u0, side), at(s1, u0, side), at(s1, u0, side, lap), at(s0, u0, side, lap)];
    b.face(side > 0 ? lip.reverse() : lip, 0.72);
    b.use('#c79f6e', { ...paintwork, vary: 0.05 });
    const inner = [at(s0, u0, side, -0.035), at(s1, u0, side, -0.035), at(s1, u1, side, -0.035), at(s0, u1, side, -0.035)];
    b.face(side > 0 ? inner : inner.reverse());
  }
  // Floorboards, laid lengthways above the bilge.
  const floor = 0.1;
  for (let q = 0; q < 5; q++) for (let k = 1; k < steps - 1; k++) {
    const [s0, s1] = [-1 + (k / steps) * 2, -1 + ((k + 1) / steps) * 2];
    const w = (s: number): number => at(s, level(s, floor), 1, -0.02)[0];
    const [f0, f1] = [-1 + q * 0.4 + 0.02, -1 + (q + 1) * 0.4 - 0.02];
    const shade = PLANKS[(q * 2 + 1) % 6];
    b.use(shade, still).face([[w(s0) * f0, floor, s0 * long], [w(s1) * f0, floor, s1 * long], [w(s1) * f1, floor, s1 * long], [w(s0) * f1, floor, s0 * long]]);
    if (q === 2) b.use('#5b4434', still).face([[-w(s0), floor - 0.02, s0 * long], [-w(s1), floor - 0.02, s1 * long], [w(s1), floor - 0.02, s1 * long], [w(s0), floor - 0.02, s0 * long]]);
  }
  // Ribs, gunwale, rubbing strake, keel, stem.
  for (const s of [-0.78, -0.52, -0.26, 0, 0.26, 0.5, 0.7]) for (const side of [-1, 1]) b.use('#a97f52', timber).tube([0.42, 0.6, 0.8, 0.98].map((u) => at(s, u, side, -0.045)), 0.022, 5);
  const along = Array.from({ length: 21 }, (_, k) => -1 + k * 0.1);
  for (const side of [-1, 1]) {
    b.use(WOOD, timber).tube(along.map((s) => { const v = at(s, 1, side, -0.012); return [v[0], v[1] + 0.012, v[2]] as Vec3; }), 0.04, 7);
    b.use('#e4a13a', { ...paintwork, vary: 0.02 }).tube(along.map((s) => at(s, 0.855, side, 0.012)), 0.019, 5);
  }
  b.use('#7a3526', paintwork).tube(along.map((s): Vec3 => [0, keel(s) - 0.02, s * long]), 0.04, 6);
  b.use(WOOD, timber).tube([[0, keel(1) - 0.06, long - 0.05], [0, 0.4, long + 0.09], [0, gun(1) + 0.16, long + 0.27]], [0.05, 0.05, 0.042], 7);
  b.use('#e4a13a', still).move(0, gun(1) + 0.19, long + 0.28, () => b.ball(0.058));
  // The transom, with her name on it.
  const stern: Vec3[] = [...[1, 0.75, 0.5, 0.25, 0.08].map((u) => at(-1, u, 1)), ...[0.08, 0.25, 0.5, 0.75, 1].map((u) => at(-1, u, -1))];
  b.use('#2b8a86', { ...paintwork, vary: 0 }).face(stern.map(([x, y, z]): Vec3 => [x, y, z - 0.03]));
  b.use('#c79f6e', { ...paintwork, vary: 0 }).face([...stern].reverse().map(([x, y, z]): Vec3 => [x, y, z + 0.03]));
  b.use(WOOD, timber).move(0, gun(-1) - 0.01, -long, () => b.box(beam(-1) * 2, 0.045, 0.1, { bevel: 0.012 }));
  b.move(0, 0, -long - 0.034, () => b.turn(Math.PI, () => paint(b, 'LA SIESTE', 0, 0.36, 0.115, 0.012, '#fff3d6')));
  // The rudder and its bar.
  b.use(WOOD_PALE, timber).move(0, 0, -long - 0.1, () => b.turn(Math.PI / 2, () => b.slab([[0.03, -0.38], [0.24, -0.34], [0.2, 0.05], [0.09, 0.2], [0.05, 0.24], [-0.02, 0.24]], 0.035)));
  b.use(IRON, still);
  for (const y of [0.02, 0.18]) b.move(0, y, -long - 0.06, () => b.cylinder(0.025, 0.025, 0.05, 7));
  // Benches, and the oars laid across them.
  for (const s of [-0.62, -0.08, 0.42]) {
    const w = at(s, level(s, 0.33), 1, -0.04)[0];
    b.use('#d3a970', timber).move(0, 0.31, s * long, () => { b.move(0, 0, -0.065, () => b.box(w * 2, 0.036, 0.12, { bevel: 0.01 })); b.move(0, 0, 0.065, () => b.box(w * 2, 0.036, 0.12, { bevel: 0.01 })); });
    for (const side of [-1, 1]) b.use(WOOD, timber).move(side * (w - 0.05), 0.2, s * long, () => b.box(0.035, 0.12, 0.16, { bevel: 0.008 }));
  }
  for (const [x, lean] of [[0.36, 0.05], [0.5, -0.02]] as const) b.move(x, 0.385, -0.25, () => b.turn(lean, () => {
    b.use('#dcb77f', timber).tube([[0, 0, -1.2], [0, 0.005, 0.75]], 0.024, 7);
    b.use(WOOD_DARK, timber).tube([[0, 0, -1.22], [0, 0, -1.0]], 0.029, 7).tube([[0, 0.002, -0.35], [0, 0.002, -0.2]], 0.031, 7);
    b.use('#f4ead2', paintwork).move(0, 0.005, 0.98, () => b.pitch(Math.PI / 2, () => b.slab([[-0.02, -0.28], [0.02, -0.28], [0.07, -0.12], [0.075, 0.2], [0.05, 0.25], [-0.05, 0.25], [-0.075, 0.2], [-0.07, -0.12]], 0.022)));
    b.use('#e4572e', paintwork).move(0, 0.005, 1.13, () => b.box(0.156, 0.026, 0.07, { bevel: 0.004, middle: true }));
  }));
  for (const side of [-1, 1]) { const v = at(-0.3, 1, side); b.use(IRON, still).move(v[0], v[1] + 0.04, v[2], () => { b.tube([[0, 0, 0], [0, 0.05, 0]], 0.014, 5); b.tube([[0, 0.14, -0.05], [0, 0.07, -0.045], [0, 0.045, 0], [0, 0.07, 0.045], [0, 0.14, 0.05]], 0.012, 5); }); }
  // Her mast, the sail rolled up along it for the day.
  const foot = 0.42 * long;
  b.use('#b98a56', timber).tube([[0, floor, foot], [0, 1.5, foot], [0, 2.75, foot - 0.02]], [0.052, 0.045, 0.028], 8);
  b.use('#e4a13a', still).move(0, 2.77, foot - 0.02, () => b.ball(0.045));
  b.use('#b98a56', timber).tube([[0, 0.98, foot - 0.04], [0, 1.06, -1.35]], [0.032, 0.022], 7);
  const roll = Array.from({ length: 13 }, (_, k): Vec3 => { const f = k / 12; return [Math.sin(k * 2.1) * 0.01, 1.09 + f * 0.05 - Math.abs(Math.sin(k * 1.571)) * 0.012, lerp(foot - 0.1, -1.2, f)]; });
  b.use('#f7ecd4', { vary: 0.02, snow: 0.6 }).tube(roll, roll.map((_, k) => (0.1 - k * 0.004) * (k % 3 === 0 ? 0.72 : 1.05) * (k === 12 || k === 0 ? 0.35 : 1)), 9);
  b.use('#c8452f', { vary: 0.02, snow: 0.4 });
  for (const k of [0, 3, 6, 9]) b.move(0, roll[k][1], roll[k][2], () => b.pitch(Math.PI / 2, () => b.tube(ring(0.078 - k * 0.002, 9), 0.014, 5)));
  b.use(ROPE, cord).tube([[0, 2.68, foot - 0.03], [0, 1.6, 1.62], [0, gun(1) + 0.1, long + 0.18]], 0.01, 4).tube([[0, 2.68, foot - 0.03], [0, 1.08, -1.32]], 0.01, 4);
  for (const side of [-1, 1]) { const v = at(0.2, 1, side); b.tube([[0, 2.6, foot - 0.02], [v[0], v[1], v[2]]], 0.009, 4); }
  // The pennant at her masthead.
  const cloth = Array.from({ length: 7 }, (_, k): Vec3[] => [0, 1].map((r): Vec3 => [0.03 + (k / 6) * 0.44, 2.68 - r * 0.2 * (1 - k / 6) - (k / 6) * 0.06, foot - 0.02 + Math.sin(k * 1.1) * 0.03 * (k / 6)]));
  b.use('#ffffff', still).skin(cloth, () => '#e4572e', (k) => (k / 6) * 0.4).skin([...cloth].reverse(), () => '#cf4a27', (k) => (1 - k / 6) * 0.4);
  // What a man needs for an afternoon: a coil, a bucket, a cushion.
  b.move(-0.12, floor, 1.32, () => coil(b, 0.16, 4, 0.018));
  b.move(-0.38, floor, -0.62, () => { b.use('#e4572e', { vary: 0.02, snow: 0.2 }).lathe([[0, 0], [0.1, 0], [0.14, 0.22], [0.15, 0.225], [0.13, 0.225], [0.09, 0.02], [0, 0.02]], 14); b.use(IRON, still).tube([[-0.14, 0.21, 0], [-0.1, 0.13, 0.13], [0.1, 0.13, 0.13], [0.14, 0.21, 0]], 0.008, 4); });
  b.use('#f3c74d', { vary: 0.03, snow: 0.3 }).move(-0.2, 0.37, -0.62 * long, () => b.turn(0.3, () => b.box(0.42, 0.1, 0.26, { bevel: 0.045 })));
  return b.build(0.5);
};

/** The two ropes that hold her, gone when she is. Seen from her own place, which is where the jetty was left behind. */
const amarres = (): MeshData => {
  const b = new Builder(1531);
  b.use(ROPE, cord);
  const x = -1.68;
  slack(b, [x, DECK + 0.45, 1.17], [-0.02, 0.86, 2.2], 0.16, 0.024, 12);
  slack(b, [x, DECK + 0.45, -4.12], [-0.4, 0.62, -1.98], 0.16, 0.024, 12);
  return b.build(0);
};

export const PORT: Record<string, () => MeshData> = { jetee0: jetee(0), jetee1: jetee(1), jetee2: jetee(2), jetee3: jetee(3), sechoir, caisses0, caisses1, barque, amarres };
export const PORT_BODIES: Record<string, () => MeshData> = { jetee0: jeteeBody(0), jetee1: jeteeBody(1), jetee2: jeteeBody(2), jetee3: jeteeBody(3), sechoir: sechoirBody };
