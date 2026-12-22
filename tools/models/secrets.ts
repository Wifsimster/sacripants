import { readFileSync } from 'node:fs';
import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { gable, STONE, WOOD, WOOD_DARK, WOOD_PALE } from './lib/assets/homes.ts';

/** The playground, the snowy pass, and a wink at every corner. All in metres. */

const ring = (n: number, r: number, f: (x: number, z: number, a: number, k: number) => void): void => {
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2;
    f(Math.sin(a) * r, Math.cos(a) * r, a, k);
  }
};
const still = { vary: 0, snow: 0 } as const;
const box = (b: Builder, color: string, x: number, y: number, z: number, w: number, h: number, d: number, bevel = 0.03, stuff = {}): void => {
  b.use(color, { vary: 0.03, ...stuff }).move(x, y, z, () => b.box(w, h, d, { bevel, middle: true }));
};
/** Pixel letters and drawings: one box for each `#`. */
const pixels = (b: Builder, rows: readonly string[], size: number, depth: number, color: string, stuff = {}): void => {
  b.use(color, { ...still, ...stuff });
  rows.forEach((row, j) => [...row].forEach((c, i) => {
    if (c === '#') b.move((i - (row.length - 1) / 2) * size, ((rows.length - 1) / 2 - j) * size, 0, () => b.box(size, size, depth, { bevel: 0, middle: true }));
  }));
};

/** The signs of the great ring: constellations, as lines from star to star. The game reads the same file. */
const SIGNS: ReadonlyArray<ReadonlyArray<ReadonlyArray<readonly [number, number]>>> = readFileSync(new URL('../../crates/world/assets/signes.txt', import.meta.url), 'utf8').trim().split('\n')
  .map((l) => l.trim().split('|')[1].split(';').map((s) => s.split(' ').map((p) => p.split(',').map(Number) as [number, number])));
/** Engraves a sign on the plane z = 0: `size` is half its width. */
const engrave = (b: Builder, n: number, size: number, color: string, thick = 0.09, stuff = {}): void => {
  b.use(color, { ...still, ...stuff });
  for (const line of SIGNS[n]) for (let k = 0; k + 1 < line.length; k++) {
    const [[x0, y0], [x1, y1]] = [line[k], line[k + 1]];
    b.move(((x0 + x1) / 2) * size, ((y0 + y1) / 2) * size, 0, () => b.roll(Math.atan2(y1 - y0, x1 - x0), () => b.box(Math.hypot(x1 - x0, y1 - y0) * size, thick * size * 1.5, thick * size, { bevel: 0, middle: true })));
  }
  for (const line of SIGNS[n]) for (const [x, y] of line) b.move(x * size, y * size, 0, () => b.box(thick * size * 3, thick * size * 3, thick * size * 1.6, { bevel: 0, middle: true }));
};

// ---------------------------------------------------------- playground

/** Two seats hang from the bar at y = 3.2, x = ±1.1. */
const swingFrame = (): MeshData => {
  const b = new Builder(901);
  for (const s of [-1, 1]) for (const z of [-1, 1]) b.use(z > 0 ? '#e4572e' : '#f5c63c', { vary: 0.02 }).tube([[s * 2.4, -0.2, z * 1.3], [s * 2.2, 3.25, 0]], 0.09, 8);
  b.use('#4f86c6', { vary: 0.02 }).tube([[-2.35, 3.2, 0], [2.35, 3.2, 0]], 0.085, 8);
  for (const s of [-1, 1]) b.use('#fff3dd', still).move(s * 2.35, 3.2, 0, () => b.ball(0.14));
  return b.build(0.6);
};
/** Hangs from the origin. */
const swingSeat = (): MeshData => {
  const b = new Builder(902);
  b.use('#8b939b', still);
  for (const s of [-1, 1]) b.tube([[s * 0.3, 0, 0], [s * 0.3, -2.55, 0]], 0.022, 5);
  b.use('#e4482e', still).move(0, -2.58, 0, () => b.box(0.74, 0.07, 0.34, { bevel: 0.025, middle: true }));
  return b.build(0.2);
};
/**
 * The slide. Steps rise from z = -4.2 to a deck at y = 3.6; the chute leaves
 * towards +z with two bumps and ends low at z = 7.2. `CHUTE` in the game follows the same line.
 */
export const CHUTE: readonly Vec3[] = [[0, 3.66, 0.7], [0, 3.45, 1.3], [0, 2.55, 2.5], [0, 2.0, 3.3], [0, 1.8, 3.9], [0, 1.15, 5.0], [0, 0.55, 6.0], [0, 0.38, 6.8], [0, 0.42, 7.3]];
const slide = (): MeshData => {
  const b = new Builder(903);
  for (let k = 0; k < 11; k++) box(b, k % 2 ? '#f5c63c' : '#fff3dd', 0, 0.16 + k * 0.33, -4.05 + k * 0.32, 1.1, 0.12, 0.36, 0.03);
  for (const s of [-1, 1]) {
    b.use('#e4572e', { vary: 0.02 }).tube([[s * 0.62, 0, -4.3], [s * 0.62, 3.55, -0.75]], 0.07, 7);
    b.tube([[s * 0.62, 1.0, -4.3], [s * 0.62, 4.45, -0.75], [s * 0.62, 4.45, 0.7], [s * 0.62, 3.7, 0.95]], 0.05, 7);
    for (const z of [-0.7, 0.65]) b.use('#4f86c6', { vary: 0.02 }).tube([[s * 0.66, -0.2, z], [s * 0.66, 5.5, z]], 0.08, 8);
  }
  box(b, '#c88a4e', 0, 3.52, -0.05, 1.5, 0.14, 1.6);
  b.move(0, 5.5, 0, () => b.use('#3fb8af', { vary: 0.04 }).lathe([[1.25, 0], [1.3, 0.05], [0.7, 0.55], [0, 0.95]], 8));
  b.use('#f5c63c', still).move(0, 6.5, 0, () => b.ball(0.13));
  // The chute: a floor and two rims.
  const across = (p: Vec3, x: number, up: number): Vec3 => [x, p[1] + up, p[2]];
  for (let k = 0; k + 1 < CHUTE.length; k++) {
    const [p, q] = [CHUTE[k], CHUTE[k + 1]];
    const strip = (x0: number, u0: number, x1: number, u1: number, color: string): void => {
      const f = [across(p, x0, u0), across(q, x0, u0), across(q, x1, u1), across(p, x1, u1)];
      b.use(color, still).face(f, 1).face([...f].reverse(), 0.7);
    };
    strip(-0.5, -0.06, 0.5, -0.06, '#ffd84a');
    strip(-0.62, 0.22, -0.5, -0.06, '#f08a2c');
    strip(0.5, -0.06, 0.62, 0.22, '#f08a2c');
  }
  for (const s of [-1, 1]) {
    b.use('#f08a2c', still).tube(CHUTE.map((p): Vec3 => [s * 0.62, p[1] + 0.22, p[2]]), 0.05, 6);
    b.use('#4f86c6', { vary: 0.02 }).tube([[s * 0.5, -0.2, 3.5], [s * 0.5, 1.85, 3.5]], 0.06, 7);
  }
  return b.build(0.5);
};
const roundabout = (): MeshData => {
  const b = new Builder(904);
  for (let k = 0; k < 8; k++) b.turn((k * Math.PI) / 4, () => b.use(['#e4572e', '#f5c63c', '#4f86c6', '#fff3dd'][k % 4], still).move(0, 0.3, 0, () => b.pitch(-Math.PI / 2, () => b.slab([[0, 0], [0.679, 1.64], [-0.679, 1.64]], 0.1))));
  b.use('#8b939b', still).move(0, 0, 0, () => b.cylinder(0.2, 0.16, 1.15, 12));
  b.use('#f5c63c', still).move(0, 1.2, 0, () => b.ball(0.2));
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => b.use('#3fb8af', still).tube([[0, 1.0, 0.12], [0, 1.1, 0.7], [0, 1.0, 1.45], [0, 0.34, 1.5]], 0.045, 7));
  return b.build(0.5);
};
const sandbox = (): MeshData => {
  const b = new Builder(905);
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => box(b, ['#e4572e', '#4f86c6', '#76b041', '#f5c63c'][k], 0, 0.14, 1.55, 3.3, 0.3, 0.24));
  b.use('#ecd08c', { vary: 0.03 }).move(0, 0.12, 0, () => b.box(3.0, 0.12, 3.0, { bevel: 0.02, middle: true }));
  // A sand castle, already a little proud.
  b.use('#dfc07a', { vary: 0.04 });
  for (const [x, z, h] of [[-0.5, -0.4, 0.6], [0.3, -0.5, 0.75], [-0.1, 0.2, 0.5]] as const) b.move(x, 0.15, z, () => b.lathe([[0.24, 0], [0.2, h], [0.26, h + 0.02], [0.24, h + 0.12], [0, h + 0.12]], 10));
  b.use('#e4482e', still).move(0.3, 1.02, -0.5, () => { b.tube([[0, 0, 0], [0, 0.36, 0]], 0.012, 5); b.move(0.1, 0.27, 0, () => b.box(0.2, 0.14, 0.012, { bevel: 0, middle: true })); });
  b.use('#4f86c6', still).move(0.95, 0.2, 0.7, () => b.lathe([[0.14, 0], [0.2, 0.3], [0.17, 0.3], [0, 0.05]], 12));
  return b.build(0.5);
};

