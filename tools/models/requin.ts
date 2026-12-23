import { clamp, lerp, smoothstep, unit, type Vec3 } from './lib/engine/math.ts';
import { Builder, mix, sketching, type MeshData } from './lib/engine/mesh.ts';
import {
  coat, cover, dim, eyes, gullet, lift, limb, pair, matte, ribbon, seat, spread, still, through, trunk, wet, write, type Outline, type Paint, type Point, type Trunk,
} from './lib/assets/anatomy.ts';
import { WOOD, WOOD_DARK, WOOD_PALE } from './lib/assets/homes.ts';

/** The one everybody hums about, and the beach that swears there is nothing to see. All in metres. */

const box = (b: Builder, color: string, x: number, y: number, z: number, w: number, h: number, d: number, bevel = 0.02, stuff = {}): void => {
  b.use(color, { ...matte, ...stuff }).move(x, y, z, () => b.box(w, h, d, { bevel, middle: true }));
};
const around = (a: number, r: number, y: number): Vec3 => [Math.sin(a) * r, y, Math.cos(a) * r];

/** The rest of the alphabet, for `write`: one box high, 0.6 wide, stroke by stroke. */
const ABC: Record<string, ReadonlyArray<readonly Point[]>> = {
  B: [[[0.07, 0], [0.07, 1], [0.4, 0.97], [0.5, 0.77], [0.4, 0.55], [0.07, 0.53]], [[0.4, 0.55], [0.56, 0.3], [0.42, 0.02], [0.07, 0]]],
  C: [[[0.55, 0.85], [0.35, 1], [0.1, 0.8], [0.05, 0.45], [0.15, 0.12], [0.36, 0], [0.56, 0.14]]],
  D: [[[0.07, 0], [0.07, 1], [0.36, 0.94], [0.56, 0.62], [0.54, 0.3], [0.34, 0.04], [0.07, 0]]],
  E: [[[0.54, 1], [0.07, 1], [0.07, 0], [0.55, 0]], [[0.07, 0.53], [0.44, 0.53]]],
  F: [[[0.54, 1], [0.07, 1], [0.07, 0]], [[0.07, 0.52], [0.42, 0.52]]],
  G: [[[0.54, 0.86], [0.34, 1], [0.1, 0.82], [0.05, 0.45], [0.14, 0.12], [0.34, 0], [0.55, 0.12], [0.55, 0.44], [0.34, 0.44]]],
  H: [[[0.07, 0], [0.07, 1]], [[0.54, 0], [0.54, 1]], [[0.07, 0.52], [0.54, 0.52]]],
  I: [[[0.3, 0], [0.3, 1]]],
  J: [[[0.48, 1], [0.48, 0.2], [0.32, 0], [0.1, 0.06], [0.05, 0.26]]],
  K: [[[0.07, 0], [0.07, 1]], [[0.54, 1], [0.1, 0.46], [0.56, 0]]],
  L: [[[0.08, 1], [0.08, 0], [0.54, 0]]],
  N: [[[0.07, 0], [0.07, 1], [0.53, 0], [0.53, 1]]],
  O: [[[0.3, 1], [0.06, 0.78], [0.04, 0.3], [0.28, 0], [0.54, 0.24], [0.56, 0.74], [0.3, 1]]],
  P: [[[0.07, 0], [0.07, 1], [0.42, 0.98], [0.55, 0.76], [0.42, 0.5], [0.07, 0.46]]],
  Q: [[[0.3, 1], [0.06, 0.78], [0.04, 0.3], [0.28, 0], [0.54, 0.24], [0.56, 0.74], [0.3, 1]], [[0.34, 0.26], [0.6, -0.06]]],
  T: [[[0.02, 1], [0.58, 1]], [[0.3, 1], [0.3, 0]]],
  U: [[[0.06, 1], [0.06, 0.26], [0.28, 0], [0.52, 0.24], [0.54, 1]]],
  V: [[[0.03, 1], [0.3, 0], [0.57, 1]]],
  W: [[[0.0, 1], [0.14, 0], [0.3, 0.66], [0.46, 0], [0.6, 1]]],
  X: [[[0.04, 1], [0.56, 0]], [[0.56, 1], [0.04, 0]]],
  Y: [[[0.04, 1], [0.3, 0.5], [0.56, 1]], [[0.3, 0.5], [0.3, 0]]],
  Z: [[[0.05, 1], [0.55, 1], [0.05, 0], [0.57, 0]]],
  É: [[[0.54, 1], [0.07, 1], [0.07, 0], [0.55, 0]], [[0.07, 0.53], [0.44, 0.53]], [[0.24, 1.14], [0.42, 1.34]]],
  ',': [[[0.3, 0.1], [0.2, -0.14]]],
  '!': [[[0.3, 1], [0.3, 0.44]], [[0.28, 0.08], [0.32, 0.08]]],
  '-': [[[0.04, 0.45], [0.56, 0.45]]],
};
/** Paint on a plank, at this place of the plane facing +z; `lean` tilts the line, as when one writes in a hurry. */
const paint = (b: Builder, text: string, x: number, y: number, h: number, thick: number, color: string, lean = 0): void => {
  b.move(x, y, 0, () => b.roll(lean, () => write(b, text, h, thick, color, ABC)));
};

// ------------------------------------------------------------- the beast

const BACK = '#4f6088';
const BELLY = '#f6f0e2';
const GUM = '#d2547e';
const PALATE = '#a83a66';
const skin = coat(BACK, '#7d93bb', BELLY, 0.5, -0.12, 0.12);

/** Half of a mouth, hollowed on the side it shows the other: `side` is π for the one above, 0 for the one below. */
const half = (line: Outline['line'], snub: number, side: number, deep: (t: number) => number): Trunk => {
  const k = trunk({ line, snub, square: 2.3 });
  // The hollow goes straight up or down, whichever way the skin faces there.
  return { ...k, at: (t, a, h = 0) => { const p = k.at(t, a, h); return [p[0], p[1] + (side ? 1 : -1) * smoothstep(0.42, 0.78, Math.cos(a - side)) * deep(t), p[2]]; } };
};
const above = half([[6.3, 0.72, 0.36, 0.2], [5.9, 0.98, 0.2, 0.62], [5.0, 1.3, -0.02, 1.04], [4.0, 1.45, -0.2, 1.26], [3.0, 1.49, -0.28, 1.34], [1.9, 1.49, -0.3, 1.3]], 0.16, Math.PI, (t) => 0.95 * smoothstep(0.24, 0.62, t));
const below = half([[2.95, 0.02, -0.34, 0.34], [2.6, 0.06, -0.56, 0.72], [1.9, 0.04, -0.86, 1.06], [1.0, 0.0, -1.06, 1.26], [0.0, 0.0, -1.14, 1.36], [-0.5, 0.0, -1.14, 1.38]], 0.12, 0, (t) => 0.62 * smoothstep(0.1, 0.5, t));

