import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { box, ring, still } from './casino.ts';
import { pixels } from './secrets.ts';

/** The black stone and what lies beyond it: the bone and the clog, the corridor of lights, the white room and its keeper. In metres. */

const WHITE = '#f6f8f8';
const TRIM = '#ffffff';
const SHADE = '#dfe8ea';
const BRASS = '#d9a441';
const BRASS_DARK = '#a87428';
const INK = '#2b2b33';
type Dot = readonly [number, number];
/** A flat shape that may have hollows, as long as each of its points can see the origin. */
const cut = (b: Builder, rim: readonly Dot[], thick: number): void => {
  rim.forEach(([x, y], k) => {
    const [u, v] = rim[(k + 1) % rim.length];
    b.face([[0, 0, thick], [x, y, thick], [u, v, thick]]).face([[x, y, 0], [u, v, 0], [u, v, thick], [x, y, thick]]);
  });
};
const starry = (r: number, dent = 0.46): Dot[] => Array.from({ length: 10 }, (_, k) => { const a = -(k / 10) * Math.PI * 2; const q = k % 2 ? r * dent : r; return [Math.sin(a) * q, Math.cos(a) * q] as const; });
/** Rows of a skin, each laid twice: two colours then meet along a sharp line. */
const twice = <T>(rows: readonly T[]): T[] => rows.flatMap((r) => [r, r]);

// ------------------------------------------------------------ the stone

/** One, four, nine: 0.53 by 2.12 by 4.77 out of the ground, and not a shade of grey. */
export const monolith = (): MeshData => {
  const b = new Builder(1400);
  b.use('#000000', still).move(0, -0.4, 0, () => b.box(2.12, 5.17, 0.53, { bevel: 0 }));
  return b.build(0);
};
/** A round paving stone, set where the sun or the moon comes to sit right on top of the black stone. */
const mark = (moon: boolean): MeshData => {
  const b = new Builder(1401);
  b.use('#8f98a1', { vary: 0.03, snow: 0 }).move(0, -0.12, 0, () => b.lathe([[0.5, 0], [0.52, 0.14], [0.47, 0.17], [0, 0.17]], 22));
  b.use('#69727b', still).move(0, 0.05, 0, () => b.lathe([[0.4, 0], [0.4, 0.008], [0.36, 0.008], [0.36, 0]], 22));
  b.move(0, 0.055, 0, () => b.pitch(-Math.PI / 2, () => {
    b.use(moon ? '#cfe0ff' : '#ffc43c', still);
    // A crescent, one slice at a time.
    if (moon) for (let k = 0; k < 14; k++) {
      const [a0, a1] = [-1 + k / 7, -1 + (k + 1) / 7].map((f) => f * 1.95);
      const [out, inn] = [(a: number): [number, number] => [Math.cos(a) * 0.27 - 0.06, Math.sin(a) * 0.27], (a: number): [number, number] => [Math.cos(a) * 0.27 - 0.066 - 0.17 * (1 - (a / 1.95) ** 2), Math.sin(a) * 0.27]];
      b.slab([inn(a0), out(a0), out(a1), inn(a1)], 0.02);
    } else {
      b.slab(Array.from({ length: 18 }, (_, k) => { const a = (k / 18) * Math.PI * 2; return [Math.cos(a) * 0.14, Math.sin(a) * 0.14] as [number, number]; }), 0.02);
      for (let k = 0; k < 8; k++) b.roll((k / 8) * Math.PI * 2, () => b.slab([[-0.035, 0.18], [0.035, 0.18], [0, 0.29]], 0.02));
    }
  }));
  return b.build(0.2);
};
/** A bone like those dogs dream of, along x. */
const bone = (): MeshData => {
  const b = new Builder(1402);
  b.use('#f7ecd2', still).tube([[-0.24, 0, 0], [-0.14, 0, 0], [0, 0.006, 0], [0.14, 0, 0], [0.24, 0, 0]], [0.052, 0.038, 0.034, 0.038, 0.052], 10);
  for (const x of [-1, 1]) for (const y of [-1, 1]) b.move(x * 0.265, y * 0.045, 0, () => b.ball(0.062, 0.058, 0.055, { detail: 2 }));
  return b.build(0.25);
};

/**
 * What the bone becomes: a clog in orbit, 2 m long, its toe towards +z. The hole for the foot is a cockpit, at
 * (0, 0.34, -0.4). Its shadow against the sky is close to that of the bone: a long body, and something at both ends.
 */