// ------------------------------------------------------------ the pass

const SNOW = '#f4f8ff';
const snowman = (): MeshData => {
  const b = new Builder(910);
  b.use(SNOW, { vary: 0.015 }).move(0, 0.42, 0, () => b.ball(0.58, 0.52, 0.58, { detail: 3, rough: 0.02 }));
  b.move(0, 1.12, 0, () => b.ball(0.42, 0.4, 0.42, { detail: 3, rough: 0.02 }));
  b.move(0, 1.7, 0, () => b.ball(0.31, 0.31, 0.31, { detail: 3 }));
  b.use('#2b2b33', still);
  for (const s of [-1, 1]) b.move(s * 0.11, 1.78, 0.28, () => b.ball(0.036));
  for (let k = 0; k < 5; k++) b.move(Math.sin((k - 2) * 0.3) * 0.17, 1.6 - Math.cos((k - 2) * 0.55) * 0.05, 0.285, () => b.ball(0.02));
  for (const y of [1.0, 1.18]) b.move(0, y, 0.41, () => b.ball(0.035));
  b.use('#f08a2c', still).move(0, 1.7, 0.29, () => b.pitch(Math.PI / 2, () => b.lathe([[0.05, 0], [0, 0.3]], 8)));
  b.use(WOOD_DARK, still);
  for (const s of [-1, 1]) { b.tube([[s * 0.36, 1.2, 0], [s * 0.85, 1.5, 0.06]], 0.025, 5); b.tube([[s * 0.72, 1.42, 0.04], [s * 0.82, 1.62, 0.1]], 0.016, 5); }
  b.use('#d8303a', still).move(0, 1.42, 0, () => b.lathe([[0.26, 0], [0.33, 0.03], [0.33, 0.12], [0.25, 0.15]], 16));
  b.use('#3b3350', still).move(0, 1.94, 0, () => b.lathe([[0.34, 0], [0.35, 0.03], [0.22, 0.05], [0.21, 0.34], [0, 0.35]], 16));
  return b.build(0.4);
};
/** A breast-high wall of snow, with a dip in the middle to throw from. */
const snowWall = (): MeshData => {
  const b = new Builder(911);
  for (let r = 0; r < 3; r++) for (let k = 0; k < 6; k++) {
    if (r === 2 && (k === 2 || k === 3)) continue;
    b.use(r % 2 ? '#e6eefb' : SNOW, { vary: 0.03 }).move((k - 2.5) * 0.66 + (r % 2 ? 0.16 : 0), 0.22 + r * 0.42, 0, () => b.box(0.64, 0.42, 0.6, { bevel: 0.09, middle: true }));
  }
  for (const s of [-1, 1]) b.use(SNOW, { vary: 0.02 }).move(s * 2.05, 0.1, 0.1, () => b.ball(0.5, 0.35, 0.55, { rough: 0.05 }));
  return b.build(0.5);
};
const igloo = (): MeshData => {
  const b = new Builder(912);
  for (let r = 0; r < 6; r++) {
    const up = (r / 6) * (Math.PI / 2);
    const n = Math.max(5, Math.round(14 * Math.cos(up)));
    ring(n, 1.75 * Math.cos(up + 0.12), (x, z, a, k) => {
      if (r < 3 && Math.abs(Math.sin(a / 2)) < 0.24) return;
      b.use((k + r) % 2 ? '#dfeafb' : SNOW, { vary: 0.02 }).move(x, 1.75 * Math.sin(up + 0.12), z, () => b.turn(a + (r % 2) * 0.1, () => b.pitch(-up, () => b.box((1.75 * Math.cos(up) * 6.28) / n * 0.97, 0.47, 0.34, { bevel: 0.06, middle: true }))));
    });
  }
  b.use(SNOW).move(0, 1.72, 0, () => b.ball(0.35, 0.16, 0.35));
  for (let k = 0; k < 7; k++) { const a = ((k - 3) / 3) * 1.45; b.use(k % 2 ? '#dfeafb' : SNOW).move(Math.sin(a) * 0.74, 0.2 + Math.cos(a) * 0.78, 1.95, () => b.roll(-a, () => b.box(0.42, 0.3, 0.8, { bevel: 0.06, middle: true }))); }
  return b.build(0.7);
};
const sled = (): MeshData => {
  const b = new Builder(913);
  for (let k = 0; k < 4; k++) box(b, '#d8303a', (k - 1.5) * 0.17, 0.26, 0, 0.15, 0.05, 1.3, 0.015);
  for (const s of [-1, 1]) {
    b.use('#e8c98a', still).tube([[s * 0.28, 0.04, -0.7], [s * 0.28, 0.04, 0.5], [s * 0.28, 0.16, 0.78], [s * 0.28, 0.42, 0.72]], 0.035, 6);
    for (const z of [-0.45, 0.35]) b.tube([[s * 0.28, 0.05, z], [s * 0.26, 0.25, z]], 0.025, 5);
  }
  b.use('#e8c98a', still).tube([[-0.28, 0.42, 0.72], [0.28, 0.42, 0.72]], 0.03, 5);
  return b.build(0.3);
};
const crossSign = (): MeshData => {
  const b = new Builder(914);
  b.use(WOOD).tube([[0, -0.3, 0], [0, 1.9, 0]], 0.07, 7);
  b.move(0, 1.5, 0.08, () => { b.use('#f5c63c', still).roll(Math.PI / 4, () => b.box(0.8, 0.8, 0.06, { bevel: 0.03, middle: true })); b.move(0, 0, 0.05, () => pixels(b, ['..#..', '#.#.#', '.###.', '#.#.#', '..#..'], 0.1, 0.03, '#2b2b33')); });
  return b.build(0.3);
};

// ------------------------------------------------------ science fiction