const mirror = (path: readonly Point[], turn: number): Point[] => [...path, ...[...path].reverse().slice(1).map(([t, a]): Point => [t, turn - a])];
const RIM_UP = mirror([[0.84, 1.86], [0.64, 1.9], [0.42, 2.02], [0.29, 2.3], [0.23, 2.7], [0.215, Math.PI]], 2 * Math.PI);
const RIM_DOWN = mirror([[0.86, 1.24], [0.56, 1.2], [0.3, 1.1], [0.14, 0.86], [0.075, 0.45], [0.06, 0]], 0);

/** A row of teeth along a jaw: flat, wide, never two alike. `to` is up or down, `inside` how far behind the edge. */
const teeth = (b: Builder, k: Trunk, path: readonly Point[], n: number, size: number, to: 1 | -1, o: { inside?: number; gold?: number; gap?: number } = {}): void => {
  const { inside = 0, gold, gap } = o;
  const line = spread(path, n);
  line.forEach(([t, a], j) => {
    if (j === gap) return;
    const p = k.at(t, a);
    const [q, r] = [k.at(...line[Math.max(0, j - 1)]), k.at(...line[Math.min(n - 1, j + 1)])];
    const along = unit([r[0] - q[0], r[1] - q[1], r[2] - q[2]]);
    // Away from the tongue, on the level.
    const side = unit([along[2], 0, -along[0]]);
    const away = Math.sign(side[0] * p[0] + side[2] * (p[2] - k.z(0.8))) || 1;
    const h = size * (0.8 + b.random() * 0.4);
    const lean = (0.16 - inside * 0.9) * away;
    const c = j === gold ? '#f2b632' : lift('#efe6cc', 0.3 + b.random() * 0.6);
    seat(b, [p[0] - side[0] * away * inside, p[1] - to * 0.05, p[2] - side[2] * away * inside], along, [side[0] * lean, to, side[2] * lean], () => b.size(1, 1, 0.42, () => {
      b.use(dim(c, 0.12), j === gold ? wet : still).lathe([[h * 0.42, -h * 0.12], [h * 0.4, h * 0.18]], 7);
      b.use(c, j === gold ? wet : still).lathe([[h * 0.4, h * 0.18], [h * 0.27, h * 0.6], [h * 0.06, h * 0.98], [0, h]], 7);
    }));
  });
};
const gum = (b: Builder, rim: readonly Point[], k: Trunk): void => {
  b.use(GUM, wet);
  limb(b, spread(rim, 23).map(([t, a]) => k.at(t, a)), [0.1, 0.13, 0.14, 0.13, 0.1], (_, a) => (Math.sin(a) > 0 ? lift(GUM, 0.16) : GUM), { around: 7, n: 32 });
};

/** A fin like a knife: `lead` cuts the water, `trail` follows, from the root to the tip; rounded in between. */
const knife = (b: Builder, lead: readonly Vec3[], trail: readonly Vec3[], thick: number, up: Vec3): void => {
  const [n, m] = [18, 7];
  const [p, q] = [through(lead, n), through(trail, n)];
  const rows = p.map((from, r) => {
    const v = r / (n - 1);
    const face = (s: number, k: number): Vec3 => {
      const u = k / m;
      const h = s * (thick / 2) * (1 - 0.82 * v) * Math.sqrt(Math.max(0, 1 - (1 - u / 0.3) ** 2 * (u < 0.3 ? 1 : 0))) * (u < 0.3 ? 1 : 1 - ((u - 0.3) / 0.7) ** 1.6);
      return [0, 1, 2].map((i) => lerp(from[i], q[r][i], u) + up[i] * h) as unknown as Vec3;
    };
    return [...Array.from({ length: m + 1 }, (_, k) => face(1, k)), ...Array.from({ length: m }, (_, k) => face(-1, m - 1 - k))];
  });
  const end = (r: number): Vec3[] => rows[r].map(() => [0, 1, 2].map((i) => (p[r][i] + q[r][i]) / 2) as unknown as Vec3);
  const tone = (r: number, k: number): string => mix(mix(BACK, '#6d82ae', smoothstep(0, 9, r)), '#3f4f76', smoothstep(m - 2, m, k <= m ? k : 2 * m - k) * 0.7 + smoothstep(n - 4, n, r) * 0.3);
  b.use('#ffffff', wet).skin([end(0), ...rows, end(n - 1)], tone);
};
const flat = (path: readonly Point[]): Vec3[] => path.map(([z, y]) => [0, y, z]);

