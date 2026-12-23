import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { WOOD, WOOD_DARK, WOOD_PALE } from './lib/assets/homes.ts';

/** What stands along the farm circuit, in metres. The racers themselves are in `racers.ts`. */

const still = { vary: 0, snow: 0 } as const;
const RUBBER = '#37323a';
const STEEL = '#cfd6dc';
const IRON = '#5a6470';
const CREAM = '#fff1d6';
const RED = '#e2412e';
const YELLOW = '#ffcf4a';

const checker = (b: Builder, w: number, h: number, side: number, z: number): void => {
  const [nx, ny] = [Math.round(w / side), Math.round(h / side)];
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const [x0, y0] = [-w / 2 + (i * w) / nx, (j * h) / ny];
    const [x1, y1] = [x0 + w / nx, y0 + h / ny];
    b.use((i + j) % 2 ? '#35323c' : '#ffffff', { ...still, snow: 0 });
    b.face([[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]).face([[x1, y0, -z], [x0, y0, -z], [x0, y1, -z], [x1, y1, -z]]);
  }
};

/** Over the line: two trusses, a chequered band, and the row of lamps that keeps everybody waiting. Facing -z, where they come from. */
const GATE = 4.35;
const gantry = (): MeshData => {
  const b = new Builder(1405);
  for (const s of [-1, 1]) {
    b.use('#a9a49a', { vary: 0.05 }).move(s * GATE, 0, 0, () => b.box(0.9, 0.35, 0.9, { bevel: 0.05, taper: 0.9 }));
    b.use(RED, still);
    for (const x of [-0.2, 0.2]) for (const z of [-0.2, 0.2]) b.tube([[s * GATE + x, 0.3, z], [s * GATE + x, 5.2, z]], 0.045, 7);
    b.use(CREAM, still);
    for (let k = 0; k < 7; k++) {
      const [y, f] = [0.4 + k * 0.7, k % 2 ? 1 : -1];
      for (const z of [-0.2, 0.2]) b.tube([[s * GATE - 0.2 * f, y, z], [s * GATE + 0.2 * f, y + 0.7, z]], 0.024, 5);
      for (const x of [-0.2, 0.2]) b.tube([[s * GATE + x, y, -0.2 * f], [s * GATE + x, y + 0.7, 0.2 * f]], 0.024, 5);
    }
    // Pennants at the top.
    b.use(STEEL, still).tube([[s * GATE, 5.2, 0], [s * GATE, 7.0, 0]], 0.03, 6);
    b.use(s < 0 ? '#4aa8ff' : YELLOW, { ...still, sway: 0.1 });
    const [p, q, r]: [Vec3, Vec3, Vec3] = [[s * GATE, 7.0, 0], [s * GATE, 6.35, 0], [s * GATE + 1.2, 6.66, 0]];
    b.face([p, q, r]).face([r, q, p], 0.88);
  }
  b.use(RED, still).move(0, 4.35, 0, () => b.box(GATE * 2 + 0.7, 0.12, 0.46, { bevel: 0.02 }));
  b.move(0, 5.5, 0, () => b.box(GATE * 2 + 0.7, 0.12, 0.46, { bevel: 0.02 }));
  b.use('#35323c', still).move(0, 4.46, 0, () => b.box(GATE * 2 + 0.5, 1.05, 0.34, { bevel: 0 }));
  b.move(0, 4.47, 0, () => checker(b, GATE * 2 + 0.5, 1.03, 0.26, 0.176));
  // The box the lamps sit in: five on each face.
  b.use('#35323c', still).move(0, 3.72, 0, () => b.box(3.5, 0.66, 0.34, { bevel: 0.05 }));
  for (let k = 0; k < 5; k++) for (const s of [-1, 1]) b.use('#1f1c26', still).move(-1.28 + k * 0.64, 4.05, s * 0.175, () => b.pitch(Math.PI / 2, () => b.cylinder(0.25, 0.25, 0.02, 18)));
  for (const s of [-1, 1]) b.use(IRON, still).tube([[s * 1.5, 4.36, 0], [s * 1.5, 4.5, 0]], 0.04, 6);
  return b.build(0.35);
};
/** One lamp, both faces of the box. */
const lampOf = (color: string, seed: number) => (): MeshData => {
  const b = new Builder(seed);
  for (const s of [-1, 1]) b.use(color, { ...still, glow: 5 }).move(0, 0, s * 0.18, () => b.ball(0.2, 0.2, 0.06, { detail: 3 }));
  return b.build(0);
};

