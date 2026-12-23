import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { gable, STONE, STRAW, WOOD, WOOD_DARK, WOOD_PALE } from './lib/assets/homes.ts';

/**
 * What the island has that Petit Peuple did not: things to steal, to ring, to
 * ride, to be shot from. Unlike the shared models these are drawn in metres.
 */

const ring = (n: number, r: number, f: (x: number, z: number, a: number, k: number) => void): void => {
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2;
    f(Math.sin(a) * r, Math.cos(a) * r, a, k);
  }
};
const still = { vary: 0, snow: 0 } as const;

// ------------------------------------------------------------ landmarks

const windmill = (): MeshData => {
  const b = new Builder(801);
  b.use('#8f8779', { vary: 0.03 }).lathe([[3.3, -1.5], [3.15, 0.9]], 18);
  for (let r = 0; r < 3; r++) ring(22, 3.12 - r * 0.05, (x, z, a, k) => b.use(k % 3 ? STONE : '#9c968b', { vary: 0.12 }).move(x, r * 0.36 - 0.1, z, () => b.turn(a, () => b.box(0.82, 0.34, 0.24, { bevel: 0.05 }))));
  b.use('#f3e6cd', { vary: 0.02 }).lathe([[2.95, 0.9], [2.15, 8.2], [0, 8.2]], 20);
  for (const y of [3.4, 6]) b.use(WOOD).move(0, y, 0, () => b.lathe([[2.95 - (y - 0.9) * 0.11, 0], [3.03 - (y - 0.9) * 0.11, 0.02], [3.03 - (y - 0.9) * 0.11, 0.22], [2.93 - (y - 0.9) * 0.11, 0.24]], 20));
  // A cone of shingles, one ring over the other.
  b.use(WOOD_DARK).move(0, 8.15, 0, () => b.lathe([[2.5, 0], [2.6, 0.05], [0, 3.1]], 18));
  for (let r = 0; r < 7; r++) {
    const rad = 2.62 * (1 - r / 7.6);
    ring(Math.max(7, Math.round(rad * 9)), rad, (x, z, a) => b.use('#4f7fb8', { vary: 0.13 }).move(x, 8.22 + r * 0.42, z, () => b.turn(a, () => b.pitch(0.86, () => b.box((rad * 6.4) / Math.max(7, Math.round(rad * 9)), 0.07, 0.68, { bevel: 0.015, middle: true })))));
  }
  b.use('#e0b24a', still).move(0, 11.2, 0, () => b.ball(0.18));
  // Door, windows, the axle.
  b.move(0, 0, 2.98, () => {
    b.use(WOOD_DARK).box(1.7, 2.45, 0.3, { bevel: 0.06 });
    for (let k = 0; k < 4; k++) b.use('#b8482f', { vary: 0.08 }).move((k - 1.5) * 0.34, 0.05, 0.1, () => b.box(0.32, 2.2, 0.16, { bevel: 0.03 }));
    b.use('#5b5f63', still).move(0.45, 1.1, 0.24, () => b.ball(0.07));
    b.use('#c9c0b0').move(0, -0.2, 0.5, () => b.box(2, 0.32, 0.9, { bevel: 0.06 }));
  });
  for (const [a, y] of [[1.4, 2.4], [-1.4, 4.6], [0, 4.7]] as const) {
    b.turn(a, () => b.move(0, y, 2.95 - (y - 0.9) * 0.112, () => b.pitch(-0.11, () => {
      b.use(WOOD_DARK).box(0.95, 1.15, 0.14, { bevel: 0.03, middle: true });
      b.use('#8ecbe0', { glow: 1, ...still }).move(0, 0, 0.05, () => b.box(0.72, 0.92, 0.1, { bevel: 0, middle: true }));
      b.use('#e9dcc4').move(0, 0, 0.1, () => { b.box(0.07, 0.92, 0.05, { bevel: 0, middle: true }); b.box(0.72, 0.07, 0.05, { bevel: 0, middle: true }); });
    })));
  }
  b.use(WOOD_DARK).move(0, 7.35, 0, () => b.pitch(Math.PI / 2, () => b.cylinder(0.22, 0.2, 3.1, 10)));
  return b.build();
};
/** Turns around z, the hub at the origin. */
const sails = (): MeshData => {
  const b = new Builder(802);
  b.use(WOOD_DARK).move(0, 0, -0.1, () => b.ball(0.42, 0.42, 0.3));
  b.use('#e0b24a', still).move(0, 0, 0.18, () => b.ball(0.18));
  for (let k = 0; k < 4; k++) {
    b.roll((k * Math.PI) / 2, () => {
      b.use(WOOD).move(0, 2.7, 0, () => b.box(0.16, 5.4, 0.14, { bevel: 0.03, middle: true }));
      for (let r = 0; r < 7; r++) b.use(WOOD_PALE).move(0.55, 1.2 + r * 0.66, 0.02, () => b.box(1.2, 0.07, 0.06, { bevel: 0, middle: true }));
      b.use(WOOD_PALE).move(1.12, 3.2, 0.02, () => b.box(0.07, 4.1, 0.06, { bevel: 0, middle: true }));
      b.use('#fff3dd', { vary: 0.03, sway: 0.004 }).move(0.6, 3.2, -0.03, () => b.pitch(0.05, () => b.box(0.98, 3.95, 0.03, { bevel: 0, middle: true })));
      b.use('#d9583c', { vary: 0.03 }).move(0.6, 4.75, -0.02, () => b.pitch(0.05, () => b.box(1.0, 0.75, 0.04, { bevel: 0, middle: true })));
    });
  }
  return b.build(0.4);
};

/** A timber frame that holds the bell, with a rope to ring it from below. */
const belfry = (): MeshData => {
  const b = new Builder(803);
  for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => { for (let c = 0; c < 4; c++) b.use(c % 2 ? STONE : '#a59e92', { vary: 0.1 }).move(-1.35 + c * 0.9, -0.5 + r * 0.42, 1.55, () => b.box(0.88, 0.41, 0.6, { bevel: 0.06 })); });
  b.use('#c9c0b0').move(0, 1.1, 0, () => b.box(3.9, 0.2, 3.9, { bevel: 0.05 }));
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.use(WOOD, { vary: 0.05 }).move(x * 1.5, 1.2, z * 1.5, () => b.roll(x * 0.045, () => b.pitch(-z * 0.045, () => b.box(0.34, 6.4, 0.34, { bevel: 0.05 }))));
  for (const y of [3.4, 7.2]) for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => b.use(WOOD_DARK).move(0, y, 1.4 - y * 0.02, () => b.box(3, 0.26, 0.2, { bevel: 0.04, middle: true })));
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => { for (const s of [-1, 1]) b.use(WOOD_DARK).move(s * 0.7, 2.3, 1.45, () => b.roll(s * 0.9, () => b.box(0.18, 2.1, 0.14, { bevel: 0.03, middle: true }))); });
  b.move(0, 7.5, 0, () => gable(b, 3.3, 3.3, 1.7, 0.5, { cover: '#d2503a', rows: 6, cols: 9 }));
  b.use('#e0b24a', still).move(0, 9.4, 0, () => b.tube([[0, 0, 0], [0, 0.9, 0]], 0.04, 6));
  b.move(0, 10.1, 0, () => b.slab([[-0.5, 0.05], [0.1, 0.1], [0.55, 0.38], [0.5, 0.05], [0.75, -0.05], [0.2, -0.18], [-0.2, -0.12]], 0.05));
  return b.build();
};
/** Hangs from the origin and swings around x. */
const bell = (): MeshData => {
  const b = new Builder(804);
  b.use(WOOD_DARK).box(1.3, 0.26, 0.3, { bevel: 0.05, middle: true });
  b.use('#d9a53a', { vary: 0, snow: 0 }).move(0, -1.35, 0, () => b.lathe([[0.55, 0.1], [0.74, 0], [0.72, 0.1], [0.55, 0.35], [0.45, 0.8], [0.36, 1.08], [0.15, 1.2], [0, 1.2]], 18));
  b.use('#b9862a', still).move(0, -1.12, 0, () => b.lathe([[0.63, 0], [0.655, 0.02], [0.6, 0.12], [0.57, 0.13]], 18));
  b.use('#5b4a2a', still).move(0, -1.38, 0, () => b.ball(0.15));
  return b.build(0.4);
};
const rope = (): MeshData => {
  const b = new Builder(805);
  b.use('#d8b878', { sway: 0.05 }).tube([[0, 0, 0], [0, -1.4, 0], [0, -2.9, 0], [0, -4.2, 0]], 0.045, 6);
  b.use('#c8442c', { sway: 0.05 }).move(0, -4.25, 0, () => b.lathe([[0.03, -0.32], [0.1, -0.3], [0.11, 0], [0.05, 0.1]], 8));
  return b.build(0);
};