/** The whole beast but its lower jaw and its tail: nose towards +z, its back 1.7 above the origin. */
const requin = (): MeshData => {
  const b = new Builder(1301);
  const k = trunk({ line: [[2.4, 1.5, -1.42, 1.46], [1.2, 1.72, -1.6, 1.62], [-0.3, 1.74, -1.5, 1.5], [-2.0, 1.36, -1.06, 1.12], [-3.6, 0.76, -0.52, 0.6], [-5.1, 0.31, -0.18, 0.22]], snub: 0, square: 2.15 });
  b.use('#ffffff', wet);
  cover(b, k, skin, { rows: 20, around: 34, open: true });
  b.use('#ffffff', still);
  gullet(b, k, 2.6, '#b03e68', '#3a1034', 34);
  // Above the mouth: skin outside, a ribbed palate inside.
  const lid: Paint = (t, a) => {
    const v = Math.cos(a);
    // At the neck, the colours of the body, height for height; towards the nose, its own.
    const neck = clamp((above.at(t, a)[1] - 0.04) / 1.46, -1, 1);
    if (t < 0.2 || v > -0.3) return skin(t * 0.3, Math.acos(lerp(Math.cos(a * 0.93), neck, smoothstep(0.5, 0.86, t))));
    if (v > -0.42) return t < 0.24 ? BELLY : GUM;
    return Math.sin(t * 46) > 0.3 ? '#c04a74' : PALATE;
  };
  b.use('#ffffff', wet);
  cover(b, above, lid, { rows: 22, around: 40 });
  gum(b, RIM_UP, above);
  teeth(b, above, RIM_UP, 25, 0.62, -1, { gold: 15, gap: 7 });
  teeth(b, above, RIM_UP, 19, 0.4, -1, { inside: 0.3 });
  b.use('#ffffff', still);
  for (const s of [1, -1]) for (let q = 0; q < 5; q++) {
    const slit = (d: number): Point[] => [0, 0.25, 0.5, 0.75, 1].map((f): Point => [0.12 + q * 0.034 + d + 0.018 * Math.sin(f * Math.PI), s * lerp(1.0 + q * 0.03, 1.95 - q * 0.05, f)]);
    ribbon(b, k, slit(0.006), 0.1, '#38406a', { lift: 0.02, n: 11 });
    ribbon(b, k, slit(-0.003), 0.075, (t, a) => lift(skin(t, a), 0.14), { lift: 0.05, n: 11 });
  }
  // One of the eyes has seen things.
  eyes(b, above, 0.62, 1.02, 0.34, { iris: '#e8b23a', white: '#fdf6e0', lid: BACK, open: 0.62, mood: 0.42, pupil: 0.34, size: 0.86, look: [0.5, -0.06], under: 0.2 }, { sink: 0.3 });
  b.use('#ffffff', still);
  const seam = (at: Trunk, path: readonly Point[], n: number, w: number): void => {
    ribbon(b, at, path, w, '#f0b6b8', { lift: 0.03, n: 14, edge: '#b98aa6' });
    for (const [t, a] of spread(path, n).slice(1, -1)) ribbon(b, at, [[t - 0.006, a - w * 1.25], [t + 0.006, a + w * 1.25]], 0.05, '#5a3a5e', { lift: 0.045, n: 4 });
  };
  seam(above, [[0.3, 0.75], [0.44, 0.52], [0.62, 0.6], [0.8, 0.44]], 7, 0.1);
  seam(k, [[0.3, -1.15], [0.4, -0.85], [0.52, -1.05]], 6, 0.12);
  for (const q of [0, 1, 2]) ribbon(b, k, [[0.36 + q * 0.035, 1.0], [0.45 + q * 0.035, 1.28], [0.5 + q * 0.035, 1.55]], 0.07, '#e9d3dc', { lift: 0.025, n: 9 });
  // A sticking plaster on the snout. Somebody, somewhere, looks after him.
  for (const s of [0.5, -0.5]) seat(b, above.at(0.2, -0.5, 0.012), above.out(0.2, -0.5), [0, 0, 1], () => b.turn(Math.PI / 2, () => b.roll(s, () => {
    box(b, '#f0c496', 0, 0, 0, 0.56, 0.17, 0.02, 0.01);
    box(b, '#fbe6c8', 0, 0, 0.012, 0.18, 0.13, 0.014, 0.005);
  })));
  // And a heart on his flank, for the one who does.
  seat(b, k.at(0.46, 1.5, 0.02), k.out(0.46, 1.5), [0, 1, 0], () => b.turn(Math.PI / 2, () => {
    b.use('#e0486a', still).slab([[0, -0.5], [0.3, -0.18], [0.5, 0.1], [0.42, 0.34], [0.2, 0.4], [0, 0.22], [-0.2, 0.4], [-0.42, 0.34], [-0.5, 0.1], [-0.3, -0.18]], 0.05);
    b.use('#fbf3e0', still).move(0, -0.02, 0.03, () => b.slab([[-0.66, -0.14], [0.66, -0.14], [0.56, 0], [0.66, 0.14], [-0.66, 0.14], [-0.56, 0]], 0.03));
    b.move(0, -0.02, 0.05, () => paint(b, 'MAMAN', 0, 0, 0.17, 0.034, '#3a3a6a'));
  }));
  // Fins: the famous one has been chewed by something bigger.
  const side: Vec3 = [1, 0, 0];
  knife(b, flat([[1.3, 1.4], [0.7, 2.0], [0.0, 2.85], [-0.6, 3.5], [-1.0, 3.84]]), flat([[-0.9, 1.3], [-1.34, 1.72], [-1.06, 2.2], [-0.96, 2.62], [-0.7, 2.84], [-0.98, 3.02], [-0.9, 3.3], [-1.02, 3.6], [-1.14, 3.88]]), 0.5, side);
  knife(b, flat([[-3.2, 0.7], [-3.7, 1.05], [-4.05, 1.32]]), flat([[-3.9, 0.55], [-4.1, 0.85], [-4.25, 1.34]]), 0.2, side);
  knife(b, flat([[-3.0, -0.6], [-3.5, -0.95], [-3.85, -1.24]]), flat([[-3.7, -0.4], [-3.85, -0.8], [-4.05, -1.24]]), 0.2, side);
  pair(b, () => {
    knife(b, [[1.2, -0.85, 1.15], [2.05, -1.3, 0.75], [2.85, -1.85, 0.0], [3.3, -2.25, -0.75]], [[1.1, -0.95, -0.35], [1.75, -1.35, -0.4], [2.45, -1.85, -0.72], [3.24, -2.3, -0.98]], 0.42, unit([0.55, 0.83, 0.1]));
    knife(b, [[0.7, -0.75, -2.0], [1.15, -1.0, -2.45], [1.4, -1.18, -2.8]], [[0.6, -0.72, -2.7], [0.95, -0.95, -2.85], [1.36, -1.2, -2.98]], 0.18, unit([0.5, 0.85, 0]));
  });
  // The rope of the barrel, three times around, and its knot.
  b.use('#d8b470', matte);
  for (const q of [0, 1, 2]) b.tube(Array.from({ length: 21 }, (_, s): Vec3 => k.at(0.8 + q * 0.012 + 0.006 * Math.sin(s * 0.3 + q), (s / 20) * Math.PI * 2, 0.035)), 0.05, 6);
  b.move(...k.at(0.81, 0.2, 0.08), () => b.ball(0.13, 0.11, 0.13));
  return b.build(0.35);
};