/** Old tyres, three stacks of them, for those who brake too late. */
const tyreWall = (): MeshData => {
  const b = new Builder(1408);
  for (const x of [-0.82, 0, 0.82]) for (let k = 0; k < 3; k++) {
    const pale = (k + Math.round(x + 1)) % 2 === 0;
    b.move(x + (b.random() - 0.5) * 0.06, k * 0.29, (b.random() - 0.5) * 0.08, () => b.use(pale ? '#fffaf0' : RED, { vary: 0.04, snow: 0.5 }).lathe([[0.2, 0.03], [0.34, 0], [0.42, 0.06], [0.42, 0.23], [0.34, 0.29], [0.2, 0.26]], 18, { smooth: true }));
    b.move(x, k * 0.29 + 0.2, 0, () => b.use(RUBBER, still).cylinder(0.26, 0.26, 0.02, 14));
  }
  return b.build(0.4);
};
/** Which way the road goes, for those who had not noticed. Points to +x. */
const chevrons = (): MeshData => {
  const b = new Builder(1409);
  for (const x of [-0.95, 0.95]) b.use(IRON, still).tube([[x, -0.3, 0], [x, 1.25, 0]], 0.045, 7);
  b.use(RED, still).move(0, 0.6, 0.04, () => b.box(2.5, 0.72, 0.05, { bevel: 0.015 }));
  for (const x of [-0.8, 0, 0.8]) b.move(x, 0.96, 0.068, () => {
    b.use('#fffaf0', still).face([[-0.28, -0.3, 0], [-0.02, -0.3, 0], [0.24, 0, 0], [-0.02, 0, 0]]).face([[-0.02, 0, 0], [0.24, 0, 0], [-0.02, 0.3, 0], [-0.28, 0.3, 0]]);
  });
  return b.build(0.2);
};
/** Drive over it. */
const turboPad = (): MeshData => {
  const b = new Builder(1410);
  b.use('#2b3a5e', still).box(2.2, 0.05, 2.6, { bevel: 0.02 });
  for (let k = 0; k < 3; k++) b.move(0, 0.055, -0.95 + k * 0.72, () => {
    b.use(k === 2 ? '#fff3a0' : '#ffc12e', { ...still, glow: 2 });
    b.face([[-0.9, 0, 0], [0, 0, 0.55], [0, 0, 0.1], [-0.9, 0, -0.42]]).face([[0, 0, 0.55], [0.9, 0, 0], [0.9, 0, -0.42], [0, 0, 0.1]]);
  });
  return b.build(0);
};

/** Where the machines sleep: an awning as long as the row, tools, and a stack of spare wheels. The row looks to +z. */
const LONG = 14.6;
const paddock = (): MeshData => {
  const b = new Builder(1411);
  const posts = [-1, -0.5, 0, 0.5, 1].map((k) => (k * (LONG - 0.4)) / 2);
  for (const x of posts) for (const [z, h] of [[-1.5, 3.0], [1.3, 2.5]]) b.use(WOOD, { vary: 0.05, snow: 0.3 }).move(x, -0.2, z, () => b.box(0.14, h + 0.2, 0.14, { bevel: 0.02 }));
  for (const [z, h] of [[-1.5, 3.0], [1.3, 2.5]]) b.use(WOOD_DARK, { snow: 0.3 }).move(0, h, z, () => b.box(LONG, 0.13, 0.13, { bevel: 0.02 }));
  // The cloth, in broad stripes, with a scalloped hem.
  const stripes = 20;
  for (let k = 0; k < stripes; k++) {
    const [x0, x1] = [-LONG / 2 + (k * LONG) / stripes, -LONG / 2 + ((k + 1) * LONG) / stripes];
    const color = k % 2 ? RED : '#fffaf0';
    b.use(color, { vary: 0.02, snow: 0.9 });
    const [back, front]: [[number, number], [number, number]] = [[3.17, -1.75], [2.62, 1.6]];
    b.face([[x0, front[0], front[1]], [x1, front[0], front[1]], [x1, back[0], back[1]], [x0, back[0], back[1]]]);
    b.use(color, { vary: 0.02, snow: 0 }).face([[x0, back[0] - 0.02, back[1]], [x1, back[0] - 0.02, back[1]], [x1, front[0] - 0.02, front[1]], [x0, front[0] - 0.02, front[1]]], 0.8);
    const mid = (x0 + x1) / 2;
    const hem: Vec3[] = [[x0, front[0], front[1]], [x0, front[0] - 0.22, front[1] + 0.02], [mid, front[0] - 0.36, front[1] + 0.03], [x1, front[0] - 0.22, front[1] + 0.02], [x1, front[0], front[1]]];
    b.face(hem).face([...hem].reverse(), 0.85);
  }
  // The bench along the back, and what lies on it.
  b.use(WOOD_PALE, { vary: 0.06, snow: 0 }).move(0, 0.82, -1.35, () => b.box(LONG - 0.8, 0.07, 0.5, { bevel: 0.015 }));
  for (const x of [-6.2, -2.1, 2.1, 6.2]) b.use(WOOD_DARK, still).move(x, 0, -1.35, () => b.box(0.1, 0.83, 0.42, { bevel: 0.01 }));
  for (const [x, c] of [[-5.2, RED], [1.1, '#3f7fb0'], [4.9, '#3f9a86']] as const) b.move(x, 0.89, -1.36, () => {
    b.use(c, still).box(0.56, 0.24, 0.28, { bevel: 0.02 });
    b.use(STEEL, still).tube([[-0.14, 0.24, 0], [-0.14, 0.31, 0], [0.14, 0.31, 0], [0.14, 0.24, 0]], 0.013, 5);
  });
  for (const [x, y, lean] of [[-3.4, 0.9, 0], [-3.4, 1.06, 0], [-2.85, 0.9, 0.05], [6.4, 0.9, 0]]) b.move(x, y, -1.36, () => b.turn(lean, () => b.use(RUBBER, still).lathe([[0.1, 0], [0.2, 0], [0.23, 0.04], [0.23, 0.12], [0.2, 0.16], [0.1, 0.16]], 16, { smooth: true })));
  // Cans of something that smells of racing.
  for (const [x, c] of [[-0.6, YELLOW], [-0.25, RED], [2.9, YELLOW]] as const) b.move(x, 0.89, -1.3, () => b.use(c, still).cylinder(0.09, 0.09, 0.22, 12).use(STEEL, still).move(0, 0.22, 0, () => b.cylinder(0.07, 0.03, 0.04, 10)));
  // Spanners on the wall of planks behind.
  b.use('#8a6a4a', { vary: 0.07, snow: 0 });
  for (let k = 0; k < 24; k++) b.move(-LONG / 2 + 0.3 + (k * (LONG - 0.6)) / 23, 0, -1.62, () => b.box(0.63, 2.1 + (k % 3) * 0.04, 0.05, { bevel: 0.01 }));
  for (let k = 0; k < 9; k++) b.move(-4.4 + k * 1.1, 1.5, -1.58, () => b.roll(0.2 - (k % 3) * 0.2, () => { b.use(STEEL, still).box(0.045, 0.34, 0.02, { bevel: 0 }); b.move(0, 0.36, 0, () => b.pitch(Math.PI / 2, () => b.cylinder(0.06, 0.06, 0.02, 10))); }));
  // Lines on the ground: one bay each.
  for (let k = 0; k <= 8; k++) b.use('#fffaf0', still).move((k - 4) * 1.75, 0.0, 0.35, () => b.box(0.07, 0.03, 2.3, { bevel: 0 }));
  return b.build(0.4);
};
export const paddockBody = (): MeshData => {
  const b = new Builder(1);
  b.use('#ffffff').move(0, 0, -1.45, () => b.box(LONG - 0.6, 0.9, 0.5, { bevel: 0 }));
  b.move(0, 0, -1.62, () => b.box(LONG - 0.2, 2.1, 0.08, { bevel: 0 }));
  for (const k of [-1, -0.5, 0, 0.5, 1]) b.move((k * (LONG - 0.4)) / 2, 0, 1.3, () => b.box(0.14, 2.5, 0.14, { bevel: 0 }));
  const roof: Vec3[] = [[-LONG / 2, 2.62, 1.6], [LONG / 2, 2.62, 1.6], [LONG / 2, 3.17, -1.75], [-LONG / 2, 3.17, -1.75]];
  b.face(roof).face([...roof].reverse());
  return b.build(0);
};