const fountain = (): MeshData => {
  const b = new Builder(806);
  ring(16, 2.5, (x, z, a, k) => b.use(k % 2 ? '#cfc6b6' : '#beb5a6', { vary: 0.05 }).move(x, -0.4, z, () => b.turn(a, () => b.box(1.02, 1.1, 0.5, { bevel: 0.08 }))));
  b.use('#8a8478').lathe([[0, 0.05], [2.4, 0.05]], 18);
  b.use('#c4bbab', { vary: 0.03 }).lathe([[0.7, 0], [0.42, 0.3], [0.34, 1.3], [0.5, 1.5], [1.3, 1.75], [1.42, 1.95], [1.3, 1.95], [0.4, 1.72], [0.2, 1.8], [0.18, 2.4], [0.34, 2.55], [0.6, 2.7], [0.52, 2.74], [0, 2.6]], 18);
  // A stone fish spits the water.
  b.use('#b3aca0', { vary: 0.03 }).move(0, 2.95, 0, () => { b.ball(0.24, 0.3, 0.2, { detail: 2 }); b.move(0, 0.32, 0, () => b.slab([[-0.24, 0.26], [0, 0], [0.24, 0.26], [0, 0.16]], 0.08)); });
  return b.build();
};
/** Laid flat at the origin, a disc of water for basins. */
const basin = (): MeshData => {
  const b = new Builder(807);
  b.use('#57c4cf', still).lathe([[1, 0], [0, 0.01]], 24);
  return b.build(0);
};

const podium = (): MeshData => {
  const b = new Builder(808);
  const step = (x: number, h: number, color: string): void => {
    b.move(x, 0, 0, () => {
      b.use(color, { vary: 0.02 }).box(1.9, h, 1.7, { bevel: 0.06 });
      b.use('#fff3dd').move(0, h - 0.02, 0, () => b.box(2.02, 0.14, 1.82, { bevel: 0.05 }));
    });
  };
  step(0, 1.5, '#f0b429');
  step(-2.05, 1.05, '#c9d3dc');
  step(2.05, 0.7, '#cd8b56');
  b.use('#ffffff', still);
  b.move(0, 0.85, 0.87, () => b.ball(0.32, 0.32, 0.06, { detail: 2 }));
  b.move(-2.05, 0.55, 0.87, () => b.ball(0.26, 0.26, 0.06, { detail: 2 }));
  b.move(2.05, 0.36, 0.87, () => b.ball(0.22, 0.22, 0.06, { detail: 2 }));
  // Les chiffres, en gros traits.
  b.use('#4a2348', still);
  const digit = (x: number, y: number, s: number, paths: Vec3[][]): void =>
    b.move(x, y, 0.93, () => { for (const p of paths) b.tube(p.map((q): Vec3 => [q[0] * s, q[1] * s, 0]), 0.16 * s, 6); });
  digit(0, 0.85, 0.24, [[[-0.35, 0.45, 0], [0.08, 0.8, 0], [0.08, -0.8, 0]]]);
  digit(-2.05, 0.55, 0.19, [[[-0.45, 0.45, 0], [-0.2, 0.78, 0], [0.25, 0.75, 0], [0.42, 0.4, 0], [0.2, 0.0, 0], [-0.45, -0.72, 0], [0.48, -0.72, 0]]]);
  digit(2.05, 0.36, 0.16, [[[-0.42, 0.75, 0], [0.4, 0.75, 0], [0.0, 0.14, 0], [0.38, -0.08, 0], [0.4, -0.5, 0], [0.1, -0.78, 0], [-0.42, -0.65, 0]]]);
  return b.build(0.5);
};
const platform = (): MeshData => {
  const b = new Builder(809);
  for (let k = 0; k < 14; k++) b.use(k % 2 ? WOOD_PALE : '#bb8d58', { vary: 0.07 }).move(-4.55 + k * 0.7, 0, 0, () => b.box(0.68, 0.5, 5, { bevel: 0.03 }));
  for (const s of [-1, 1]) b.use(WOOD_DARK).move(0, 0.02, s * 2.5, () => b.box(9.9, 0.42, 0.14, { bevel: 0.03 }));
  for (const s of [-1, 1]) {
    b.use(WOOD).move(s * 4.8, 0, -2.3, () => b.cylinder(0.12, 0.1, 5, 8));
    b.use('#e0b24a', still).move(s * 4.8, 5.05, -2.3, () => b.ball(0.18));
  }
  const cloth = ['#d9483b', '#fff3dd'];
  for (let k = 0; k < 12; k++) {
    const f = (k + 0.5) / 12;
    b.use(cloth[k % 2], { sway: 0.006, vary: 0.02 }).move(-4.8 + f * 9.6, 4.9 - Math.sin(f * Math.PI) * 0.6 - 0.55, -2.3, () => b.box(0.8, 1.1, 0.04, { bevel: 0, middle: true }));
  }
  return b.build();
};

const noticeBoard = (): MeshData => {
  const b = new Builder(810);
  for (const s of [-1, 1]) b.use(WOOD_DARK).move(s * 0.95, -0.3, 0, () => b.box(0.16, 2.5, 0.16, { bevel: 0.03 }));
  b.use(WOOD_PALE, { vary: 0.03 }).move(0, 1.35, 0, () => b.box(1.8, 1.15, 0.08, { bevel: 0.02, middle: true }));
  b.move(0, 2.05, 0, () => b.turn(0, () => gable(b, 2.1, 0.5, 0.28, 0.12, { cover: '#d2503a', rows: 2, cols: 7 })));
  const papers = ['#fff8e6', '#ffe9b8', '#f6d5d0', '#dcefd8'];
  for (let k = 0; k < 5; k++) b.use(papers[k % 4], still).move(-0.6 + (k % 3) * 0.58, 1.58 - Math.floor(k / 3) * 0.52, 0.06, () => b.roll((b.random() - 0.5) * 0.25, () => b.box(0.42, 0.44, 0.02, { bevel: 0, middle: true })));
  return b.build();
};

const goal = (): MeshData => {
  const b = new Builder(811);
  for (const s of [-1, 1]) b.use('#fff3dd', { vary: 0.02 }).move(s * 2.2, -0.2, 0, () => b.cylinder(0.12, 0.12, 2.6, 8));
  b.use('#fff3dd').move(-2.32, 2.4, 0, () => b.roll(-Math.PI / 2, () => b.cylinder(0.12, 0.12, 4.64, 8)));
  b.use('#e9dcc4', still);
  for (let k = 0; k <= 10; k++) b.tube([[-2.2 + k * 0.44, 2.35, 0], [-2.2 + k * 0.44, 1.2, -0.85], [-2.2 + k * 0.44, 0, -1.2]], 0.018, 3);
  for (const [y, z] of [[1.75, -0.5], [1.2, -0.85], [0.6, -1.05], [0.05, -1.2]]) b.tube([[-2.2, y, z], [2.2, y, z]], 0.018, 3);
  return b.build(0);
};

/** The arch of a race. */
const arch = (): MeshData => {
  const b = new Builder(812);
  for (const s of [-1, 1]) {
    for (let k = 0; k < 8; k++) b.use(k % 2 ? '#ffffff' : '#e4482e', { vary: 0.02 }).move(s * 2.2, k * 0.42 - 0.1, 0, () => b.cylinder(0.17, 0.17, 0.42, 10));
    b.use('#e0b24a', still).move(s * 2.2, 3.42, 0, () => b.ball(0.24));
  }
  for (let k = 0; k < 13; k++) {
    const f = (k + 0.5) / 13;
    b.use(k % 2 ? '#ffffff' : '#e4482e', { sway: 0.004 }).move(-2.2 + f * 4.4, 3.15 - Math.sin(f * Math.PI) * 0.45, 0, () => b.slab([[-0.17, 0.14], [0, -0.32], [0.17, 0.14]], 0.03));
  }
  return b.build(0.2);
};

