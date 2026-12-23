import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { WOOD_PALE } from './lib/assets/homes.ts';

/**
 * What rolls. Drawn in metres, each moving part on its own around the point it turns about: the game puts them back
 * together. What is white with a tint takes the colour of the machine.
 */

const still = { vary: 0, snow: 0 } as const;
const paint = { ...still, tint: 1 } as const;
const RUBBER = '#37323a';
const STEEL = '#cfd6dc';
const CREAM = '#fff1d6';

const ring = (r: number, n = 24, from = 0, to = Math.PI * 2): Vec3[] =>
  Array.from({ length: n + 1 }, (_, k): Vec3 => { const a = from + ((to - from) * k) / n; return [0, Math.sin(a) * r, Math.cos(a) * r]; });

/** All the way round, and one step more so that the ends hide in one another. */
const tyre = (r: number): Vec3[] => ring(r, 25, 0, (Math.PI * 2 * 25) / 24);

/** Where the hubs and the head of the frame stand. `crates/client/src/wheels.rs` knows the same numbers. */
const HUB = 0.26;
const [BACK, FRONT] = [-0.45, 0.47];
const HEAD: Vec3 = [0, 0.66, 0.3];

const CRANK: Vec3 = [0, 0.27, -0.02];
const rel = (v: Vec3): Vec3 => [v[0] - HEAD[0], v[1] - HEAD[1], v[2] - HEAD[2]];