/** The lower jaw, hanging from its hinge at the origin: with all that was caught in it and never went down. */
const machoire = (): MeshData => {
  const b = new Builder(1302);
  const floor: Paint = (t, a) => {
    const v = Math.cos(a);
    return v < 0.3 ? skin(0.2, Math.PI - (Math.PI - a) * 0.8) : v < 0.45 ? GUM : dim(PALATE, 0.55 * smoothstep(0.55, 1, t));
  };
  b.use('#ffffff', wet);
  cover(b, below, floor, { rows: 16, around: 36 });
  gum(b, RIM_DOWN, below);
  teeth(b, below, RIM_DOWN, 21, 0.54, 1, { gap: 5 });
  teeth(b, below, RIM_DOWN, 15, 0.34, 1, { inside: 0.28 });
  // A tongue, with its groove.
  b.use('#e8708e', wet);
  limb(b, [[0, -0.42, -0.2], [0, -0.3, 0.8], [0, -0.12, 1.6], [0, 0.06, 2.2]], [0.6, 0.64, 0.54, 0.2], (_, a) => (Math.abs(Math.cos(a)) < 0.2 && Math.sin(a) > 0 ? '#c85478' : '#ee7f9c'), { around: 14, n: 16, flat: 0.42 });
  if (sketching()) return b.build(0);
  // The plate of a car that was only passing by.
  b.move(0.86, 0.3, 2.16, () => b.turn(0.72, () => b.roll(-0.3, () => {
    box(b, '#1c1c22', 0, 0, 0, 1.02, 0.27, 0.035, 0.012, { glow: 5 });
    b.move(0, 0, 0.021, () => paint(b, '1975 GL 29', 0, 0, 0.17, 0.028, '#f4f2ea'));
    for (const s of [-1, 1]) b.use('#c8ccd2', wet).move(s * 0.46, 0.08, 0.02, () => b.ball(0.022, 0.022, 0.012));
  })));
  // An alarm clock, still going.
  b.move(-0.92, 0.36, 1.35, () => b.turn(-0.9, () => b.roll(0.28, () => {
    b.pitch(Math.PI / 2, () => {
      b.use('#e0463a', wet).move(0, -0.1, 0, () => b.lathe([[0, 0], [0.24, 0], [0.28, 0.04], [0.28, 0.16], [0.25, 0.2]], 20));
      b.use('#fdf6e2', still).move(0, 0.085, 0, () => b.lathe([[0.25, 0], [0, 0.004]], 20));
    });
    b.use('#2b2036', still);
    for (let q = 0; q < 12; q++) b.roll((q / 12) * Math.PI * 2, () => b.move(0, 0.205, 0.095, () => b.box(0.018, q % 3 ? 0.03 : 0.055, 0.008, { bevel: 0, middle: true })));
    b.roll(-1.0, () => b.move(0, 0.06, 0.1, () => b.box(0.028, 0.13, 0.008, { bevel: 0, middle: true })));
    b.roll(0.5, () => b.move(0, 0.085, 0.104, () => b.box(0.018, 0.18, 0.008, { bevel: 0, middle: true })));
    for (const s of [-1, 1]) {
      b.use('#f2c34a', wet).move(s * 0.17, 0.27, 0, () => b.roll(-s * 0.5, () => b.lathe([[0.1, 0], [0.09, 0.05], [0.04, 0.085], [0, 0.09]], 12)));
      b.use('#8a6a2a', matte).tube([[s * 0.15, -0.2, 0], [s * 0.22, -0.32, 0.02]], 0.025, 6);
    }
    b.use('#8a6a2a', matte).tube([[-0.09, 0.36, 0], [0, 0.44, 0], [0.09, 0.36, 0]], 0.018, 6);
  })));
  // A tin of sardines, opened from the inside.
  b.move(-0.62, 0.22, 2.2, () => b.turn(-0.4, () => b.roll(0.5, () => {
    b.use('#c9d0d8', wet).lathe([[0, 0], [0.17, 0], [0.18, 0.015], [0.17, 0.03], [0.17, 0.27], [0.18, 0.285], [0.165, 0.29], [0.15, 0.1], [0, 0.1]], 16);
    b.use('#e8b23a', still).lathe([[0.173, 0.06], [0.173, 0.23]], 16);
    b.move(0, 0.29, -0.16, () => b.pitch(-1.1, () => b.use('#dfe5ea', wet).lathe([[0, 0], [0.16, 0], [0.16, 0.014], [0, 0.014]], 14)));
    b.use('#4a7ab0', still).move(0, 0.145, 0.176, () => b.slab([[-0.09, 0], [-0.02, 0.04], [0.05, 0.015], [0.09, 0.045], [0.09, -0.045], [0.05, -0.015], [-0.02, -0.04]], 0.006));
  })));
  return b.build(0.2);
};
/** The tail, swinging from its root: the upper half does most of the work. */
const queue = (): MeshData => {
  const b = new Builder(1303);
  const k = trunk({ line: [[0.42, 0.38, -0.25, 0.29], [-0.4, 0.33, -0.2, 0.2], [-0.95, 0.24, -0.12, 0.08]], snub: 0 });
  b.use('#ffffff', wet);
  cover(b, k, skin, { rows: 5, around: 18 });
  knife(b, flat([[0.1, 0.1], [-0.6, 0.75], [-1.4, 1.75], [-2.1, 2.7], [-2.45, 2.95]]), flat([[-0.95, 0.0], [-1.35, 0.55], [-1.75, 1.35], [-2.2, 2.2], [-2.55, 2.98]]), 0.34, [1, 0, 0]);
  knife(b, flat([[0.0, 0.05], [-0.65, -0.5], [-1.25, -1.05], [-1.75, -1.5]]), flat([[-0.95, 0.1], [-1.25, -0.35], [-1.5, -0.95], [-1.85, -1.54]]), 0.3, [1, 0, 0]);
  return b.build(0.2);
};

// ------------------------------------------------- what he carries along

/** A barrel lying on the water, a rope on its belly. Its axis runs along x, the sea is at y = 0. */
const tonneau = (): MeshData => {
  const b = new Builder(1304);
  b.roll(Math.PI / 2, () => {
    b.use('#f2c21c', wet).lathe([[0.45, -0.72], [0.5, -0.5], [0.535, -0.25], [0.545, 0], [0.535, 0.25], [0.5, 0.5], [0.45, 0.72]], 24);
    // Both ends set back, as they are; the hoops stand out.
    for (const s of [-1, 1]) b.size(1, s, 1, () => b.use('#d69c12', matte).lathe([[0.45, 0.66], [0, 0.66]], 24).use('#f2c21c', wet).lathe([[0.45, 0.72], [0.42, 0.73], [0.41, 0.66]], 24));
    for (const [y, r] of [[-0.66, 0.47], [-0.27, 0.545], [0.27, 0.545], [0.66, 0.47]] as const) b.use('#5a4636', wet).move(0, y, 0, () => b.lathe([[r - 0.02, -0.045], [r + 0.022, -0.04], [r + 0.022, 0.04], [r - 0.02, 0.045]], 24));
    b.use('#5a4636', matte).move(0.22, 0.66, 0, () => b.cylinder(0.07, 0.07, 0.04, 8));
    // Rust.
    b.use('#b8741c', still);
    for (const [a, y, r] of [[0.7, 0.45, 0.08], [2.9, -0.47, 0.1], [4.2, 0.12, 0.07], [5.4, -0.45, 0.08]] as const) b.turn(a, () => b.move(0, y, 0.545 - y * y * 0.17, () => b.ball(r, r * 0.6, 0.02)));
  });
  // His number: there were others before.
  b.pitch(-0.24, () => b.move(-0.46, 0, 0.525, () => paint(b, '3', 0, 0, 0.36, 0.06, '#3a2a20')));
  b.use('#d8b470', matte);
  for (const x of [-0.12, 0.0, 0.13]) b.tube(Array.from({ length: 19 }, (_, s): Vec3 => { const a = (s / 18) * Math.PI * 2; return [x + 0.04 * Math.sin(a * 2), Math.cos(a) * 0.59, Math.sin(a) * 0.59]; }), 0.04, 6);
  b.tube([[0.05, 0.02, 0.6], [0.1, -0.2, 0.95], [0.05, -0.55, 1.5], [0, -1.0, 2.2]], 0.045, 6);
  return b.build(0.2);
};