const bigMushroom = (v: number): MeshData => {
  const b = new Builder(820 + v);
  const cap = ['#d9402f', '#8a5fc9', '#e88f2a'][v];
  b.use('#f6ead2', { vary: 0.02 }).lathe([[0.62, -0.4], [0.5, 0.1], [0.36, 0.7], [0.4, 1.25], [0, 1.3]], 12);
  b.use('#efe0c2').move(0, 0.95, 0, () => b.lathe([[0.38, 0], [0.62, -0.12], [0.6, -0.05], [0.4, 0.12]], 12));
  b.use('#f2dcc0').move(0, 1.12, 0, () => b.lathe([[0.36, 0.1], [1.45, 0]], 20));
  b.use(cap, { vary: 0 }).move(0, 1.1, 0, () => b.lathe([[1.45, 0], [1.56, 0.08], [1.5, 0.36], [1.18, 0.7], [0.65, 0.92], [0, 1]], 22));
  b.use('#fff6e2', still);
  for (const [a, h, r] of [[0.3, 0.62, 0.22], [1.5, 0.45, 0.17], [2.5, 0.66, 0.2], [3.6, 0.4, 0.24], [4.5, 0.68, 0.16], [5.5, 0.42, 0.18], [0.9, 0.95, 0.2]] as const) {
    const rad = Math.sqrt(Math.max(0, 1 - h ** 2.2)) * 1.5;
    b.move(Math.sin(a) * rad * 0.98, 1.1 + h * 0.98, Math.cos(a) * rad * 0.98, () => b.turn(a, () => b.pitch(-(1.25 - h), () => b.ball(r, r, 0.05, { detail: 1 }))));
  }
  return b.build(0.5);
};

const cannonBase = (): MeshData => {
  const b = new Builder(830);
  for (const s of [-1, 1]) {
    b.use(WOOD, { vary: 0.05 }).move(s * 0.62, 0.28, 0, () => b.turn(Math.PI / 2, () => b.slab([[-1.3, 0], [1.1, 0], [1.1, 0.75], [0.3, 0.95], [-0.5, 0.6], [-1.3, 0.35]], 0.2)));
    for (const z of [-0.85, 0.75]) b.use(WOOD_DARK).move(s * 0.82, 0.36, z, () => b.roll(Math.PI / 2, () => b.move(0, -0.1, 0, () => { b.cylinder(0.36, 0.36, 0.2, 14); b.use('#8b939b', still).move(0, 0.1, 0, () => b.ball(0.1)); b.use(WOOD_DARK); })));
  }
  b.use(WOOD_DARK).move(0, 0.42, 0, () => b.box(1.2, 0.16, 2.2, { bevel: 0.03 }));
  return b.build();
};
/** Points towards +z from its trunnions, wide enough for a child. */
const cannonTube = (): MeshData => {
  const b = new Builder(831);
  b.pitch(Math.PI / 2, () => {
    b.use('#3f4750', { vary: 0.02, snow: 0.3 }).move(0, -1.2, 0, () => b.lathe([[0, -0.1], [0.42, 0], [0.62, 0.25], [0.62, 0.6], [0.55, 1.2], [0.5, 2.6], [0.64, 2.72], [0.64, 2.95], [0.46, 2.95], [0.44, 1.8], [0, 1.8]], 20));
    b.use('#e0b24a', still);
    for (const y of [-0.75, 0.05, 1.1]) b.move(0, y, 0, () => b.lathe([[0.56, 0], [0.64, 0.02], [0.64, 0.12], [0.55, 0.14]], 20));
    b.use('#3f4750', still).move(0, -1.42, 0, () => b.ball(0.16));
  });
  b.use('#f3e6cd', still).move(0, 0.5, -0.95, () => b.tube([[0, 0, 0], [0, 0.16, -0.05], [0.05, 0.28, -0.12]], 0.03, 5));
  return b.build(0.5);
};

const balloon = (): MeshData => {
  const b = new Builder(832);
  const n = 16;
  for (let k = 0; k < n; k++) {
    b.use(['#e4482e', '#fff3dd', '#f0b429', '#fff3dd'][k % 4], { vary: 0.01, snow: 0.6 });
    const prof: ReadonlyArray<readonly [number, number]> = [[0.7, 0], [1.6, 1.1], [2.8, 2.9], [3.25, 4.6], [2.95, 6.2], [1.9, 7.4], [0.01, 7.95]];
    const a0 = (k / n) * Math.PI * 2;
    const a1 = ((k + 1) / n) * Math.PI * 2;
    for (let r = 1; r < prof.length; r++) {
      const at = (a: number, q: readonly [number, number], bulge = 1): Vec3 => [Math.sin(a) * q[0] * bulge, q[1] + 3.2, Math.cos(a) * q[0] * bulge];
      const m = (a0 + a1) / 2;
      const c = b['shade' as never] as unknown;
      void c;
      b.face([at(a0, prof[r - 1]), at(m, prof[r - 1], 1.03), at(m, prof[r], 1.03), at(a0, prof[r])]);
      b.face([at(m, prof[r - 1], 1.03), at(a1, prof[r - 1]), at(a1, prof[r]), at(m, prof[r], 1.03)]);
    }
  }
  b.use('#c49a5c', { vary: 0.06 });
  for (let k = 0; k < 4; k++) b.turn((k * Math.PI) / 2, () => { for (let r = 0; r < 5; r++) b.move(0, r * 0.2, 0.72, () => b.box(1.5, 0.19, 0.12, { bevel: 0.03 })); });
  b.use('#93693a').box(1.4, 0.1, 1.4, { bevel: 0.02 });
  for (const x of [-1, 1]) for (const z of [-1, 1]) b.use('#8a6a42', still).tube([[x * 0.7, 1, z * 0.7], [x * 0.5, 3.3, z * 0.5]], 0.03, 4);
  b.use('#6b7075', still).move(0, 1.9, 0, () => b.cylinder(0.2, 0.16, 0.3, 10));
  return b.build(0.4);
};

const penGate = (): MeshData => {
  const b = new Builder(833);
  // Hinged at the origin, along +x.
  for (const y of [0.35, 0.75, 1.15]) b.use('#e8dcc2', { vary: 0.05 }).move(1.35, y, 0, () => b.box(2.7, 0.16, 0.08, { bevel: 0.02, middle: true }));
  for (const x of [0.1, 1.35, 2.6]) b.use('#d8c9a8').move(x, 0.12, 0, () => b.box(0.16, 1.25, 0.1, { bevel: 0.02 }));
  b.move(1.35, 0.75, 0.03, () => b.roll(1.15, () => b.box(0.12, 2.7, 0.06, { bevel: 0.02, middle: true })));
  return b.build(0.3);
};

const target = (): MeshData => {
  const b = new Builder(834);
  for (const s of [-1, 1]) b.use(WOOD_DARK).tube([[s * 0.75, -0.1, 0.25], [s * 0.2, 2.1, -0.05]], 0.06, 6);
  b.use(WOOD_DARK).tube([[0, -0.1, -0.9], [0, 2, -0.05]], 0.06, 6);
  b.move(0, 1.35, 0.1, () => b.pitch(-0.12, () => b.pitch(Math.PI / 2, () => {
    b.use(STRAW, { vary: 0.03 }).cylinder(0.85, 0.85, 0.16, 20);
    [['#fff8e6', 0.8], ['#2f6db0', 0.62], ['#e4482e', 0.42], ['#f5c63c', 0.2]].forEach(([c, r], k) => b.use(c as string, still).move(0, 0.165 + k * 0.006, 0, () => b.lathe([[r as number, 0], [0, 0.002]], 20)));
  })));
  return b.build(0.4);
};

const swordStone = (): MeshData => {
  const b = new Builder(835);
  b.use('#9aa0a0', { vary: 0.05 }).move(0, 0.35, 0, () => b.ball(1.15, 0.75, 0.95, { flat: true, rough: 0.12, detail: 2 }));
  b.use('#7fa85a', { vary: 0.08 }).move(-0.35, 0.92, 0.1, () => b.ball(0.5, 0.12, 0.42, { rough: 0.15 }));
  return b.build();
};
const sword = (): MeshData => {
  const b = new Builder(836);
  b.use('#dfe7ee', still).slab([[-0.09, 0], [0.09, 0], [0.09, 1], [-0.09, 1]], 0.05);
  b.use('#e0b24a', still).move(0, 1.02, 0, () => b.box(0.62, 0.1, 0.12, { bevel: 0.03, middle: true }));
  b.use('#8a3b2a', still).move(0, 1.05, 0, () => b.cylinder(0.05, 0.05, 0.3, 8));
  b.use('#e4482e', still).move(0, 1.42, 0, () => b.ball(0.09));
  return b.build(0.2);
};

