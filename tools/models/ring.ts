import { readFileSync } from 'node:fs';
import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { STONE } from './lib/assets/homes.ts';

/** The great ring: what holds it, what locks, what bursts out of it, and the room at the far end of its second address. */

const still = { vary: 0, snow: 0 } as const;
const TAU = Math.PI * 2;
/** Turns a lathe so that it goes around the z axis, as the ring does. */
const upright = (b: Builder, draw: () => void): void => { b.pitch(Math.PI / 2, draw); };

/** The fixed rim, 4 m across inside, its middle at y = 2.15. The jaws, the track and the iris come apart. */
const ringGate = (): MeshData => {
  const b = new Builder(922);
  b.move(0, 2.15, 0, () => {
    upright(b, () => {
      b.use('#737c86', { vary: 0.03, snow: 0.5 }).lathe([[2.35, -0.27], [2.4, -0.31], [2.6, -0.31], [2.68, -0.23], [2.68, 0.23], [2.6, 0.31], [2.4, 0.31], [2.35, 0.27], [2.35, -0.27]], 72);
      // A raised hoop on either face, and one around the back of it all.
      for (const s of [-1, 1]) b.use('#8d97a2', { vary: 0.02, snow: 0.5 }).lathe([[2.44, s * 0.31], [2.46, s * 0.345], [2.52, s * 0.345], [2.54, s * 0.31]], 72);
      b.use('#59626c', { vary: 0.02, snow: 0.6 }).lathe([[2.68, -0.09], [2.73, -0.06], [2.73, 0.06], [2.68, 0.09]], 72);
    });
    for (let k = 0; k < 36; k++) b.roll(((k + 0.5) / 36) * TAU, () => {
      b.use(k % 2 ? '#5d6670' : '#666f79', { vary: 0.03, snow: 0.4 });
      for (const half of [0, Math.PI]) b.turn(half, () => b.move(0, 2.585, 0.3, () => b.box(0.2, 0.1, 0.05, { bevel: 0.012, middle: true })));
      b.move(0, 2.7, 0, () => b.box(0.07, 0.07, 0.44, { bevel: 0.015, middle: true }));
    });
    // The cheeks each jaw slides between.
    for (let k = 0; k < 9; k++) b.roll((k / 9) * TAU, () => {
      b.use('#454d56', { vary: 0.03, snow: 0.4 });
      for (const s of [-1, 1]) b.move(s * 0.3, 2.62, 0, () => b.roll(s * 0.2, () => b.box(0.11, 0.42, 0.78, { bevel: 0.03, middle: true })));
      b.use('#525b65', { vary: 0.03, snow: 0.6 }).move(0, 2.79, 0, () => b.box(0.5, 0.09, 0.66, { bevel: 0.03, middle: true }));
    });
  });
  for (let k = 0; k < 3; k++) b.use(k % 2 ? '#8d9298' : STONE, { vary: 0.03 }).move(0, 0.02 + (2 - k) * -0.02, 0, () => b.box(3.6 - k * 0.1, 0.36 - k * 0.12, 1.7 + k * 0.5, { bevel: 0.05, middle: true }));
  return b.build(0.4);
};
/** One jaw, at the top of a ring centred on the origin: it opens outwards and slams back. Its glass is dull until lit. */
const ringJaw = (): MeshData => {
  const b = new Builder(940);
  for (const half of [0, Math.PI]) b.turn(half, () => {
    b.use('#8a94a0', { vary: 0.03, snow: 0 }).move(0, 2.5, 0.3, () => b.slab([[-0.24, 0.2], [0.24, 0.2], [0.09, -0.24], [-0.09, -0.24]], 0.12));
    b.use('#5b2a20', still).move(0, 2.53, 0.415, () => b.slab([[-0.15, 0.12], [0.15, 0.12], [0.03, -0.17], [-0.03, -0.17]], 0.03));
    b.use('#b4bec9', still);
    for (const s of [-1, 1]) b.move(s * 0.14, 2.49, 0.43, () => b.roll(s * -0.34, () => b.box(0.045, 0.42, 0.05, { bevel: 0.012, middle: true })));
    b.move(0, 2.7, 0.41, () => b.box(0.36, 0.05, 0.07, { bevel: 0.015, middle: true }));
  });
  b.use('#6b747f', still).move(0, 2.62, 0, () => b.box(0.34, 0.18, 0.6, { bevel: 0.03, middle: true }));
  return b.build(0.2);
};
/** Its light, over the dull glass. */
const ringLight = (): MeshData => {
  const b = new Builder(984);
  for (const half of [0, Math.PI]) b.turn(half, () => b.use('#e8480c', { glow: 2, ...still }).move(0, 2.53, 0.43, () => b.slab([[-0.14, 0.11], [0.14, 0.11], [0.025, -0.16], [-0.025, -0.16]], 0.035)));
  return b.build(0);
};
/** One of the twenty blades of the iris: hinged on the rim, it reaches the middle at y = -2. Tilted, so that each lies on the next. */
const irisBlade = (): MeshData => {
  const b = new Builder(985);
  // Curved like a claw: once shut, the twenty of them draw a whirlpool.
  const free: [number, number][] = [[0.4, 0.08], [0.43, -0.4], [0.4, -0.85], [0.3, -1.3], [0.16, -1.7], [0.0, -2.03]];
  const back: [number, number][] = [[-0.09, -1.98], [-0.16, -1.7], [-0.24, -1.3], [-0.33, -0.85], [-0.4, -0.4], [-0.42, 0.08]];
  b.turn(-0.075, () => {
    b.use('#6f7c8b', { vary: 0.05, snow: 0 }).slab([...free, ...back], 0.022);
    // A worn bright edge, in convex lengths, a groove along it, two rivets by the hinge.
    const strip = (from: number, wide: number, z: number, thick: number): void => {
      for (let k = 0; k + 1 < free.length; k++) {
        const [[x, y], [u, v]] = [free[k]!, free[k + 1]!];
        const narrow = (f: number): number => 1 - 0.6 * (f / (free.length - 1));
        b.move(0, 0, z, () => b.slab([[x - from * narrow(k), y], [u - from * narrow(k + 1), v], [u - (from + wide) * narrow(k + 1), v], [x - (from + wide) * narrow(k), y]], thick));
      }
    };
    b.use('#dfe7ee', still);
    strip(0, 0.045, 0.012, 0.02);
    b.use('#4d5865', still);
    strip(0.2, 0.05, 0.012, 0.014);
    for (const x of [-0.2, 0.3]) b.move(x, -0.06, 0.02, () => b.ball(0.035, 0.035, 0.02));
  });
  return b.build(0);
};
/** A film of light inside the ring. */
const ringPool = (): MeshData => {
  const b = new Builder(923);
  for (const s of [1, -1]) b.pitch((s * Math.PI) / 2, () => b.use('#5cc8ff', { glow: 4, ...still }).lathe([[2.34, 0], [0, 0.01]], 64));
  return b.build(0);
};
/** What bursts out when it opens, one metre long: the shader stirs it. Its foot is on the film, at z = 0.1. */
const ringSurge = (): MeshData => {
  const b = new Builder(941);
  const rows = 30;
  const line: [number, number][] = [];
  for (let k = 0; k <= rows; k++) {
    const f = k / rows;
    // A neck, then a swollen head that closes on itself.
    const r = (1.95 - 0.75 * Math.sin(Math.min(1, f / 0.55) * Math.PI * 0.5) + 0.62 * Math.exp(-(((f - 0.72) / 0.17) ** 2))) * Math.sqrt(Math.max(0, 1 - Math.max(0, (f - 0.7) / 0.3) ** 2.2));
    line.push([Math.max(0, r), 0.1 + f * 0.9]);
  }
  upright(b, () => b.use('#5cc8ff', { glow: 4, ...still }).lathe(line, 56));
  return b.build(0);
};
/** Somebody met the iris from behind, arms wide open. On the plane z = 0, 1.5 m tall. */
const ringDent = (): MeshData => {
  const b = new Builder(942);
  b.use('#aeb8c3', still);
  const lump = (x: number, y: number, w: number, h: number, roll = 0): void => { b.move(x, y, 0, () => b.roll(roll, () => b.ball(w, h, 0.09, { detail: 2 }))); };
  lump(0, 0.46, 0.25, 0.27);
  lump(0, -0.02, 0.24, 0.34);
  for (const s of [-1, 1]) {
    lump(s * 0.38, 0.24, 0.24, 0.085, s * 0.75);
    lump(s * 0.6, 0.47, 0.1, 0.1);
    lump(s * 0.21, -0.46, 0.1, 0.27, s * 0.36);
    lump(s * 0.34, -0.72, 0.13, 0.08, s * 0.2);
  }
  return b.build(0);
};
/** Frost on somebody's shoulders, seen from the middle of the chest: two drifts, a collar of ice, a few icicles. */
const frost = (): MeshData => {
  const b = new Builder(943);
  for (const s of [-1, 1]) {
    b.use('#f2f9ff', still).move(s * 0.13, 0.15, 0, () => b.roll(s * -0.3, () => b.ball(0.085, 0.04, 0.085, { rough: 0.012 })));
    b.use('#c4e8ff', still);
    for (const [x, z, h] of [[0.17, 0.05, 0.07], [0.19, -0.02, 0.1], [0.16, -0.07, 0.06]] as const) b.move(s * x, 0.13, z, () => b.pitch(Math.PI, () => b.lathe([[0.016, 0], [0.01, h * 0.5], [0, h]], 6)));
  }
  b.use('#f2f9ff', still).move(0, 0.17, -0.07, () => b.ball(0.1, 0.03, 0.05, { rough: 0.01 }));
  return b.build(0);
};