/** One striped sock, hanging from its cuff, darned at the heel. */
const chaussette = (): MeshData => {
  const b = new Builder(1305);
  const bands = ['#e4482e', '#fff3dd', '#e4482e', '#fff3dd', '#e4482e', '#fff3dd', '#e4482e', '#fff3dd', '#4f86c6'];
  b.use('#ffffff', still);
  limb(b, [[0, 0, 0], [0.01, -0.12, 0.01], [0, -0.28, 0], [0, -0.42, 0.02], [0, -0.5, 0.12], [0.01, -0.54, 0.26]], [0.075, 0.08, 0.085, 0.095, 0.085, 0.07], '', { around: 12, n: 27, bands, flat: 0.62 });
  b.use('#f5c63c', still).move(0.045, -0.44, -0.02, () => b.roll(0.3, () => b.box(0.03, 0.07, 0.07, { bevel: 0.008, middle: true })));
  return b.build(0);
};

// --------------------------------------------------------- the false one

/** Grey paint on one side, and on the other what it really is. On its plank, at the level of the sea. */
const fauxAileron = (): MeshData => {
  const b = new Builder(1306);
  const card: Point[] = [[0.42, 0.42], [0.06, 0.98], [-0.36, 1.34], [-0.62, 1.36], [-0.5, 1.02], [-0.44, 0.5], [-0.62, 0], [0.62, 0]];
  b.turn(-Math.PI / 2, () => {
    b.use('#c39355', { vary: 0.02, snow: 0 }).slab(card, 0.05);
    b.use('#5d6c8e', still).move(0, 0, 0.03, () => b.slab(card.map(([x, y]): Point => [x * 0.95 - 0.01, y * 0.97 + 0.012]), 0.012));
    b.use('#6f80a4', still);
    for (const [x, y, w] of [[0.1, 0.34, 0.5], [-0.12, 0.66, 0.42], [-0.2, 0.96, 0.3]] as const) b.move(x, y, 0.038, () => b.roll(-0.12, () => b.box(w, 0.05, 0.006, { bevel: 0, middle: true })));
    b.move(0, 0, -0.027, () => b.turn(Math.PI, () => {
      paint(b, 'FRAGILE', 0.03, 0.44, 0.125, 0.026, '#a8322a', 0.05);
      paint(b, 'HAUT', 0.17, 0.7, 0.12, 0.026, '#3a2a20', -0.06);
      b.use('#3a2a20', still).move(0.24, 0.93, 0.001, () => { b.box(0.03, 0.2, 0.004, { bevel: 0, middle: true }); b.move(0, 0.12, 0, () => b.slab([[-0.07, 0], [0.07, 0], [0, 0.09]], 0.004)); });
    }));
    // Far too much sticky tape.
    b.use('#efe2b8', { ...still, glow: 5 });
    for (const [x, y, r] of [[0.44, 0.05, 0.5], [-0.5, 0.06, -0.4], [0.0, 0.04, 0.05]] as const) b.move(x, y, 0, () => b.roll(r, () => b.box(0.34, 0.09, 0.09, { bevel: 0.004, middle: true })));
  });
  box(b, '#e8a43a', 0, -0.04, 0, 0.44, 0.09, 1.7, 0.03);
  for (const z of [-0.5, 0.1, 0.55]) box(b, '#fff3dd', 0, -0.035, z, 0.45, 0.095, 0.1, 0.01);
  return b.build(0.25);
};
/** One of the two behind it: a bathing cap, a mask too big, and the grin of a job well done. */
const farceur = (seed: number, cap: string, trim: string): (() => MeshData) => () => {
  const b = new Builder(seed);
  b.use('#f6c9a2', matte).ball(0.2, 0.21, 0.2, { detail: 2 });
  b.use(cap, wet).move(0, 0.03, -0.015, () => b.ball(0.212, 0.2, 0.212, { detail: 2, shape: (v) => (v[1] < 0.1 ? 0.9 : 1) }));
  for (const y of [0.09, 0.15]) b.use(trim, still).move(0, y, -0.015, () => b.lathe([[0.2 - (y - 0.09) * 0.7, 0], [0.208 - (y - 0.09) * 0.8, 0.012], [0.196 - (y - 0.09) * 0.8, 0.024]], 20));
  b.move(0, 0.03, 0.14, () => {
    b.use('#2f3a5c', wet).size(1, 0.72, 1, () => b.pitch(Math.PI / 2, () => b.lathe([[0.15, 0], [0.165, 0.03], [0.165, 0.075], [0.145, 0.09], [0.14, 0.06]], 20)));
    b.use('#9fdcf0', wet).size(1, 0.72, 1, () => b.pitch(Math.PI / 2, () => b.lathe([[0.145, 0.055], [0, 0.062]], 20)));
    for (const s of [-1, 1]) {
      b.use('#ffffff', still).move(s * 0.055, 0.005, 0.064, () => b.ball(0.036, 0.045, 0.01));
      b.use('#231726', still).move(s * 0.05, 0.0, 0.074, () => b.ball(0.017, 0.022, 0.006));
    }
  });
  b.use('#7a2438', still).move(0, -0.115, 0.165, () => b.ball(0.07, 0.035, 0.03));
  b.use('#fffaf0', still).move(0, -0.1, 0.183, () => b.box(0.075, 0.018, 0.02, { bevel: 0.004, middle: true }));
  b.use(trim, still).tube([[-0.05, -0.13, 0.19], [-0.2, -0.12, 0.14], [-0.235, 0.05, 0.04], [-0.23, 0.42, 0]], 0.022, 7);
  b.use('#e4482e', still).tube([[-0.23, 0.38, 0], [-0.23, 0.46, 0]], 0.026, 7);
  b.use('#f6c9a2', matte).move(0, -0.26, -0.02, () => b.ball(0.2, 0.12, 0.14));
  return b.build(0.15);
};

// ------------------------------------------------------------- the beach