const ufo = (): MeshData => {
  const b = new Builder(837);
  b.use('#b9c4d0', { vary: 0, snow: 0 }).lathe([[0, -0.5], [1.1, -0.45], [2.9, 0], [3.05, 0.12], [2.8, 0.25], [1.4, 0.6], [0, 0.65]], 26);
  b.use('#7fe0c4', { glow: 1, ...still }).move(0, 0.55, 0, () => b.ball(1.15, 0.95, 1.15, { detail: 3 }));
  ring(10, 2.45, (x, z, _a, k) => b.use(k % 2 ? '#ffe066' : '#ff6b8a', { glow: 2, ...still }).move(x, 0.3, z, () => b.ball(0.16)));
  b.use('#aef5ff', { glow: 2, ...still }).move(0, -0.52, 0, () => b.lathe([[0, 0], [0.8, 0.03]], 16));
  return b.build(0);
};

const chestBase = (): MeshData => {
  const b = new Builder(838);
  b.use(WOOD, { vary: 0.06 }).box(1.2, 0.62, 0.8, { bevel: 0.04 });
  b.use('#3c2a1c', still).move(0, 0.6, 0, () => b.box(1.02, 0.03, 0.62, { bevel: 0 }));
  b.use('#e0b24a', still);
  for (const x of [-0.45, 0.45]) b.move(x, -0.01, 0, () => b.box(0.12, 0.65, 0.84, { bevel: 0.02 }));
  b.move(0, 0.42, 0.41, () => b.box(0.22, 0.24, 0.06, { bevel: 0.02 }));
  return b.build(0.4);
};
/** Hinged along x at the origin, opens backwards. */
const chestLid = (): MeshData => {
  const b = new Builder(839);
  b.move(-0.6, 0, 0.4, () => b.roll(-Math.PI / 2, () => {
    b.use('#8c5a35', { vary: 0.05 });
    for (let k = 0; k < 6; k++) { const a = -Math.PI / 2 + ((k + 0.5) / 6) * Math.PI; b.move(-Math.cos(a) * 0.36, 0.6, Math.sin(a) * 0.38, () => b.turn(-a, () => b.box(0.08, 1.2, 0.22, { bevel: 0.015, middle: true }))); }
  }));
  b.use('#e0b24a', still);
  for (const x of [-0.45, 0.45]) b.tube([0, 1, 2, 3, 4, 5, 6].map((k): Vec3 => { const a = (k / 6) * Math.PI; return [x, Math.sin(a) * 0.41, 0.4 - Math.cos(a) * 0.42]; }), 0.05, 5);
  return b.build(0.2);
};
const mound = (): MeshData => {
  const b = new Builder(840);
  b.use('#9a6f48', { vary: 0.06 }).ball(1, 0.32, 0.9, { rough: 0.1, detail: 2 });
  b.use('#c8442c', still);
  for (const s of [-1, 1]) b.move(0, 0.34, 0, () => b.turn(s * 0.78, () => b.box(1.2, 0.05, 0.2, { bevel: 0.01, middle: true })));
  return b.build(0.3);
};
const hole = (): MeshData => {
  const b = new Builder(841);
  b.use('#4a3220', still).lathe([[0.85, 0.03], [0, 0.04]], 16);
  ring(11, 0.95, (x, z, a) => b.use('#9a6f48', { vary: 0.1 }).move(x, 0.05, z, () => b.turn(a, () => b.ball(0.32, 0.2, 0.24, { rough: 0.15 }))));
  return b.build(0.2);
};

/** The giant asleep under the hill: only the face shows. Eyelids are separate. */
const giantFace = (): MeshData => {
  const b = new Builder(842);
  const skin = '#8fae6b';
  b.use(skin, { vary: 0.02 });
  b.move(0, 2.6, -1.8, () => b.ball(5, 4.4, 3.2, { detail: 3, rough: 0.03 }));
  b.use('#9dbb78').move(0, 2, 1.55, () => b.ball(0.95, 1.05, 1.1, { detail: 2 }));
  for (const s of [-1, 1]) {
    b.use('#5f7d3c', { vary: 0.1 }).move(s * 1.75, 4.35, 1.15, () => b.roll(-s * 0.15, () => b.ball(1.15, 0.28, 0.4, { rough: 0.2 })));
    b.use('#e88f86').move(s * 2.6, 1.6, 0.7, () => b.turn(s * 0.6, () => b.ball(0.75, 0.5, 0.25)));
    b.use('#fffaf0', still).move(s * 1.7, 3.25, 0.72, () => b.ball(0.85, 0.7, 0.6, { detail: 2 }));
    b.use('#3a2a20', still).move(s * 1.6, 3.2, 1.28, () => b.ball(0.32, 0.34, 0.1, { detail: 2 }));
  }
  b.use('#4d5f38', still).tube([[-1.5, 0.75, 1.05], [-0.7, 0.45, 1.3], [0, 0.4, 1.36], [0.7, 0.45, 1.3], [1.5, 0.75, 1.05]], 0.11, 6);
  b.use('#6e9f48', { vary: 0.16, sway: 0.02 });
  for (let k = 0; k < 420; k++) {
    const a = b.random() * Math.PI * 2;
    const h = 0.42 + b.random() * 0.6;
    const r = Math.sqrt(Math.max(0, 1 - h * h));
    const n: Vec3 = [Math.sin(a) * r, h, Math.cos(a) * r];
    if (n[2] > 0.62 && h < 0.75) continue;
    b.leaf([n[0] * 5, 2.6 + n[1] * 4.4, -1.8 + n[2] * 3.2], n, 0.7 + b.random() * 0.5, 0.85 + b.random() * 0.3, 0.02);
  }
  return b.build(0.6);
};
const giantLids = (): MeshData => {
  const b = new Builder(843);
  for (const s of [-1, 1]) b.use('#84a361', { vary: 0.01 }).move(s * 1.7, 3.25, 0.74, () => b.ball(0.92, 0.77, 0.68, { detail: 2 }));
  b.use('#4d5f38', still);
  for (const s of [-1, 1]) b.tube([[s * 1.7 - 0.75, 3.05, 1.12], [s * 1.7, 2.85, 1.4], [s * 1.7 + 0.75, 3.05, 1.12]], 0.05, 5);
  return b.build(0.2);
};

const buoy = (): MeshData => {
  const b = new Builder(844);
  b.use('#e4482e', still).lathe([[0, -0.5], [0.6, -0.35], [0.72, 0], [0.5, 0.3], [0.3, 1]], 14);
  b.use('#ffffff', still).lathe([[0.66, 0.08], [0.7, 0.1], [0.56, 0.28], [0.52, 0.3]], 14);
  b.use('#ffd27a', { glow: 3, ...still }).move(0, 1.12, 0, () => b.ball(0.18));
  return b.build(0.2);
};
const diving = (): MeshData => {
  const b = new Builder(845);
  b.use(WOOD_DARK).box(0.9, 0.5, 1.2, { bevel: 0.05 });
  b.use('#4f86c6', { vary: 0.03 }).move(0, 0.5, 1.6, () => b.box(0.7, 0.1, 4, { bevel: 0.03 }));
  return b.build(0.3);
};
const signpost = (): MeshData => {
  const b = new Builder(846);
  b.use(WOOD_DARK).move(0, -0.4, 0, () => b.cylinder(0.11, 0.09, 3.4, 8));
  for (const [y, a, c] of [[2.6, 0.3, '#e8c98f'], [2.15, 2.6, '#dfba7a'], [1.7, -1.2, '#e8c98f']] as const) b.use(c, { vary: 0.04 }).move(0, y, 0, () => b.turn(a, () => b.move(0.55, 0, 0.1, () => b.slab([[-0.6, -0.17], [0.5, -0.17], [0.78, 0], [0.5, 0.17], [-0.6, 0.17]], 0.07))));
  return b.build(0.3);
};
/** Nothing here: a plain board to write on. */
const plaque = (): MeshData => {
  const b = new Builder(847);
  b.use('#9c968b', { vary: 0.04 }).box(1.1, 1.3, 0.24, { bevel: 0.06 });
  b.use('#c4bbab', { vary: 0.02 }).move(0, 0.72, 0.1, () => b.box(0.86, 0.86, 0.08, { bevel: 0.03, middle: true }));
  b.use('#7d7567', still);
  for (let k = 0; k < 4; k++) b.move(0, 0.98 - k * 0.17, 0.145, () => b.box(0.62 - (k % 2) * 0.14, 0.045, 0.01, { bevel: 0, middle: true }));
  return b.build(0.4);
};