/** Letters cut with a chisel, in a box 1.2 wide and 2 tall around the origin. */
const CUTS: Record<string, string> = {
  A: '-.6,-1 0,1 .6,-1;-.35,-.25 .35,-.25', B: '.2,.05 -.55,.05 -.55,1 .25,1 .5,.75 .5,.3 .2,.05 .55,-.25 .55,-.7 .25,-1 -.55,-1 -.55,.05',
  C: '.55,.65 .2,1 -.2,1 -.55,.55 -.55,-.55 -.2,-1 .2,-1 .55,-.65', D: '-.55,-1 -.55,1 .15,1 .55,.5 .55,-.5 .15,-1 -.55,-1',
  E: '.5,1 -.5,1 -.5,-1 .5,-1;-.5,.05 .3,.05', F: '.5,1 -.5,1 -.5,-1;-.5,.05 .3,.05',
  G: '.55,.65 .2,1 -.2,1 -.55,.55 -.55,-.55 -.2,-1 .2,-1 .55,-.6 .55,-.05 .1,-.05', H: '-.55,1 -.55,-1;.55,1 .55,-1;-.55,0 .55,0',
  I: '0,1 0,-1;-.25,1 .25,1;-.25,-1 .25,-1', J: '-.1,1 .45,1 .45,-.6 .15,-1 -.2,-1 -.5,-.6', K: '-.5,1 -.5,-1;.5,1 -.5,-.1;-.15,.2 .55,-1',
  L: '-.45,1 -.45,-1 .5,-1', M: '-.65,-1 -.6,1 0,0 .6,1 .65,-1', N: '-.55,-1 -.55,1 .55,-1 .55,1',
  O: '.2,1 -.2,1 -.6,.5 -.6,-.5 -.2,-1 .2,-1 .6,-.5 .6,.5 .2,1', P: '-.5,-1 -.5,1 .2,1 .5,.7 .5,.25 .2,-.05 -.5,-.05',
  Q: '.2,1 -.2,1 -.6,.5 -.6,-.5 -.2,-1 .2,-1 .6,-.5 .6,.5 .2,1;.1,-.45 .6,-1.1', R: '-.5,-1 -.5,1 .2,1 .5,.7 .5,.25 .2,-.05 -.5,-.05;0,-.05 .55,-1',
  S: '.5,.65 .15,1 -.2,1 -.5,.65 -.5,.3 .5,-.3 .5,-.65 .15,-1 -.2,-1 -.5,-.65', T: '-.6,1 .6,1;0,1 0,-1', U: '-.55,1 -.55,-.55 -.2,-1 .2,-1 .55,-.55 .55,1',
  V: '-.6,1 0,-1 .6,1', X: '-.55,1 .55,-1;.55,1 -.55,-1', Y: '-.6,1 0,0 .6,1;0,0 0,-1', Z: '-.55,1 .55,1 -.55,-1 .55,-1',
};
const cut = (b: Builder, letter: string, x: number, y: number, size: number): void => {
  for (const line of CUTS[letter].split(';').map((l) => l.split(' ').map((p) => p.split(',').map(Number)))) for (let k = 0; k + 1 < line.length; k++) {
    const [[x0, y0], [x1, y1]] = [line[k], line[k + 1]];
    b.move(x + ((x0 + x1) / 2) * size, y + ((y0 + y1) / 2) * size, 0, () => b.roll(Math.atan2(y1 - y0, x1 - x0), () => b.box(Math.hypot(x1 - x0, y1 - y0) * size + size * 0.2, size * 0.24, 0.02, { bevel: 0.004, middle: true })));
  }
};
/** The grid the postman knocks by. The game reads the same file. */
const GRID = readFileSync(new URL('../../crates/world/assets/grille.txt', import.meta.url), 'utf8').trim().split(/\s+/);
/** The slab that can count: rows in red, columns in blue, and one letter as an example, for whoever wonders which comes first. */
const rapStone = (): MeshData => {
  const b = new Builder(944);
  b.use('#8278a0', { vary: 0.05, snow: 0 }).move(0, -0.2, 0, () => b.slab([[-1.02, 0], [1.02, 0], [0.98, 1.7], [0.8, 2.28], [0.1, 2.42], [-0.62, 2.34], [-0.96, 1.9]], 0.3));
  b.use('#6c628a', { vary: 0.04, snow: 0 }).move(0, 1.12, 0.145, () => b.box(1.78, 1.86, 0.03, { bevel: 0.012, middle: true }));
  for (const [x, z, r] of [[-0.95, 0.2, 0.24], [0.9, 0.25, 0.3], [0.2, 0.32, 0.18], [-0.4, 0.3, 0.14]] as const) b.use('#6c628a', { vary: 0.1, snow: 0 }).move(x, 0, z, () => b.ball(r, r * 0.6, r, { rough: 0.05 }));
  const [red, blue, chalk] = ['#ff7a48', '#6ad0ff', '#fff0d0'];
  const count = (n: number, x: number, y: number, color: string): void => {
    b.use(color, still);
    for (let k = 0; k < n; k++) b.move(x + k * 0.048, y, 0, () => b.pitch(Math.PI / 2, () => b.cylinder(0.019, 0.019, 0.02, 10)));
  };
  b.move(0, 0, 0.172, () => {
    GRID.forEach((line, j) => {
      const y = 1.7 - j * 0.262;
      count(j + 1, -0.53 - j * 0.048, y, red);
      count(j + 1, -0.35 + j * 0.27 - j * 0.024, 1.93, blue);
      b.use(chalk, still);
      [...line].forEach((letter, i) => cut(b, letter, -0.35 + i * 0.27, y, 0.082));
    });
    b.use('#8278a0', still).move(0, 0.475, 0, () => b.box(1.5, 0.02, 0.012, { bevel: 0, middle: true }));
    count(2, -0.36, 0.33, red);
    count(3, -0.1, 0.33, blue);
    b.use(chalk, still);
    cut(b, GRID[1][2], 0.32, 0.33, 0.082);
  });
  return b.build(0.2);
};