const MORSE: Record<string, string> = {
  A: '.-', B: '-...', C: '-.-.', D: '-..', E: '.', F: '..-.', G: '--.', H: '....', I: '..', J: '.---', K: '-.-', L: '.-..', M: '--', N: '-.',
  O: '---', P: '.--.', Q: '--.-', R: '.-.', S: '...', T: '-', U: '..-', V: '...-', W: '.--', X: '-..-', Y: '-.--', Z: '--..',
};
/** Swimming is forbidden. Or not: somebody with a sash went over it. On its back, how buoys talk. */
const interdite = (): MeshData => {
  const b = new Builder(1310);
  for (const s of [-1, 1]) b.use(WOOD_DARK, { vary: 0.05 }).move(s * 1.25, -0.6, 0, () => b.cylinder(0.075, 0.065, 3.35, 8));
  for (let k = 0; k < 5; k++) box(b, k % 2 ? '#fbf6ea' : '#f4ecdb', 0, 1.02 + k * 0.33, 0, 2.86 - (k % 2) * 0.05, 0.32, 0.17, 0.015);
  b.use('#d8382e', still);
  for (const [x, y, w, h] of [[0, 0.9, 2.74, 0.06], [0, 2.46, 2.74, 0.06], [-1.36, 1.68, 0.06, 1.6], [1.36, 1.68, 0.06, 1.6]] as const) b.move(x, y, 0.09, () => b.box(w, h, 0.02, { bevel: 0, middle: true }));
  b.move(0, 0, 0.09, () => {
    paint(b, 'BAIGNADE', 0.24, 2.1, 0.33, 0.07, '#26233a');
    paint(b, 'INTERDITE', 0.0, 1.64, 0.35, 0.072, '#d8382e');
    // The little picture: a fin in a red ring.
    b.move(-1.02, 2.09, 0, () => {
      b.use('#26233a', still).slab([[-0.13, -0.08], [0.13, -0.08], [0.09, 0.02], [0.1, 0.15], [-0.02, 0.09]], 0.012);
      b.use('#d8382e', still).pitch(Math.PI / 2, () => b.lathe([[0.18, 0], [0.18, 0.014], [0.225, 0.014], [0.225, 0]], 24));
      b.roll(0.8, () => b.move(0, 0, 0.012, () => b.box(0.4, 0.045, 0.012, { bevel: 0, middle: true })));
    });
    // The brush of the town hall, in a hurry.
    b.move(0, 0, 0.022, () => {
      b.use('#2f6fc0', still);
      b.move(0.05, 1.66, 0, () => b.roll(0.05, () => b.box(2.45, 0.055, 0.006, { bevel: 0, middle: true })));
      b.move(0.0, 1.58, 0, () => b.roll(-0.035, () => b.box(2.3, 0.045, 0.006, { bevel: 0, middle: true })));
      paint(b, 'MAIS  SI,  MAIS  SI  !', -0.04, 1.23, 0.18, 0.034, '#2f6fc0', 0.03);
      paint(b, '- LE  MAIRE', 0.72, 1.0, 0.12, 0.022, '#2f6fc0', 0.02);
    });
  });
  if (sketching()) return b.build(0.3);
  // The back, for those who come out of the water.
  b.turn(Math.PI, () => b.move(0, 0, 0.09, () => {
    box(b, '#23445a', 0, 1.68, 0, 2.7, 1.52, 0.02, 0.008);
    b.move(0, 0, 0.014, () => {
      paint(b, 'CE  QUE  DIT  LA  BOUÉE', 0, 2.29, 0.135, 0.024, '#ffd76a');
      const dash = (c: string, x: number, y: number): number => {
        const w = c === '-' ? 0.095 : 0.034;
        b.use('#8fe0ff', still).move(x + w / 2, y, 0, () => b.box(w, 0.036, 0.006, { bevel: 0, middle: true }));
        return x + w + 0.026;
      };
      Object.entries(MORSE).forEach(([letter, code], k) => {
        const [x, y] = [-1.2 + Math.floor(k / 7) * 0.64, 2.08 - (k % 7) * 0.178];
        paint(b, letter, x + 0.05, y, 0.125, 0.026, '#fff6e0');
        [...code].reduce((u, c) => dash(c, u, y), x + 0.19);
      });
      // A dong lasts, a ding does not.
      for (const [c, word, y] of [['.', 'DING', 1.17], ['-', 'DONG', 1.03]] as const) { dash(c, 0.72, y); paint(b, word, 1.05, y, 0.1, 0.018, '#ffd76a'); }
    });
  }));
  return b.build(0.25);
};

/** The high chair of the lifeguard, who left a note, and a flag that is red today. */
const vigie = (): MeshData => {
  const b = new Builder(1311);
  const [white, red] = ['#fbf4e4', '#e0463a'];
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.use(white, matte).tube([[x * 0.78, -0.3, z * 0.72], [x * 0.52, 2.5, z * 0.4]], 0.065, 7);
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.use(red, matte).tube([[x * 0.7, 0.6, z * 0.62], [x * 0.58, 1.9, -z * 0.46]], 0.04, 6);
  for (let k = 0; k < 6; k++) { const f = 0.12 + k * 0.155; box(b, k % 2 ? red : white, 0, -0.1 + f * 2.7, 0.72 - f * 0.33, 1.42 - f * 0.4, 0.09, 0.09, 0.02); }
  box(b, WOOD_PALE, 0, 2.5, 0, 1.3, 0.09, 1.05);
  box(b, white, 0, 2.86, 0.0, 1.06, 0.08, 0.72);
  for (let k = 0; k < 4; k++) box(b, k % 2 ? white : red, -0.4 + k * 0.265, 3.36, -0.36, 0.24, 0.95, 0.06);
  for (const x of [-1, 1]) { box(b, white, x * 0.56, 3.14, 0.02, 0.1, 0.06, 0.8); b.use(white, matte).tube([[x * 0.56, 2.52, 0.36], [x * 0.56, 3.12, 0.36]], 0.035, 6); }
  // The parasol, and the binoculars nobody is looking through.
  b.use(WOOD, matte).tube([[-0.3, 2.5, -0.44], [-0.3, 4.9, -0.44]], 0.035, 6);
  b.move(-0.3, 4.5, -0.3, () => b.pitch(0.12, () => {
    for (let k = 0; k < 8; k++) {
      const [p, q] = [(k / 8) * Math.PI * 2, ((k + 1) / 8) * Math.PI * 2];
      b.use(k % 2 ? white : red, matte).face([around(p, 1.35, 0), around(q, 1.35, 0), around(q, 0.75, 0.34), around(p, 0.75, 0.34)]);
      b.face([around(p, 0.75, 0.34), around(q, 0.75, 0.34), [0, 0.52, 0]]).face([around(q, 1.35, 0), around(p, 1.35, 0), [0, 0.42, 0]], 0.7);
    }
  }));
  for (const s of [-1, 1]) b.use('#2f3a5c', wet).move(0.3 + s * 0.06, 2.95, 0.12, () => b.pitch(Math.PI / 2, () => b.lathe([[0.035, -0.08], [0.055, 0.02], [0.055, 0.09], [0, 0.085]], 10)));
  // A ring to throw, never thrown.
  b.move(0.0, 1.62, 0.66, () => b.pitch(0.12, () => { for (let k = 0; k < 8; k++) b.use(k % 2 ? white : red, matte).tube(Array.from({ length: 5 }, (_, s): Vec3 => { const a = ((k + s / 4) / 8) * Math.PI * 2; return [Math.sin(a) * 0.32, Math.cos(a) * 0.32, 0]; }), 0.085, 8); }));
  b.move(0.36, 2.28, 0.5, () => b.pitch(0.1, () => b.roll(-0.05, () => {
    box(b, '#fff8d8', 0, 0, 0, 0.62, 0.34, 0.015, 0.004);
    b.move(0, 0, 0.01, () => { paint(b, 'JE REVIENS', 0, 0.07, 0.085, 0.016, '#3a3a6a'); paint(b, 'UN JOUR', 0.02, -0.07, 0.07, 0.013, '#3a3a6a', 0.04); });
  })));
  // The flag.
  b.use(white, matte).tube([[0.6, 2.5, -0.5], [0.6, 5.6, -0.5]], [0.04, 0.03], 7);
  b.use('#f2c34a', wet).move(0.6, 5.64, -0.5, () => b.ball(0.07));
  const cloth = Array.from({ length: 9 }, (_, k): Vec3[] => [0, 1, 2, 3].map((r): Vec3 => [0.62 + (k / 8) * 1.35, 5.5 - r * 0.27 - (k / 8) * 0.08, -0.5 + Math.sin(k * 0.95) * 0.09 * (k / 8)]));
  b.use('#ffffff', still);
  b.skin(cloth, () => red, (k) => (k / 8) * 0.5);
  b.skin([...cloth].reverse(), () => dim(red, 0.1), (k) => (1 - k / 8) * 0.5);
  return b.build(0.35);
};