// -------------------------------------------------------------- animals

const goose = (): MeshData => {
  const b = new Builder(850);
  b.use('#ffffff', { vary: 0.01, snow: 0 }).move(0, 0.42, -0.05, () => b.ball(0.24, 0.23, 0.36, { detail: 2, shape: (v) => 1 + Math.max(0, -v[2]) * 0.12 * (1 + v[1]) }));
  b.move(0, 0.5, -0.36, () => b.pitch(-0.7, () => b.ball(0.1, 0.06, 0.16)));
  b.tube([[0, 0.5, 0.2], [0, 0.72, 0.31], [0, 0.95, 0.3], [0, 1.06, 0.33]], [0.12, 0.085, 0.075, 0.08], 9);
  b.move(0, 1.1, 0.36, () => b.ball(0.1, 0.095, 0.125, { detail: 2 }));
  b.use('#f28c28', still).move(0, 1.07, 0.5, () => b.ball(0.06, 0.035, 0.11));
  b.use('#1f1a18', still);
  for (const s of [-1, 1]) b.move(s * 0.085, 1.13, 0.41, () => b.ball(0.017));
  b.use('#f28c28', still);
  for (const s of [-1, 1]) { b.tube([[s * 0.1, 0.26, 0], [s * 0.1, 0.03, 0.02]], 0.022, 5); b.move(s * 0.1, 0.02, 0.07, () => b.ball(0.07, 0.018, 0.1)); }
  b.use('#f1f1ec', still);
  for (const s of [-1, 1]) b.move(s * 0.21, 0.47, -0.08, () => b.turn(s * 0.1, () => b.ball(0.06, 0.14, 0.28, { detail: 2 })));
  return b.build(0.35);
};
const duck = (): MeshData => {
  const b = new Builder(851);
  b.use('#f6d13c', still).move(0, 0.1, 0, () => b.ball(0.19, 0.15, 0.25, { detail: 2 }));
  b.move(0, 0.31, 0.15, () => b.ball(0.115, 0.11, 0.12, { detail: 2 }));
  b.move(0, 0.18, -0.24, () => b.pitch(-0.7, () => b.ball(0.07, 0.04, 0.1)));
  b.use('#f28c28', still).move(0, 0.29, 0.28, () => b.ball(0.05, 0.025, 0.065));
  b.use('#1f1a18', still);
  for (const s of [-1, 1]) b.move(s * 0.07, 0.34, 0.23, () => b.ball(0.016));
  return b.build(0.2);
};
const cat = (): MeshData => {
  const b = new Builder(852);
  b.use('#e8963a', { vary: 0.02, snow: 0 });
  b.move(0, 0.24, -0.02, () => b.ball(0.16, 0.2, 0.2, { detail: 2 }));
  b.move(0, 0.38, 0.06, () => b.ball(0.12, 0.17, 0.11, { detail: 2 }));
  b.move(0, 0.62, 0.1, () => { b.ball(0.18, 0.155, 0.155, { detail: 2 }); for (const s of [-1, 1]) b.move(s * 0.11, 0.15, 0, () => b.lathe([[0.065, 0], [0, 0.12]], 4)); });
  b.tube([[0, 0.12, -0.18], [0.16, 0.08, -0.3], [0.32, 0.1, -0.18], [0.34, 0.16, 0]], [0.045, 0.045, 0.042, 0.03], 7);
  for (const s of [-1, 1]) b.move(s * 0.07, 0.1, 0.13, () => { b.tube([[0, 0.22, -0.02], [0, 0, 0]], 0.045, 7); b.move(0, -0.06, 0.03, () => b.ball(0.055, 0.04, 0.07)); });
  b.use('#fff3dd', still).move(0, 0.57, 0.225, () => b.ball(0.075, 0.05, 0.05));
  b.move(0, 0.37, 0.145, () => b.ball(0.07, 0.1, 0.04));
  b.use('#c96a5a', still).move(0, 0.6, 0.275, () => b.ball(0.018, 0.014, 0.012));
  b.use('#2c1d18', still);
  for (const s of [-1, 1]) b.move(s * 0.075, 0.645, 0.235, () => b.ball(0.02, 0.028, 0.014));
  return b.build(0.35);
};
const cow = (): MeshData => {
  const b = new Builder(853);
  b.use('#fdf6ea', { vary: 0.01, snow: 0 }).move(0, 0.98, -0.05, () => b.ball(0.5, 0.48, 0.85, { detail: 3 }));
  b.use('#4a3a33', still);
  for (const [x, y, z, r] of [[0.42, 1.15, 0.2, 0.26], [-0.44, 1.05, -0.3, 0.3], [0.3, 1.36, -0.45, 0.24], [-0.25, 1.38, 0.35, 0.2]] as const) b.move(x, y, z, () => b.ball(r * 0.6, r, r, { detail: 1 }));
  b.use('#fdf6ea', still);
  for (const x of [-0.27, 0.27]) for (const z of [-0.55, 0.45]) { b.move(x, 0.12, z, () => b.cylinder(0.12, 0.13, 0.6, 9)); }
  b.use('#4a3a33', still);
  for (const x of [-0.27, 0.27]) for (const z of [-0.55, 0.45]) b.move(x, 0, z, () => b.cylinder(0.14, 0.12, 0.14, 9));
  b.use('#ffb3b8', still).move(0, 0.58, -0.3, () => b.ball(0.2, 0.14, 0.22));
  b.use('#fdf6ea', still).move(0, 1.4, 0.92, () => b.ball(0.3, 0.32, 0.34, { detail: 2 }));
  b.use('#ffc2bd', still).move(0, 1.26, 1.18, () => b.ball(0.25, 0.18, 0.16, { detail: 2 }));
  b.use('#8a4a4a', still);
  for (const s of [-1, 1]) b.move(s * 0.09, 1.3, 1.32, () => b.ball(0.028));
  b.use('#1f1a18', still);
  for (const s of [-1, 1]) b.move(s * 0.16, 1.5, 1.2, () => b.ball(0.04, 0.055, 0.03));
  b.use('#4a3a33', still);
  for (const s of [-1, 1]) b.move(s * 0.38, 1.5, 0.88, () => b.roll(s * -0.2, () => b.ball(0.18, 0.08, 0.05)));
  b.use('#efe0bd', still);
  for (const s of [-1, 1]) b.tube([[s * 0.17, 1.66, 0.88], [s * 0.3, 1.78, 0.9], [s * 0.31, 1.92, 0.94]], [0.05, 0.04, 0.01], 6);
  b.use('#e0b24a', still).move(0, 1.02, 0.98, () => b.lathe([[0.1, 0], [0.08, 0.12], [0, 0.16]], 8));
  return b.build(0.35);
};
const gnome = (): MeshData => {
  const b = new Builder(854);
  b.use('#3f77b5', still).lathe([[0.2, 0], [0.24, 0.04], [0.2, 0.34], [0.12, 0.44], [0, 0.44]], 12);
  b.use('#5b3a22', still).move(0, 0.16, 0, () => b.lathe([[0.226, 0], [0.235, 0.01], [0.228, 0.06], [0.215, 0.07]], 12));
  b.use('#f3c29b', still).move(0, 0.52, 0.02, () => b.ball(0.15, 0.14, 0.14, { detail: 2 }));
  b.move(0, 0.51, 0.17, () => b.ball(0.045));
  b.use('#ffffff', still).move(0, 0.38, 0.1, () => b.ball(0.15, 0.2, 0.09, { detail: 2 }));
  b.use('#d9402f', still).move(0, 0.56, 0, () => b.lathe([[0.17, 0], [0.18, 0.02], [0.1, 0.26], [0, 0.5]], 12));
  b.use('#1f1a18', still);
  for (const s of [-1, 1]) b.move(s * 0.055, 0.55, 0.145, () => b.ball(0.016, 0.022, 0.01));
  b.use('#6b4a30', still);
  for (const s of [-1, 1]) b.move(s * 0.09, 0.02, 0.17, () => b.ball(0.08, 0.05, 0.12));
  return b.build(0.3);
};