const clog = (): MeshData => {
  const b = new Builder(1403);
  const N = 24;
  // Along the sole, from the heel to the point that curls up: how far, half-width, height of the sole, height of the top.
  const cuts: ReadonlyArray<readonly [number, number, number, number]> = [
    [-1.0, 0.03, 0.02, 0.1], [-0.99, 0.13, -0.12, 0.22], [-0.95, 0.21, -0.21, 0.3], [-0.86, 0.265, -0.24, 0.33], [-0.72, 0.285, -0.24, 0.33], [-0.55, 0.28, -0.23, 0.31], [-0.4, 0.265, -0.19, 0.3],
    [-0.25, 0.255, -0.15, 0.32], [-0.1, 0.26, -0.15, 0.37], [0.05, 0.28, -0.18, 0.415], [0.2, 0.305, -0.215, 0.425], [0.35, 0.315, -0.23, 0.4], [0.5, 0.305, -0.225, 0.35], [0.64, 0.275, -0.2, 0.3],
    [0.76, 0.23, -0.145, 0.265], [0.86, 0.175, -0.06, 0.27], [0.94, 0.12, 0.05, 0.305], [1.0, 0.075, 0.17, 0.36], [1.035, 0.045, 0.28, 0.42], [1.045, 0.02, 0.36, 0.44],
  ];
  const rows = cuts.map(([z, w, y0, y1]) => Array.from({ length: N + 1 }, (_, k): Vec3 => {
    const a = (k / N) * Math.PI * 2;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    // Round above, squarer below: it was carved to stand.
    const q = s < 0 ? 0.62 : 0.9;
    return [Math.sign(c) * Math.abs(c) ** q * w, (y0 + y1) / 2 + Math.sign(s) * Math.abs(s) ** q * ((y1 - y0) / 2), z];
  }));
  b.use('#e2b064', still).skin(twice(rows).slice(1, -1), (r, k) => {
    const j = Math.floor((r + 1) / 2) - ((r + 1) % 2 ? 0 : 1);
    if (j === 10 || j === 13) return '#fff3dd';
    if (j === 11 || j === 12) return '#d8382f';
    return Math.sin((k / N) * Math.PI * 2) < -0.7 ? '#a8743a' : ['#e2b064', '#e6b76c', '#deab5e'][Math.floor(k / 3) % 3];
  });
  for (const [x, s] of [[0, 1], [-0.13, 0.7], [0.13, 0.7]] as const) b.move(x, 0.385 - x * x * 1.4, 0.42, () => b.pitch(-Math.PI / 2 + 0.26, () => { b.use('#ffd23a', still); cut(b, starry(0.062 * s), 0.014); }));
  // The hole for the foot, its rim, and the cushion inside.
  b.move(0, 0.3, -0.48, () => {
    b.use('#4a2c18', still).ball(0.2, 0.045, 0.37, { detail: 3 });
    b.use('#c08a44', still).tube(Array.from({ length: 33 }, (_, k): Vec3 => { const a = (k / 32) * Math.PI * 2; return [Math.cos(a) * 0.2, 0.028 + 0.02 * Math.max(0, Math.sin(a)) ** 2 - 0.025 * Math.cos(a) ** 2, Math.sin(a) * 0.38]; }), 0.03, 8);
  });
  // A windscreen for the pilot, brass and glass.
  b.use(BRASS, still).tube([[-0.17, 0.33, -0.03], [-0.14, 0.5, -0.06], [0, 0.57, -0.07], [0.14, 0.5, -0.06], [0.17, 0.33, -0.03]], 0.018, 6);
  b.use('#bfe9f5', { ...still, glow: 5 }).move(0, 0.42, -0.045, () => b.pitch(-0.12, () => b.ball(0.145, 0.14, 0.008, { detail: 2 })));
  // Two wings that drink the sun.
  for (const s of [-1, 1]) {
    b.use('#c9ced6', still).tube([[s * 0.24, 0.05, 0.12], [s * 0.62, 0.08, 0.12]], 0.03, 7);
    b.move(s * 1.32, 0.09, 0.12, () => b.pitch(-0.3, () => {
      box(b, BRASS, 0, 0, 0, 1.42, 0.05, 0.66, 0.012, still);
      for (let i = 0; i < 5; i++) for (let j = 0; j < 2; j++) for (const face of [-1, 1]) box(b, (i + j) % 2 ? '#2458b8' : '#2f6bd0', (i - 2) * 0.274, face * 0.022, (j - 0.5) * 0.3, 0.254, 0.03, 0.28, 0.006, { ...still, glow: 5 });
    }));
  }
  // At the heel, a bowl listens to the island. It also serves at breakfast.
  b.use('#c9ced6', still).tube([[0, 0.3, -0.82], [0, 0.7, -0.945]], 0.018, 6);
  b.move(0, 0.68, -0.96, () => b.pitch(-0.7, () => {
    b.use('#ffffff', still).lathe([[0.05, 0], [0.17, 0.06], [0.23, 0.17], [0.21, 0.17], [0.15, 0.08], [0, 0.05]], 18);
    b.use('#3f7fd0', still).move(0, 0.135, 0, () => b.lathe([[0.222, 0], [0.236, 0.036], [0.212, 0.036]], 18));
    b.use('#c9ced6', still).tube([[0, 0.05, 0], [0, 0.3, 0]], 0.01, 5);
    b.use('#ff4a3a', { ...still, glow: 2 }).move(0, 0.32, 0, () => b.ball(0.03));
  }));
  // Three nails in the sole, as on any good clog.
  for (const z of [-0.8, -0.62]) b.use('#8b939b', still).move(0, -0.2, z, () => b.ball(0.03, 0.015, 0.03));
  return b.build(0.3);
};

// ------------------------------------------------------------ the corridor

/** The black slab one rides, lying on its back: its top is at y = 0. */
const rushSlab = (): MeshData => {
  const b = new Builder(1410);
  b.use('#000000', still).move(0, -0.53, 0, () => b.box(2.12, 0.53, 4.77, { bevel: 0 }));
  return b.build(0);
};
/** The walls of the corridor, seen from inside: the game paints the light on them. It opens at z = -14 and goes far. */
export const RUSH = { r: 9, from: -14, to: 170 } as const;
const rushTube = (): MeshData => {
  const b = new Builder(1411);
  const [n, m] = [40, 46];
  const at = (k: number, j: number): Vec3 => { const a = (k / n) * Math.PI * 2; return [Math.sin(a) * RUSH.r, 1 + Math.cos(a) * RUSH.r, RUSH.from + (j / m) * (RUSH.to - RUSH.from)]; };
  b.use('#ffffff', still).skin(Array.from({ length: m + 1 }, (_, j) => Array.from({ length: n + 1 }, (_, k) => at(k, j))), () => '#ffffff');
  for (const end of [0, m]) b.face(Array.from({ length: n }, (_, k) => at(k, end)));
  return b.build(0);
};

// ------------------------------------------------------------ the white room

/** Inside, from the middle of the floor: half its width and depth, and its height. `beyond.rs` says the same. */
export const ROOM = { x: 5.5, z: 5.25, h: 5.2 } as const;
const DOOR = { w: 1.6, h: 2.6 } as const;