/** « Come and swim »: a poster as large as a house. Somebody has completed the picture. */
const affiche = (): MeshData => {
  const b = new Builder(1312);
  for (const x of [-2.3, 0, 2.3]) {
    b.use(WOOD_DARK, { vary: 0.05 }).move(x, -0.5, -0.12, () => b.box(0.17, 4.5, 0.17, { bevel: 0.02 }));
    b.use(WOOD, { vary: 0.05 }).tube([[x, -0.2, -1.3], [x, 2.6, -0.18]], 0.06, 6);
  }
  for (let k = 0; k < 7; k++) box(b, k % 2 ? '#c9a273' : '#bd9465', 0, 1.12 + k * 0.4, -0.03, 5.5, 0.39, 0.07, 0.012, { vary: 0.05 });
  // Paper cut-outs, one over the other.
  const cut = (shape: readonly Point[], color: string, z: number): void => { b.use(color, still).move(0, 0, z, () => b.slab(shape, 0.008)); };
  const round = (x: number, y: number, r: number, ry = r): Point[] => Array.from({ length: 20 }, (_, k): Point => [x + Math.cos((k / 20) * Math.PI * 2) * r, y + Math.sin((k / 20) * Math.PI * 2) * ry]);
  cut([[-2.6, 1.02], [2.6, 1.02], [2.6, 3.6], [-2.6, 3.6]], '#9fdcec', 0.012);
  cut(round(1.75, 2.98, 0.4), '#ffd84a', 0.02);
  for (let k = 0; k < 10; k++) { const a = (k / 10) * Math.PI * 2; b.use('#ffd84a', still).move(1.75 + Math.cos(a) * 0.56, 2.98 + Math.sin(a) * 0.56, 0.02, () => b.roll(a, () => b.box(0.18, 0.06, 0.008, { bevel: 0, middle: true }))); }
  for (const [j, color] of [[0, '#4fb3dc'], [1, '#3a96cc'], [2, '#2a7ab8']] as const) {
    const top = Array.from({ length: 27 }, (_, k): Point => [-2.6 + k * 0.2, 2.0 - j * 0.36 + Math.sin(k * 0.95 + j * 1.7) * 0.07]);
    for (let k = 1; k < top.length; k++) cut([[top[k - 1][0], 1.02], [top[k][0], 1.02], top[k], top[k - 1]], color, 0.026 + j * 0.012);
  }
  // A sheep on a rubber ring, delighted.
  b.move(0.62, 1.86, 0, () => {
    cut(round(0, 0.02, 0.62, 0.24), '#ff7ab0', 0.034);
    cut(round(0, 0.06, 0.4, 0.12), '#ffd3e4', 0.043);
    for (const [x, y, r] of [[-0.24, 0.24, 0.2], [0, 0.32, 0.24], [0.22, 0.24, 0.2], [0, 0.16, 0.26]] as const) cut(round(x, y, r), '#fffaf0', 0.05);
    cut(round(0.34, 0.46, 0.15, 0.18), '#4a3a44', 0.058);
    for (const s of [0.29, 0.39]) { cut(round(s, 0.5, 0.036), '#ffffff', 0.066); cut(round(s + 0.008, 0.496, 0.017), '#231726', 0.074); }
    cut([[0.28, 0.4], [0.34, 0.365], [0.4, 0.4], [0.34, 0.385]], '#ffd3c8', 0.066);
    cut(round(0.34, 0.63, 0.13, 0.07), '#fffaf0', 0.064);
  });
  b.move(0, 0, 0.022, () => {
    paint(b, 'VENEZ  VOUS', -0.85, 3.3, 0.36, 0.085, '#d8382e');
    paint(b, 'BAIGNER !', -0.85, 2.76, 0.42, 0.1, '#d8382e');
  });
  b.move(0, 0, 0.066, () => paint(b, 'LA  MER  EST  TOUJOURS  CALME', 0, 1.17, 0.17, 0.034, '#eaf8ff'));
  // Children have been here: black paint, and drips.
  const ink = '#1d1a2a';
  cut([[-0.95, 1.72], [0.02, 1.72], [-0.12, 2.0], [-0.1, 2.42], [-0.02, 2.62], [-0.34, 2.5], [-0.66, 2.16]], ink, 0.082);
  for (const [x, y, l] of [[-0.74, 1.72, 0.3], [-0.42, 1.72, 0.17], [-0.16, 1.72, 0.42]] as const) b.use(ink, still).move(x, y - l / 2, 0.08, () => b.box(0.035, l, 0.012, { bevel: 0, middle: true }));
  cut(round(-1.72, 2.1, 0.62, 0.27), '#fffaf0', 0.066);
  cut([[-1.24, 2.02], [-0.98, 1.96], [-1.3, 2.18]], '#fffaf0', 0.066);
  b.move(0, 0, 0.076, () => paint(b, 'GLOUPS', -1.72, 2.1, 0.2, 0.042, ink, 0.07));
  // And the little moustache every poster gets in the end.
  b.use(ink, still).move(0.96, 2.265, 0.08, () => b.slab([[-0.11, 0.02], [-0.05, 0.035], [0, 0.015], [0.05, 0.035], [0.11, 0.02], [0.05, -0.005], [0, 0.0], [-0.05, -0.005]].reverse() as Point[], 0.006));
  return b.build(0.25);
};