// ------------------------------------------------------ things to carry
// Their middle is at the origin, so that they roll and fly properly.

const pie = (): MeshData => {
  const b = new Builder(860);
  b.use('#c9d0d6', still).move(0, -0.09, 0, () => b.lathe([[0, 0], [0.22, 0], [0.3, 0.1]], 16));
  b.use('#b5304f', still).move(0, 0.01, 0, () => b.lathe([[0.27, 0], [0, 0.03]], 16));
  b.use('#dca052', { vary: 0.03, snow: 0 });
  ring(14, 0.28, (x, z, a) => b.move(x, 0.02, z, () => b.turn(a, () => b.ball(0.07, 0.045, 0.05))));
  for (let k = -2; k <= 2; k++) {
    const w = Math.sqrt(1 - (k / 2.8) ** 2) * 0.52;
    b.move(k * 0.095, 0.04, 0, () => b.box(0.045, 0.025, w, { bevel: 0, middle: true }));
    b.move(0, 0.05, k * 0.095, () => b.box(w, 0.025, 0.045, { bevel: 0, middle: true }));
  }
  return b.build(0.2);
};
const cheese = (): MeshData => {
  const b = new Builder(861);
  b.use('#f2c23c', { vary: 0.01, snow: 0 }).move(0, -0.22, 0, () => b.lathe([[0, 0], [0.62, 0], [0.68, 0.06], [0.68, 0.38], [0.62, 0.44], [0, 0.44]], 24));
  b.use('#d9a02a', still);
  for (const [a, y, r] of [[0.4, 0.05, 0.09], [1.6, -0.06, 0.07], [2.7, 0.06, 0.1], [4, -0.04, 0.08], [5.2, 0.07, 0.07]] as const) b.move(Math.sin(a) * 0.67, y, Math.cos(a) * 0.67, () => b.turn(a, () => b.ball(r, r, 0.02)));
  b.use('#d8402f', still).move(0, 0.222, 0, () => b.lathe([[0.3, 0], [0, 0.006]], 16));
  return b.build(0.2);
};
const fish = (): MeshData => {
  const b = new Builder(862);
  b.use('#5ab0d6', { vary: 0, snow: 0 }).ball(0.11, 0.17, 0.32, { detail: 2 });
  b.use('#dff2fa', still).move(0, -0.05, 0.02, () => b.ball(0.095, 0.13, 0.28, { detail: 2 }));
  b.use('#3d8cb8', still).move(0, 0, -0.38, () => b.turn(Math.PI / 2, () => b.slab([[-0.08, 0], [0.12, 0.19], [0.07, 0], [0.12, -0.19]], 0.03)));
  b.move(0, 0.17, -0.03, () => b.turn(Math.PI / 2, () => b.slab([[-0.14, 0], [0.12, 0], [0.08, 0.1]], 0.025)));
  b.use('#ffffff', still);
  for (const s of [-1, 1]) b.move(s * 0.075, 0.05, 0.2, () => b.ball(0.035, 0.04, 0.035));
  b.use('#1f1a18', still);
  for (const s of [-1, 1]) b.move(s * 0.1, 0.05, 0.215, () => b.ball(0.016, 0.02, 0.018));
  return b.build(0.15);
};
const oldBoot = (): MeshData => {
  const b = new Builder(863);
  b.use('#7a5236', { vary: 0.05, snow: 0 }).tube([[0, 0.28, -0.08], [0, 0, -0.08], [0, -0.1, -0.05]], [0.12, 0.11, 0.11], 10);
  b.move(0, -0.12, 0.08, () => b.ball(0.11, 0.09, 0.2, { detail: 2 }));
  b.use('#4a3220', still).move(0, -0.2, 0.03, () => b.box(0.2, 0.05, 0.44, { bevel: 0.02 }));
  return b.build(0.3);
};
const tomato = (): MeshData => {
  const b = new Builder(864);
  b.use('#e23b2a', still).ball(0.14, 0.12, 0.14, { detail: 2 });
  b.use('#5b9a3c', still);
  for (let k = 0; k < 5; k++) b.blade([0, 0.11, 0], [Math.sin(k * 1.257), 0.15, Math.cos(k * 1.257)], 0.09, 0.04, [0, 1, 0], 1, 0, 0.01);
  return b.build(0.1);
};
const apple = (): MeshData => {
  const b = new Builder(865);
  b.use('#c9d23c', still).ball(0.13, 0.125, 0.13, { detail: 2 });
  b.use('#e2553a', still).move(0.03, 0.015, 0.02, () => b.ball(0.12, 0.115, 0.12, { detail: 2 }));
  b.use('#6b4a30', still).tube([[0, 0.1, 0], [0.02, 0.18, 0]], 0.012, 4);
  b.use('#5b9a3c', still).blade([0.01, 0.15, 0], [1, 0.4, 0.2], 0.11, 0.06, [0, 1, 0], 1, 0);
  return b.build(0.1);
};
const carrot = (): MeshData => {
  const b = new Builder(866);
  b.use('#ef7f26', { vary: 0, snow: 0 }).pitch(Math.PI / 2, () => b.move(0, -0.2, 0, () => b.lathe([[0, -0.08], [0.05, 0.1], [0.08, 0.32], [0.05, 0.38], [0, 0.38]], 10)));
  b.use('#5b9a3c', still);
  for (let k = 0; k < 5; k++) b.blade([0, 0, 0.17], [Math.sin(k * 1.26) * 0.4, Math.cos(k * 1.26) * 0.4, 1], 0.22, 0.05, [0, 1, 0], 1, 0.01);
  return b.build(0.1);
};
const pumpkin = (): MeshData => {
  const b = new Builder(867);
  b.use('#ee8a2c', { vary: 0, snow: 0.2 }).ball(0.42, 0.34, 0.42, { detail: 3, shape: (v) => 1 - Math.abs(Math.cos(Math.atan2(v[0], v[2]) * 4)) ** 8 * 0.09 * (1 - v[1] * v[1]) });
  b.use('#6d8c3a', still).tube([[0, 0.28, 0], [0.02, 0.42, 0.01], [0.09, 0.48, 0.03]], [0.06, 0.045, 0.04], 7);
  return b.build(0.2);
};
const bucket = (): MeshData => {
  const b = new Builder(868);
  b.use('#9fb0ba', { vary: 0.02, snow: 0 }).move(0, -0.2, 0, () => b.lathe([[0, 0], [0.17, 0], [0.24, 0.38], [0.22, 0.38], [0.16, 0.04], [0, 0.04]], 14));
  b.use('#6b7a84', still);
  for (const y of [-0.12, 0.1]) b.move(0, y, 0, () => b.lathe([[0.19 + (y + 0.2) * 0.18, 0], [0.2 + (y + 0.2) * 0.18, 0.03]], 14));
  b.tube([[-0.23, 0.16, 0], [-0.17, 0.36, 0], [0, 0.42, 0], [0.17, 0.36, 0], [0.23, 0.16, 0]], 0.014, 5);
  return b.build(0.3);
};
const crate = (): MeshData => {
  const b = new Builder(869);
  for (const s of [-1, 1]) {
    for (let k = 0; k < 4; k++) {
      b.use(k % 2 ? WOOD_PALE : '#bb8d58', { vary: 0.07 });
      b.move(0, -0.375 + k * 0.25, s * 0.47, () => b.box(0.98, 0.24, 0.07, { bevel: 0.015, middle: true }));
      b.move(s * 0.47, -0.375 + k * 0.25, 0, () => b.box(0.07, 0.24, 0.98, { bevel: 0.015, middle: true }));
      b.move(-0.375 + k * 0.25, s * 0.47, 0, () => b.box(0.24, 0.07, 0.98, { bevel: 0.015, middle: true }));
    }
  }
  b.use(WOOD, { vary: 0.04 });
  for (const a of [-1, 1]) for (const c of [-1, 1]) {
    b.move(a * 0.45, 0, c * 0.45, () => b.box(0.14, 1.04, 0.14, { bevel: 0.02, middle: true }));
    b.move(a * 0.45, c * 0.45, 0, () => b.box(0.14, 0.14, 1.04, { bevel: 0.02, middle: true }));
    b.move(0, a * 0.45, c * 0.45, () => b.box(1.04, 0.14, 0.14, { bevel: 0.02, middle: true }));
  }
  for (const s of [-1, 1]) b.move(0, 0, s * 0.5, () => b.roll(0.78, () => b.box(0.12, 1.1, 0.05, { bevel: 0.01, middle: true })));
  return b.build(0.3);
};
const keg = (): MeshData => {
  const b = new Builder(870);
  b.use(WOOD, { vary: 0.07 }).move(0, -0.5, 0, () => b.lathe([[0, 0], [0.33, 0], [0.42, 0.3], [0.42, 0.7], [0.33, 1], [0.28, 1], [0.28, 0.94], [0, 0.94]], 14, { smooth: false }));
  b.use('#6b7075', { snow: 0.3 });
  for (const y of [-0.3, 0.2]) b.move(0, y, 0, () => b.lathe([[0.4, 0], [0.435, 0.01], [0.435, 0.09], [0.4, 0.1]], 14));
  return b.build(0.3);
};
const underpants = (): MeshData => {
  const b = new Builder(871);
  b.use('#ffffff', { vary: 0.02, snow: 0, sway: 0.01 }).slab([[-0.3, 0.2], [-0.34, -0.14], [-0.08, -0.2], [0, -0.04], [0.08, -0.2], [0.34, -0.14], [0.3, 0.2]], 0.1);
  b.use('#e4482e', still).move(0, 0.2, 0, () => b.box(0.62, 0.07, 0.14, { bevel: 0.01, middle: true }));
  for (const [x, y] of [[-0.18, 0.05], [0.16, 0.02], [0.02, 0.1], [-0.22, -0.09], [0.23, -0.09]]) for (const s of [-1, 1]) b.move(x, y, s * 0.052, () => b.ball(0.035, 0.035, 0.006));
  return b.build(0.1);
};
const topHat = (): MeshData => {
  const b = new Builder(872);
  b.use('#3b3350', { vary: 0, snow: 0 }).move(0, -0.18, 0, () => b.lathe([[0.2, 0.02], [0.38, 0.02], [0.41, 0.06], [0.38, 0.08], [0.23, 0.06], [0.215, 0.3], [0.255, 0.48], [0.24, 0.5], [0, 0.49]], 20));
  b.use('#e4482e', still).move(0, -0.11, 0, () => b.lathe([[0.226, 0], [0.24, 0.01], [0.23, 0.1], [0.22, 0.11]], 20));
  b.use('#f5c63c', still).move(0.05, -0.05, 0.22, () => b.slab([[-0.05, -0.045], [0.05, -0.045], [0.05, 0.045], [-0.05, 0.045]], 0.03));
  return b.build(0.2);
};
const kepi = (): MeshData => {
  const b = new Builder(873);
  b.use('#2f4a86', { vary: 0, snow: 0 }).move(0, -0.12, 0, () => b.lathe([[0.235, 0], [0.24, 0.03], [0.21, 0.22], [0.19, 0.24], [0, 0.23]], 18));
  b.use('#e0b24a', still).move(0, -0.1, 0, () => b.lathe([[0.24, 0], [0.245, 0.01], [0.24, 0.05], [0.23, 0.055]], 18));
  b.use('#1f2433', still).move(0, -0.11, 0.2, () => b.pitch(0.25, () => b.ball(0.2, 0.02, 0.14)));
  b.use('#e4482e', still).move(0, 0.15, 0.05, () => b.ball(0.045));
  return b.build(0.2);
};
const crown = (): MeshData => {
  const b = new Builder(874);
  b.use('#f5c63c', still).move(0, -0.1, 0, () => b.lathe([[0.21, 0], [0.225, 0.01], [0.225, 0.09], [0.205, 0.1]], 18));
  ring(7, 0.215, (x, z, a, k) => {
    b.use('#f5c63c', still).move(x, -0.03, z, () => b.turn(a, () => b.slab([[-0.09, 0], [0.09, 0], [0, 0.2]], 0.03)));
    b.use(['#e4482e', '#4f86c6', '#76b041'][k % 3], still).move(x * 1.05, -0.055, z * 1.05, () => b.ball(0.028));
    b.use('#fff3dd', still).move(x, 0.18, z, () => b.ball(0.03));
  });
  return b.build(0.1);
};
const trophy = (): MeshData => {
  const b = new Builder(875);
  b.use('#f5c63c', still).move(0, -0.35, 0, () => b.lathe([[0.2, 0], [0.2, 0.08], [0.06, 0.14], [0.05, 0.28], [0.12, 0.34], [0.25, 0.5], [0.28, 0.75], [0.25, 0.75], [0.1, 0.42], [0, 0.4]], 18));
  for (const s of [-1, 1]) b.tube([[s * 0.25, 0.32, 0], [s * 0.42, 0.28, 0], [s * 0.38, 0.1, 0], [s * 0.18, 0.06, 0]], 0.03, 6);
  b.use('#7a5236', still).move(0, -0.42, 0, () => b.box(0.44, 0.12, 0.44, { bevel: 0.02 }));
  return b.build(0.2);
};
const cowbell = (): MeshData => {
  const b = new Builder(876);
  b.use('#d9a53a', still).move(0, -0.16, 0, () => b.lathe([[0.17, 0], [0.15, 0.02], [0.1, 0.24], [0, 0.27]], 8));
  b.use('#7a5236', still).tube([[-0.06, 0.08, 0], [0, 0.2, 0], [0.06, 0.08, 0]], 0.022, 5);
  b.use('#5b4a2a', still).move(0, -0.17, 0, () => b.ball(0.045));
  return b.build(0.2);
};
const button = (): MeshData => {
  const b = new Builder(877);
  b.pitch(Math.PI / 2, () => {
    b.use('#f7c534', { glow: 0, vary: 0, snow: 0 }).move(0, -0.045, 0, () => b.lathe([[0, 0], [0.26, 0], [0.3, 0.045], [0.26, 0.09], [0.21, 0.09], [0.19, 0.06], [0, 0.06]], 22));
    b.use('#8a5a12', still);
    for (const x of [-1, 1]) for (const z of [-1, 1]) for (const y of [-0.047, 0.018]) b.move(x * 0.07, y, z * 0.07, () => b.lathe([[0.034, 0], [0, 0.004]], 8));
  });
  return b.build(0);
};
const rocket = (): MeshData => {
  const b = new Builder(878);
  b.use('#b98a52', still).move(0, -0.75, 0, () => b.cylinder(0.018, 0.018, 1.1, 5));
  for (let k = 0; k < 4; k++) b.use(k % 2 ? '#fff3dd' : '#4f86c6', still).move(0, -0.05 + k * 0.13, 0, () => b.cylinder(0.1, 0.1, 0.13, 12));
  b.use('#e4482e', still).move(0, 0.47, 0, () => b.lathe([[0.13, 0], [0.13, 0.03], [0, 0.26]], 12));
  return b.build(0.1);
};
const shovel = (): MeshData => {
  const b = new Builder(879);
  b.use(WOOD_PALE, still).tube([[0, -0.1, 0], [0, 0.75, 0]], 0.028, 7);
  b.tube([[-0.11, 0.78, 0], [0.11, 0.78, 0]], 0.028, 6);
  b.use('#8b939b', still).move(0, -0.28, 0, () => b.slab([[-0.13, 0.2], [0.13, 0.2], [0.13, -0.05], [0, -0.2], [-0.13, -0.05]], 0.03));
  return b.build(0.1);
};
const horn = (): MeshData => {
  const b = new Builder(880);
  b.use('#e8d7b0', still).tube([[0, -0.12, -0.3], [0, -0.14, -0.1], [0, -0.05, 0.12], [0, 0.14, 0.26]], [0.025, 0.05, 0.09, 0.15], 12);
  b.use('#c8442c', still).tube([[0, -0.14, -0.1], [0, 0.1, -0.02], [0, 0.0, 0.16]], 0.014, 5);
  return b.build(0.2);
};
const lantern = (): MeshData => {
  const b = new Builder(881);
  b.use('#4a4f55', still).move(0, -0.18, 0, () => b.cylinder(0.12, 0.12, 0.05, 10));
  b.use('#ffd27a', { glow: 2, ...still }).move(0, -0.02, 0, () => b.ball(0.09, 0.12, 0.09));
  b.use('#4a4f55', still).move(0, 0.12, 0, () => b.lathe([[0.13, 0], [0.05, 0.1], [0, 0.12]], 10));
  b.tube([[-0.1, 0.14, 0], [0, 0.3, 0], [0.1, 0.14, 0]], 0.012, 5);
  return b.build(0);
};
const moustache = (): MeshData => {
  const b = new Builder(882);
  b.use('#2c1d18', still);
  for (const s of [-1, 1]) b.tube([[0, 0, 0], [s * 0.1, -0.03, 0.01], [s * 0.2, 0, 0], [s * 0.27, 0.09, -0.02]], [0.045, 0.05, 0.03, 0.006], 7);
  return b.build(0);
};
const medal = (v: number): MeshData => {
  const b = new Builder(883 + v);
  b.use('#c8442c', still);
  for (const s of [-1, 1]) b.move(s * 0.05, 0.12, 0, () => b.roll(s * 0.35, () => b.box(0.07, 0.26, 0.015, { bevel: 0, middle: true })));
  b.pitch(Math.PI / 2, () => b.use(['#f5c63c', '#cfd8e0', '#cd8b56'][v], still).move(0, -0.02, 0.05, () => b.lathe([[0, 0], [0.1, 0], [0.11, 0.02], [0.1, 0.04], [0.08, 0.04], [0.075, 0.03], [0, 0.03]], 16)));
  return b.build(0);
};
/** What every rascal carries: a leather bag, a rolled blanket, and the notebook sticking out. Worn on the back of a torso. */
const pack = (): MeshData => {
  const b = new Builder(891);
  const leather = { vary: 0.02, snow: 0.1 };
  b.move(0, 0.03, -0.165, () => {
    b.use('#a8683a', leather).box(0.19, 0.15, 0.085, { bevel: 0.026 });
    b.use('#8a522c', leather).move(0, 0.074, -0.012, () => b.box(0.2, 0.085, 0.092, { bevel: 0.024 }));
    for (const s of [-1, 1]) {
      b.use('#6b3d20', leather).move(s * 0.05, 0.012, -0.058, () => b.box(0.018, 0.12, 0.008, { bevel: 0.003 }));
      b.use('#f0c75e', { vary: 0, snow: 0 }).move(s * 0.05, 0.055, -0.064, () => b.box(0.028, 0.026, 0.008, { bevel: 0.004, middle: true }));
      b.use('#b8763f', leather).move(s * 0.105, 0.012, 0, () => b.box(0.034, 0.075, 0.062, { bevel: 0.014 }));
    }
    // The blanket, striped, with its two straps.
    b.move(0, 0.186, -0.002, () => b.roll(Math.PI / 2, () => {
      b.use('#4f9fb0', { vary: 0.02, snow: 0.1 }).lathe([[0, -0.125], [0.03, -0.125], [0.042, -0.115], [0.042, 0.115], [0.03, 0.125], [0, 0.125]], 14);
      b.use('#fff3dd', { vary: 0, snow: 0.1 });
      for (const y of [-0.095, 0.07]) b.move(0, y, 0, () => b.lathe([[0.041, 0], [0.0435, 0.003], [0.0435, 0.022], [0.041, 0.025]], 14));
      b.use('#6b3d20', leather);
      for (const y of [-0.052, 0.036]) b.move(0, y, 0, () => b.lathe([[0.042, 0], [0.047, 0.002], [0.047, 0.014], [0.042, 0.016]], 14));
    }));
    // The notebook of mischief.
    b.use('#e4442e', { vary: 0, snow: 0 }).move(0.108, 0.09, 0.004, () => b.roll(-0.16, () => b.box(0.018, 0.092, 0.062, { bevel: 0.004 })));
    b.use('#fff8e2', { vary: 0, snow: 0 }).move(0.108, 0.093, 0.007, () => b.roll(-0.16, () => b.box(0.012, 0.094, 0.06, { bevel: 0.002 })));
  });
  b.use('#7a4726', leather);
  for (const s of [-1, 1]) {
    b.tube([[s * 0.07, 0.17, -0.125], [s * 0.078, 0.25, -0.05], [s * 0.076, 0.238, 0.055], [s * 0.082, 0.15, 0.115], [s * 0.1, 0.06, 0.1], [s * 0.115, 0.05, 0]], 0.0125, 5);
  }
  return b.build(0.35);
};
/** A cape for the children, tied at the neck, hanging behind. */
const cape = (): MeshData => {
  const b = new Builder(890);
  b.use('#ffffff', { tint: 1, vary: 0, snow: 0 });
  const rows: ReadonlyArray<readonly [number, number, number]> = [[0.2, 0.07, -0.075], [0.12, 0.13, -0.14], [0, 0.165, -0.19], [-0.13, 0.19, -0.225]];
  const cols = 6;
  const at = (r: number, c: number): Vec3 => {
    const [y, w, z] = rows[r];
    const f = (c / cols) * 2 - 1;
    return [f * w, y - (r === 3 ? Math.abs(Math.sin(c * 1.6)) * 0.02 : 0), z + f * f * (0.05 + r * 0.02) + (r > 0 ? Math.sin(c * 2.1) * 0.008 * r : 0)];
  };
  for (let r = 1; r < rows.length; r++) for (let c = 0; c < cols; c++) {
    const q = [at(r - 1, c), at(r - 1, c + 1), at(r, c + 1), at(r, c)];
    b.face(q, 1);
    b.face([...q].reverse(), 0.9);
  }
  b.use('#f5c63c', still).move(0, 0.225, 0.075, () => b.ball(0.022));
  return b.build(0);
};
const mask = (): MeshData => {
  const b = new Builder(891);
  b.use('#2c2430', still).move(0, 0.2, 0.004, () => b.lathe([[0.226, -0.035], [0.234, -0.03], [0.234, 0.035], [0.226, 0.04]], 24));
  b.use('#ffffff', still);
  for (const s of [-1, 1]) b.move(s * 0.077, 0.2, 0.218, () => b.turn(s * 0.36, () => b.ball(0.036, 0.034, 0.012, { detail: 2 })));
  return b.build(0);
};
/** A plain white disc and a soft ball: shadows, bubbles, targets on the ground. */
const disc = (): MeshData => { const b = new Builder(892); b.use('#ffffff', { ...still, tint: 1 }).lathe([[1, 0], [0, 0.002]], 28); return b.build(0); };
const orb = (): MeshData => { const b = new Builder(893); b.use('#ffffff', { ...still, tint: 1 }).ball(1, 1, 1, { detail: 3 }); return b.build(0); };
const block = (): MeshData => { const b = new Builder(894); b.use('#ffffff', { ...still, tint: 1 }).box(1, 1, 1, { bevel: 0.03, middle: true }); return b.build(0); };

