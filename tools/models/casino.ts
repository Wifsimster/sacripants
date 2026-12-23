import type { Vec3 } from './lib/engine/math.ts';
import { Builder, sketching, type MeshData } from './lib/engine/mesh.ts';

/**
 * Le Bouton d'Or, the seaside casino: a wide open pavilion, its table and its machines. All in metres, fronts face
 * +z. What it gives away is in `lots.ts`.
 */

export const still = { vary: 0, snow: 0 } as const;
export const [RED, CREAM, GOLD, PLUM, WOOD, DARK, FELT] = ['#d8303a', '#fff3dd', '#f5c63c', '#4b1f52', '#9a5a32', '#5a2f22', '#1f7d5c'] as const;
export const FLASHY = ['#ff5a4a', '#ffd84a', '#5fd0ff', '#ff8fd0', '#8be06a'] as const;

export const ring = (n: number, r: number, f: (x: number, z: number, a: number, k: number) => void): void => {
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2;
    f(Math.sin(a) * r, Math.cos(a) * r, a, k);
  }
};
/** A point at this angle from +z, this far from the axis. */
export const at = (a: number, r: number, y: number): Vec3 => [Math.sin(a) * r, y, Math.cos(a) * r];
export const box = (b: Builder, color: string, x: number, y: number, z: number, w: number, h: number, d: number, bevel = 0.02, stuff = {}): void => {
  b.use(color, { vary: 0.02, snow: 0, ...stuff }).move(x, y, z, () => b.box(w, h, d, { bevel, middle: true }));
};
/** One bar per run of `#`: letters a neighbour could have cut out of a plank. */
const pixels = (b: Builder, rows: readonly string[], size: number, depth: number, color: string, stuff = {}): void => {
  b.use(color, { ...still, ...stuff });
  rows.forEach((row, j) => {
    for (const run of row.matchAll(/#+/g)) {
      const mid = run.index + (run[0].length - 1) / 2;
      b.move((mid - (row.length - 1) / 2) * size, ((rows.length - 1) / 2 - j) * size, 0, () => b.box(size * run[0].length, size, depth, { bevel: 0, middle: true }));
    }
  });
};
const DIGITS: Record<string, readonly string[]> = {
  0: ['###', '#.#', '#.#', '#.#', '###'], 1: ['.#.', '##.', '.#.', '.#.', '###'], 2: ['###', '..#', '###', '#..', '###'], 3: ['###', '..#', '.##', '..#', '###'],
  4: ['#.#', '#.#', '###', '..#', '..#'], 5: ['###', '#..', '###', '..#', '###'], 6: ['###', '#..', '###', '#.#', '###'], 7: ['###', '..#', '.#.', '.#.', '.#.'],
  8: ['###', '#.#', '###', '#.#', '###'], 9: ['###', '#.#', '###', '..#', '###'],
};
const LETTERS: Record<string, readonly string[]> = {
  A: ['.###.', '#...#', '#...#', '#####', '#...#', '#...#', '#...#'], B: ['####.', '#...#', '#...#', '####.', '#...#', '#...#', '####.'], C: ['.####', '#....', '#....', '#....', '#....', '#....', '.####'],
  D: ['####.', '#...#', '#...#', '#...#', '#...#', '#...#', '####.'], E: ['#####', '#....', '#....', '####.', '#....', '#....', '#####'], F: ['#####', '#....', '#....', '####.', '#....', '#....', '#....'],
  I: ['###', '.#.', '.#.', '.#.', '.#.', '.#.', '###'], L: ['#....', '#....', '#....', '#....', '#....', '#....', '#####'], M: ['#...#', '##.##', '#.#.#', '#.#.#', '#...#', '#...#', '#...#'],
  N: ['#...#', '##..#', '##..#', '#.#.#', '#..##', '#..##', '#...#'], O: ['.###.', '#...#', '#...#', '#...#', '#...#', '#...#', '.###.'], R: ['####.', '#...#', '#...#', '####.', '#.#..', '#..#.', '#...#'],
  S: ['.####', '#....', '#....', '.###.', '....#', '....#', '####.'], T: ['#####', '..#..', '..#..', '..#..', '..#..', '..#..', '..#..'], U: ['#...#', '#...#', '#...#', '#...#', '#...#', '#...#', '.###.'],
  V: ['#...#', '#...#', '#...#', '#...#', '.#.#.', '.#.#.', '..#..'],
  "'": ['#', '#', '.', '.', '.', '.', '.'], ' ': ['..', '..', '..', '..', '..', '..', '..'],
};
const spell = (text: string, font = LETTERS): string[] => {
  const all = [...text].map((c) => font[c]);
  return all[0].map((_, j) => all.map((g) => g[j]).join('.'));
};
/** The golden button of the house, standing up, facing +z. */
export const badge = (b: Builder, r: number, stuff = {}): void => {
  b.pitch(Math.PI / 2, () => {
    const round = r < 0.03 ? 10 : r < 0.1 ? 16 : 28;
    b.use(GOLD, { ...still, glow: 5, ...stuff }).move(0, -0.15 * r, 0, () => b.lathe([[0, 0], [0.86 * r, 0], [r, 0.15 * r], [0.86 * r, 0.3 * r], [0.7 * r, 0.3 * r], [0.63 * r, 0.2 * r], [0, 0.2 * r]], round));
    if (r < 0.012) return;
    b.use('#8a5a12', still);
    for (const x of [-1, 1]) for (const z of [-1, 1]) b.move(x * 0.23 * r, 0.056 * r, z * 0.23 * r, () => b.lathe([[0.115 * r, 0], [0, 0.01 * r]], r < 0.05 ? 5 : 10));
  });
};
export const bulb = (b: Builder, x: number, y: number, z: number, r: number, color: string, glow: 2 | 3 = 2): void => {
  b.use(color, { ...still, glow }).move(x, y, z, () => b.ball(r, r * 1.15, r, { detail: r > 0.05 ? 1 : 0 }));
};

// -------------------------------------------------------- the pavilion

const [R, DECK, HIGH, SIDES] = [8.6, 0.25, 4.6, 16] as const;
const COLUMNS = Array.from({ length: 8 }, (_, k) => Math.PI / 8 + (k * Math.PI) / 4);

const casino = (): MeshData => {
  const b = new Builder(1101);
  // A step, then the floor: rings of planks around a red carpet with a golden edge.
  b.use('#e8d9bd', { vary: 0, snow: 0.5 }).lathe([[R + 0.62, -0.5], [R + 0.62, 0.1], [R + 0.56, 0.125], [R, 0.125]], 40);
  b.use(CREAM, { vary: 0, snow: 0.3 }).lathe([[R, -0.4], [R + 0.05, 0.2], [R, DECK], [R - 0.12, DECK]], 40);
  const rings = [4.3, 5.4, 6.5, 7.6, R - 0.11];
  for (let r = 1; r < rings.length; r++) for (let k = 0; k < 40; k++) {
    const [a0, a1] = [0, 1].map((e) => ((k + e + (r % 2) * 0.5) / 40) * Math.PI * 2);
    b.use((k + r) % 2 ? '#c98d56' : '#b97c47', { vary: 0.035, snow: 0 }).face([at(a0, rings[r - 1], DECK), at(a0, rings[r], DECK), at(a1, rings[r], DECK), at(a1, rings[r - 1], DECK)]);
  }
  const round = (r0: number, r1: number, y: number, color: string): void => {
    b.use(color, still).move(0, y, 0, () => b.lathe([[r1, 0], [r0, 0]], 40));
  };
  round(0, 4.3, DECK, '#b5202f');
  round(3.95, 4.15, DECK + 0.004, GOLD);
  round(3.7, 3.78, DECK + 0.004, '#e8707a');
  // The runner goes down the steps to meet whoever comes.
  const runner = (x: number, y: number, color: string): void => {
    b.use(color, still);
    const line = [[DECK + y, 4.1], [DECK + y, R + 0.08], [0.13 + y, R + 0.1], [0.13 + y, R + 0.64], [-0.3, R + 0.66]] as const;
    for (let k = 1; k < line.length; k++) {
      const [[y0, z0], [y1, z1]] = [line[k - 1], line[k]];
      b.face([[-x, y1, z1], [x, y1, z1], [x, y0, z0], [-x, y0, z0]]);
    }
  };
  runner(1.3, 0.006, GOLD);
  runner(1.18, 0.012, '#c3263a');

  // Columns like sticks of rock.
  for (const a of COLUMNS) b.move(Math.sin(a) * 7.95, DECK, Math.cos(a) * 7.95, () => b.turn(a, () => {
    b.use(GOLD, still).lathe([[0.36, 0], [0.36, 0.14], [0.27, 0.24], [0.24, 0.34]], 14);
    b.use(CREAM, still).lathe([[0.2, 0.3], [0.19, HIGH - 0.55]], 14);
    for (let s = 0; s < 2; s++) b.use(RED, still).tube(Array.from({ length: 34 }, (_, k): Vec3 => at(s * Math.PI + (k / 33) * 11, 0.185, 0.36 + (k / 33) * (HIGH - 1))), 0.055, 5);
    b.use(GOLD, still).move(0, HIGH - 0.6, 0, () => b.lathe([[0.22, 0], [0.24, 0.08], [0.4, 0.3], [0.4, 0.42], [0.3, 0.45]], 14));
    b.move(0, HIGH - 0.95, 0.28, () => badge(b, 0.17));
  }));

  // The canopy: sixteen stripes swelling up to the big button.
  const slope = [[9.25, HIGH - 0.02], [7.4, 5.5], [4.9, 6.5], [2.4, 7.15], [0.7, 7.75], [0.5, 8.1]] as const;
  const [eave, edge] = slope[0];
  for (let k = 0; k < SIDES; k++) {
    const [a0, a1] = [((k - 0.5) / SIDES) * Math.PI * 2, ((k + 0.5) / SIDES) * Math.PI * 2];
    const pale = k % 2 === 1;
    for (let s = 1; s < slope.length; s++) {
      const [[r0, y0], [r1, y1]] = [slope[s - 1], slope[s]];
      const q = [at(a0, r0, y0), at(a1, r0, y0), at(a1, r1, y1), at(a0, r1, y1)];
      b.use(pale ? CREAM : RED, { vary: 0, snow: 1 }).face(q);
      b.use(pale ? '#fbe6c6' : '#c6414a', still).face(q.map(([x, y, z]): Vec3 => [x, y - 0.07, z]).reverse(), 0.9);
    }
    // A scalloped edge, and a bulb at every seam.
    for (let s = 0; s < 3; s++) {
      const [c0, c1] = [a0 + ((a1 - a0) * s) / 3, a0 + ((a1 - a0) * (s + 1)) / 3];
      const f = [at(c0, eave, edge), at(c0, eave + 0.02, edge - 0.2), at((c0 + c1) / 2, eave + 0.03, edge - 0.42), at(c1, eave + 0.02, edge - 0.2), at(c1, eave, edge)];
      b.use(pale ? RED : CREAM, { vary: 0, snow: 0.3 }).face(f).face([...f].reverse(), 0.8);
    }
    b.use(GOLD, still).tube([at(a0, eave + 0.02, edge), at(a1, eave + 0.02, edge)], 0.06, 6);
    bulb(b, ...at(a0, eave + 0.1, edge + 0.06), 0.085, FLASHY[k % 5]);
  }
  b.use(GOLD, still).move(0, 8.05, 0, () => b.lathe([[0.55, 0], [0.6, 0.08], [0.3, 0.2], [0.2, 0.45], [0.3, 0.55], [0, 0.6]], 18));
  b.move(0, 9.35, 0, () => badge(b, 0.95));

  // The beam the columns carry, and what hangs from it.
  b.use('#f1dcb8', still).lathe([[7.75, HIGH - 0.12], [8.12, HIGH - 0.12], [8.12, HIGH + 0.22], [7.75, HIGH + 0.22], [7.75, HIGH - 0.12]], 32);
  COLUMNS.forEach((a, c) => {
    const [p, q] = [at(a, 7.7, HIGH - 0.2), at(a + Math.PI / 4, 7.7, HIGH - 0.2)];
    const path = Array.from({ length: 11 }, (_, k): Vec3 => { const t = k / 10; return [p[0] + (q[0] - p[0]) * t, p[1] - 0.75 * (1 - (2 * t - 1) ** 2), p[2] + (q[2] - p[2]) * t]; });
    b.use('#3a2a3c', still).tube(path, 0.018, 4);
    path.slice(1, -1).forEach((v, k) => bulb(b, v[0], v[1] - 0.08, v[2], 0.085, FLASHY[(k + c) % 5], 3));
  });
  // The chandelier: two hoops of candles over the table.
  b.use('#8a5a12', still).tube([[0, 7.6, 0], [0, 5.55, 0]], 0.03, 6);
  for (const [r, y, n] of [[1.25, 5.05, 10], [0.7, 5.5, 6]] as const) {
    b.use(GOLD, still).tube(Array.from({ length: 25 }, (_, k) => at((k / 24) * Math.PI * 2, r, y)), 0.05, 6);
    ring(n, r, (x, z, _, k) => {
      b.use(CREAM, still).move(x, y, z, () => b.cylinder(0.045, 0.045, 0.2, 7));
      bulb(b, x, y + 0.29, z, 0.075, '#ffd98a');
      if (k % 2 === 0) b.use(GOLD, still).tube([[x, y, z], [x * 0.5, y + 0.45, z * 0.5], [0, 5.75, 0]], 0.02, 4);
    });
  }

  // The sign, over the way in: letters one can read from the beach.
  b.move(0, 5.95, 8.75, () => b.pitch(-0.04, () => {
    for (const s of [-1, 1]) b.use('#8a5a12', still).tube([[s * 2.1, -0.9, -0.1], [s * 1.9, 0.2, -1.55]], 0.06, 6);
    box(b, GOLD, 0, 0, 0, 6.3, 1.9, 0.16, 0.08);
    box(b, PLUM, 0, 0, 0.05, 6.02, 1.62, 0.16, 0.05);
    b.move(0, 0.2, 0.17, () => pixels(b, spell('CASINO'), 0.135, 0.08, '#ffe27a', { glow: 2 }));
    b.move(0, -0.56, 0.16, () => pixels(b, spell("LE BOUTON D'OR"), 0.042, 0.05, '#ff9db8', { glow: 2 }));
    for (let k = 0; k < 16; k++) for (const s of [-1, 1]) bulb(b, -3.0 + k * 0.4, s * 0.89, 0.1, 0.075, FLASHY[(k + (s > 0 ? 0 : 2)) % 5]);
    for (let k = 0; k < 4; k++) for (const s of [-1, 1]) bulb(b, s * 3.08, -0.54 + k * 0.36, 0.1, 0.075, FLASHY[(k + (s > 0 ? 1 : 3)) % 5]);
    for (const s of [-1, 1]) b.move(s * 2.72, 0.2, 0.18, () => badge(b, 0.22));
  }));

  // Behind the machines, a plum screen sewn with buttons.
  const [w0, wide, n] = [Math.PI - 0.78, 1.56, 14];
  for (let k = 0; k < n; k++) {
    const [a0, a1] = [w0 + (wide * k) / n, w0 + (wide * (k + 1)) / n];
    const [am, top] = [(a0 + a1) / 2, 2.85 + 0.35 * Math.sin(((k + 0.5) / n) * Math.PI)];
    b.use(k % 2 ? '#6a2c70' : '#7a3680', still).face([at(a1, 7.55, DECK), at(a0, 7.55, DECK), at(a0, 7.55, top), at(a1, 7.55, top)]);
    b.use(k % 2 ? RED : CREAM, { vary: 0.01, snow: 0 }).face([at(a0, 7.67, DECK), at(a1, 7.67, DECK), at(a1, 7.67, top), at(a0, 7.67, top)]);
    b.use(GOLD, still).tube([at(a0, 7.61, top), at(a1, 7.61, top)], 0.075, 6);
    for (const y of [0.9, 1.6, 2.3]) b.move(...at(am, 7.5, y + (k % 2) * 0.35), () => b.turn(am + Math.PI, () => badge(b, 0.085)));
  }

  // Posts and velvet ropes at the door, and two palms in their pots.
  for (const s of [-1, 1]) {
    const posts = [[1.75, 9.6], [1.75, 8.15], [2.75, 7.35]] as const;
    posts.forEach(([x, z], k) => {
      const y = z > R ? 0.02 : DECK;
      b.use(GOLD, still).move(s * x, y, z, () => b.lathe([[0.19, 0], [0.19, 0.03], [0.05, 0.08], [0.035, 0.85], [0.07, 0.9], [0.07, 0.98], [0, 1.02]], 12));
      if (!k) return;
      const [px, pz] = posts[k - 1];
      const py = pz > R ? 0.02 : DECK;
      b.use('#a81c34', still).tube([0, 0.2, 0.4, 0.6, 0.8, 1].map((t): Vec3 => [s * (px + (x - px) * t), 0.86 + py + (y - py) * t - 0.3 * (1 - (2 * t - 1) ** 2), pz + (z - pz) * t]), 0.05, 7);
    });
    b.move(s * 4.55, DECK, 6.35, () => {
      b.use('#c96a3a', still).lathe([[0.26, 0], [0.4, 0.5], [0.44, 0.52], [0.44, 0.62], [0.36, 0.62], [0, 0.55]], 14);
      b.use('#8a5f3c', { vary: 0.03, snow: 0 }).tube([[0, 0.5, 0], [0.05 * s, 1.1, 0], [0, 1.65, 0.05]], [0.09, 0.075, 0.06], 7);
      for (let k = 0; k < 11; k++) b.use(k % 2 ? '#4f9a48' : '#6ab552', { vary: 0.05, snow: 0, sway: 0.02 }).blade([0, 1.62, 0], [Math.sin(k * 2.4), 0.75 - (k % 3) * 0.3, Math.cos(k * 2.4)], 0.95, 0.24, [0, 1, 0], 1, 0.03, 0.3);
    });
  }
  return b.build(0.5);
};
/** What one bumps into: the floor, its step, the columns, the screen and the roof. */
const casinoBody = (): MeshData => {
  const b = new Builder(1);
  b.lathe([[R + 0.62, -0.5], [R + 0.62, 0.125], [R, 0.125]], 24);
  b.lathe([[R, -0.2], [R, DECK], [0, DECK]], 24);
  for (const a of COLUMNS) b.move(Math.sin(a) * 7.95, 0, Math.cos(a) * 7.95, () => b.box(0.5, HIGH, 0.5, { bevel: 0 }));
  for (let k = 0; k < 6; k++) {
    const [a0, a1] = [Math.PI - 0.78 + k * 0.26, Math.PI - 0.52 + k * 0.26];
    b.face([at(a1, 7.55, 0), at(a0, 7.55, 0), at(a0, 7.55, 3.1), at(a1, 7.55, 3.1)]).face([at(a0, 7.67, 0), at(a1, 7.67, 0), at(a1, 7.67, 3.1), at(a0, 7.67, 3.1)]);
  }
  b.lathe([[9.25, HIGH - 0.05], [7.4, 5.5], [4.9, 6.5], [2.4, 7.15], [0.6, 7.9], [0, 8.2]], 16);
  b.lathe([[0, 8.0], [0.6, 7.8], [2.4, 7.05], [4.9, 6.4], [7.4, 5.4], [9.25, HIGH - 0.1]], 16);
  for (const s of [-1, 1]) b.move(s * 4.55, DECK, 6.35, () => b.box(0.7, 1.4, 0.7, { bevel: 0 }));
  return b.build(0);
};

// ----------------------------------------------------------- the table

/** The wheel sits at x = BOWL, on a top TOP high. `felt` in the game follows the same grid. */
const [BOWL, TOP] = [-1.45, 0.9] as const;
const REDS = new Set([1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36]);
const WHEEL = [0, 32, 15, 19, 4, 21, 2, 25, 17, 34, 6, 27, 13, 36, 11, 30, 8, 23, 10, 5, 24, 16, 33, 1, 20, 14, 31, 9, 22, 18, 29, 7, 28, 12, 35, 3, 26];
/** Outline of the table, round at the wheel, `grow` wider than its felt. */
const outline = (grow: number): Array<readonly [number, number]> => {
  const [x0, x1, z, r] = [-2.3 - grow, 2.12 + grow, 0.78 + grow, 0.4 + grow];
  const arc = (cx: number, cz: number, from: number, rad: number): Array<readonly [number, number]> =>
    Array.from({ length: 6 }, (_, k) => { const a = from + (k / 5) * (Math.PI / 2); return [cx + Math.cos(a) * rad, cz + Math.sin(a) * rad] as const; });
  return [...arc(x1 - r, z - r, 0, r), ...arc(x0 + z, 0, Math.PI / 2, z), ...arc(x0 + z, 0, Math.PI, z).slice(1), ...arc(x1 - r, r - z, Math.PI * 1.5, r)];
};
const plate = (b: Builder, grow: number, y: number, h: number, color: string, stuff = {}): void => {
  b.use(color, { ...still, ...stuff }).move(0, y + h / 2, 0, () => b.pitch(-Math.PI / 2, () => b.slab(outline(grow), h)));
};
const roulette = (): MeshData => {
  const b = new Builder(1102);
  // Fat carved legs, a skirt with golden buttons, a rail to lean on.
  for (const [x, z] of [[1.6, 0.5], [1.6, -0.5], [-0.3, 0.5], [-0.3, -0.5]] as const) b.use(DARK, still).move(x, 0, z, () => b.lathe([[0.16, 0], [0.17, 0.06], [0.08, 0.14], [0.14, 0.34], [0.09, 0.52], [0.15, 0.62]], 12));
  b.use(DARK, still).move(BOWL, 0, 0, () => b.lathe([[0.62, 0], [0.62, 0.08], [0.3, 0.18], [0.24, 0.4], [0.5, 0.62]], 20));
  plate(b, -0.06, 0.55, 0.28, WOOD);
  plate(b, 0.0, 0.56, 0.05, GOLD);
  plate(b, 0.0, 0.78, 0.04, GOLD);
  for (let k = 0; k < 9; k++) for (const s of [-1, 1]) b.move(-0.65 + k * 0.32, 0.69, s * 0.725, () => b.turn(s > 0 ? 0 : Math.PI, () => badge(b, 0.045)));
  plate(b, 0.13, 0.81, 0.09, '#7a2230', { glow: 5 });
  plate(b, 0.0, 0.82, 0.085, FELT);
  // The felt. Columns run away from the wheel, the lowest row is nearest to the players.
  const patch = (x: number, z: number, w: number, d: number, y: number, color: string): void => {
    b.use(color, still).move(x, TOP + y, z, () => b.face([[-w / 2, 0, d / 2], [w / 2, 0, d / 2], [w / 2, 0, -d / 2], [-w / 2, 0, -d / 2]]));
  };
  const cell = (x: number, z: number, w: number, d: number, color: string): void => {
    patch(x, z, w, d, 0.008, '#f7ecd0');
    patch(x, z, w - 0.014, d - 0.014, 0.012, color);
  };
  const mark = (x: number, z: number, text: string, size: number): void => {
    if (!sketching()) b.move(x, TOP + 0.014, z, () => b.pitch(-Math.PI / 2, () => pixels(b, spell(text, DIGITS), size, 0.004, CREAM)));
  };
  const dot = (x: number, z: number, r: number): void => { b.use(CREAM, still).move(x, TOP + 0.014, z, () => b.lathe([[r, 0], [0, 0.002]], 10)); };
  const [BLACK, SCARLET] = ['#26222c', '#c8262f'] as const;
  cell(-0.65, -0.2, 0.18, 0.66, '#2fa36f');
  mark(-0.65, -0.2, '0', 0.026);
  for (let n = 1; n <= 36; n++) {
    const [x, z] = [-0.46 + Math.floor((n - 1) / 3) * 0.2, 0.02 - ((n - 1) % 3) * 0.22];
    cell(x, z, 0.2, 0.22, REDS.has(n) ? SCARLET : BLACK);
    mark(x, z, String(n), 0.021);
  }
  const span = (x: number, z: number, from: number, to: number, gap: number): void => {
    mark(x - gap, z, String(from), 0.021);
    for (const d of [-0.05, 0, 0.05]) dot(x + d, z, 0.011);
    mark(x + gap, z, String(to), 0.021);
  };
  for (let k = 0; k < 3; k++) {
    cell(-0.16 + k * 0.8, 0.245, 0.8, 0.23, FELT);
    span(-0.16 + k * 0.8, 0.245, k * 12 + 1, k * 12 + 12, 0.2);
  }
  // Below: 1 to 18, even, red, black, odd, 19 to 36. Two dots side by side for even, one for odd.
  for (let k = 0; k < 6; k++) {
    const x = -0.36 + k * 0.4;
    cell(x, 0.475, 0.4, 0.23, k === 2 ? SCARLET : k === 3 ? BLACK : FELT);
    if (k === 0) span(x, 0.475, 1, 18, 0.12);
    if (k === 1) { dot(x - 0.05, 0.475, 0.035); dot(x + 0.05, 0.475, 0.035); }
    if (k === 4) dot(x, 0.475, 0.035);
    if (k === 5) span(x, 0.475, 19, 36, 0.12);
  }
  // The croupier's side: stacks of buttons sorted by colour, and the rake.
  for (let k = 0; k < 6; k++) for (let s = 0; s < 2; s++) b.use([RED, '#3f8fd0', '#f5c63c', '#5fae5a', '#8a4fa8', CREAM][k], still).move(0.02 + k * 0.13, TOP, -0.66 + s * 0.09, () => b.cylinder(0.045, 0.045, 0.05 + ((k * 7 + s * 3) % 4) * 0.018, 12));
  b.use('#c98d56', still).tube([[1.05, TOP + 0.03, -0.62], [1.92, TOP + 0.03, -0.62]], 0.014, 6);
  box(b, '#c98d56', 1.0, TOP + 0.035, -0.62, 0.04, 0.05, 0.22, 0.01);
  // The bowl: polished wood, eight golden studs that make the ball jump.
  b.use('#6b3322', { ...still, glow: 5 }).move(BOWL, TOP - 0.02, 0, () => b.lathe([[0.78, 0], [0.8, 0.08], [0.77, 0.15], [0.72, 0.16], [0.7, 0.13], [0.6, 0.075], [0.57, 0.06], [0.57, 0.02], [0, 0.02]], 40));
  b.use(GOLD, still).move(BOWL, TOP - 0.02, 0, () => b.lathe([[0.775, 0.145], [0.76, 0.17], [0.735, 0.168], [0.725, 0.155]], 40));
  ring(8, 0.645, (x, z, a, k) => b.use(GOLD, still).move(BOWL + x, TOP + 0.088, z, () => b.turn(a + (k % 2 ? Math.PI / 2 : 0), () => b.ball(0.012, 0.012, 0.04))));
  return b.build(0.45);
};
const rouletteBody = (): MeshData => {
  const b = new Builder(1);
  b.pitch(-Math.PI / 2, () => b.move(0, 0, 0.45, () => b.slab(outline(0.1), 0.9)));
  b.move(BOWL, TOP - 0.05, 0, () => b.cylinder(0.76, 0.76, 0.16, 12));
  return b.build(0);
};
/** What turns inside the bowl. Pocket 0 is at +z, the next ones follow towards +x; the ball rests 0.4 from the middle. */
const rotor = (): MeshData => {
  const b = new Builder(1103);
  const step = (Math.PI * 2) / 37;
  WHEEL.forEach((n, k) => {
    const [a0, a1] = [(k - 0.5) * step, (k + 0.5) * step];
    const color = n === 0 ? '#2fa36f' : REDS.has(n) ? '#d02832' : '#24202a';
    const slope = (r0: number, y0: number, r1: number, y1: number, light = 1): void => { b.use(color, still).face([at(a0, r1, y1), at(a0, r0, y0), at(a1, r0, y0), at(a1, r1, y1)], light); };
    slope(0.565, 0.082, 0.455, 0.05);
    slope(0.455, 0.05, 0.45, 0.012, 0.8);
    slope(0.45, 0.012, 0.345, 0.012, 0.86);
    b.use(GOLD, still).tube([at(a1, 0.456, 0.054), at(a1, 0.345, 0.05)], 0.0045, 4);
    if (!sketching()) b.turn(k * step, () => b.move(0, 0.0695, 0.51, () => b.pitch(-Math.PI / 2 + 0.28, () => pixels(b, spell(String(n), DIGITS), 0.0098, 0.004, '#fff8e6'))));
  });
  b.use(GOLD, still).lathe([[0.568, 0.078], [0.572, 0.09], [0.56, 0.088]], 48);
  b.lathe([[0.46, 0.052], [0.457, 0.058], [0.45, 0.052]], 48);
  b.use('#7a3a22', { ...still, glow: 5 }).lathe([[0.345, 0.012], [0.345, 0.05], [0.33, 0.056], [0.12, 0.1], [0.1, 0.12]], 36);
  for (let k = 0; k < 8; k++) b.use('#c98d56', still).face([at(k * 0.7854 - 0.05, 0.325, 0.0605), at(k * 0.7854 + 0.05, 0.325, 0.0605), at(k * 0.7854, 0.13, 0.101)]);
  // The turret, and four arms to throw it round.
  b.use(GOLD, { ...still, glow: 5 }).lathe([[0.11, 0.11], [0.08, 0.13], [0.04, 0.18], [0.055, 0.22], [0.03, 0.25], [0.05, 0.28], [0.03, 0.31], [0, 0.32]], 18);
  ring(4, 0.12, (x, z) => { b.tube([[0, 0.2, 0], [x, 0.2, z]], 0.011, 6); b.move(x * 1.05, 0.2, z * 1.05, () => b.ball(0.024, 0.024, 0.024, { detail: 2 })); });
  return b.build(0.3);
};
/** A chip on the felt, tint 1: one colour for each player. */
const chip = (): MeshData => {
  const b = new Builder(1104);
  b.use('#ffffff', { ...still, tint: 1 }).lathe([[0, 0], [0.058, 0], [0.062, 0.006], [0.062, 0.022], [0.058, 0.028], [0.045, 0.028], [0.042, 0.024], [0, 0.024]], 18);
  b.use(CREAM, still);
  ring(6, 0.0585, (x, z, a) => b.move(x, 0.014, z, () => b.turn(a, () => b.box(0.02, 0.026, 0.009, { bevel: 0, middle: true }))));
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.use('#3a2a3c', still).move(x * 0.013, 0.0245, z * 0.013, () => b.lathe([[0.0065, 0], [0, 0.001]], 6));
  return b.build(0);
};

// -------------------------------------------------------- the machines

const THEMES = [
  { body: RED, trim: CREAM, belly: '#8a1f2c' },
  { body: '#3a4fb0', trim: '#5fe0e8', belly: '#232a62' },
  { body: '#1f8f94', trim: GOLD, belly: '#0f4f5c' },
] as const;
/** The reels show at y = 1.32, z = 0.23; the drums and the lever are drawn apart, since they move. */
const slot = (v: number): MeshData => {
  const b = new Builder(1110 + v);
  const t = THEMES[v];
  // The cabinet: a foot, a belly, a sloping desk, the window, a rounded crown.
  box(b, DARK, 0, 0.06, 0, 1.12, 0.12, 0.82, 0.03);
  const side: Array<readonly [number, number]> = [[-0.38, 0.1], [0.36, 0.1], [0.36, 0.78], [0.44, 0.86], [0.44, 0.96], [0.24, 1.06], [0.18, 1.7], [0.1, 1.98], [-0.38, 1.98]];
  const depth = (y: number, h: number, from: readonly number[], w: number, x: number): void => { b.use(t.body, still).move(x, y, 0, () => b.turn(-Math.PI / 2, () => b.slab([[-0.38, 0], [from[0], 0], [from[1], h], [-0.38, h]], w))); };
  // Hollow behind the window, or the drums would be lost in the wood.
  b.use(t.body, still).turn(-Math.PI / 2, () => b.slab([...side.slice(0, 6), [0.235, 1.1], [-0.38, 1.1]], 1.0));
  depth(1.54, 0.44, [0.196, 0.1], 1.0, 0);
  for (const s of [-1, 1]) depth(1.09, 0.46, [0.236, 0.194], 0.08, s * 0.46);
  box(b, '#1d1824', 0, 1.32, -0.3, 0.86, 0.46, 0.16, 0);
  for (const s of [-1, 1]) b.use(t.trim, still).move(s * 0.5, 0, 0, () => b.turn(-Math.PI / 2, () => {
    const line = side.slice(1, -1);
    for (let k = 1; k < line.length; k++) b.tube([[line[k - 1][0], line[k - 1][1], 0], [line[k][0], line[k][1], 0]], 0.03, 6);
  }));
  // Belly glass: the house button on a sunburst.
  b.move(0, 0.44, 0.365, () => {
    box(b, GOLD, 0, 0, 0, 0.82, 0.54, 0.03, 0.02);
    box(b, t.belly, 0, 0, 0.012, 0.74, 0.46, 0.03, 0.01);
    for (let k = 0; k < 12; k++) b.use(k % 2 ? '#ffb43c' : '#ff7a4a', { ...still, glow: 1 }).move(0, 0, 0.0295, () => b.roll((k * Math.PI) / 6, () => b.face([[0.04, 0, 0], [0.215, -0.03, 0], [0.215, 0.03, 0]])));
    b.move(0, 0, 0.05, () => badge(b, 0.12));
  });
  // The desk: three big buttons, a slot for the stake, a cup for the winnings.
  b.move(0, 1.03, 0.36, () => b.pitch(0.46, () => {
    ['#ff5a4a', '#ffd84a', '#8be06a'].forEach((c, k) => {
      b.use('#2c2430', still).move(-0.28 + k * 0.17, -0.012, 0, () => b.cylinder(0.062, 0.062, 0.02, 14));
      b.use(c, { ...still, glow: 2 }).move(-0.28 + k * 0.17, 0.006, 0, () => b.ball(0.05, 0.026, 0.05, { detail: 2 }));
    });
    box(b, GOLD, 0.29, 0.005, 0, 0.2, 0.025, 0.12, 0.008);
    box(b, '#2c2430', 0.29, 0.018, 0, 0.13, 0.012, 0.018, 0);
  }));
  b.use(GOLD, still).move(0, 0.8, 0.44, () => b.lathe([[0.1, 0], [0.24, 0.04], [0.26, 0.09], [0.23, 0.09], [0.1, 0.03], [0, 0.03]], 18));
  for (let k = 0; k < 7; k++) { const r = 0.045 * Math.sqrt(k); b.move(Math.sin(k * 2.4) * r, 0.85 + (k % 2) * 0.015, 0.44 + Math.cos(k * 2.4) * r, () => b.pitch(-1.3 + (k % 3) * 0.2, () => badge(b, 0.05))); }
  // The window: a golden frame, three openings on the drums that turn behind.
  b.move(0, 1.32, 0.23, () => b.pitch(-0.09, () => {
    for (const y of [-0.2, 0.2]) box(b, GOLD, 0, y, 0, 0.94, 0.07, 0.1, 0.02);
    for (const x of [-0.42, -0.14, 0.14, 0.42]) box(b, GOLD, x, 0, 0, Math.abs(x) < 0.2 ? 0.05 : 0.09, 0.42, 0.1, 0.02);
    for (const s of [-1, 1]) b.use('#ff4a3a', { ...still, glow: 2 }).move(s * 0.425, 0, 0.06, () => b.roll(s > 0 ? Math.PI : 0, () => b.slab([[-0.03, 0.035], [0.03, 0], [-0.03, -0.035]], 0.02)));
  }));
  // The pot, in lights, above.
  b.move(0, 1.77, 0.165, () => b.pitch(-0.2, () => {
    box(b, '#2a1030', 0, 0, 0, 0.8, 0.2, 0.03, 0.01);
    for (let k = 0; k < 10; k++) for (const s of [-1, 1]) bulb(b, -0.36 + k * 0.08, s * 0.115, 0.01, 0.018, FLASHY[(k + (s > 0 ? 0 : 2)) % 5]);
    b.move(0, 0, 0.02, () => badge(b, 0.07));
    for (const s of [-1, 1]) for (let k = 0; k < 3; k++) b.move(s * (0.14 + k * 0.09), 0, 0.02, () => badge(b, 0.035));
  }));
  // Where the lever turns.
  b.use(GOLD, still).move(0.5, 1.12, 0.02, () => b.roll(-Math.PI / 2, () => b.lathe([[0.09, 0], [0.09, 0.05], [0.05, 0.08], [0, 0.08]], 14)));
  // On top, what the machine is about.
  b.move(0, 1.98, -0.12, () => [henHouse, robotHead, littleBoat][v](b));
  return b.build(0.5);
};
/** A gable, and its hen brooding a golden button. */
const henHouse = (b: Builder): void => {
  b.use(CREAM, still).slab([[-0.5, 0], [0.5, 0], [0.5, 0.12], [0, 0.46], [-0.5, 0.12]], 0.36);
  for (const s of [-1, 1]) b.use('#b5202f', still).move(s * 0.27, 0.31, 0, () => b.roll(-s * 0.6, () => b.box(0.66, 0.05, 0.46, { bevel: 0.015, middle: true })));
  b.use('#e0b05a', { vary: 0.06, snow: 0 }).move(0, 0.03, 0.2, () => b.ball(0.24, 0.05, 0.12, { rough: 0.12 }));
  b.move(0.17, 0.09, 0.27, () => badge(b, 0.05));
  b.move(-0.02, 0.13, 0.2, () => {
    b.use('#fffaf0', still).ball(0.13, 0.11, 0.12, { detail: 2 });
    b.move(0, 0.13, 0.04, () => b.ball(0.07, 0.075, 0.07, { detail: 2 }));
    b.use('#e4302a', still);
    for (const [y, z] of [[0.21, 0.0], [0.225, 0.045], [0.205, 0.085]] as const) b.move(0, y, z, () => b.ball(0.02, 0.028, 0.024));
    b.use('#ffb43c', still).move(0, 0.125, 0.105, () => b.pitch(Math.PI / 2, () => b.cylinder(0.022, 0, 0.05, 6)));
    b.use('#2c1d18', still);
    for (const s of [-1, 1]) b.move(s * 0.035, 0.15, 0.1, () => b.ball(0.012));
  });
};
/** The robot of tomorrow, as imagined yesterday. */
const robotHead = (b: Builder): void => {
  box(b, '#cfd8e0', 0, 0.24, 0, 0.52, 0.4, 0.34, 0.05);
  box(b, '#1d2436', 0, 0.27, 0.165, 0.42, 0.2, 0.03, 0.02);
  for (const s of [-1, 1]) {
    b.use('#5fe0e8', { ...still, glow: 2 }).move(s * 0.1, 0.28, 0.185, () => b.ball(0.05, 0.05, 0.014, { detail: 2 }));
    b.use('#ff8a3c', still).move(s * 0.26, 0.24, 0, () => b.roll((-s * Math.PI) / 2, () => b.cylinder(0.08, 0.06, 0.07, 10)));
  }
  for (let k = 0; k < 5; k++) box(b, '#3a4fb0', -0.12 + k * 0.06, 0.1, 0.175, 0.035, 0.05, 0.02, 0);
  b.use('#8b939b', still).tube([[0, 0.44, 0], [0, 0.6, 0]], 0.014, 5);
  bulb(b, 0, 0.64, 0, 0.05, '#ff5a4a');
};
/** Its portrait, for the reels. */
export const robotFace = (): MeshData => {
  const b = new Builder(1124);
  robotHead(b);
  return b.build(0.3);
};
/** Two waves, and the little boat that rides them. */
const littleBoat = (b: Builder): void => {
  for (const [y, z, c] of [[0.0, -0.06, '#2f9fd0'], [-0.03, 0.06, '#5fc4e8']] as const) b.use(c, still).move(0, y, z, () => b.slab([[-0.52, 0], [0.52, 0], ...Array.from({ length: 13 }, (_, k): readonly [number, number] => [0.52 - (k / 12) * 1.04, 0.14 + 0.05 * Math.sin(k * 1.55 + z * 20)])], 0.1));
  b.move(0.02, 0.2, 0, () => b.roll(0.12, () => {
    b.use('#e4572e', still).slab([[-0.22, 0.12], [-0.15, 0], [0.14, 0], [0.25, 0.14]], 0.16);
    b.use(CREAM, still).slab([[-0.23, 0.15], [-0.22, 0.12], [0.25, 0.14], [0.26, 0.17]], 0.18);
    b.use('#8a5f3c', still).tube([[0.02, 0.1, 0], [0.02, 0.52, 0]], 0.014, 5);
    b.use('#fffaf0', still).slab([[0.03, 0.19], [0.2, 0.2], [0.03, 0.5]], 0.008);
    b.use(GOLD, still).slab([[0.01, 0.46], [-0.15, 0.2], [0.01, 0.19]], 0.008);
  }));
};
const slotBody = (): MeshData => {
  const b = new Builder(1);
  b.box(1.12, 0.96, 0.84, { bevel: 0 });
  b.move(0, 0.96, -0.1, () => b.box(1.04, 1.3, 0.56, { bevel: 0 }));
  return b.build(0);
};
/** A drum behind the window, turning about x; its eight pictures are only blots of colour with a shape. */
const reel = (): MeshData => {
  const b = new Builder(1114);
  b.roll(Math.PI / 2, () => b.use('#fff8e8', still).move(0, -0.115, 0, () => b.lathe([[0, 0], [0.19, 0], [0.19, 0.23], [0, 0.23]], 24)));
  const marks: Array<() => void> = [
    () => badge(b, 0.052),
    () => { b.use('#e4302a', still).ball(0.05, 0.045, 0.02, { detail: 2 }); b.use('#4f9a48', still).move(0, 0.045, 0, () => b.box(0.05, 0.014, 0.014, { bevel: 0, middle: true })); },
    () => { b.use('#3f8fd0', still).ball(0.06, 0.032, 0.018, { detail: 2 }); b.move(0.065, 0, 0, () => b.slab([[-0.02, 0], [0.025, -0.035], [0.025, 0.035]], 0.014)); },
    () => { b.use('#3b3350', still).slab([[-0.035, -0.03], [0.035, -0.03], [0.04, 0.05], [-0.04, 0.05]], 0.02); b.move(0, -0.035, 0, () => b.box(0.12, 0.016, 0.02, { bevel: 0, middle: true })); },
  ];
  for (let k = 0; k < 8; k++) b.pitch((k * Math.PI) / 4, () => b.move(0, 0, 0.192, marks[k % 4]));
  return b.build(0);
};
/** Turns about x at the origin. */
const lever = (): MeshData => {
  const b = new Builder(1115);
  b.use('#cfd8e0', { ...still, glow: 5 }).tube([[0, 0, 0], [0.05, 0.03, 0], [0.06, 0.12, 0], [0.06, 0.46, 0]], 0.022, 8);
  b.use('#e4302a', { ...still, glow: 5 }).move(0.06, 0.52, 0, () => b.ball(0.075, 0.075, 0.075, { detail: 3 }));
  return b.build(0);
};

// ---------------------------------------------- the prizes, the till

/** Five steps of a glass case; what is on them is drawn apart, at x = (k − 2) × 0.62 and y = 1.02. */
const vitrine = (): MeshData => {
  const b = new Builder(1120);
  box(b, DARK, 0, 0.06, 0, 3.5, 0.12, 0.92, 0.03);
  box(b, '#7a3680', 0, 0.5, 0, 3.4, 0.8, 0.82, 0.03);
  for (let k = 0; k < 5; k++) {
    const x = (k - 2) * 0.62;
    box(b, GOLD, x, 0.5, 0.415, 0.5, 0.56, 0.02, 0.01);
    box(b, ['#8b939b', '#4f9a48', '#3f8fd0', '#8a4fa8', '#e8a020'][k], x, 0.5, 0.423, 0.42, 0.48, 0.02, 0.01);
    b.move(x, 0.5, 0.445, () => badge(b, 0.11));
    b.use(CREAM, still).move(x, 0.95, 0.02, () => b.lathe([[0.25, 0], [0.24, 0.05], [0.18, 0.065], [0, 0.065]], 20));
    bulb(b, x, 2.12, 0.3, 0.05, '#ffe9a8');
  }
  box(b, GOLD, 0, 0.93, 0, 3.5, 0.06, 0.92, 0.02);
  box(b, '#5c2a64', 0, 1.6, -0.41, 3.4, 1.3, 0.06, 0.02);
  for (let k = 0; k < 8; k++) for (let j = 0; j < 3; j++) b.move(-1.5 + k * 0.42 + (j % 2) * 0.2, 1.2 + j * 0.36, -0.375, () => badge(b, 0.03));
  for (const x of [-1.7, 1.7]) for (const z of [-0.4, 0.4]) b.use(GOLD, still).move(x, 0.95, z, () => b.cylinder(0.035, 0.035, 1.3, 8));
  for (const z of [-0.4, 0.4]) box(b, GOLD, 0, 0.98, z, 3.4, 0.03, 0.03, 0);
  box(b, RED, 0, 2.27, 0, 3.6, 0.1, 1.0, 0.03);
  for (let k = 0; k < 12; k++) {
    const x = -1.8 + k * 0.3;
    const f: Vec3[] = [[x, 2.24, 0.5], [x, 2.12, 0.51], [x + 0.15, 2.04, 0.515], [x + 0.3, 2.12, 0.51], [x + 0.3, 2.24, 0.5]];
    b.use(k % 2 ? CREAM : RED, still).face(f).face([...f].reverse(), 0.8);
  }
  b.move(0, 2.62, 0.1, () => {
    box(b, GOLD, 0, 0, 0, 1.5, 0.6, 0.1, 0.05);
    box(b, PLUM, 0, 0, 0.03, 1.36, 0.48, 0.1, 0.03);
    b.move(0, 0, 0.1, () => pixels(b, spell('LOTS'), 0.048, 0.04, '#ffe27a', { glow: 2 }));
    for (let k = 0; k < 7; k++) for (const s of [-1, 1]) bulb(b, -0.69 + k * 0.23, s * 0.3, 0.05, 0.035, FLASHY[(k + (s > 0 ? 0 : 2)) % 5]);
  });
  return b.build(0.45);
};
const vitrineBody = (): MeshData => {
  const b = new Builder(1);
  b.box(3.5, 0.98, 0.92, { bevel: 0 });
  b.move(0, 0.98, -0.41, () => b.box(3.4, 1.3, 0.08, { bevel: 0 }));
  b.move(0, 2.22, 0, () => b.box(3.6, 0.1, 1.0, { bevel: 0 }));
  return b.build(0);
};
/** The till: a counter, its brass register, jars of buttons and a bell nobody answers. */
const casinoBar = (): MeshData => {
  const b = new Builder(1121);
  box(b, DARK, 0, 0.06, 0, 3.1, 0.12, 0.86, 0.03);
  box(b, WOOD, 0, 0.52, 0, 3.0, 0.84, 0.76, 0.03);
  for (let k = 0; k < 7; k++) { box(b, '#7a4228', -1.26 + k * 0.42, 0.52, 0.385, 0.34, 0.66, 0.02, 0.01); b.move(-1.26 + k * 0.42, 0.56, 0.4, () => badge(b, 0.07)); }
  box(b, '#7a2230', 0, 0.98, 0.02, 3.2, 0.08, 0.95, 0.03, { glow: 5 });
  b.use(GOLD, still).tube([[-1.5, 0.22, 0.5], [1.5, 0.22, 0.5]], 0.035, 8);
  b.move(-0.75, 1.02, -0.05, () => {
    box(b, '#c9902c', 0, 0.16, 0, 0.6, 0.32, 0.46, 0.03);
    b.use('#e0aa3c', still).move(0, 0.32, 0, () => b.turn(-Math.PI / 2, () => b.slab([[-0.22, 0], [0.2, 0], [0.06, 0.26], [-0.2, 0.26]], 0.56)));
    for (let k = 0; k < 4; k++) for (let j = 0; j < 3; j++) b.use(j === 1 ? CREAM : '#2c2430', still).move(-0.18 + k * 0.12, 0.38 + j * 0.06, 0.17 - j * 0.033, () => b.pitch(1.0, () => b.cylinder(0.03, 0.03, 0.025, 10)));
    box(b, GOLD, 0, 0.66, -0.08, 0.5, 0.18, 0.08, 0.03);
    b.move(0, 0.66, -0.035, () => pixels(b, spell('000', DIGITS), 0.024, 0.02, '#7a1420'));
    box(b, '#8a5a12', 0, 0.09, 0.24, 0.5, 0.1, 0.02, 0.01);
    b.use(GOLD, still).move(0, 0.09, 0.26, () => b.ball(0.025));
    b.use('#cfd8e0', still).tube([[0.31, 0.3, 0], [0.42, 0.3, 0], [0.42, 0.46, 0.1]], 0.016, 6);
    b.use('#e4302a', still).move(0.42, 0.48, 0.11, () => b.ball(0.035));
  });
  ([[0.1, 0.2], [0.5, 0.26], [0.95, 0.17]] as const).forEach(([x, r], j) => b.move(x, 1.02, -0.06, () => {
    b.use(['#bfe4ea', '#d6f0dc', '#f2dcea'][j], { ...still, glow: 5 }).lathe([[0, 0], [r * 0.9, 0], [r, 0.04], [r, 0.12], [r * 0.99, 0.13]], 16);
    b.use(GOLD, { vary: 0.08, snow: 0 }).move(0, 0.1, 0, () => b.ball(r * 0.93, r * 0.7, r * 0.93, { detail: 2, rough: 0.05 }));
    for (let k = 0; k < 12; k++) { const a = k * 2.4; b.move(Math.sin(a) * r * 0.72, 0.1 + r * (0.66 - 0.025 * k), Math.cos(a) * r * 0.72, () => b.turn(a, () => b.pitch(-0.9, () => badge(b, 0.045)))); }
  }));
  b.use('#cfd8e0', { ...still, glow: 5 }).move(1.35, 1.02, 0.18, () => b.lathe([[0.1, 0], [0.1, 0.015], [0.085, 0.05], [0.03, 0.08], [0.012, 0.085], [0.012, 0.105], [0, 0.11]], 14));
  for (const x of [-1.35, 1.35]) {
    b.use(GOLD, still).move(x, 1.02, -0.3, () => b.lathe([[0.1, 0], [0.1, 0.02], [0.02, 0.06], [0.018, 0.5]], 12));
    b.use('#ffcf7a', { ...still, glow: 3 }).move(x, 1.5, -0.3, () => b.lathe([[0.2, 0], [0.11, 0.2], [0, 0.2]], 14));
  }
  return b.build(0.45);
};
const barBody = (): MeshData => { const b = new Builder(1); b.box(3.2, 1.02, 0.95, { bevel: 0 }); b.move(-0.75, 1.02, -0.05, () => b.box(0.6, 0.72, 0.46, { bevel: 0 })); return b.build(0); };

const GREEN_PAINT = '#1f8a4c';
/** A decree on two posts: closed, on account of being shocked. Somebody has been round with a pot of green paint since. */
const casinoNotice = (): MeshData => {
  const b = new Builder(1122);
  for (const s of [-1, 1]) b.use('#8a6446', { vary: 0.04, snow: 0.2 }).move(s * 0.52, -0.1, 0, () => b.box(0.09, 1.75, 0.09, { bevel: 0.015 }));
  box(b, '#c9a06a', 0, 1.2, 0.05, 1.3, 0.92, 0.05, 0.02);
  b.move(0.02, 1.2, 0.085, () => b.roll(0.03, () => {
    box(b, '#fbf3df', 0, 0, 0, 1.04, 0.74, 0.012, 0);
    b.move(0, 0.2, 0.01, () => pixels(b, spell('FERME'), 0.026, 0.006, '#c8808a'));
    b.use('#c8808a', still).move(0.33, 0.325, 0.01, () => b.roll(0.5, () => b.box(0.07, 0.026, 0.006, { bevel: 0 })));
    for (let k = 0; k < 2; k++) box(b, '#a99aa4', 0, 0.065 - k * 0.05, 0.008, 0.8, 0.016, 0.006, 0);
    b.use('#4f5fb0', still).tube([[0.2, -0.31, 0.012], [0.26, -0.27, 0.012], [0.31, -0.33, 0.012], [0.37, -0.28, 0.012], [0.45, -0.32, 0.012]], 0.006, 4);
    // Two strokes of the brush, and the good news.
    b.use(GREEN_PAINT, still).tube([[-0.46, 0.12, 0.024], [-0.1, 0.2, 0.026], [0.46, 0.29, 0.024]], 0.02, 6);
    b.tube([[-0.45, 0.28, 0.024], [0.05, 0.2, 0.026], [0.45, 0.11, 0.024]], 0.02, 6);
    b.move(-0.02, -0.145, 0.014, () => b.roll(0.05, () => pixels(b, spell('OUVERT'), 0.026, 0.012, GREEN_PAINT)));
    for (const [x, y, l] of [[-0.31, -0.26, 0.07], [0.12, -0.24, 0.1]] as const) b.use(GREEN_PAINT, still).tube([[x, y + 0.05, 0.014], [x, y - l + 0.05, 0.016]], 0.009, 5);
  }));
  b.use('#c0c6cc', still);
  for (const [x, y] of [[-0.47, 1.52], [0.5, 1.55], [-0.46, 0.88], [0.5, 0.86]] as const) b.move(x, y, 0.1, () => b.ball(0.022, 0.022, 0.012));
  // The brush, left in its pot.
  b.use('#b9bec6', still).move(0.42, 0, 0.34, () => b.lathe([[0, 0], [0.12, 0], [0.13, 0.2], [0.115, 0.2], [0, 0.16]], 12));
  b.use(GREEN_PAINT, still).move(0.42, 0.165, 0.34, () => b.lathe([[0.112, 0], [0, 0.002]], 12));
  b.use('#c98d56', still).tube([[0.42, 0.12, 0.34], [0.56, 0.42, 0.3]], 0.018, 6);
  return b.build(0.4);
};
/** A poster on a panel, one corner coming off: there is a switch behind it. */
const casinoPoster = (): MeshData => {
  const b = new Builder(1123);
  for (const s of [-1, 1]) b.use('#8a6446', { vary: 0.04, snow: 0.2 }).move(s * 0.62, -0.1, -0.06, () => b.box(0.1, 2.5, 0.1, { bevel: 0.015 }));
  box(b, '#7a8a94', 0, 1.42, 0, 1.4, 1.9, 0.06, 0.02);
  // The switch, that nobody was meant to see.
  b.use('#3a2a3c', still).move(0.5, 0.7, 0.03, () => b.pitch(Math.PI / 2, () => b.cylinder(0.085, 0.085, 0.025, 14)));
  bulb(b, 0.5, 0.7, 0.07, 0.05, '#ff4a3a');
  const [w, h, z] = [0.6, 0.85, 0.045];
  b.use('#ffcf4a', still).face([[-w, 1.42 - h, z], [w * 0.42, 1.42 - h, z], [w, 1.42 - h * 0.42, z], [w, 1.42 + h, z], [-w, 1.42 + h, z]]);
  const curl: Vec3[] = [[w * 0.42, 1.42 - h, z + 0.002], [w, 1.42 - h * 0.42, z + 0.002], [w * 0.62, 1.42 - h * 0.5, z + 0.16]];
  b.use('#fff8e6', still).face(curl).face([...curl].reverse(), 0.8);
  box(b, '#c3263a', 0, 2.08, z, 1.1, 0.24, 0.012, 0);
  b.move(0, 2.08, z + 0.01, () => pixels(b, spell('CASINO'), 0.026, 0.008, '#fff3dd'));
  // A rocket, a moon, and three stars that look like buttons.
  b.use('#3a2a62', still).move(0, 1.5, z + 0.004, () => b.pitch(Math.PI / 2, () => b.lathe([[0.44, 0], [0, 0.002]], 28)));
  b.move(-0.02, 1.48, z + 0.012, () => b.roll(-0.5, () => {
    b.use(CREAM, still).slab([[-0.09, -0.24], [0.09, -0.24], [0.11, 0.05], [0, 0.32], [-0.11, 0.05]], 0.012);
    b.use(RED, still).slab([[-0.09, -0.24], [-0.1, -0.05], [-0.19, -0.3]], 0.012).slab([[0.09, -0.24], [0.19, -0.3], [0.1, -0.05]], 0.012);
    b.use('#ff9a3c', still).slab([[-0.06, -0.25], [0, -0.42], [0.06, -0.25]], 0.012);
    b.use('#5fc4e8', still).move(0, 0.04, 0.008, () => b.pitch(Math.PI / 2, () => b.lathe([[0.045, 0], [0, 0.002]], 14)));
  }));
  for (const [x, y] of [[-0.42, 1.86], [0.44, 1.8], [-0.4, 1.0]] as const) b.move(x, y, z + 0.012, () => badge(b, 0.055));
  return b.build(0.4);
};

export const CASINO: Record<string, () => MeshData> = {
  casino, roulette, rotor, chip, slot0: () => slot(0), slot1: () => slot(1), slot2: () => slot(2), reel, lever, vitrine, casinoBar, casinoNotice, casinoPoster,
};
/** What one bumps into, where even the sketch would be too much. */
export const BODIES: Record<string, () => MeshData> = { casino: casinoBody, roulette: rouletteBody, slot0: slotBody, slot1: slotBody, slot2: slotBody, vitrine: vitrineBody, casinoBar: barBody };