const monolith = (): MeshData => { const b = new Builder(920); box(b, '#101014', 0, 2.1, 0, 2.1, 4.8, 0.53, 0.01, still); return b.build(0); };
const phoneBox = (): MeshData => {
  const b = new Builder(921);
  const blue = '#2456a8';
  box(b, blue, 0, 0.08, 0, 1.7, 0.3, 1.7, 0.04, still);
  box(b, '#1d4a94', 0, 1.35, 0, 1.36, 2.4, 1.36, 0.02, still);
  for (const x of [-1, 1]) for (const z of [-1, 1]) box(b, blue, x * 0.68, 1.4, z * 0.68, 0.18, 2.6, 0.18, 0.03, still);
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => {
    for (const s of [-1, 1]) {
      b.use('#fff3c8', { glow: 1, ...still }).move(s * 0.3, 2.12, 0.67, () => b.box(0.42, 0.46, 0.05, { bevel: 0, middle: true }));
      box(b, blue, s * 0.3, 2.12, 0.71, 0.05, 0.46, 0.03, 0, still);
      for (const y of [0.5, 1.02, 1.54]) box(b, blue, s * 0.3, y, 0.7, 0.44, 0.42, 0.05, 0.02, still);
    }
    box(b, blue, 0, 1.35, 0.7, 0.08, 2.4, 0.06, 0.01, still);
    box(b, '#14264a', 0, 2.62, 0.72, 1.3, 0.24, 0.14, 0.02, still);
    b.move(0, 2.62, 0.8, () => pixels(b, ['#.#.###.#.#.##', '###.#.#.#.#.#.', '#.#.###.###.##'], 0.05, 0.02, '#fff8e0', { glow: 2 }));
  });
  box(b, blue, 0, 2.84, 0, 1.45, 0.16, 1.45, 0.03, still);
  box(b, blue, 0, 2.98, 0, 1.15, 0.14, 1.15, 0.03, still);
  b.use('#eef6ff', { glow: 3, ...still }).move(0, 3.2, 0, () => b.cylinder(0.1, 0.1, 0.22, 10));
  return b.build(0.2);
};
/** The great ring, 4 m across: the fixed rim. What turns, lights up or closes comes apart, below. Its middle is at y = 2.15. */
const ringGate = (): MeshData => {
  const b = new Builder(922);
  b.move(0, 2.15, 0, () => {
    for (let k = 0; k < 36; k++) b.roll((k / 36) * Math.PI * 2, () => b.use(k % 4 ? '#7c858e' : '#69727b', { vary: 0.04, snow: 0.6 }).move(0, 2.46, 0, () => b.box(0.45, 0.24, 0.6, { bevel: 0.04, middle: true })));
    for (let k = 0; k < 9; k++) b.roll((k / 9) * Math.PI * 2, () => {
      b.use('#4e565e', { vary: 0.03, snow: 0.6 }).move(0, 2.52, 0.24, () => b.slab([[-0.27, 0.16], [0.27, 0.16], [0.12, -0.24], [-0.12, -0.24]], 0.2));
    });
  });
  for (let k = 0; k < 3; k++) box(b, k % 2 ? '#8d9298' : STONE, 0, 0.02 + (2 - k) * -0.02, 0, 3.6 - k * 0.1, 0.36 - k * 0.12, 1.7 + k * 0.5, 0.05);
  return b.build(0.4);
};
/** The inner ring, with its symbols: it spins while dialling. Centred on the origin. */
const ringTrack = (): MeshData => {
  const b = new Builder(983);
  for (let k = 0; k < 39; k++) b.roll((k / 39) * Math.PI * 2, () => {
    b.use(k % 2 ? '#8f98a1' : '#868f99', { vary: 0.03, snow: 0 }).move(0, 2.16, 0, () => b.box(0.355, 0.36, 0.42, { bevel: 0.015, middle: true }));
    for (const half of [0, Math.PI]) b.turn(half, () => b.move(0, 2.16, 0.215, () => engrave(b, k, 0.115, '#3f4852', 0.13)));
  });
  return b.build(0.2);
};
/** One chevron's light, at the top of a ring centred on the origin. */
const ringLight = (): MeshData => {
  const b = new Builder(984);
  for (const half of [0, Math.PI]) b.turn(half, () => b.use('#e8420c', { glow: 2, ...still }).move(0, 2.5, 0.35, () => b.slab([[-0.17, 0.12], [0.17, 0.12], [0, -0.18]], 0.08)));
  return b.build(0);
};
/** One of the twenty blades of the iris: hinged at the origin, it reaches the middle at y = -2. */
const irisBlade = (): MeshData => {
  const b = new Builder(985);
  b.use('#aab4bf', { vary: 0.02, snow: 0 }).slab([[-0.36, 0.06], [0.36, 0.06], [0.3, -0.7], [0.14, -1.45], [0.02, -2.06], [-0.1, -1.5], [-0.3, -0.75]], 0.03);
  b.use('#76818d', still).move(0, 0, 0.018, () => b.slab([[-0.36, 0.06], [-0.29, 0.06], [-0.22, -0.75], [-0.03, -1.55], [0.02, -2.06], [-0.1, -1.5], [-0.3, -0.75]], 0.02));
  return b.build(0);
};
/** A standing stone with a blank face, at y = 0.92, where the game shows one sign and its rank. */
const signStone = (): MeshData => {
  const b = new Builder(987);
  b.use('#8f98a1', { vary: 0.05 }).move(0, -0.25, 0, () => b.slab([[-0.5, 0], [0.5, 0], [0.46, 1.35], [0.28, 1.72], [-0.2, 1.78], [-0.46, 1.4]], 0.34));
  b.use('#69727b', still).move(0, 0.92, 0.17, () => b.pitch(Math.PI / 2, () => b.cylinder(0.36, 0.36, 0.02, 24)));
  ring(7, 0.55, (x, z, a, k) => b.use('#6f9a4a', { vary: 0.15 }).move(x, 0, z * 0.6, () => b.ball(0.16 + (k % 3) * 0.05, 0.1, 0.14, { rough: 0.2 })));
  return b.build(0.4);
};
/** A sign on its own, half a metre wide, glowing softly. */
const sign = (n: number): MeshData => { const b = new Builder(1000 + n); engrave(b, n, 0.25, '#bfeaff', 0.13, { glow: 2 }); return b.build(0); };

// ------------------------------------------------------------ the cave