// ------------------------------------------------ the room that is on no map

/** One pixel of its walls, in metres, and their size in pixels. */
const PIX = 0.25;
const [WIDE, LONG, TALL] = [44, 56, 21];
const INK: Record<string, readonly [string, number]> = {
  // Colour, and how far it stands out: the sky at the back, whatever is near in front.
  a: ['#2a1a56', 0], b: ['#3d2272', 0], c: ['#5e2c86', 0], d: ['#8c3a8c', 0], e: ['#c04f80', 0], f: ['#e87868', 0], g: ['#f8a858', 0], h: ['#ffd070', 0],
  s: ['#fff0a0', 0.05], S: ['#ffc848', 0.05],
  m: ['#4a3a78', 0.08], M: ['#5e4c90', 0.08], w: ['#e8e4ff', 0.09],
  l: ['#2c6a5c', 0.14], L: ['#3c8a64', 0.14], v: ['#1f4a52', 0.18], V: ['#2a5e58', 0.18],
  o: ['#2454a0', 0.12], O: ['#4c8cd8', 0.13], y: ['#e8c078', 0.16],
  r: ['#d84848', 0.22], R: ['#a02c48', 0.22], W: ['#f4ecd8', 0.22], k: ['#1c1230', 0.24], n: ['#8a5838', 0.22], N: ['#ffe070', 0.26], G: ['#98a4b8', 0.22], Y: ['#f8d038', 0.24], T: ['#ff9830', 0.25], B: ['#58c8ff', 0.25],
};
/** What stands in the landscape: column of its left edge, row of its foot. */
const FIGURES: ReadonlyArray<readonly [number, number, readonly string[]]> = [
  // The lighthouse, the ring on its beach, the village, a boat and what follows it.
  [60, 6, ['..rr..', '.rNNr.', '.kNNk.', '.WWWW.', '.rrrr.', '.WWWW.', '.rrrr.', '.WWWW.', 'WWkkWW']],
  [76, 4, ['..GGGG..', '.GBBBBG.', 'GBBBBBBG', 'GBBBBBBG', 'GBBBBBBG', '.GBBBBG.', '..GGGG..', '.GGGGGG.']],
  [152, 6, ['...rr...', '..rrrr..', '.rrrrrr.', 'rrrrrrrr', '.WWWWWW.', '.WNWWNW.', '.WWWkWW.', '.WWWkWW.']],
  [162, 6, ['..RR..', '.RRRR.', 'RRRRRR', '.WNWW.', '.WWkW.', '.WWkW.']],
  [170, 6, ['...k..', '..rr..', '.rrrr.', 'rrrrrr', '.WWWW.', '.WNNW.', '.WWkW.', '.WWkW.']],
  // A sheep, twice.
  [181, 5, ['.WWWW..', 'WWWWWkk', 'WWWWWk.', '.k..k..']],
  [190, 6, ['..WWWW.', 'kkWWWWW', '.kWWWWW', '..k..k.']],
  [6, 3, ['...n....', '...nWW..', '...nWWW.', '...n....', 'nnnnnnnn', '.nnnnnn.']],
  [18, 3, ['..k', '.kk', 'kkk']],
];
/** The island as somebody might have drawn it in 1980, all around, from the wall behind the ring to its right. */
const landscape = (u: number, v: number): string => {
  const all = 2 * (WIDE + LONG);
  const t = (u / all) * TAU;
  for (const [x, y, rows] of FIGURES) {
    const c = rows[rows.length - 1 - (v - y)]?.[u - x];
    if (c && c !== '.') return c;
  }
  const near = 4 + Math.round(1.6 * Math.sin(t * 5 + 1) + 1.1 * Math.sin(t * 11));
  const sea = u < 48 || u > 196;
  if (sea && v < 4) return (u * 3 + v * 7) % 11 < 3 ? 'O' : 'o';
  if (!sea && u < 88 && v < 4) return 'y';
  if (!sea && v < near) return (u + v) % 7 < 2 ? 'V' : 'v';
  const hill = 7 + Math.round(2.2 * Math.sin(t * 3 + 2) + 1.3 * Math.sin(t * 8));
  if (!sea && v < hill) return (u * 5 + v * 3) % 13 < 3 ? 'L' : 'l';
  const peak = 17 - Math.abs(u - 176) * 0.8;
  if (v < peak) return v > 13 - (u % 3) ? 'w' : (u + 2 * v) % 9 < 3 ? 'M' : 'm';
  const [dx, dy] = [u - 26, v - 6];
  if (dx * dx + dy * dy < 30) return (v % 3 === 0 && v < 8) ? 'S' : 's';
  return 'hgfedcbaa'[Math.min(8, Math.floor(Math.max(0, v - 4) / 1.9))];
};
/** The four walls, seen from inside: where they are, which way they look, how many pixels, and the first column of each. */
const WALLS = [[0, -LONG, 0, WIDE, 0], [WIDE, 0, -Math.PI / 2, LONG, WIDE], [0, LONG, Math.PI, WIDE, WIDE + LONG], [-WIDE, 0, Math.PI / 2, LONG, 2 * WIDE + LONG]] as const;