const raft = (): MeshData => {
  const b = new Builder(895);
  for (let k = 0; k < 7; k++) b.use('#8a6446', { vary: 0.1 }).move(-1.2 + k * 0.4, 0, -1.7, () => b.pitch(Math.PI / 2, () => b.cylinder(0.2, 0.2, 3.4, 8)));
  for (const z of [-1.1, 1.1]) b.use(WOOD).move(0, 0.24, z, () => b.box(2.9, 0.1, 0.26, { bevel: 0.03, middle: true }));
  b.use(WOOD_DARK).move(0, 0.2, 0, () => b.cylinder(0.08, 0.06, 3.2, 7));
  b.use('#fff3dd', { sway: 0.01 }).move(0, 2.2, 0.05, () => b.box(1.7, 1.5, 0.03, { bevel: 0, middle: true }));
  return b.build(0.4);
};

export const EXTRA: Record<string, () => MeshData> = {
  windmill, sails, belfry, bell, rope, fountain, basin, podium, platform, noticeBoard, goal, arch, balloon, penGate, target, swordStone, sword, ufo,
  bigMushroom0: () => bigMushroom(0), bigMushroom1: () => bigMushroom(1), bigMushroom2: () => bigMushroom(2),
  cannonBase, cannonTube, chestBase, chestLid, mound, hole, giantFace, giantLids, buoy, diving, signpost, plaque, raft,
  goose, duck, cat, cow, gnome,
  pie, cheese, fish, oldBoot, tomato, apple, carrot, pumpkin, bucket, crate, keg, underpants, topHat, kepi, crown, trophy, cowbell, button, rocket, shovel, horn, lantern, moustache,
  medal0: () => medal(0), medal1: () => medal(1), medal2: () => medal(2),
  pack, cape, mask, disc, orb, block,
};