/** The floor, walls and vault of the forgotten cave, seen from inside. 17 m in radius; the floor is at y = 0. */
const cave = (): MeshData => {
  const b = new Builder(988);
  const wave = (x: number, y: number, z: number): number => Math.sin(x * 0.7 + z * 0.4) * 0.5 + Math.sin(z * 0.9 - y * 0.8 + 1.3) * 0.35 + Math.sin((x + y) * 1.7 + z * 1.1) * 0.22;
  const [around, rows] = [56, 18];
  const at = (i: number, j: number): Vec3 => {
    const a = ((i % around) / around) * Math.PI * 2;
    const f = j / rows;
    // From the middle of the floor, out to the wall, then up and over.
    const [r, y] = f < 0.42 ? [(f / 0.42) * 15.5, 0] : [15.5 * Math.cos(((f - 0.42) / 0.58) * (Math.PI / 2)) + 1.5 * Math.sin(((f - 0.42) / 0.58) * Math.PI), 9.5 * Math.sin(((f - 0.42) / 0.58) * (Math.PI / 2))];
    const [x, z] = [Math.sin(a) * r, Math.cos(a) * r];
    const w = wave(x, y, z);
    if (f < 0.42) return [x, w * 0.16 * Math.min(1, Math.max(0, (r - 4) / 4)) + Math.max(0, r - 12) ** 2 * 0.09, z];
    const k = 1 + w * 0.09;
    return [x * k, Math.max(0.6, y * (1 + w * 0.12)) + (f < 0.46 ? 0.5 : 0), z * k];
  };
  for (let j = 0; j < rows; j++) for (let i = 0; i < around; i++) {
    const f = j / rows;
    const tone = f < 0.4 ? ['#7d7391', '#857a97', '#756b8a'] : ['#5d5478', '#665c82', '#544b6e'];
    b.use(tone[(i * 7 + j * 3) % 3], { vary: 0.06, snow: 0 });
    const quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
    if (j === 0) b.face([quad[0], quad[3], quad[2]], 1); else b.face([quad[0], quad[3], quad[2], quad[1]], 1);
  }
  // Teeth of stone, above and below.
  for (let k = 0; k < 46; k++) {
    const a = b.random() * Math.PI * 2;
    const r = 5 + b.random() * 8.5;
    const [x, z, h] = [Math.sin(a) * r, Math.cos(a) * r, 0.8 + b.random() * 2.2];
    b.use('#6c628a', { vary: 0.08, snow: 0 }).move(x, 9.4 * Math.sqrt(Math.max(0.05, 1 - (r / 16.8) ** 2)) + 0.4, z, () => b.pitch(Math.PI, () => b.lathe([[0.42, 0], [0.24, h * 0.4], [0.1, h * 0.75], [0, h]], 7)));
  }
  for (let k = 0; k < 16; k++) {
    const a = (k / 16) * Math.PI * 2 + b.random() * 0.2;
    if (Math.cos(a) < -0.75 || Math.cos(a - 1.9) > 0.9) continue;
    const h = 0.7 + b.random() * 1.8;
    b.use('#8278a0', { vary: 0.08, snow: 0 }).move(Math.sin(a) * 13.4, 0, Math.cos(a) * 13.4, () => b.lathe([[0.5, 0], [0.28, h * 0.4], [0.12, h * 0.8], [0, h]], 7));
  }
  return b.build(0);
};
/** A cluster of crystals; the tint sets their light. */
const crystals = (): MeshData => {
  const b = new Builder(989);
  for (const [x, z, h, p, r, t] of [[0, 0, 1.7, 0, 0.05, 0.26], [0.35, 0.1, 1.1, 0.1, -0.4, 0.19], [-0.32, 0.12, 1.25, -0.1, 0.35, 0.2], [0.08, 0.38, 0.8, 0.5, 0, 0.16], [-0.12, -0.34, 0.95, -0.45, 0.1, 0.17]] as const)
    b.move(x, -0.1, z, () => b.pitch(p, () => b.roll(r, () => b.use('#ffffff', { glow: 2, tint: 1, snow: 0, vary: 0.05 }).lathe([[t, 0], [t * 1.15, h * 0.72], [0, h]], 6))));
  return b.build(0);
};
/** Long ago, somebody drew the ring, the sheep and those who came. On the plane z = 0. */
const caveArt = (): MeshData => {
  const b = new Builder(990);
  const [red, black, ochre] = ['#c4583a', '#2f2838', '#e0a44a'];
  b.use('#8f84a6', { vary: 0.05, snow: 0 }).move(0.2, 0, -0.32, () => b.slab([[-3.1, -1.9], [3.0, -1.9], [2.8, 0.9], [1.6, 1.5], [-1.2, 1.7], [-2.9, 1.1]], 0.6));
  b.use(red, still).move(-1.6, 0.2, 0, () => { for (let k = 0; k < 20; k++) b.roll((k / 20) * Math.PI * 2, () => b.move(0, 0.72, 0, () => b.box(0.24, 0.1, 0.03, { bevel: 0, middle: true }))); });
  b.use(ochre, still).move(-1.6, 0.2, 0, () => { for (let k = 0; k < 7; k++) b.roll((k / 7) * Math.PI * 2, () => b.move(0, 0.92, 0, () => b.box(0.08, 0.16, 0.03, { bevel: 0, middle: true }))); });
  const person = (x: number, y: number, c: string, up: number): void => { b.use(c, still).move(x, y, 0, () => { b.move(0, 0.42, 0, () => b.ball(0.1, 0.1, 0.02)); b.box(0.07, 0.4, 0.03, { bevel: 0, middle: true }); for (const s of [-1, 1]) { b.move(s * 0.12, 0.12, 0, () => b.roll(s * up, () => b.box(0.06, 0.32, 0.03, { bevel: 0, middle: true }))); b.move(s * 0.09, -0.32, 0, () => b.roll(s * 0.3, () => b.box(0.06, 0.34, 0.03, { bevel: 0, middle: true }))); } }); };
  person(-0.3, 0, black, -2.4); person(0.15, 0.05, red, 0.8); person(0.6, -0.05, black, -2.4);
  for (const [x, y] of [[1.3, 0.35], [2.1, 0.1], [1.6, -0.35]] as const) b.use(ochre, still).move(x, y, 0, () => { b.ball(0.26, 0.17, 0.02); b.move(0.28, 0.08, 0, () => b.ball(0.09, 0.08, 0.02)); b.use(black, still); for (const l of [-0.14, -0.04, 0.08, 0.16]) b.move(l, -0.22, 0, () => b.box(0.04, 0.18, 0.03, { bevel: 0, middle: true })); });
  return b.build(0);
};
/** The way out: a rope hanging from the light of the well. Hangs from the origin. */
const caveRope = (): MeshData => {
  const b = new Builder(991);
  b.use('#d9b878', still).tube([[0, 0, 0], [0.03, -4, 0], [-0.02, -8.4, 0.02]], 0.05, 6);
  for (let k = 0; k < 6; k++) b.move(0, -7.9 + k * 1.2, 0, () => b.ball(0.09));
  return b.build(0);
};

/** The dialling desk: a slanted dial, two rounds of keys and a red dome. */
const ringDesk = (): MeshData => {
  const b = new Builder(986);
  b.use('#69727b', { vary: 0.04 }).move(0, -0.2, 0, () => b.lathe([[0.42, 0], [0.3, 0.25], [0.22, 0.75], [0.34, 1.0], [0, 1.0]], 10));
  b.move(0, 0.92, 0.02, () => b.pitch(0.5, () => {
    b.use('#4e565e', still).lathe([[0.5, -0.08], [0.56, 0], [0.54, 0.07], [0, 0.08]], 24);
    for (const [n, r, w] of [[19, 0.44, 0.115], [19, 0.3, 0.078]] as const) ring(n, r, (x, z, a, k) => b.use(k % 2 ? '#a3adb7' : '#8f98a1', still).move(x, 0.09, z, () => b.turn(a, () => b.box(w, 0.035, 0.11, { bevel: 0.01, middle: true }))));
    b.use('#ff4a2a', { glow: 2, ...still }).move(0, 0.08, 0, () => b.ball(0.15, 0.09, 0.15, { detail: 2 }));
  }));
  // The iris lever, on the side.
  box(b, '#8b939b', 0.36, 0.62, 0, 0.12, 0.3, 0.16, 0.02, still);
  b.use('#f5c63c', still).tube([[0.42, 0.62, 0], [0.56, 0.86, 0.02]], 0.022, 6);
  b.move(0.57, 0.88, 0.02, () => b.ball(0.05));
  return b.build(0.3);
};
/** A film of light inside the ring. */
const ringPool = (): MeshData => { const b = new Builder(923); b.pitch(Math.PI / 2, () => b.use('#5cc8ff', { glow: 4, ...still }).lathe([[2.0, 0], [0, 0.03]], 28)); b.pitch(-Math.PI / 2, () => b.lathe([[2.0, 0], [0, 0.03]], 28)); return b.build(0); };
const tracks = (): MeshData => {
  const b = new Builder(924);
  for (const s of [-1, 1]) for (let k = 0; k < 14; k++) box(b, k % 2 ? '#2a2422' : '#38302c', s * 0.72 + Math.sin(k * 0.5) * 0.02, 0.03, -4 + k * 0.6, 0.26, 0.03, 0.62, 0, still);
  return b.build(0);
};
const pod = (): MeshData => {
  const b = new Builder(925);
  b.pitch(-0.5, () => b.roll(0.3, () => {
    b.use('#e9e4d8', { vary: 0.03 }).move(0, 0.4, 0, () => b.lathe([[0, -0.2], [1.1, 0], [1.25, 0.4], [1.1, 1.5], [0.7, 2.2], [0.3, 2.45], [0, 2.5]], 14));
    b.use('#4a7fb0', still).move(0, 1.0, 0, () => b.lathe([[1.24, 0], [1.27, 0.03], [1.22, 0.25], [1.19, 0.26]], 14));
    b.use('#1f2b3a', { glow: 1, ...still }).move(0, 1.75, 0.95, () => b.pitch(0.4, () => b.ball(0.42, 0.36, 0.12)));
    for (let k = 0; k < 3; k++) b.turn((k * Math.PI * 2) / 3, () => box(b, '#c8442c', 0, 0.6, -1.3, 0.12, 0.9, 0.6, 0.03));
  }));
  ring(11, 2.1, (x, z, a, k) => b.use('#d9b878', { vary: 0.08 }).move(x, -0.05, z, () => b.ball(0.7 + (k % 3) * 0.12, 0.42, 0.6, { rough: 0.15 })));
  return b.build(0.5);
};
/** Old, mossy, and very gentle. Sits with a flower in its hand. */
const robot = (): MeshData => {
  const b = new Builder(926);
  const [metal, moss] = ['#a39a83', '#6f9a4a'];
  b.use(metal, { vary: 0.06 }).move(0, 1.7, 0, () => b.ball(1.05, 1.35, 0.85, { detail: 3 }));
  b.move(0, 3.45, 0.1, () => b.ball(0.62, 0.55, 0.55, { detail: 3 }));
  b.use('#7d745f', still).move(0, 3.0, 0, () => b.cylinder(0.3, 0.3, 0.3, 12));
  b.use('#35302a', still).move(0, 3.52, 0.55, () => b.ball(0.3, 0.2, 0.12));
  b.use('#8fe6ff', { glow: 2, ...still }).move(0.13, 3.55, 0.65, () => b.ball(0.07));
  b.move(-0.12, 3.5, 0.65, () => b.ball(0.05));
  b.use('#5b564a', still).move(0, 1.9, 0.8, () => b.pitch(Math.PI / 2, () => b.lathe([[0.32, 0], [0.34, 0.03], [0.22, 0.06], [0, 0.03]], 16)));
  for (const s of [-1, 1]) {
    b.use(metal, { vary: 0.08 });
    b.tube([[s * 1.0, 2.5, 0], [s * 1.6, 1.7, 0.25], [s * 1.45, 0.75, 0.95], [s * 1.2, 0.5, 1.35]], [0.26, 0.24, 0.2, 0.24], 9);
    b.tube([[s * 0.5, 0.65, 0.3], [s * 0.85, 0.75, 1.5], [s * 0.9, 0.2, 2.2]], [0.36, 0.3, 0.3], 9);
    b.move(s * 0.9, 0.15, 2.4, () => b.ball(0.36, 0.26, 0.5));
    b.use(moss, { vary: 0.15 }).move(s * 0.75, 2.75, -0.1, () => b.ball(0.5, 0.2, 0.45, { rough: 0.2 }));
  }
  b.use(moss, { vary: 0.15 }).move(0.1, 3.95, 0, () => b.ball(0.45, 0.15, 0.4, { rough: 0.25 }));
  b.move(-0.3, 1.0, 0.75, () => b.ball(0.35, 0.3, 0.14, { rough: 0.25 }));
  b.use('#4a8f3c', { sway: 0.03 }).tube([[1.2, 0.6, 1.4], [1.22, 1.15, 1.45]], 0.02, 5);
  ring(6, 0.1, (x, z) => b.use('#ffb3d0', { sway: 0.03, ...still }).move(1.22 + x, 1.2, 1.46 + z, () => b.ball(0.075, 0.04, 0.075)));
  b.use('#ffd84a', still).move(1.22, 1.22, 1.46, () => b.ball(0.05));
  return b.build(0.6);
};
const milestone = (): MeshData => {
  const b = new Builder(927);
  b.use('#f1ead9', { vary: 0.02 }).move(0, -0.2, 0, () => b.box(0.62, 0.95, 0.36, { bevel: 0.05 }));
  b.use('#e4482e', still).move(0, 0.75, 0, () => b.pitch(Math.PI / 2, () => b.move(0, -0.18, 0, () => b.cylinder(0.31, 0.31, 0.36, 16))));
  b.move(0, 0.38, 0.19, () => pixels(b, ['#.#.###', '#.#...#', '###.###', '..#.#..', '..#.###'], 0.065, 0.02, '#2b2b33'));
  return b.build(0.3);
};