/** A mudguard: a strip bent around the hub. */
const guard = (b: Builder, from: number, to: number, n: number): void => {
  const arc = ring(0.3, n, from, to);
  for (let k = 1; k < arc.length; k++) {
    const [p, q] = [arc[k - 1], arc[k]];
    b.face([[-0.05, p[1], p[2]], [0.05, p[1], p[2]], [0.05, q[1], q[2]], [-0.05, q[1], q[2]]]);
    b.face([[0.05, p[1], p[2]], [-0.05, p[1], p[2]], [-0.05, q[1], q[2]], [0.05, q[1], q[2]]], 0.8);
  }
};
const stays = (b: Builder, r = 0.018): void => {
  for (const s of [-1, 1]) {
    b.tube([[s * 0.02, 0.27, -0.03], [s * 0.05, 0.26, -0.2], [s * 0.055, HUB, BACK]], r, 6);
    b.tube([[0, 0.4, -0.13], [s * 0.05, 0.36, -0.26], [s * 0.055, HUB, BACK]], r * 0.9, 6);
  }
};
const chain = (b: Builder): void => { b.use('#6b6470', still).tube([[0.045, 0.21, 0.02], [0.05, 0.22, -0.2], [0.05, 0.235, -0.42]], 0.008, 4); };
const reflector = (b: Builder): void => { b.use('#ff4a3a', { ...still, glow: 3 }).move(0, 0.42, -0.71, () => b.ball(0.035, 0.035, 0.02, { detail: 2 })); };
/** The saddle, low enough for short legs. */
const saddle = (b: Builder, color: string): void => {
  b.use(STEEL, still).tube([[0, 0.41, -0.14], [0, 0.48, -0.165]], 0.016, 6);
  b.use(color, still).move(0, 0.503, -0.18, () => b.ball(0.1, 0.042, 0.1, { detail: 3 }));
  b.move(0, 0.505, -0.1, () => b.ball(0.05, 0.034, 0.13, { detail: 3 }));
};
/** Where a friend sits. */
const rack = (b: Builder, metal: string, slats: string): void => {
  b.use(metal, still);
  for (const s of [-1, 1]) {
    b.tube([[s * 0.03, 0.42, -0.145], [s * 0.075, 0.58, -0.32], [s * 0.075, 0.6, -0.4], [s * 0.075, 0.6, -0.7]], 0.011, 5);
    b.tube([[s * 0.075, 0.6, -0.55], [s * 0.062, HUB, BACK]], 0.01, 5);
  }
  b.use(slats, { ...still, vary: 0.05 });
  for (let k = -1; k <= 1; k++) b.move(k * 0.052, 0.612, -0.52, () => b.box(0.044, 0.018, 0.36, { bevel: 0.005 }));
};
/** Straight tubes, as on anything meant for jumping. */
const diamond = (b: Builder, r: number): void => {
  b.use('#ffffff', paint);
  b.tube([HEAD, [0, 0.47, -0.145]], r, 8);
  b.tube([[0, 0.59, 0.32], CRANK], r * 1.08, 8);
  b.tube([CRANK, [0, 0.49, -0.155]], r, 8);
  b.tube([[0, 0.56, 0.335], [0, 0.72, 0.278]], r * 1.25, 8);
  stays(b);
};
const legs = (b: Builder, r = 0.018): void => {
  for (const s of [-1, 1]) b.tube([[s * 0.03, 0.57, 0.335], [s * 0.055, 0.48, 0.36], [s * 0.058, 0.36, 0.41], [s * 0.058, HUB, FRONT]].map((v) => rel(v as Vec3)), r, 6);
  b.tube([rel([-0.04, 0.575, 0.332]), rel([0.04, 0.575, 0.332])], r * 1.1, 6);
};
/** A pipe bent the same way on both sides, from the middle out, and the grips at its ends. */
const bars = (b: Builder, half: readonly Vec3[], metal: string, grip: string): void => {
  const left = half.map((v): Vec3 => [-v[0], v[1], v[2]]).reverse();
  b.use(metal, still).tube([rel([0, 0.58, 0.33]), rel([0, 0.76, 0.262])], 0.02, 7);
  b.tube([...left, ...half].map(rel), 0.014, 7);
  const [p, q] = [half[half.length - 2], half[half.length - 1]];
  const past: Vec3 = [q[0] + (q[0] - p[0]) * 0.35, q[1] + (q[1] - p[1]) * 0.35, q[2] + (q[2] - p[2]) * 0.35];
  b.use(grip, still);
  for (const s of [-1, 1]) {
    b.tube([p, past].map((v) => rel([v[0] * s, v[1], v[2]])), 0.021, 7);
    b.move(...rel([past[0] * s, past[1], past[2]]), () => b.ball(0.0205, 0.0205, 0.012, { detail: 1 }));
  }
};
const lamp = (b: Builder, at: Vec3, r: number, shell: string, stuff: object = still): void => {
  b.use(shell, stuff).move(...rel(at), () => b.ball(r, r, r * 1.2, { detail: 2 }));
  b.use('#fff0b0', { ...still, glow: 3 }).move(...rel([at[0], at[1], at[2] + r]), () => b.ball(r * 0.8, r * 0.8, r * 0.44, { detail: 2 }));
};

/** A child's bicycle: fat tyres, a curved frame one steps through, and a rack for a friend. */
const bike = (): MeshData => {
  const b = new Builder(1201);
  b.use('#ffffff', paint);
  b.tube([HEAD, [0, 0.5, 0.2], [0, 0.35, 0.09], CRANK], 0.032, 8);
  b.tube([[0, 0.6, 0.31], [0, 0.42, 0.21], [0, 0.29, 0.09], CRANK], 0.026, 8);
  b.tube([CRANK, [0, 0.36, -0.09], [0, 0.43, -0.145]], 0.03, 8);
  stays(b);
  // The rear mudguard, with its reflector.
  b.move(0, HUB, BACK, () => guard(b, 0.75, Math.PI + 0.35, 14));
  reflector(b);
  saddle(b, '#7a4a2c');
  rack(b, STEEL, WOOD_PALE);
  // The chain and its guard.
  b.use('#ffffff', paint).tube([[0.045, 0.31, 0.03], [0.05, 0.31, -0.2], [0.05, 0.285, -0.4]], 0.02, 5);
  chain(b);
  // A flag, so that the grown-ups see it coming.
  b.use(CREAM, still).tube([[-0.07, 0.3, BACK], [-0.09, 0.8, -0.52], [-0.1, 1.28, -0.6]], [0.009, 0.007, 0.005], 5);
  b.use('#ff8a2a', { ...still, sway: 0.05 });
  const [p, q, r]: [Vec3, Vec3, Vec3] = [[-0.1, 1.28, -0.6], [-0.1, 1.08, -0.565], [-0.13, 1.15, -0.86]];
  b.face([p, q, r]).face([r, q, p], 0.88);
  return b.build(0.2);
};