/** A frame of mouldings laid on a wall that faces +z. */
const moulding = (b: Builder, x: number, y: number, w: number, h: number, t = 0.05): void => {
  b.use(TRIM, still);
  for (const s of [-1, 1]) {
    b.move(x + (s * (w - t)) / 2, y, 0.02, () => b.box(t, h, 0.05, { bevel: 0.015, middle: true }));
    b.move(x, y + (s * (h - t)) / 2, 0.02, () => b.box(w, t, 0.05, { bevel: 0.015, middle: true }));
  }
};
/** What hangs on the walls, told in three pictures: the first hen, the stone, the clog. */
const picture = (b: Builder, k: number): void => {
  const disc = (x: number, y: number, r: number, color: string, z = 0.05): void => { b.use(color, still).move(x, y, z, () => b.pitch(Math.PI / 2, () => b.cylinder(r, r, 0.012, 20))); };
  box(b, ['#f3d9a4', '#ee9a6a', '#232a56'][k], 0, 0, 0.03, 1.0, 1.24, 0.03, 0, still);
  for (const s of [-1, 1]) {
    box(b, BRASS, s * 0.54, 0, 0.05, 0.1, 1.42, 0.08, 0.025, still);
    box(b, BRASS, 0, s * 0.66, 0.05, 1.18, 0.1, 0.08, 0.025, still);
  }
  if (k === 0) {
    disc(0.05, -0.12, 0.21, '#fffaf0');
    disc(0.17, 0.13, 0.12, '#fffaf0', 0.052);
    b.use('#e2362c', still);
    for (let j = 0; j < 3; j++) b.move(0.1 + j * 0.06, 0.26 - Math.abs(j - 1) * 0.015, 0.054, () => b.ball(0.034, 0.04, 0.01));
    b.use('#f2ac32', still).move(0.3, 0.12, 0.058, () => b.slab([[-0.03, 0.04], [0.09, 0], [-0.03, -0.04]], 0.012));
    disc(0.2, 0.16, 0.018, INK, 0.062);
    b.use('#e8a23a', still).tube([[0.0, -0.3, 0.06], [0.0, -0.45, 0.06]], 0.012, 5).tube([[0.1, -0.3, 0.06], [0.1, -0.45, 0.06]], 0.012, 5);
    b.use('#ffffff', still).move(0.33, 0.33, 0.06, () => b.roll(0.9, () => b.box(0.24, 0.05, 0.02, { bevel: 0, middle: true })));
    for (const s of [-1, 1]) for (const t of [-1, 1]) disc(0.33 + Math.cos(0.9) * 0.13 * s - Math.sin(0.9) * 0.03 * t, 0.33 + Math.sin(0.9) * 0.13 * s + Math.cos(0.9) * 0.03 * t, 0.038, '#ffffff', 0.06);
  } else if (k === 1) {
    disc(0, 0.34, 0.13, '#ffe39a');
    box(b, '#f7f3f0', 0, -0.47, 0.05, 1.0, 0.3, 0.02, 0, still);
    box(b, '#000000', 0, -0.05, 0.06, 0.24, 0.54, 0.02, 0, still);
  } else {
    for (const [x, y, r] of [[-0.35, 0.42, 0.016], [0.3, 0.5, 0.012], [0.4, 0.1, 0.018], [-0.15, 0.24, 0.01], [-0.4, -0.1, 0.012], [0.1, 0.38, 0.014], [0.32, -0.28, 0.01]] as const) disc(x, y, r, '#fff6d8');
    // The Earth, as much of it as the frame lets in.
    const rim = (x: number): Dot => [x, -1.15 + Math.sqrt(0.78 ** 2 - x * x)];
    b.use('#4fb0c8', still).move(0, 0, 0.044, () => b.slab([[-0.49, -0.61], [0.49, -0.61], ...Array.from({ length: 15 }, (_, k) => rim(0.49 - k * 0.07))], 0.012));
    for (const [x, y, w] of [[-0.22, -0.5, 0.13], [0.14, -0.44, 0.1], [0.3, -0.54, 0.09]] as const) b.use('#a9d8a0', still).move(x, y, 0.052, () => b.ball(w, 0.035, 0.006, { detail: 2 }));
    b.use('#e2b064', still).move(0, 0.02, 0.06, () => b.roll(0.25, () => b.slab([[-0.27, -0.06], [0.14, -0.06], [0.3, 0.05], [0.26, 0.1], [0.05, 0.07], [-0.06, 0.02], [-0.27, 0.09]], 0.02)));
    for (const s of [-1, 1]) box(b, '#2f6bd0', s * 0.3 - 0.02, 0.02 + s * 0.02, 0.052, 0.2, 0.09, 0.01, 0, still);
  }
};
const whiteRoom = (): MeshData => {
  const b = new Builder(1420);
  const { x: X, z: Z, h: H } = ROOM;
  // A floor of light: large tiles, barely apart.
  b.use(SHADE, still).move(0, -0.2, 0, () => b.box(X * 2 + 0.6, 0.19, Z * 2 + 0.6, { bevel: 0 }));
  const [nx, nz] = [10, 10];
  for (let i = 0; i < nx; i++) for (let j = 0; j < nz; j++) b.use('#ffffff', still).move((i - (nx - 1) / 2) * ((X * 2) / nx), 0, (j - (nz - 1) / 2) * ((Z * 2) / nz), () => { const [w, d] = [(X * 2) / nx - 0.05, (Z * 2) / nz - 0.05]; b.face([[-w / 2, 0, d / 2], [w / 2, 0, d / 2], [w / 2, 0, -d / 2], [-w / 2, 0, -d / 2]]); });
  b.use(WHITE, still).move(0, H, 0, () => b.box(X * 2 + 0.6, 0.2, Z * 2 + 0.6, { bevel: 0 }));
  // Four walls, all looking inwards; the door is in the one at +z.
  const wall = (yaw: number, far: number, half: number, dress: () => void): void => {
    b.turn(yaw, () => b.move(0, 0, -far, () => {
      b.use(WHITE, still).move(0, 0, -0.15, () => b.box(half * 2 + 0.6, H, 0.3, { bevel: 0 }));
      // Skirting, dado and cornice.
      b.use(TRIM, still).move(0, 0, 0.03, () => b.box(half * 2, 0.22, 0.06, { bevel: 0.02 }));
      b.move(0, 1.1, 0.025, () => b.box(half * 2, 0.07, 0.07, { bevel: 0.02, middle: true }));
      b.move(0, H - 0.1, 0.06, () => b.box(half * 2, 0.2, 0.16, { bevel: 0.05, middle: true }));
      b.move(0, H - 0.26, 0.03, () => b.box(half * 2, 0.08, 0.09, { bevel: 0.03, middle: true }));
      dress();
    }));
  };
  const panels = (at: readonly number[], w: number): void => { for (const x of at) { moulding(b, x, 2.85, w, 3); moulding(b, x, 0.64, w, 0.66); } };
  wall(0, Z, X, () => { panels([-4.2, -1.4, 1.4, 4.2], 2.3); b.move(-1.4, 2.62, 0, () => picture(b, 1)); });
  wall(Math.PI / 2, X, Z, () => { panels([-3.5, 0, 3.5], 2.7); b.move(0, 2.62, 0, () => picture(b, 0)); });
  wall(-Math.PI / 2, X, Z, () => { panels([-3.5, 0, 3.5], 2.7); b.move(0, 2.62, 0, () => picture(b, 2)); });
  wall(Math.PI, Z, X, () => {
    panels([-4.5, 4.5], 1.6);
    b.use(TRIM, still);
    for (const s of [-1, 1]) b.move(s * (DOOR.w / 2 + 0.14), 0, 0.06, () => b.box(0.22, DOOR.h + 0.1, 0.14, { bevel: 0.03 }));
    b.move(0, DOOR.h + 0.14, 0.07, () => b.box(DOOR.w + 0.72, 0.2, 0.2, { bevel: 0.05, middle: true }));
  });
  // A rose on the ceiling.
  b.move(0, H, 0, () => { b.use(TRIM, still).move(0, -0.06, 0, () => b.lathe([[0, 0], [0.42, 0], [0.5, 0.06]], 28)); ring(12, 0.62, (x, z, a) => b.move(x, -0.02, z, () => b.turn(a, () => b.ball(0.11, 0.05, 0.2, { detail: 2 })))); });
  return b.build(0.35);
};
/** What stops one from walking through all this white. */
export const whiteRoomBody = (): MeshData => {
  const b = new Builder(1421);
  const { x: X, z: Z, h: H } = ROOM;
  for (const y of [-0.5, H]) b.move(0, y, 0, () => b.box(X * 2 + 1, 0.5, Z * 2 + 1, { bevel: 0 }));
  for (const s of [-1, 1]) {
    b.move(s * (X + 0.25), 0, 0, () => b.box(0.5, H, Z * 2 + 1, { bevel: 0 }));
    b.move(0, 0, s * (Z + 0.25), () => b.box(X * 2 + 1, H, 0.5, { bevel: 0 }));
  }
  return b.build(0);
};
/** One leaf of the door, hinged at the origin and reaching towards +x; its good side looks at +z. */
const whiteDoor = (): MeshData => {
  const b = new Builder(1422);
  const w = DOOR.w / 2;
  b.use(WHITE, still).move(w / 2, 0.01, 0, () => b.box(w - 0.01, DOOR.h - 0.02, 0.07, { bevel: 0.01 }));
  for (const side of [0, Math.PI]) b.move(w / 2, 0, 0, () => b.turn(side, () => b.move(0, 0, 0.035, () => { moulding(b, 0, 1.72, w - 0.24, 1.3); moulding(b, 0, 0.58, w - 0.24, 0.7); })));
  for (const z of [-1, 1]) b.use(BRASS, still).move(w - 0.1, 1.15, z * 0.07, () => b.ball(0.05));
  return b.build(0.2);
};
/** Its head is at -z. Nobody has ever slept in it. */
const whiteBed = (): MeshData => {
  const b = new Builder(1423);
  for (const [z, h] of [[-1.12, 1.05], [1.12, 0.72]] as const) {
    b.use(TRIM, still).move(0, 0, z, () => b.slab([[-0.72, 0], [0.72, 0], [0.72, h * 0.72], [0.6, h * 0.8], [0.42, h * 0.84], [0.2, h * 0.97], [0, h], [-0.2, h * 0.97], [-0.42, h * 0.84], [-0.6, h * 0.8], [-0.72, h * 0.72]], 0.1));
    for (const s of [-1, 1]) b.use(BRASS, still).move(s * 0.72, h * 0.78, z, () => b.ball(0.065));
  }
  for (const s of [-1, 1]) box(b, TRIM, s * 0.68, 0.32, 0, 0.08, 0.22, 2.2, 0.03, still);
  box(b, '#ffffff', 0, 0.44, 0, 1.28, 0.3, 2.14, 0.1, still);
  // Tucked in with a set square.
  box(b, '#a9d8d2', 0, 0.56, 0.3, 1.36, 0.16, 1.56, 0.07, still);
  box(b, '#d9f0ec', 0, 0.62, -0.42, 1.36, 0.08, 0.26, 0.035, still);
  for (let k = 0; k < 4; k++) box(b, '#8fc7c0', 0, 0.645, -0.05 + k * 0.33, 1.3, 0.012, 0.05, 0, still);
  b.use('#ffffff', still).move(0, 0.68, -0.8, () => b.pitch(0.2, () => b.ball(0.46, 0.12, 0.22, { detail: 3, shape: (n) => 1 + 0.12 * Math.abs(n[0]) })));
  return b.build(0.4);
};
/** Laid for one, for the last sixty years. The chair of the one who eats is at -x. */
const whiteTable = (): MeshData => {
  const b = new Builder(1424);
  const T = 0.8;
  // The cloth falls in folds.
  const folds: Vec3[][] = [[0.0, T], [0.7, T], [0.8, T - 0.015], [0.83, T - 0.1], [0.86, 0.42]].map(([r, y], j) => Array.from({ length: 49 }, (_, k): Vec3 => { const a = (k / 48) * Math.PI * 2; const wave = j < 3 ? 0 : (j - 2) * 0.03 * Math.sin(a * 12); return [Math.sin(a) * (r + wave), y, Math.cos(a) * (r + wave)]; }));
  // A gingham, which only shows where it hangs: checks two by two, pale where one thread crosses the other.
  const [hem, brim] = [folds[4], folds[2]];
  b.use('#ffffff', still).skin([...folds].slice(0, 3).reverse(), () => '#ffffff');
  const drop = Array.from({ length: 5 }, (_, j) => hem.map((p, k): Vec3 => [0, 1, 2].map((a) => p[a] + (brim[k][a] - p[a]) * (j / 4)) as unknown as Vec3));
  b.skin(twice(drop).slice(1, -1).map((r) => twice(r).slice(1, -1)), (j, k) => ['#ffffff', '#ee9d96', '#cf3a35'][((j + 1) >> 1 << 1 === j + 1 ? (j + 1) / 2 - 1 : j / 2) % 2 + (((k + 1) >> 1 << 1 === k + 1 ? (k + 1) / 2 - 1 : k / 2) % 2)]);
  b.use(SHADE, still).lathe([[0.34, 0], [0.36, 0.05], [0.1, 0.12], [0.08, T - 0.06]], 16);
  const plate = (x: number, z: number, r: number): void => { b.use('#ffffff', still).move(x, T, z, () => b.lathe([[r * 0.6, 0], [r, 0.022], [r * 0.96, 0.028], [r * 0.6, 0.012], [0, 0.012]], 20)); };
  // The bowl with two ears, and the milk.
  b.move(-0.42, T, 0, () => {
    b.use('#ffffff', still).lathe([[0.06, 0], [0.065, 0.015], [0.13, 0.06], [0.155, 0.13], [0.143, 0.13], [0.12, 0.07]], 20);
    b.use('#3f7fd0', still).move(0, 0.1, 0, () => b.lathe([[0.146, 0], [0.156, 0.024]], 20));
    for (const s of [-1, 1]) b.use('#ffffff', still).move(0, 0.105, s * 0.17, () => b.ball(0.035, 0.012, 0.03));
    b.use('#9a6238', still).move(0, 0.1, 0, () => b.cylinder(0.13, 0.13, 0.004, 20));
  });
  // Bread: half of it is gone.
  b.use('#e2a24a', { vary: 0.05, snow: 0 }).move(0.12, T + 0.06, -0.36, () => b.turn(0.4, () => { b.tube([[-0.3, 0, 0], [-0.26, 0, 0], [-0.1, 0, 0], [0.12, 0, 0]], [0.02, 0.05, 0.062, 0.06], 10); b.use('#fff0cc', still).move(0.12, 0, 0, () => b.ball(0.012, 0.052, 0.052)); for (let k = 0; k < 3; k++) b.use('#fbd79a', still).move(-0.2 + k * 0.1, 0.055, 0, () => b.turn(0.6, () => b.ball(0.012, 0.012, 0.05))); }));
  plate(-0.05, 0.36, 0.17);
  for (const [x, z, a] of [[-0.08, 0.33, 0.3], [0.0, 0.4, 1.2]] as const) b.move(x, T + 0.035, z, () => b.turn(a, () => { b.use('#e2a24a', still).box(0.2, 0.025, 0.075, { bevel: 0.01, middle: true }); b.use('#c81f3a', still).move(0, 0.015, 0, () => b.box(0.17, 0.012, 0.055, { bevel: 0.005, middle: true })); }));
  // An egg, already opened, and a jar without a label.
  b.move(-0.36, T, -0.36, () => { b.use('#ffffff', still).lathe([[0.045, 0], [0.05, 0.01], [0.014, 0.03], [0.045, 0.07], [0.04, 0.07]], 14); b.use('#f3d2ac', still).move(0, 0.08, 0, () => b.ball(0.036, 0.045, 0.036, { detail: 2 })); b.use('#ffb21e', still).move(0, 0.118, 0, () => b.ball(0.022, 0.01, 0.022)); });
  b.move(0.34, T, 0.12, () => { b.use('#b3122e', { ...still, glow: 5 }).cylinder(0.075, 0.08, 0.13, 14); b.use('#ffffff', still).move(0, 0.13, 0, () => b.lathe([[0.088, 0], [0.09, 0.03], [0, 0.036]], 14)); });
  // The coffee pot, enamelled.
  b.move(0.16, T, 0.02, () => { b.use('#f4f7f8', still).lathe([[0.1, 0], [0.105, 0.02], [0.062, 0.24], [0.07, 0.25], [0.03, 0.29], [0, 0.29]], 16); b.use(INK, still).move(0, 0.305, 0, () => b.ball(0.018)); b.use('#f4f7f8', still).tube([[-0.08, 0.1, 0], [-0.15, 0.17, 0], [-0.18, 0.24, 0]], [0.03, 0.02, 0.014], 8); b.tube([[0.07, 0.21, 0], [0.16, 0.19, 0], [0.15, 0.08, 0], [0.095, 0.06, 0]], 0.012, 6); });
  return b.build(0.4);
};
/** The seat is at y = 0.45; one looks at +z. */
const whiteChair = (): MeshData => {
  const b = new Builder(1425);
  for (const x of [-1, 1]) {
    b.use(TRIM, still).tube([[x * 0.2, 0, 0.2], [x * 0.19, 0.42, 0.18]], [0.02, 0.03], 7);
    b.tube([[x * 0.21, 0, -0.24], [x * 0.19, 0.44, -0.19], [x * 0.19, 1.02, -0.27]], [0.02, 0.03, 0.022], 7);
  }
  box(b, TRIM, 0, 0.42, 0, 0.48, 0.05, 0.46, 0.02, still);
  box(b, '#a9d8d2', 0, 0.46, 0.01, 0.42, 0.06, 0.4, 0.028, still);
  b.use(TRIM, still).move(0, 0.98, -0.265, () => b.slab([[-0.21, -0.07], [0.21, -0.07], [0.22, 0.02], [0.1, 0.08], [0, 0.1], [-0.1, 0.08], [-0.22, 0.02]], 0.035));
  for (const x of [-0.09, 0, 0.09]) b.tube([[x, 0.45, -0.2], [x, 0.94, -0.262]], 0.012, 5);
  return b.build(0.3);
};
/** A tall clock with a belly. Its hands, put by the game at (0, 2.06, 0.2), turn the wrong way. */
const whiteClock = (): MeshData => {
  const b = new Builder(1426);
  // Hips, waist, belly, neck, then a round head: stacked in slices, so that the hollows stay hollow.
  const half = (y: number): number => (y < 0.34 ? 0.31 : y < 1.7 ? 0.245 + 0.075 * Math.sin(((y - 0.34) / 1.36) * Math.PI * 2 - 1.9) : y < 2.24 ? 0.29 : 0.29 * Math.sqrt(Math.max(0.02, 1 - ((y - 2.24) / 0.32) ** 2)));
  const steps = [0, 0.33, ...Array.from({ length: 17 }, (_, k) => 0.341 + k * 0.0849), 1.71, 2.239, ...Array.from({ length: 9 }, (_, k) => 2.24 + 0.32 * Math.sin(((k + 1) / 9) * (Math.PI / 2)))];
  b.use(TRIM, still);
  for (let k = 0; k + 1 < steps.length; k++) {
    const [y0, y1] = [steps[k], steps[k + 1]];
    const [w0, w1] = [half(y0), half(y1)];
    b.slab([[-w0, y0], [w0, y0], [w1, y1], [-w1, y1]], 0.3);
  }
  for (const [y, w] of [[0.34, 0.35], [1.71, 0.33], [2.24, 0.33]] as const) box(b, TRIM, 0, y, 0.01, w * 2, 0.05, 0.36, 0.02, still);
  b.move(0, 2.06, 0.15, () => b.pitch(Math.PI / 2, () => { b.use(BRASS, still).lathe([[0.25, 0], [0.25, 0.03], [0.21, 0.035]], 28); b.use('#fffdf6', still).cylinder(0.212, 0.212, 0.022, 28); }));
  for (let k = 0; k < 12; k++) b.move(Math.sin((k / 12) * Math.PI * 2) * 0.172, 2.06 + Math.cos((k / 12) * Math.PI * 2) * 0.172, 0.176, () => b.roll(-(k / 12) * Math.PI * 2, () => { b.use(INK, still).box(k % 3 ? 0.012 : 0.022, k % 3 ? 0.03 : 0.045, 0.006, { bevel: 0, middle: true }); }));
  // Through the glass, the pendulum's belly.
  b.use('#cfe0e4', { ...still, glow: 5 }).move(0, 1.12, 0.152, () => b.pitch(Math.PI / 2, () => b.cylinder(0.17, 0.17, 0.008, 24)));
  b.use(BRASS, still).move(0, 1.12, 0.15, () => b.pitch(Math.PI / 2, () => b.lathe([[0.2, 0], [0.2, 0.03], [0.165, 0.035]], 24)));
  return b.build(0.3);
};
const clockHand = (long: number, wide: number): MeshData => { const b = new Builder(1427); b.use(INK, still).slab([[-wide, -0.03], [wide, -0.03], [wide * 0.6, long * 0.7], [0, long], [-wide * 0.6, long * 0.7]], 0.008); return b.build(0); };
const pendulum = (): MeshData => { const b = new Builder(1428); b.use(BRASS, still).tube([[0, 0, 0], [0, -0.42, 0]], 0.01, 5); b.move(0, -0.46, 0, () => b.ball(0.075, 0.075, 0.02, { detail: 3 })); return b.build(0); };