// ------------------------------------------------------------- pictures

const idol = (): MeshData => {
  const b = new Builder(930);
  const gold = { ...still };
  b.use('#f2b92e', gold).move(0, 0.14, 0, () => b.ball(0.17, 0.16, 0.13));
  b.move(0, 0.37, 0, () => b.ball(0.15, 0.13, 0.13));
  b.use('#c98f16', gold);
  for (const s of [-1, 1]) { b.move(s * 0.055, 0.39, 0.12, () => b.ball(0.03)); b.tube([[s * 0.15, 0.22, 0], [s * 0.2, 0.12, 0.08], [s * 0.08, 0.1, 0.14]], 0.035, 6); b.move(s * 0.16, 0.38, 0, () => b.ball(0.045)); }
  b.move(0, 0.32, 0.12, () => b.box(0.1, 0.03, 0.04, { bevel: 0, middle: true }));
  b.move(0, -0.06, 0, () => b.cylinder(0.17, 0.15, 0.09, 12));
  return b.build(0.2);
};
const pedestal = (): MeshData => { const b = new Builder(931); b.use(STONE).move(0, -0.2, 0, () => b.lathe([[0.5, 0], [0.5, 0.3], [0.3, 0.38], [0.28, 0.95], [0.42, 1.05], [0.42, 1.2], [0, 1.2]], 10)); return b.build(0.4); };
const boulder = (): MeshData => { const b = new Builder(932); b.use('#9a9186', { vary: 0.12 }).ball(1, 1, 1, { detail: 3, rough: 0.09 }); return b.build(0.2); };
const fin = (): MeshData => { const b = new Builder(933); b.turn(Math.PI / 2, () => b.use('#5b6b7a', still).slab([[-0.7, -0.5], [0.75, -0.5], [0.6, 0.1], [0.68, 0.85], [0.1, 0.6], [-0.35, 0.1]], 0.12)); return b.build(0.1); };
const footprint = (): MeshData => {
  const b = new Builder(934);
  b.use('#6d5a3e', { vary: 0.05 }).move(0, 0.02, 0, () => b.lathe([[1.0, 0], [0, 0.01]], 18));
  for (const s of [-1, 0, 1]) b.move(s * 0.75, 0.025, 1.25 - Math.abs(s) * 0.25, () => b.turn(s * 0.5, () => b.size(0.4, 1, 0.95, () => b.lathe([[1, 0], [0, 0.01]], 12))));
  b.use('#57a4c4', still).move(0, 0.04, 0, () => b.lathe([[0.72, 0], [0, 0.01]], 18));
  ring(12, 1.15, (x, z, a, k) => { if (z < 0.7) b.use('#8a7450', { vary: 0.1 }).move(x, 0.02, z, () => b.ball(0.34, 0.14, 0.3, { rough: 0.2 })); });
  return b.build(0.2);
};
const henHouse = (): MeshData => {
  const b = new Builder(935);
  for (const x of [-1, 1]) for (const z of [-1, 1]) box(b, WOOD_DARK, x * 0.85, 0.35, z * 0.6, 0.14, 0.9, 0.14);
  box(b, WOOD_PALE, 0, 1.15, 0, 2, 0.9, 1.4);
  b.use('#2b2420', still).move(0, 1.1, 0.68, () => b.ball(0.26, 0.32, 0.06));
  b.move(0, 1.6, 0, () => gable(b, 2.0, 1.4, 0.75, 0.25, { cover: '#d2503a', rows: 3, cols: 6 }));
  b.move(0, 0.38, 1.15, () => b.pitch(0.75, () => box(b, WOOD, 0, 0, 0, 0.42, 0.06, 1.15)));
  box(b, '#f1ead9', 0.68, 1.15, 0.73, 0.42, 0.5, 0.04, 0.01, still);
  for (const y of [1.28, 1.16, 1.04]) box(b, '#4a4038', 0.68, y, 0.76, 0.3, 0.03, 0.02, 0, still);
  return b.build(0.5);
};

// --------------------------------------------------------------- games