/** Chalk on slate, then five nails across it. A shark, a very small sailor, and a price. */
const ardoise = (): MeshData => {
  const b = new Builder(1313);
  for (const s of [-1, 1]) b.use(WOOD, matte).tube([[s * 0.42, -0.05, 0.16], [s * 0.36, 1.02, -0.06]], 0.028, 6);
  b.use(WOOD, matte).tube([[0, 0, -0.4], [0, 0.96, -0.07]], 0.028, 6);
  const [white, amber] = ['#f2f4ea', '#ffd76a'];
  const chalk = (path: readonly Point[], w = 0.014, color = white): void => {
    b.use(color, still);
    for (let k = 1; k < path.length; k++) {
      const [p, q] = [path[k - 1], path[k]];
      b.move((p[0] + q[0]) / 2, (p[1] + q[1]) / 2, 0, () => b.roll(Math.atan2(q[1] - p[1], q[0] - p[0]), () => b.box(Math.hypot(q[0] - p[0], q[1] - p[1]) + w * 0.6, w, 0.004, { bevel: 0, middle: true })));
    }
  };
  b.move(0, 0.66, 0.03, () => b.pitch(-0.19, () => {
    box(b, WOOD_PALE, 0, 0, 0, 1.1, 0.8, 0.05, 0.015);
    box(b, '#25382f', 0, 0, 0.022, 0.99, 0.69, 0.02, 0.004);
    b.move(0, 0, 0.035, () => {
      // His back, his fin, his tail; then the mouth, wide open.
      chalk(spread([[-0.05, 0.16], [-0.16, 0.2], [-0.3, 0.14], [-0.4, 0.06]], 8));
      chalk([[-0.14, 0.2], [-0.2, 0.31], [-0.25, 0.17]]);
      chalk([[-0.4, 0.06], [-0.47, 0.17], [-0.44, 0.03], [-0.47, -0.08], [-0.4, 0.02]]);
      chalk(spread([[-0.4, 0.02], [-0.28, -0.05], [-0.14, -0.1], [0.02, -0.1]], 8));
      chalk([[-0.05, 0.16], [0.08, 0.13], [-0.06, 0.04], [0.02, -0.1]]);
      chalk([[0.06, 0.125], [0.035, 0.085], [0.02, 0.105], [-0.005, 0.06], [-0.02, 0.085], [-0.04, 0.045]], 0.01);
      chalk([[0.015, -0.085], [0.005, -0.045], [-0.012, -0.06], [-0.025, -0.01], [-0.035, -0.03]], 0.01);
      chalk([[-0.12, 0.13], [-0.1, 0.115]], 0.022);
      // The sailor, arms up.
      chalk(Array.from({ length: 9 }, (_, k): Point => [0.17 + Math.cos(k * 0.785) * 0.028, 0.09 + Math.sin(k * 0.785) * 0.028]), 0.01, amber);
      for (const path of [[[0.17, 0.06], [0.17, -0.02], [0.14, -0.07]], [[0.17, -0.02], [0.2, -0.07]], [[0.125, 0.09], [0.17, 0.035], [0.215, 0.09]]] as Point[][]) chalk(path, 0.011, amber);
      paint(b, '100 oo', 0.25, 0.24, 0.1, 0.015, white, 0.06);
      paint(b, 'CONTANT', 0.355, 0.02, 0.046, 0.008, white, -0.05);
      paint(b, 'SEAU  COMPRIS', 0.19, -0.26, 0.055, 0.009, white, 0.02);
      for (let k = 0; k < 5; k++) chalk(spread([[-0.46, -0.2 + k * 0.035], [-0.2, -0.27 + k * 0.035], [0.0, -0.235 + k * 0.03]], 5), 0.0055, '#8fa79a');
    });
  }));
  return b.build(0.2);
};

/** The buoy that talks: a cage on a float, a lamp above. The sea is at y = 0; its bell hangs at 2.24, its light sits at 2.45. */
const boueeCloche = (): MeshData => {
  const b = new Builder(1314);
  b.use('#e4482e', wet).lathe([[0, -0.9], [0.55, -0.8], [0.95, -0.35], [1.02, 0.05], [0.96, 0.3], [0.86, 0.38], [0, 0.4]], 22);
  b.use('#fff3dd', still).lathe([[1.0, -0.08], [1.03, -0.05], [1.035, 0.1], [1.0, 0.16]], 22);
  const iron = '#3a4460';
  b.use(iron, matte);
  for (let k = 0; k < 4; k++) { const a = (k / 4) * Math.PI * 2 + Math.PI / 4; b.tube([around(a, 0.74, 0.34), around(a, 0.3, 2.3)], 0.05, 7); }
  for (const [y, r] of [[1.0, 0.61], [1.7, 0.45]] as const) b.tube(Array.from({ length: 17 }, (_, s) => around((s / 16) * Math.PI * 2, r, y)), 0.03, 6);
  b.move(0, 2.26, 0, () => b.lathe([[0, 0], [0.36, 0], [0.38, 0.04], [0.36, 0.09], [0.2, 0.12], [0, 0.12]], 16));
  // The initial of an old friend, and what a gull thinks of it.
  b.move(0, 0.03, 1.04, () => paint(b, 'Q', 0, 0, 0.3, 0.055, '#26233a'));
  b.use('#f8f8f2', still).move(-0.5, 0.36, 0.45, () => b.ball(0.11, 0.03, 0.14));
  b.use(iron, matte).move(0, 2.38, 0, () => {
    b.lathe([[0.2, 0], [0.2, 0.05], [0.12, 0.06]], 12);
    for (let k = 0; k < 4; k++) { const a = (k / 4) * Math.PI * 2; b.tube([around(a, 0.17, 0.05), around(a, 0.17, 0.38)], 0.014, 5); }
    b.move(0, 0.38, 0, () => b.lathe([[0.22, 0], [0.2, 0.05], [0.05, 0.13], [0, 0.14]], 12));
  });
  b.use('#c8b890', wet).move(0, 2.45, 0, () => b.lathe([[0.1, 0], [0.13, 0.06], [0.13, 0.22], [0.1, 0.3]], 12));
  return b.build(0.3);
};
/** Its lamp, once lit. */
const boueeFeu = (): MeshData => {
  const b = new Builder(1315);
  b.use('#fff0b0', { glow: 2, ...still }).lathe([[0, 0], [0.12, 0.01], [0.155, 0.08], [0.155, 0.24], [0.12, 0.31], [0, 0.32]], 12);
  return b.build(0);
};
/** Its bell. */
const boueeBattant = (): MeshData => {
  const b = new Builder(1316);
  b.use('#d9a23a', wet).lathe([[0.27, -0.62], [0.3, -0.6], [0.25, -0.5], [0.17, -0.3], [0.13, -0.12], [0.06, -0.05], [0, -0.04]], 18);
  b.use('#7a5618', matte).lathe([[0, -0.15], [0.1, -0.2], [0.2, -0.4], [0.27, -0.62]], 14);
  b.use('#3a4460', matte).tube([[0, 0.05, 0], [0, -0.55, 0]], 0.02, 5).move(0, -0.62, 0, () => b.ball(0.07));
  return b.build(0.1);
};

export const REQUIN: Record<string, () => MeshData> = {
  requin, 'requin:machoire': machoire, 'requin:queue': queue, tonneau, chaussette, fauxAileron,
  'farceur:0': farceur(1307, '#f06a9a', '#fff3dd'), 'farceur:1': farceur(1308, '#3fa06a', '#ffd84a'),
  interdite, vigie, affiche, 'ardoise:requin': ardoise, 'bouee:cloche': boueeCloche, 'bouee:feu': boueeFeu, 'bouee:battant': boueeBattant,
};