/** What the handlebar turns: fork, lamp, bell, and a crate in front with something white in it that wants to phone home. */
const bikeFork = (): MeshData => {
  const b = new Builder(1202);
  b.use('#ffffff', paint);
  legs(b);
  b.move(0, HUB - HEAD[1], FRONT - HEAD[2], () => guard(b, 0.55, Math.PI - 0.1, 12));
  bars(b, [[0, 0.765, 0.262], [0.12, 0.8, 0.25], [0.2, 0.845, 0.17], [0.21, 0.83, 0.1]], STEEL, '#7a4a2c');
  b.use('#f3c74d', still).move(...rel([-0.13, 0.835, 0.235]), () => b.ball(0.034, 0.026, 0.034, { detail: 2 }));
  lamp(b, [0, 0.665, 0.4], 0.05, '#ffffff', paint);
  // The crate.
  b.move(...rel([0, 0.74, 0.47]), () => {
    b.use(WOOD_PALE, { ...still, vary: 0.06 });
    for (const s of [-1, 1]) for (let k = 0; k < 2; k++) {
      b.move(s * 0.145, k * 0.078, 0, () => b.box(0.016, 0.064, 0.25, { bevel: 0.004 }));
      b.move(0, k * 0.078, s * 0.118, () => b.box(0.3, 0.064, 0.016, { bevel: 0.004 }));
    }
    b.box(0.29, 0.016, 0.24, { bevel: 0 });
    b.use('#fff6ea', still).move(0, 0.15, 0, () => b.ball(0.12, 0.1, 0.1, { detail: 3, carved: true, shape: (n) => 1 + Math.sin(Math.atan2(n[0], n[2]) * 7) * 0.05 }));
  });
  return b.build(0.2);
};

const wheel = (seed: number, wall: string, spoke: string, knobs = false) => (): MeshData => {
  const b = new Builder(seed);
  b.use(RUBBER, still).tube(tyre(0.225), 0.036, 8);
  if (knobs) for (let k = 0; k < 22; k++) b.pitch((k / 22) * Math.PI * 2, () => b.move(0, 0.252, 0, () => b.box(0.062, 0.014, 0.03, { bevel: 0.004 })));
  b.use(wall, still).tube(tyre(0.19), 0.016, 6);
  b.use(spoke, still);
  for (let k = 0; k < 10; k++) { const a = (k / 10) * Math.PI * 2; b.tube([[0, 0, 0], [0, Math.sin(a) * 0.185, Math.cos(a) * 0.185]], 0.0055, 4); }
  b.roll(Math.PI / 2, () => b.move(0, -0.055, 0, () => b.cylinder(0.026, 0.026, 0.11, 8)));
  return b.build(0);
};

/*
 * Four bicycles left in front of the arcade by a gang of friends, one autumn of the eighties. Nothing here is copied from
 * anywhere: a shape, a colour and two or three things to recognise their owners by.
 */