const questionBlock = (): MeshData => {
  const b = new Builder(940);
  box(b, '#f5b82e', 0, 0, 0, 1, 1, 1, 0.06, still);
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => {
    b.move(0, 0, 0.5, () => pixels(b, ['.###.', '#...#', '...##', '..#..', '.....', '..#..'], 0.105, 0.04, '#fffbe8'));
    for (const x of [-1, 1]) for (const y of [-1, 1]) b.use('#a8691a', still).move(x * 0.39, y * 0.39, 0.5, () => b.ball(0.045));
  });
  return b.build(0.1);
};
const emptyBlock = (): MeshData => { const b = new Builder(941); box(b, '#9a6a44', 0, 0, 0, 1, 1, 1, 0.06, still); for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => { for (const x of [-1, 1]) for (const y of [-1, 1]) b.use('#5e3f28', still).move(x * 0.39, y * 0.39, 0.5, () => b.ball(0.045)); }); return b.build(0.1); };
const pipe = (): MeshData => {
  const b = new Builder(942);
  b.use('#3fae4a', { vary: 0.01 }).move(0, -0.3, 0, () => b.lathe([[0.82, 0], [0.82, 1.35], [0.98, 1.36], [0.98, 1.85], [0.78, 1.85], [0.76, 0.5], [0, 0.5]], 22));
  b.use('#7fdc72', still).move(-0.45, 0.2, 0.66, () => b.box(0.12, 1.0, 0.1, { bevel: 0.03, middle: true }));
  b.use('#10240f', still).move(0, 0.3, 0, () => b.lathe([[0.75, 0], [0, 0.01]], 18));
  return b.build(0.3);
};
const heartCrate = (): MeshData => {
  const b = new Builder(943);
  box(b, '#c9ced6', 0, 0, 0, 0.92, 0.92, 0.92, 0.08, still);
  for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) box(b, '#8b929c', x * 0.36, y * 0.36, z * 0.36, 0.32, 0.32, 0.32, 0.06, still);
  const heart = ['.#.#.', '#####', '#####', '.###.', '..#..'];
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => b.move(0, 0, 0.47, () => pixels(b, heart, 0.085, 0.05, '#ff7ab0')));
  for (const s of [-1, 1]) b.pitch((s * Math.PI) / 2, () => b.move(0, 0, 0.47, () => pixels(b, heart, 0.085, 0.05, '#ff7ab0')));
  return b.build(0.2);
};
/** A pocket console the size of a boat, half swallowed by the sand. */
const console_ = (): MeshData => {
  const b = new Builder(944);
  b.pitch(-0.42, () => b.roll(0.12, () => b.move(0, 1.1, 0, () => {
    box(b, '#cfcabb', 0, 0, 0, 2.4, 3.9, 0.62, 0.12, still);
    box(b, '#6c6b78', 0, 0.95, 0.3, 2.0, 1.5, 0.08, 0.05, still);
    box(b, '#9bbc2e', 0, 0.98, 0.35, 1.3, 1.15, 0.03, 0, still);
    b.move(0, 0.98, 0.37, () => pixels(b, ['..#.....#..', '...#...#...', '..#######..', '.##.###.##.', '###########', '#.#######.#', '#.#.....#.#', '...##.##...'], 0.09, 0.015, '#2f4a1c'));
    box(b, '#2f2e38', -0.68, -0.72, 0.34, 0.66, 0.2, 0.1, 0.02, still);
    box(b, '#2f2e38', -0.68, -0.72, 0.34, 0.2, 0.66, 0.1, 0.02, still);
    for (const [x, y] of [[0.45, -0.85], [0.86, -0.62]]) b.use('#a3285a', still).move(x, y, 0.33, () => b.ball(0.18, 0.18, 0.09));
    for (const x of [-0.3, 0.12]) b.move(x, -1.4, 0.32, () => b.roll(0.45, () => box(b, '#8d8a94', 0, 0, 0, 0.36, 0.1, 0.06, 0.02, still)));
    for (let k = 0; k < 5; k++) b.move(0.62 + k * 0.1, -1.5 + k * 0.045, 0.32, () => b.roll(-0.45, () => box(b, '#8d8a94', 0, 0, 0, 0.04, 0.4, 0.03, 0, still)));
  })));
  ring(9, 1.35, (x, z) => b.use('#ecd3a0', { vary: 0.05 }).move(x, -0.12, z * 0.8, () => b.ball(0.65, 0.3, 0.55, { rough: 0.12 })));
  return b.build(0.4);
};
const smallSign = (): MeshData => {
  const b = new Builder(945);
  b.use(WOOD).tube([[0, -0.3, 0], [0, 1.1, 0]], 0.05, 6);
  box(b, WOOD_PALE, 0, 1.1, 0.05, 1.05, 0.6, 0.07);
  for (const y of [1.25, 1.12, 0.99]) box(b, '#5a4632', y === 0.99 ? -0.15 : 0, y, 0.095, y === 0.99 ? 0.5 : 0.8, 0.04, 0.02, 0, still);
  return b.build(0.3);
};
const cubeTree = (): MeshData => {
  const b = new Builder(946);
  for (let k = 0; k < 4; k++) box(b, k % 2 ? '#7a5532' : '#6b4a2b', 0, 0.5 + k, 0, 1, 1, 1, 0.02, still);
  for (let y = 0; y < 3; y++) for (let x = -2; x <= 2; x++) for (let z = -2; z <= 2; z++) {
    if ((y === 2 && Math.max(Math.abs(x), Math.abs(z)) > 1) || (Math.abs(x) === 2 && Math.abs(z) === 2) || Math.max(Math.abs(x), Math.abs(z), y === 2 ? 2 : 0) < 2) continue;
    box(b, ['#4f9a3a', '#5aa844', '#468c34'][(x * 7 + z * 3 + y * 5 + 40) % 3], x, 3.5 + y, z, 1, 1, 1, 0.02, still);
  }
  box(b, '#5aa844', 0, 5.5, 0, 1, 1, 1, 0.02, still);
  return b.build(0.5);
};

// --------------------------------------------------------------- manga