// ------------------------------------------------------------ its keeper

/** A bull's-eye window, brass and plaster, looking at +z; the ball of the eye goes at the origin. */
const keeperFrame = (): MeshData => {
  const b = new Builder(1430);
  b.pitch(Math.PI / 2, () => {
    b.use(TRIM, still).lathe([[0.76, 0], [0.76, 0.06], [0.7, 0.12], [0.6, 0.12], [0.56, 0.08]], 40);
    b.use(BRASS, still).lathe([[0.57, 0.04], [0.57, 0.15], [0.53, 0.2], [0.47, 0.2], [0.44, 0.14], [0.44, 0]], 40);
    b.use('#16090b', still).move(0, 0.005, 0, () => b.cylinder(0.45, 0.45, 0.01, 40));
    ring(12, 0.52, (x, z) => b.use(BRASS_DARK, still).move(x, 0.2, z, () => b.ball(0.022, 0.012, 0.022)));
  });
  // Leaves of plaster around it, like a wig on a judge.
  for (const s of [-1, 1]) for (let k = 0; k < 5; k++) { const a = 0.55 + k * 0.4; b.use(TRIM, still).move(s * Math.sin(a) * 0.86, Math.cos(a) * 0.86, 0.03, () => b.roll(-s * (a + 0.7), () => b.ball(0.075, 0.19, 0.045, { detail: 2 }))); }
  b.use(TRIM, still).move(0, 0.9, 0.04, () => b.ball(0.13, 0.11, 0.07, { detail: 2 }));
  return b.build(0.25);
};
/** The ball: dark glass, then embers. It looks at +z. */
const keeperBall = (): MeshData => {
  const b = new Builder(1431);
  b.use('#5a0a10', { ...still, glow: 5 }).ball(0.4, 0.4, 0.4, { detail: 4, paint: (n) => 0.4 + 0.9 * Math.max(0, n[2]) });
  const cap = (r: number, spread: number, color: string, stuff = {}): void => { b.use(color, { ...still, ...stuff }).skin(Array.from({ length: 5 }, (_, j) => { const f = (1 - j / 4) * spread; return Array.from({ length: 31 }, (_, k): Vec3 => { const a = (k / 30) * Math.PI * 2; return [Math.cos(a) * Math.sin(f) * r, Math.sin(a) * Math.sin(f) * r, Math.cos(f) * r]; }); }), () => color); };
  cap(0.404, 0.6, '#a3121a', { glow: 5 });
  cap(0.407, 0.42, '#5c060b');
  return b.build(0);
};
/** The light in the pupil, on its own: the game swells it when he speaks and lets it die when his plugs go. */
const keeperGlow = (): MeshData => {
  const b = new Builder(1432);
  b.use('#e01410', { ...still, glow: 2 }).move(0, 0, 0.398, () => b.ball(0.105, 0.105, 0.02, { detail: 3 }));
  b.use('#ffb04a', { ...still, glow: 2 }).move(0, 0, 0.41, () => b.ball(0.042, 0.042, 0.014, { detail: 2 }));
  return b.build(0);
};
const keeperShine = (): MeshData => { const b = new Builder(1433); b.use('#ffffff', { ...still, glow: 2 }).move(-0.15, 0.17, 0.35, () => b.turn(-0.4, () => b.pitch(-0.45, () => b.ball(0.05, 0.028, 0.008, { detail: 2 })))); return b.build(0); };
/** A lid of brass over the ball: hinged at the origin, open when it looks straight up. */
const keeperLid = (): MeshData => {
  const b = new Builder(1434);
  const [n, m, r] = [24, 10, 0.428];
  const at = (k: number, j: number, r: number): Vec3 => { const [a, up] = [(k / n) * Math.PI, (j / m) * (Math.PI / 2)]; return [-Math.cos(a) * r, Math.sin(a) * Math.sin(up) * r, Math.sin(a) * Math.cos(up) * r]; };
  b.use(BRASS, still).skin(Array.from({ length: m + 1 }, (_, j) => Array.from({ length: n + 1 }, (_, k) => at(k, j, r))), (j) => (j < 1 ? BRASS_DARK : j % 3 === 1 ? '#cf9a38' : BRASS));
  b.use(BRASS_DARK, still).tube(Array.from({ length: n + 1 }, (_, k) => at(k, 0, r + 0.004)), 0.016, 7);
  return b.build(0);
};
/** The board that says his name, like those of old railway stations: five windows, 0.24 apart. */
const keeperBoard = (): MeshData => {
  const b = new Builder(1435);
  box(b, BRASS, 0, 0, 0.02, 1.36, 0.36, 0.08, 0.03, still);
  box(b, '#15161b', 0, 0, 0.05, 1.26, 0.28, 0.05, 0.01, still);
  return b.build(0);
};
const LETTERS: Record<string, readonly string[]> = {
  G: ['.###.', '#...#', '#....', '#.###', '#...#', '#...#', '.###.'],
  H: ['#...#', '#...#', '#...#', '#####', '#...#', '#...#', '#...#'],
  A: ['.###.', '#...#', '#...#', '#####', '#...#', '#...#', '#...#'],
  N: ['#...#', '##..#', '##..#', '#.#.#', '#..##', '#..##', '#...#'],
  T: ['#####', '..#..', '..#..', '..#..', '..#..', '..#..', '..#..'],
};
const flap = (letter: string): MeshData => {
  const b = new Builder(1436);
  for (const s of [-1, 1]) box(b, '#2a2c34', 0, s * 0.059, 0, 0.2, 0.113, 0.02, 0.006, still);
  b.move(0, 0, 0.011, () => pixels(b, LETTERS[letter], 0.026, 0.006, '#fff2cf', { glow: 5 }));
  return b.build(0);
};
/** Where his memories are kept: four sockets, 0.3 apart, at y = 1.35. It looks at +z. */
const keeperPanel = (): MeshData => {
  const b = new Builder(1437);
  box(b, TRIM, 0, 1.35, 0.03, 1.5, 0.95, 0.1, 0.04, still);
  box(b, '#e9d9b8', 0, 1.35, 0.075, 1.32, 0.78, 0.04, 0.02, still);
  for (let k = 0; k < 4; k++) b.move((k - 1.5) * 0.3, 1.4, 0.1, () => {
    b.pitch(Math.PI / 2, () => { b.use(BRASS, still).lathe([[0.1, 0], [0.1, 0.03], [0.07, 0.035], [0.066, 0]], 20); b.use('#16161b', still).cylinder(0.068, 0.068, 0.006, 20); });
    b.use(INK, still).move(0, -0.2, 0, () => b.box(0.16, 0.05, 0.008, { bevel: 0, middle: true }));
  });
  for (const x of [-1, 1]) for (const y of [-1, 1]) b.use(BRASS, still).move(x * 0.6, 1.35 + y * 0.33, 0.1, () => b.ball(0.022, 0.022, 0.012));
  // He asks nicely.
  b.use('#c8332f', still).move(0, 1.68, 0.1, () => b.slab([[-0.09, -0.06], [0.09, -0.06], [0, 0.09]], 0.012));
  return b.build(0.2);
};
/** One memory: an amber valve and its two pins, pointing out of the panel towards +z. */
const keeperPlug = (): MeshData => {
  const b = new Builder(1438);
  b.pitch(Math.PI / 2, () => {
    b.use(BRASS, still).lathe([[0.055, 0], [0.058, 0.05], [0.05, 0.06]], 16);
    b.use('#ff8a2a', { ...still, glow: 2 }).lathe([[0.036, 0.05], [0.046, 0.09], [0.046, 0.19], [0.03, 0.235], [0, 0.245]], 16);
    b.use(BRASS, still).move(0, 0.24, 0, () => b.ball(0.016));
  });
  return b.build(0);
};
/** The same once pulled out: cold, and with nothing left to say. */
const keeperDead = (): MeshData => {
  const b = new Builder(1439);
  b.pitch(Math.PI / 2, () => {
    b.use(BRASS_DARK, still).lathe([[0.055, 0], [0.058, 0.05], [0.05, 0.06]], 16);
    b.use('#6f6a66', { ...still, glow: 5 }).lathe([[0.036, 0.05], [0.046, 0.09], [0.046, 0.19], [0.03, 0.235], [0, 0.245]], 16);
    for (const s of [-1, 1]) b.use('#8b939b', still).tube([[s * 0.024, 0, 0], [s * 0.024, -0.06, 0]], 0.008, 5);
  });
  return b.build(0);
};