/** The leader's: a long seat patched up with tape, tall bars, and a rail to lean back on. */
const bikeBanana = (): MeshData => {
  const b = new Builder(1211);
  b.use('#ffffff', paint);
  for (const s of [-1, 1]) b.tube([[s * 0.012, 0.645, 0.3], [s * 0.022, 0.6, 0.12], [s * 0.035, 0.49, -0.1], [s * 0.05, 0.36, -0.3], [s * 0.056, HUB, BACK]], 0.02, 7);
  b.tube([[0, 0.59, 0.315], [0, 0.45, 0.22], [0, 0.31, 0.1], CRANK], 0.028, 8);
  b.tube([CRANK, [0, 0.49, -0.12]], 0.026, 8);
  b.tube([[0, 0.56, 0.335], [0, 0.72, 0.278]], 0.034, 8);
  for (const s of [-1, 1]) b.tube([[s * 0.02, 0.27, -0.03], [s * 0.05, 0.26, -0.2], [s * 0.055, HUB, BACK]], 0.018, 6);
  b.use(STEEL, still).move(0, HUB, BACK, () => guard(b, 0.75, Math.PI + 0.2, 14));
  reflector(b);
  // The seat, and the tape that holds it together.
  const line: [number, number, number][] = [[-0.02, 0.512, 0.028], [-0.06, 0.52, 0.05], [-0.16, 0.522, 0.072], [-0.32, 0.535, 0.086], [-0.5, 0.566, 0.096], [-0.64, 0.602, 0.09], [-0.71, 0.63, 0.055]];
  const at = (z: number): [number, number] => {
    const k = Math.max(1, line.findIndex((p) => p[0] <= z));
    const [p, q] = [line[k - 1], line[k]];
    const f = (z - p[0]) / (q[0] - p[0]);
    return [p[1] + (q[1] - p[1]) * f, p[2] + (q[2] - p[2]) * f];
  };
  const flat = 0.42;
  const strip = (color: string, from: number, to: number, fat: number): void => {
    const n = Math.max(2, Math.round((from - to) / 0.05));
    const zs = Array.from({ length: n + 1 }, (_, k) => from + ((to - from) * k) / n);
    b.use(color, still).size(1, flat, 1, () => b.tube(zs.map((z): Vec3 => [0, at(z)[0] / flat, z]), zs.map((z) => at(z)[1] + fat), 14));
  };
  strip('#3f3a48', -0.021, -0.709, 0);
  strip('#b9c2cc', -0.2, -0.29, 0.005);
  strip('#a9b3be', -0.27, -0.33, 0.007);
  strip('#b9c2cc', -0.52, -0.6, 0.005);
  b.use(STEEL, still).tube([[0, 0.41, -0.13], [0, 0.51, -0.14]], 0.016, 6);
  for (const s of [-1, 1]) b.tube([[s * 0.064, HUB, BACK], [s * 0.088, 0.6, -0.67], [s * 0.08, 0.9, -0.755], [s * 0.04, 0.965, -0.77], [0, 0.972, -0.772]], 0.011, 6);
  b.tube([[-0.082, 0.76, -0.715], [0.082, 0.76, -0.715]], 0.009, 5);
  b.use('#ffffff', paint).tube([[0.045, 0.31, 0.03], [0.05, 0.31, -0.2], [0.05, 0.285, -0.4]], 0.02, 5);
  chain(b);
  return b.build(0.2);
};
const bikeBananaFork = (): MeshData => {
  const b = new Builder(1212);
  b.use('#ffffff', paint);
  legs(b);
  // The spring that makes it look faster.
  b.use(STEEL, still).tube(Array.from({ length: 41 }, (_, k): Vec3 => { const a = (k / 40) * Math.PI * 10; return rel([Math.cos(a) * 0.026, 0.55 + (k / 40) * 0.12, 0.4 - (k / 40) * 0.03 + Math.sin(a) * 0.026]); }), 0.008, 5);
  for (const s of [-1, 1]) b.tube([[s * 0.066, HUB, FRONT + 0.03], [s * 0.05, 0.42, 0.44], [s * 0.02, 0.55, 0.4]].map((v) => rel(v as Vec3)), 0.009, 5);
  b.move(0, HUB - HEAD[1], FRONT - HEAD[2], () => guard(b, 0.75, Math.PI - 0.3, 12));
  bars(b, [[0, 0.72, 0.277], [0.075, 0.725, 0.275], [0.135, 0.82, 0.25], [0.18, 0.9, 0.21], [0.2, 0.9, 0.14], [0.21, 0.865, 0.06]], STEEL, '#3f3a48');
  b.use('#f3c74d', still).move(...rel([-0.16, 0.885, 0.23]), () => b.ball(0.032, 0.026, 0.032, { detail: 2 }));
  lamp(b, [0, 0.745, 0.34], 0.055, STEEL);
  // Ribbons at the ends, in the colours of the evening.
  for (const s of [-1, 1]) ['#ff5a4a', '#ffd24a', '#4ac0ff'].forEach((c, k) => b.use(c, { ...still, sway: 0.05 }).tube([rel([s * 0.213, 0.85, 0.035]), rel([s * (0.225 + k * 0.012), 0.8, 0.0 - k * 0.012]), rel([s * (0.23 + k * 0.016), 0.72, -0.02 - k * 0.02])], 0.006, 4));
  return b.build(0.2);
};