/** Three steps to watch from. */
const bleachers = (): MeshData => {
  const b = new Builder(1412);
  for (let k = 0; k < 3; k++) {
    const [y, z] = [0.36 + k * 0.4, 0.75 - k * 0.72];
    for (let j = 0; j < 2; j++) b.use(j ? WOOD_PALE : '#bd8f5c', { vary: 0.06, snow: 0.7 }).move(0, y, z - 0.13 + j * 0.27, () => b.box(5.6, 0.06, 0.25, { bevel: 0.012 }));
    if (k) b.use(WOOD_DARK, { snow: 0.4 }).move(0, y - 0.24, z + 0.42, () => b.box(5.6, 0.05, 0.3, { bevel: 0.01 }));
  }
  for (const x of [-2.6, 0, 2.6]) {
    b.use(WOOD, { vary: 0.05, snow: 0.2 });
    for (let k = 0; k < 3; k++) b.move(x, -0.2, 0.75 - k * 0.72, () => b.box(0.12, 0.56 + k * 0.4, 0.4, { bevel: 0.015 }));
    b.tube([[x, 0.0, 1.0], [x, 1.1, -0.85]], 0.05, 6);
  }
  // The rail at the back, with its little flags.
  b.use(WOOD_DARK, { snow: 0.4 }).tube([[-2.7, 1.95, -0.98], [2.7, 1.95, -0.98]], 0.045, 7);
  for (const x of [-2.7, 0, 2.7]) b.tube([[x, 0, -0.98], [x, 1.95, -0.98]], 0.05, 7);
  [RED, YELLOW, '#4aa8ff', '#5cb85a', RED, YELLOW, '#4aa8ff', '#5cb85a'].forEach((c, k) => {
    const x = -2.4 + k * 0.68;
    const f: Vec3[] = [[x - 0.15, 1.92, -0.95], [x, 1.55, -0.94], [x + 0.15, 1.92, -0.95]];
    b.use(c, { ...still, sway: 0.03 }).face(f).face([...f].reverse(), 0.88);
  });
  return b.build(0.4);
};

export const KARTS: Record<string, () => MeshData> = {
  gantry, gantryRed: lampOf('#ff3b2a', 1406), gantryGreen: lampOf('#4cff6a', 1407),
  tyreWall, chevrons, turboPad, paddock, bleachers,
};