const starBall = (n: number): MeshData => {
  const b = new Builder(950 + n);
  b.use('#ff9d1e', still).ball(0.26, 0.26, 0.26, { detail: 3 });
  b.use('#fff2c4', still).move(-0.1, 0.13, 0.17, () => b.ball(0.045));
  const star = [...Array(10).keys()].map((k): [number, number] => { const [a, r] = [(k * Math.PI) / 5, k % 2 ? 0.026 : 0.058]; return [Math.sin(a) * r, Math.cos(a) * r]; });
  const spots: ReadonlyArray<readonly [number, number]> = n === 1 ? [[0, 0]] : [...Array(n).keys()].map((k) => (n > 5 && k === 0 ? ([0, 0] as const) : ([Math.sin((k * 6.283) / (n > 5 ? n - 1 : n)) * 0.42, Math.cos((k * 6.283) / (n > 5 ? n - 1 : n)) * 0.42] as const)));
  for (const half of [0, Math.PI]) b.turn(half, () => { for (const [x, y] of spots) b.turn(x, () => b.pitch(-y, () => b.use('#d8261c', still).move(0, 0, 0.255, () => b.slab(star, 0.02)))); });
  return b.build(0);
};
const dragonHead = (): MeshData => {
  const b = new Builder(960);
  const [green, pale] = ['#3fae5a', '#d9e58a'];
  b.use(green, still).ball(1, 0.8, 1.15, { detail: 3 });
  b.move(0, -0.18, 1.35, () => b.ball(0.66, 0.42, 0.9, { detail: 3 }));
  b.use(pale, still).move(0, -0.52, 1.2, () => b.ball(0.55, 0.22, 0.85, { detail: 2 }));
  for (const s of [-1, 1]) {
    b.use('#fff6d0', still).move(s * 0.55, 0.42, 0.75, () => b.ball(0.24, 0.26, 0.2));
    b.use('#d8261c', { glow: 2, ...still }).move(s * 0.6, 0.42, 0.92, () => b.ball(0.11));
    b.use('#8a5a2c', still).tube([[s * 0.45, 0.7, -0.1], [s * 0.8, 1.4, -0.7], [s * 0.7, 2.1, -1.1]], [0.16, 0.1, 0.03], 7);
    b.tube([[s * 0.7, 1.3, -0.62], [s * 1.2, 1.6, -0.5]], [0.08, 0.02], 6);
    b.use(pale, still).tube([[s * 0.45, -0.05, 2.0], [s * 1.2, 0.2, 2.1], [s * 1.9, -0.3, 1.5], [s * 2.5, 0.1, 0.7]], [0.06, 0.05, 0.035, 0.01], 6);
    b.use('#22301c', still).move(s * 0.2, 0.08, 2.15, () => b.ball(0.07));
    b.use('#fff6e0', still).move(s * 0.4, -0.5, 1.95, () => b.pitch(Math.PI, () => b.lathe([[0.07, 0], [0, 0.3]], 6)));
  }
  for (let k = 0; k < 5; k++) b.use('#2f8a46', still).move(0, 0.7 - k * 0.06, -0.2 - k * 0.24, () => b.pitch(-0.7, () => b.lathe([[0.2, 0], [0, 0.75]], 6)));
  return b.build(0.2);
};
const dragonPart = (): MeshData => {
  const b = new Builder(961);
  b.use('#3fae5a', still).ball(0.8, 0.8, 1.1, { detail: 2 });
  b.use('#d9e58a', still).move(0, -0.3, 0, () => b.ball(0.6, 0.58, 1.02, { detail: 2 }));
  b.use('#2f8a46', still).move(0, 0.6, 0, () => b.pitch(-0.5, () => b.lathe([[0.2, 0], [0, 0.8]], 6)));
  return b.build(0.1);
};
const busStop = (): MeshData => {
  const b = new Builder(962);
  b.use('#8b939b', still).tube([[0, -0.2, 0], [0, 2.4, 0]], 0.05, 7);
  b.pitch(Math.PI / 2, () => { b.use('#e4482e', still).move(0, -0.03, -2.45, () => b.cylinder(0.4, 0.4, 0.06, 20)); b.use('#fff8ec', still).move(0, 0.031, -2.45, () => b.cylinder(0.31, 0.31, 0.012, 20)); });
  b.move(0, 2.45, 0.06, () => pixels(b, ['.#...#.', '.#####.', '##.#.##', '#######', '.##.##.'], 0.07, 0.02, '#4a5a68'));
  box(b, '#fff8ec', 0, 1.35, 0.06, 0.46, 0.62, 0.04, 0.01, still);
  for (let k = 0; k < 5; k++) box(b, '#6a7a88', 0, 1.55 - k * 0.1, 0.09, 0.34, 0.025, 0.01, 0, still);
  // Somebody left an umbrella.
  b.move(0.75, 0, 0.1, () => {
    b.use(WOOD_DARK, still).tube([[0, 0, 0], [0, 1.65, 0]], 0.022, 5);
    b.use('#c8442c', still).move(0, 1.45, 0, () => b.lathe([[0.75, 0], [0.76, 0.02], [0.4, 0.27], [0, 0.36]], 8));
  });
  return b.build(0.2);
};
const soot = (): MeshData => {
  const b = new Builder(963);
  b.use('#17151a', still).ball(0.12, 0.12, 0.12, { detail: 2, rough: 0.25 });
  for (const s of [-1, 1]) { b.use('#ffffff', still).move(s * 0.045, 0.03, 0.1, () => b.ball(0.038)); b.use('#17151a', still).move(s * 0.045, 0.03, 0.135, () => b.ball(0.013)); }
  return b.build(0);
};
const blackBook = (): MeshData => {
  const b = new Builder(964);
  b.use(STONE).move(0, -0.2, 0, () => b.lathe([[0.42, 0], [0.34, 0.15], [0.26, 0.9], [0.4, 1.05], [0.4, 1.15], [0, 1.15]], 8));
  b.move(0, 1.0, 0, () => b.pitch(0.35, () => { box(b, '#f1ead9', 0, 0, 0, 0.42, 0.05, 0.56, 0, still); box(b, '#17151a', 0, 0.035, 0, 0.46, 0.025, 0.6, 0.01, still); box(b, '#d9d5cc', 0, 0.05, -0.1, 0.28, 0.01, 0.07, 0, still); }));
  return b.build(0.2);
};
/** One hundred tons, says the head. */
const hammer = (): MeshData => {
  const b = new Builder(965);
  b.use(WOOD_PALE, still).tube([[0, -0.3, 0], [0, 1.2, 0]], 0.05, 7);
  b.move(0, 1.45, 0, () => { b.pitch(Math.PI / 2, () => b.use('#5b6068', still).move(0, -0.55, 0, () => b.lathe([[0, 0], [0.36, 0], [0.4, 0.06], [0.4, 1.04], [0.36, 1.1], [0, 1.1]], 16))); for (const s of [0, Math.PI]) b.turn(s, () => b.move(0, 0, 0.56, () => pixels(b, ['#.###.###.###', '#.#.#.#.#..#.', '#.#.#.#.#..#.', '#.###.###..#.'], 0.045, 0.02, '#ffffff'))); });
  return b.build(0.1);
};

// ------------------------------------------------- eighties, nineties