/** The scout's: made for jumping ditches, with foam wherever it hurts. */
const FOAM = '#46552f';
const SAND = '#c8b57e';
const bikeGreen = (): MeshData => {
  const b = new Builder(1213);
  diamond(b, 0.026);
  const mid = (t: number): Vec3 => [0, HEAD[1] + (0.47 - HEAD[1]) * t, HEAD[2] + (-0.145 - HEAD[2]) * t];
  b.use(FOAM, still).tube([mid(0.2), mid(0.5), mid(0.8)], 0.044, 9);
  b.use(SAND, still);
  for (const t of [0.27, 0.73]) b.tube([mid(t - 0.03), mid(t + 0.03)], 0.047, 9);
  for (const [t, x, up] of [[0.4, 0.034, 0.022], [0.52, -0.03, 0.03], [0.6, 0.03, 0.03]]) b.use('#2f3a22', still).move(x, mid(t)[1] + up, mid(t)[2], () => b.ball(0.02, 0.016, 0.03, { detail: 1 }));
  saddle(b, RUBBER);
  rack(b, RUBBER, '#5b5148');
  // A rolled blanket under the friend's seat, tied with string: one never knows how long a search will last.
  b.use(FOAM, { ...still, vary: 0.05 }).tube([[-0.12, 0.655, -0.71], [0.12, 0.655, -0.71]], 0.05, 9);
  b.use(SAND, still);
  for (const s of [-1, 1]) {
    b.tube([[s * 0.075, 0.655, -0.71], [s * 0.09, 0.655, -0.71]], 0.053, 9);
    b.move(s * 0.118, 0.655, -0.71, () => b.ball(0.008, 0.048, 0.048, { detail: 2 }));
  }
  b.use('#ff4a3a', { ...still, glow: 3 }).move(0, 0.5, -0.66, () => b.ball(0.035, 0.035, 0.02, { detail: 2 }));
  chain(b);
  return b.build(0.2);
};
const bikeGreenFork = (): MeshData => {
  const b = new Builder(1214);
  b.use('#ffffff', paint);
  legs(b, 0.021);
  bars(b, [[0, 0.745, 0.268], [0.06, 0.75, 0.266], [0.155, 0.885, 0.215], [0.19, 0.89, 0.16], [0.21, 0.865, 0.07]], RUBBER, '#ff8a2a');
  b.use(RUBBER, still).tube([rel([-0.13, 0.85, 0.23]), rel([0.13, 0.85, 0.23])], 0.012, 6);
  b.use(FOAM, still).tube([rel([-0.09, 0.85, 0.23]), rel([0.09, 0.85, 0.23])], 0.034, 9);
  // The plate, with a number somebody might recognise.
  b.move(...rel([0, 0.72, 0.36]), () => b.pitch(-0.25, () => {
    b.use(CREAM, still).slab([[-0.085, -0.03], [-0.05, -0.085], [0.05, -0.085], [0.085, -0.03], [0.085, 0.07], [-0.085, 0.07]], 0.014);
    b.use('#d8432e', still);
    for (const s of [-1, 1]) { b.move(s * 0.026, -0.055, 0.01, () => b.box(0.02, 0.1, 0.008, { bevel: 0 })); b.move(s * 0.026 - 0.014, 0.022, 0.01, () => b.roll(-0.7, () => b.box(0.013, 0.026, 0.008, { bevel: 0 }))); }
  }));
  // A torch held by two turns of string.
  b.use(RUBBER, still).tube([rel([0.075, 0.9, 0.17]), rel([0.075, 0.9, 0.27])], 0.02, 8);
  b.tube([rel([0.075, 0.9, 0.27]), rel([0.075, 0.9, 0.31])], [0.022, 0.034], 8);
  b.use('#fff0b0', { ...still, glow: 3 }).move(...rel([0.075, 0.9, 0.312]), () => b.ball(0.03, 0.03, 0.014, { detail: 2 }));
  return b.build(0.2);
};