const secretRoom = (): MeshData => {
  const b = new Builder(945);
  for (const [x, z, yaw, wide, first] of WALLS) b.move((x * PIX) / 2, 0, (z * PIX) / 2, () => b.turn(yaw, () => {
    const names = yaw === Math.PI;
    for (let v = 0; v < TALL; v++) for (let u = 0; u < wide;) {
      // The wall of names is left to the night: the game writes on it.
      const at = (k: number): string => (names && v >= 5 && v < 20 && k >= 2 && k < wide - 2 ? 'k' : landscape(first + k, v));
      const c = at(u);
      let n = 1;
      while (u + n < wide && at(u + n) === c) n++;
      const [color, out] = INK[c];
      b.use(color, { vary: 0.035, snow: 0 }).move((u + n / 2 - wide / 2) * PIX, (v + 0.5) * PIX, (names && c === 'k' ? 0.02 : out) / 2 - 0.2, () => b.box(n * PIX, PIX, 0.4 + (names && c === 'k' ? 0.02 : out), { bevel: 0, middle: true }));
      u += n;
    }
    if (names) {
      // Its frame, in steps, lit from within.
      b.use('#ffb040', { glow: 2, ...still });
      for (const y of [5, 20]) b.move(0, y * PIX, 0.05, () => b.box((wide - 4) * PIX, 0.05, 0.06, { bevel: 0, middle: true }));
      for (const s of [-1, 1]) b.move(s * (wide / 2 - 2) * PIX, 12.5 * PIX, 0.05, () => b.box(0.05, 15 * PIX, 0.06, { bevel: 0, middle: true }));
    }
  }));
  // A meadow in two greens, and a path of sand from the ring to the wall of names.
  const tile = 0.5;
  for (let i = 0; i < WIDE / 2; i++) for (let j = 0; j < LONG / 2; j++) {
    const [x, z] = [(i + 0.5) * tile - (WIDE * PIX) / 2, (j + 0.5) * tile - (LONG * PIX) / 2];
    const bend = Math.abs(x - Math.round(Math.sin(z * 0.6)) * 0.5) < 1;
    b.use(bend ? ((i + j) % 2 ? '#d8b070' : '#cda463') : ((i * 7 + j * 3) % 5 < 2 ? '#2f7a58' : '#276a50'), { vary: 0.05, snow: 0 }).move(x, bend ? -0.02 : 0, z, () => b.box(tile, 0.12, tile, { bevel: 0.012, middle: true }));
  }
  // The night overhead, with square stars.
  const top = TALL * PIX;
  b.use('#1c1238', { vary: 0.02, snow: 0 }).move(0, top + 0.1, 0, () => b.box(WIDE * PIX + 0.8, 0.2, LONG * PIX + 0.8, { bevel: 0, middle: true }));
  for (let k = 0; k < 70; k++) {
    const [x, z] = [Math.round((b.random() - 0.5) * (WIDE - 4)) * PIX, Math.round((b.random() - 0.5) * (LONG - 4)) * PIX];
    const s = k % 6 ? 0.07 : 0.14;
    b.use(['#8f88c0', '#6f78c8', '#b08cb8'][k % 3], { glow: 2, ...still }).move(x, top - 0.01, z, () => b.box(s, 0.04, s, { bevel: 0, middle: true }));
  }
  return b.build(0.5);
};
/** What one bumps into there: a plain box, open inside. */
export const roomBody = (): MeshData => {
  const b = new Builder(1);
  const [w, l, h] = [(WIDE * PIX) / 2, (LONG * PIX) / 2, TALL * PIX];
  b.use('#ffffff');
  for (const s of [-1, 1]) {
    b.move(s * (w + 0.35), h / 2, 0, () => b.box(1, h + 2, 2 * l + 2, { bevel: 0, middle: true }));
    b.move(0, h / 2, s * (l + 0.35), () => b.box(2 * w + 2, h + 2, 1, { bevel: 0, middle: true }));
  }
  b.move(0, -0.45, 0, () => b.box(2 * w + 2, 1, 2 * l + 2, { bevel: 0, middle: true }));
  b.move(0, h + 0.5, 0, () => b.box(2 * w + 2, 1, 2 * l + 2, { bevel: 0, middle: true }));
  return b.build(0);
};
/** A pedestal in steps, far too grand for what it carries. Its top is at y = 0.95. */
const plinth = (): MeshData => {
  const b = new Builder(946);
  for (const [w, y, h, c] of [[1.5, 0, 0.18, '#5e4c90'], [1.14, 0.18, 0.16, '#6e5ca4'], [0.62, 0.34, 0.44, '#7e6cb8'], [0.86, 0.78, 0.17, '#9684d0']] as const) b.use(c, { vary: 0.03, snow: 0 }).move(0, y, 0, () => b.box(w, h, w, { bevel: 0.015 }));
  b.use('#ffd070', { glow: 2, ...still });
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => b.move(0, 0.56, 0.315, () => { for (const [x, y] of [[0, 0.09], [-0.09, 0], [0.09, 0], [0, -0.09]] as const) b.move(x, y, 0, () => b.box(0.07, 0.07, 0.02, { bevel: 0, middle: true })); }));
  return b.build(0.2);
};
/** The golden book, open on its desk. */
const lectern = (): MeshData => {
  const b = new Builder(947);
  b.use('#6a4630', { vary: 0.05, snow: 0 });
  b.box(0.62, 0.1, 0.5, { bevel: 0.02 });
  b.move(0, 0.1, 0, () => b.box(0.17, 0.85, 0.17, { bevel: 0.02 }));
  b.move(0, 1.02, 0.02, () => b.pitch(0.5, () => {
    b.use('#7c5438', { vary: 0.05, snow: 0 }).box(0.84, 0.06, 0.6, { bevel: 0.015, middle: true });
    b.move(0, -0.01, 0.31, () => b.box(0.84, 0.1, 0.05, { bevel: 0.012, middle: true }));
    b.use('#c8961c', still).move(0, 0.045, 0, () => b.box(0.72, 0.03, 0.5, { bevel: 0.008, middle: true }));
    for (const s of [-1, 1]) b.move(s * 0.17, 0.085, 0, () => b.roll(s * 0.09, () => {
      b.use('#f8ecc8', still).box(0.33, 0.05, 0.45, { bevel: 0.012, middle: true });
      b.use('#b08a50', still);
      for (let k = 0; k < 6; k++) b.move(s * 0.01, 0.027, -0.16 + k * 0.06, () => b.box(k % 3 === 2 ? 0.16 : 0.25, 0.004, 0.016, { bevel: 0, middle: true }));
    }));
    b.use('#d83a4a', still).move(0.02, 0.1, 0.24, () => b.box(0.035, 0.012, 0.2, { bevel: 0, middle: true }));
  }));
  return b.build(0.2);
};
/** A dot. Grey. */
const dot = (): MeshData => {
  const b = new Builder(948);
  b.use('#9a9a9a', still).box(1, 1, 1, { bevel: 0, middle: true });
  return b.build(0);
};

export const RING: Record<string, () => MeshData> = { ringGate, ringJaw, ringLight, irisBlade, ringPool, ringSurge, ringDent, frost, rapStone, secretRoom, plinth, lectern, dot };