const minitel = (): MeshData => {
  const b = new Builder(970);
  box(b, WOOD, 0, 0.4, 0, 1.0, 0.08, 0.7);
  for (const x of [-1, 1]) for (const z of [-1, 1]) box(b, WOOD_DARK, x * 0.42, 0.15, z * 0.28, 0.08, 0.5, 0.08);
  box(b, '#c9b48c', 0, 0.74, -0.08, 0.62, 0.56, 0.42, 0.05, still);
  box(b, '#1b2430', 0, 0.78, 0.13, 0.46, 0.36, 0.03, 0.01, still);
  b.move(0, 0.8, 0.15, () => pixels(b, ['###.#...#.###', '..#.##.##.#..', '.##.#.#.#.###', '..#.#...#...#', '###.#...#.###'], 0.028, 0.008, '#8fe6b0', { glow: 2 }));
  b.move(0, 0.47, 0.3, () => b.pitch(0.2, () => { box(b, '#b89f74', 0, 0, 0, 0.6, 0.05, 0.28, 0.01, still); for (let k = 0; k < 24; k++) box(b, '#4a4038', -0.22 + (k % 8) * 0.063, 0.035, -0.08 + Math.floor(k / 8) * 0.075, 0.045, 0.02, 0.05, 0, still); }));
  return b.build(0.3);
};
const tape = (): MeshData => {
  const b = new Builder(971);
  b.move(0, 0.42, 0, () => b.pitch(-0.25, () => {
    box(b, '#23212a', 0, 0, 0, 1.3, 0.78, 0.2, 0.03, still);
    box(b, '#fff3dd', 0, 0.2, 0.105, 1.1, 0.24, 0.01, 0, still);
    for (const y of [0.24, 0.16]) box(b, '#c8442c', 0, y, 0.115, 0.9, 0.025, 0.01, 0, still);
    for (const s of [-1, 1]) b.pitch(Math.PI / 2, () => { b.use('#f1ead9', still).move(s * 0.3, 0.1, 0.12, () => b.cylinder(0.12, 0.12, 0.02, 12)); });
    b.use('#5b3a2a', still).tube([[0.4, -0.36, 0], [0.7, -0.44, 0.25], [0.5, -0.4, 0.5], [0.95, -0.44, 0.6]], 0.02, 4);
  }));
  return b.build(0.2);
};
const rubik = (): MeshData => {
  const b = new Builder(972);
  const colors = ['#e4342e', '#ff8c1a', '#ffffff', '#ffd92e', '#2f9e44', '#2b62c8'];
  b.move(0, 0.95, 0, () => b.pitch(0.35, () => b.roll(0.25, () => {
    box(b, '#17151a', 0, 0, 0, 1.8, 1.8, 1.8, 0.06, still);
    const faces: ReadonlyArray<(f: () => void) => void> = [(f) => f(), (f) => b.turn(Math.PI, f), (f) => b.pitch(-Math.PI / 2, f), (f) => b.pitch(Math.PI / 2, f), (f) => b.turn(Math.PI / 2, f), (f) => b.turn(-Math.PI / 2, f)];
    faces.forEach((put, n) => put(() => { for (let k = 0; k < 9; k++) box(b, colors[(n + (k * 7 + n * 5) % 11) % 6], ((k % 3) - 1) * 0.58, (Math.floor(k / 3) - 1) * 0.58, 0.9, 0.5, 0.5, 0.04, 0.02, still); }));
  })));
  return b.build(0.2);
};
const arcade = (): MeshData => {
  const b = new Builder(973);
  for (const s of [-1, 1]) b.move(s * 0.46, 0, 0, () => b.turn(Math.PI / 2, () => b.use(s > 0 ? '#e4572e' : '#e4572e', still).slab([[-0.5, 0], [0.45, 0], [0.45, 2.15], [-0.35, 2.15], [-0.48, 1.85], [-0.2, 1.55], [-0.3, 1.1], [-0.62, 0.98], [-0.62, 0.85], [-0.5, 0.8]], 0.06)));
  box(b, '#2b2440', 0, 1.0, -0.08, 0.88, 2.0, 0.6, 0.01, still);
  b.move(0, 1.32, 0.24, () => b.pitch(-0.25, () => { box(b, '#101526', 0, 0, 0, 0.8, 0.6, 0.04, 0, still); b.move(0, 0.05, 0.03, () => pixels(b, ['..#...#..', '.#######.', '##.###.##', '#########', '#.#...#.#', '...#.#...'], 0.06, 0.01, '#5cffb0', { glow: 2 })); }));
  box(b, '#ffd84a', 0, 1.99, 0.36, 0.86, 0.26, 0.05, 0.01, { glow: 2, ...still });
  b.move(0, 0.95, 0.4, () => b.pitch(0.15, () => { box(b, '#3b3350', 0, 0, 0, 0.86, 0.06, 0.4, 0, still); b.use('#8b939b', still).tube([[-0.25, 0, 0], [-0.25, 0.16, 0]], 0.02, 5); b.use('#e4342e', still).move(-0.25, 0.19, 0, () => b.ball(0.05)); [['#4f86c6', 0.05], ['#ffd84a', 0.17], ['#76b041', 0.29]].forEach(([c, x]) => b.use(c as string, still).move(x as number, 0.04, 0, () => b.ball(0.045, 0.03, 0.045))); }));
  box(b, '#17151a', 0, 0.45, 0.24, 0.3, 0.4, 0.04, 0.01, still);
  return b.build(0.2);
};
const boombox = (): MeshData => {
  const b = new Builder(974);
  box(b, '#c0c6ce', 0, 0.42, 0, 1.5, 0.7, 0.36, 0.05, still);
  for (const s of [-1, 1]) b.pitch(Math.PI / 2, () => { b.use('#23212a', still).move(s * 0.48, 0.18, -0.38, () => b.cylinder(0.25, 0.25, 0.03, 18)); b.use('#5b6068', still).move(s * 0.48, 0.2, -0.38, () => b.cylinder(0.12, 0.1, 0.03, 14)); });
  box(b, '#23212a', 0, 0.36, 0.19, 0.38, 0.26, 0.03, 0.01, still);
  for (let k = 0; k < 6; k++) box(b, ['#e4342e', '#ffd84a', '#76b041'][k % 3], -0.17 + k * 0.068, 0.62, 0.19, 0.045, 0.06, 0.03, 0, still);
  b.use('#8b939b', still).tube([[-0.6, 0.76, 0], [-0.55, 1.0, 0], [0.55, 1.0, 0], [0.6, 0.76, 0]], 0.03, 6);
  b.tube([[0.62, 0.76, -0.1], [0.95, 1.5, -0.15]], 0.012, 4);
  return b.build(0.2);
};
const eggPet = (): MeshData => {
  const b = new Builder(975);
  b.move(0, 0.5, 0, () => b.pitch(-0.3, () => {
    b.use('#ff8ac0', still).ball(0.5, 0.58, 0.24, { detail: 3 });
    box(b, '#fff3dd', 0, 0.08, 0.2, 0.48, 0.42, 0.06, 0.04, still);
    box(b, '#b8c48a', 0, 0.08, 0.235, 0.36, 0.32, 0.02, 0, still);
    b.move(0, 0.08, 0.25, () => pixels(b, ['.###.', '#####', '#.#.#', '#####', '.#.#.'], 0.05, 0.01, '#3a4420'));
    for (const x of [-0.15, 0, 0.15]) b.use('#ffd84a', still).move(x, -0.29 - (x ? 0 : 0.04), 0.19, () => b.ball(0.05));
    b.use('#8b939b', still).tube([[0, 0.58, 0], [0.05, 0.75, 0.02], [0.2, 0.85, 0], [0.32, 0.72, 0]], 0.02, 5);
  }));
  return b.build(0.2);
};

/** The wanted posters, pinned on the board. */
const posters = (): MeshData => {
  const b = new Builder(976);
  [[-0.62, 0.05, 0.06], [0, 0.1, -0.04], [0.62, 0.02, 0.05]].forEach(([x, y, r], k) => b.move(x, y, 0, () => b.roll(r, () => {
    box(b, '#f0dfb8', 0, 0, 0, 0.5, 0.7, 0.02, 0, still);
    box(b, '#6a4a2c', 0, 0.27, 0.015, 0.36, 0.06, 0.01, 0, still);
    b.use(['#ffd9b8', '#d9a074', '#f3c29b'][k], still).move(0, 0.05, 0.02, () => b.ball(0.12, 0.13, 0.02));
    b.use(['#5a3a22', '#2e2a28', '#c98a3a'][k], still).move(0, 0.13, 0.03, () => b.ball(0.13, 0.07, 0.02));
    box(b, '#c8442c', 0, -0.23, 0.015, 0.34, 0.07, 0.01, 0, still);
  })));
  return b.build(0);
};
/** A boxing glove for the cartoon punch. */
const glove = (): MeshData => {
  const b = new Builder(977);
  b.use('#e4342e', still).move(0, 0, 0.05, () => b.ball(0.13, 0.12, 0.15, { detail: 2 }));
  b.move(-0.1, 0.02, 0.02, () => b.ball(0.055, 0.05, 0.08));
  b.use('#fff3dd', still).move(0, 0, -0.12, () => b.pitch(Math.PI / 2, () => b.cylinder(0.085, 0.085, 0.07, 10)));
  return b.build(0);
};

/** A frozen pond, 6.5 m in radius, laid on the snow. */
const icePond = (): MeshData => {
  const b = new Builder(980);
  b.use('#bfe6f7', still).lathe([[6.5, 0], [6.3, 0.05], [0, 0.06]], 40);
  b.use('#e9f8ff', still);
  for (const [a, r, l] of [[0.3, 2, 2.6], [1.4, 3.4, 2.2], [2.6, 1.2, 3.2], [3.9, 3.0, 2.4], [5.0, 4.2, 1.8], [5.7, 1.8, 2.0]] as const) b.turn(a, () => b.move(0, 0.065, r, () => b.turn(0.5 + a, () => { b.box(0.05, 0.01, l, { bevel: 0, middle: true }); b.move(0, 0, l * 0.3, () => b.turn(0.9, () => b.box(0.035, 0.01, l * 0.5, { bevel: 0, middle: true }))); })));
  ring(20, 6.5, (x, z, a, k) => b.use('#f4f8ff', { vary: 0.02, snow: 0 }).move(x, 0.02, z, () => b.ball(0.75 + (k % 3) * 0.15, 0.2, 0.55, { rough: 0.1 })));
  return b.build(0.2);
};
const snowball = (): MeshData => { const b = new Builder(981); b.use('#f8fbff', still).ball(1, 1, 1, { detail: 2, rough: 0.05 }); return b.build(0); };
/** The core of an energy ball. */
const energy = (): MeshData => { const b = new Builder(982); b.use('#bff0ff', { glow: 2, ...still }).ball(1, 1, 1, { detail: 3 }); return b.build(0); };

export const SECRETS: Record<string, () => MeshData> = {
  swingFrame, swingSeat, slide, roundabout, sandbox, snowman, snowWall, igloo, sled, crossSign,
  monolith, phoneBox, ringGate, ringTrack, ringLight, irisBlade, ringDesk, signStone, cave, crystals, caveArt, caveRope, ringPool,
  ...Object.fromEntries([...SIGNS.keys()].map((n) => [`sign${n}`, () => sign(n)])), tracks, pod, robot, milestone,
  idol, pedestal, boulder, fin, footprint, henHouse,
  questionBlock, emptyBlock, pipe, heartCrate, console: console_, smallSign, cubeTree,
  ...Object.fromEntries([1, 2, 3, 4, 5, 6, 7].map((n) => [`starBall${n}`, () => starBall(n)])),
  dragonHead, dragonPart, busStop, soot, blackBook, hammer,
  minitel, tape, rubik, arcade, boombox, eggPet, posters, glove, icePond, snowball, energy,
};