/** The one who thinks of everything: a full basket, a radio with its aerial up, and enough pudding for a siege. */
const NAVY = '#2f5aa8';
const bikeBasket = (): MeshData => {
  const b = new Builder(1215);
  diamond(b, 0.028);
  b.use('#fffaf0', still);
  for (const t of [0.3, 0.42]) b.tube([t - 0.025, t + 0.025].map((k): Vec3 => [0, HEAD[1] + (0.47 - HEAD[1]) * k, HEAD[2] + (-0.145 - HEAD[2]) * k]), 0.031, 8);
  b.use(NAVY, still).tube([0.34, 0.38].map((k): Vec3 => [0, HEAD[1] + (0.47 - HEAD[1]) * k, HEAD[2] + (-0.145 - HEAD[2]) * k]), 0.032, 8);
  b.use('#fffaf0', still).move(0, HUB, BACK, () => guard(b, 0.75, Math.PI + 0.35, 14));
  reflector(b);
  saddle(b, NAVY);
  rack(b, STEEL, '#fffaf0');
  // Two bags hang from the rack.
  for (const s of [-1, 1]) {
    b.use(NAVY, { ...still, vary: 0.04 }).move(s * 0.115, 0.4, -0.55, () => b.box(0.06, 0.18, 0.24, { bevel: 0.018 }));
    b.use('#d8432e', still).move(s * 0.12, 0.52, -0.55, () => b.box(0.066, 0.07, 0.25, { bevel: 0.016 }));
    b.use('#f3c74d', still).move(s * 0.155, 0.525, -0.55, () => b.box(0.008, 0.022, 0.03, { bevel: 0 }));
  }
  b.use('#fffaf0', still).tube([[0.045, 0.31, 0.03], [0.05, 0.31, -0.2], [0.05, 0.285, -0.4]], 0.02, 5);
  chain(b);
  return b.build(0.2);
};
const bikeBasketFork = (): MeshData => {
  const b = new Builder(1216);
  b.use('#ffffff', paint);
  legs(b);
  b.use('#fffaf0', still).move(0, HUB - HEAD[1], FRONT - HEAD[2], () => guard(b, 0.55, Math.PI - 0.1, 12));
  bars(b, [[0, 0.765, 0.262], [0.12, 0.8, 0.25], [0.2, 0.845, 0.17], [0.21, 0.83, 0.1]], STEEL, NAVY);
  b.use('#d8432e', still).move(...rel([-0.13, 0.835, 0.235]), () => b.ball(0.034, 0.026, 0.034, { detail: 2 }));
  lamp(b, [0, 0.635, 0.4], 0.045, NAVY);
  b.move(...rel([0, 0.71, 0.46]), () => {
    // Wicker: hoops, and stakes between them.
    const hoop = (y: number, k: number, r: number): void => {
      const [w, d] = [0.15 * k, 0.115 * k];
      b.tube([[-w, y, -d * 0.6], [-w * 0.75, y, -d], [w * 0.75, y, -d], [w, y, -d * 0.6], [w, y, d * 0.6], [w * 0.75, y, d], [-w * 0.75, y, d], [-w, y, d * 0.6], [-w, y, -d * 0.6]], r, 5);
    };
    b.use('#c98f4e', { ...still, vary: 0.08 });
    for (let k = 0; k < 6; k++) hoop(0.012 + k * 0.028, 0.86 + k * 0.03, 0.0145);
    b.use('#a8703a', still);
    hoop(0.176, 1.05, 0.017);
    b.box(0.25, 0.012, 0.19, { bevel: 0 });
    // The puddings.
    for (const [x, z, r] of [[-0.075, 0.03, 0.2], [0.0, 0.055, 0.9], [-0.02, -0.035, 1.7]]) b.move(x, 0.115, z, () => b.turn(r, () => {
      b.use('#fffaf0', still).cylinder(0.027, 0.034, 0.055, 10);
      b.use('#5a3320', still).move(0, 0.052, 0, () => b.cylinder(0.03, 0.028, 0.008, 10));
    }));
    // The radio.
    b.move(0.085, 0.07, 0, () => b.roll(-0.16, () => {
      b.use('#3b3944', still).box(0.055, 0.19, 0.045, { bevel: 0.008 });
      b.use('#8d8a96', still).move(0, 0.115, 0.024, () => b.box(0.036, 0.05, 0.004, { bevel: 0 }));
      b.use('#ff8a2a', { ...still, glow: 3 }).move(-0.012, 0.176, 0.024, () => b.ball(0.007, 0.007, 0.005, { detail: 1 }));
      b.use(STEEL, still).tube([[0.016, 0.185, 0], [0.016, 0.42, -0.012]], [0.006, 0.003], 5);
      b.move(0.016, 0.42, -0.012, () => b.ball(0.007, 0.007, 0.007, { detail: 1 }));
    }));
  });
  return b.build(0.2);
};