// ------------------------------------------------------------ on people

/** A nightcap, worn since the beginning of time. Placed on a head like the hats of `people.ts`. */
const nightcap = (): MeshData => {
  const b = new Builder(1440);
  const stripe = (j: number): string => (j % 2 ? '#c9dcf5' : '#ffffff');
  // Each ring leans as the cap does there: any more, and one would see the hair through the fold.
  const spine: Array<readonly [number, number, number, number, number]> = [[0, 0.285, -0.01, 0.226, 0], [0, 0.36, -0.015, 0.212, 0.04], [0.012, 0.44, -0.025, 0.172, 0.2], [0.045, 0.52, -0.04, 0.126, 0.5], [0.105, 0.58, -0.05, 0.088, 0.95], [0.18, 0.592, -0.055, 0.06, 1.5], [0.246, 0.555, -0.055, 0.038, 2.1], [0.282, 0.48, -0.05, 0.018, 2.6]];
  const rings = spine.map(([x, y, z, r, lean]) => { return Array.from({ length: 21 }, (_, k): Vec3 => { const a = (k / 20) * Math.PI * 2; const [u, v] = [Math.sin(a) * r, Math.cos(a) * r]; return [x + u * Math.cos(lean), y - u * Math.sin(lean), z + v]; }); });
  b.use('#ffffff', still).skin(twice(rings).slice(1, -1), (j) => stripe((j + 1) % 2 ? j / 2 : (j - 1) / 2));
  b.use('#ffffff', still).move(0, 0.285, -0.01, () => b.lathe([[0.226, 0], [0.246, 0.012], [0.246, 0.05], [0.226, 0.062]], 22));
  b.use('#ff8a7a', { vary: 0.03, snow: 0 }).move(0.294, 0.43, -0.05, () => b.ball(0.05, 0.05, 0.05, { detail: 2, rough: 0.08 }));
  return b.build(0.2);
};
/** Held upright, by the end of its handle. */
const spoon = (): MeshData => {
  const b = new Builder(1441);
  b.use('#dfe5ea', { ...still, glow: 5 }).tube([[0, -0.06, 0], [0, 0.05, 0], [0, 0.12, 0.004]], [0.009, 0.007, 0.006], 7);
  b.move(0, 0.155, 0.006, () => b.ball(0.027, 0.04, 0.008, { detail: 2 }));
  return b.build(0);
};
/** Eyes full of stars, literally: five points, as large as the white of an eye. */
const eyeStar = (): MeshData => {
  const b = new Builder(1442);
  b.use('#241a4a', still).ball(0.042, 0.05, 0.013, { detail: 3 });
  b.use('#ff9a1e', still).move(0, 0, 0.0105, () => cut(b, starry(0.046, 0.52), 0.005));
  b.use('#ffb01e', { ...still, glow: 2 }).move(0, 0, 0.0145, () => cut(b, starry(0.035, 0.5), 0.003));
  for (const [x, y] of [[0.027, 0.031], [-0.028, -0.03]] as const) b.use('#ffffff', { ...still, glow: 2 }).move(x, y, 0.0085, () => b.ball(0.0045, 0.0045, 0.002));
  return b.build(0);
};

export const BEYOND: Record<string, () => MeshData> = {
  monolith, dawnMark: () => mark(false), moonMark: () => mark(true), bone, clog, rushSlab, rushTube,
  whiteRoom, whiteDoor, whiteBed, whiteTable, whiteChair, whiteClock, clockHour: () => clockHand(0.1, 0.012), clockMinute: () => clockHand(0.155, 0.009), pendulum,
  keeperFrame, keeperBall, keeperGlow, keeperShine, keeperLid, keeperBoard, keeperPanel, keeperPlug, keeperDead,
  ...Object.fromEntries(Object.keys(LETTERS).map((l) => [`flap${l}`, () => flap(l)])),
  nightcap, spoon, 'eye:star': eyeStar,
};
/** How the white room is walked in. */
export const BEYOND_BODIES: Record<string, () => MeshData> = { whiteRoom: whiteRoomBody };