/** The one they found in the woods: a grown-up's machine made small, and lights that blink though nobody plugged them in. */
const bikeWoods = (): MeshData => {
  const b = new Builder(1217);
  diamond(b, 0.022);
  b.use('#7a3a1e', still);
  for (const t of [0.24, 0.32, 0.4]) b.tube([t - 0.014, t + 0.014].map((k): Vec3 => [0, HEAD[1] + (0.47 - HEAD[1]) * k, HEAD[2] + (-0.145 - HEAD[2]) * k]), 0.025, 8);
  b.use('#ffffff', paint).move(0, HUB, BACK, () => guard(b, 0.75, Math.PI + 0.35, 14));
  reflector(b);
  saddle(b, '#6b3f26');
  rack(b, STEEL, WOOD_PALE);
  b.use('#7a3a1e', still).tube([[0.045, 0.31, 0.03], [0.05, 0.31, -0.2], [0.05, 0.285, -0.4]], 0.02, 5);
  chain(b);
  // The string of lights, wound along the frame then up a rod.
  const wind = (from: Vec3, to: Vec3, turns: number, r: number, bulbs: number, first: number): void => {
    const spot = (t: number, out: number): Vec3 => { const a = t * turns * Math.PI * 2; return [from[0] + (to[0] - from[0]) * t + Math.cos(a) * out, from[1] + (to[1] - from[1]) * t + Math.sin(a) * out, from[2] + (to[2] - from[2]) * t]; };
    b.use('#3d5a3a', still).tube(Array.from({ length: turns * 8 + 1 }, (_, k) => spot(k / (turns * 8), r)), 0.005, 4);
    for (let k = 0; k < bulbs; k++) b.use(['#ff4a3a', '#ffd24a', '#4aa8ff', '#5cd66a', '#ff7ad0'][(k + first) % 5], { ...still, glow: 3 }).move(...spot((k + 0.5) / bulbs, r + 0.014), () => b.ball(0.0155, 0.02, 0.0155, { detail: 1 }));
  };
  wind([0, HEAD[1] - 0.01, HEAD[2] - 0.03], [0, 0.48, -0.13], 4, 0.032, 6, 0);
  wind([0, 0.56, 0.3], [0, 0.3, 0.0], 3, 0.033, 5, 2);
  b.use(CREAM, still).tube([[-0.07, 0.3, BACK], [-0.09, 0.8, -0.56], [-0.1, 1.2, -0.62]], [0.009, 0.007, 0.005], 5);
  wind([-0.074, 0.62, -0.52], [-0.1, 1.17, -0.615], 5, 0.016, 7, 3);
  // A wizard's pennant.
  b.use('#6a4fb0', { ...still, sway: 0.05 });
  const [p, q, r]: [Vec3, Vec3, Vec3] = [[-0.1, 1.2, -0.62], [-0.099, 1.0, -0.59], [-0.13, 1.08, -0.88]];
  b.face([p, q, r]).face([r, q, p], 0.88);
  return b.build(0.2);
};
const bikeWoodsFork = (): MeshData => {
  const b = new Builder(1218);
  b.use('#ffffff', paint);
  legs(b, 0.016);
  b.move(0, HUB - HEAD[1], FRONT - HEAD[2], () => guard(b, 0.55, Math.PI - 0.1, 12));
  // Racing bars turned over, so that short arms can reach them.
  bars(b, [[0, 0.765, 0.262], [0.14, 0.77, 0.27], [0.185, 0.79, 0.33], [0.2, 0.84, 0.31], [0.205, 0.86, 0.2], [0.21, 0.84, 0.09]], STEEL, '#7a3a1e');
  b.use('#7a3a1e', still);
  for (const s of [-1, 1]) b.tube([[s * 0.14, 0.77, 0.27], [s * 0.185, 0.79, 0.33], [s * 0.2, 0.84, 0.31], [s * 0.205, 0.86, 0.2]].map((v) => rel(v as Vec3)), 0.0175, 7);
  b.use('#f3c74d', still).move(...rel([-0.09, 0.795, 0.262]), () => b.ball(0.032, 0.026, 0.032, { detail: 2 }));
  lamp(b, [0, 0.665, 0.4], 0.055, STEEL);
  return b.build(0.2);
};

/** Both pedals, around the axle. */
const bikeCrank = (): MeshData => {
  const b = new Builder(1204);
  b.use('#f3c74d', still).roll(Math.PI / 2, () => b.move(0, -0.052, 0, () => b.cylinder(0.062, 0.062, 0.012, 14)));
  b.use(STEEL, still);
  for (const s of [-1, 1]) b.tube([[s * 0.03, 0, 0], [s * 0.066, 0, 0], [s * 0.075, s * 0.085, 0]], 0.011, 5);
  b.use(RUBBER, still);
  for (const s of [-1, 1]) b.move(s * 0.125, s * 0.085, 0, () => b.box(0.085, 0.022, 0.07, { bevel: 0.006, middle: true }));
  return b.build(0);
};

export const WHEELS: Record<string, () => MeshData> = {
  bike, bikeFork, bikeBanana, bikeBananaFork, bikeGreen, bikeGreenFork, bikeBasket, bikeBasketFork, bikeWoods, bikeWoodsFork, bikeCrank,
  bikeWheel: wheel(1203, CREAM, STEEL), bikeWheelMud: wheel(1205, '#5b5148', '#8d8a96', true), bikeWheelTan: wheel(1206, '#d3a468', STEEL),
};
