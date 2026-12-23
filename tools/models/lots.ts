import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { at, badge, box, bulb, CREAM, FLASHY, GOLD, ring, still } from './casino.ts';

/** What the casino gives away. Hats and outfits follow `lib/assets/people.ts`, one unit tall; the rest is in metres. */

// ------------------------------------------------------------ the hats

/** Placed on a head like those of `people.ts`: skull at 0.205 above the neck, brims near 0.3. */
const hats: Record<string, (b: Builder) => void> = {
  visor: (b) => b.pitch(-0.06, () => {
    b.use('#1f7d5c', still).move(0, 0.285, -0.01, () => b.lathe([[0.228, 0], [0.243, 0.005], [0.243, 0.06], [0.228, 0.065]], 20));
    b.use('#4fd08a', { ...still, glow: 5 });
    const rim = (r: number, y: number, a: number): Vec3 => [Math.sin(a) * r, y, Math.cos(a) * r - 0.01];
    const far = (a: number): number => 0.24 + 0.19 * Math.cos(a * 1.25);
    for (let k = 0; k < 12; k++) {
      const [a0, a1] = [-1.25 + k * 0.2083, -1.25 + (k + 1) * 0.2083];
      const q = [rim(0.24, 0.3, a0), rim(far(a0), 0.262, a0), rim(far(a1), 0.262, a1), rim(0.24, 0.3, a1)];
      b.face(q).face([...q].reverse(), 0.8);
    }
    b.move(0, 0.315, 0.235, () => badge(b, 0.032));
  }),
  party: (b) => b.move(0.02, 0.36, -0.01, () => b.roll(-0.1, () => {
    b.use('#ff6fa8', still).lathe([[0.15, 0], [0.155, 0.01], [0.004, 0.42]], 18);
    for (let k = 0; k < 3; k++) b.use(['#ffd84a', '#5fd0ff', '#8be06a'][k], still).move(0, 0.055 + k * 0.105, 0, () => b.lathe([[0.137 - k * 0.0385, 0], [0.141 - k * 0.0385, 0.006], [0.128 - k * 0.0385, 0.034], [0.122 - k * 0.0385, 0.036]], 18));
    for (let k = 0; k < 9; k++) b.use(FLASHY[k % 5], { ...still, sway: 0.02 }).blade([0, 0.41, 0], [Math.sin(k * 0.7), 0.9, Math.cos(k * 0.7)], 0.13, 0.035, [0, 1, 0], 1, 0.02, 0.05);
    ring(12, 0.148, (x, z) => b.use(CREAM, still).move(x, 0.01, z, () => b.ball(0.021)));
  })),
  chef: (b) => {
    b.use('#ffffff', still).move(0, 0.29, -0.01, () => b.lathe([[0.222, 0], [0.234, 0.005], [0.226, 0.13], [0.21, 0.135]], 20));
    ring(7, 0.15, (x, z, _, k) => b.use(k % 2 ? '#ffffff' : '#f4f0ea', still).move(x, 0.49, z - 0.01, () => b.ball(0.125, 0.125, 0.125, { detail: 2 })));
    b.use('#ffffff', still).move(0, 0.56, -0.01, () => b.ball(0.15, 0.12, 0.15, { detail: 2 }));
    ring(20, 1, (x, z) => b.use('#e2dccf', still).tube([[x * 0.233, 0.3, z * 0.233 - 0.01], [x * 0.229, 0.41, z * 0.229 - 0.01]], 0.004, 3));
  },
  propeller: (b) => {
    for (let k = 0; k < 6; k++) {
      const wedge: Vec3[][] = ([[0.24, 0], [0.228, 0.08], [0.17, 0.15], [0.09, 0.188], [0.0, 0.2]] as const).map(([r, y]) => Array.from({ length: 4 }, (_, j): Vec3 => at(((k + j / 3) / 6) * Math.PI * 2, r, y)));
      b.move(0, 0.29, -0.01, () => b.use('#ffffff', still).skin(wedge, () => ['#e4302a', '#ffd84a', '#3f8fd0', '#5fae5a', '#ff8a3c', '#8a4fa8'][k]));
    }
    b.use('#3f8fd0', still).move(0, 0.3, 0.2, () => b.pitch(0.22, () => b.ball(0.18, 0.018, 0.14, { detail: 2 })));
    b.use('#8b939b', still).move(0, 0.48, -0.01, () => b.cylinder(0.012, 0.012, 0.075, 6));
    b.move(0, 0.55, -0.01, () => {
      for (const s of [-1, 1]) b.use(s > 0 ? '#ff5a4a' : '#ffd84a', still).move(s * 0.1, 0, 0, () => b.pitch(s * 0.45, () => b.ball(0.1, 0.009, 0.036, { detail: 2 })));
      b.use('#3f8fd0', still).ball(0.022);
    });
  },
  bunny: (b) => {
    b.use('#f7a6c4', still).tube(Array.from({ length: 15 }, (_, k): Vec3 => { const a = -1.45 + (k / 14) * 2.9; return [Math.sin(a) * 0.236, 0.21 + Math.cos(a) * 0.228, -0.01]; }), 0.018, 7);
    // One ear stands, the other never listens.
    const [up, bent]: [Vec3[], Vec3[]] = [[[0, 0, 0], [0, 0.12, 0], [0, 0.27, -0.005], [0, 0.42, -0.01], [0, 0.52, -0.015]], [[0, 0, 0], [0, 0.12, 0], [0, 0.27, -0.005], [0.012, 0.4, 0.0], [0.05, 0.46, 0.07], [0.055, 0.42, 0.14]]];
    for (const s of [-1, 1]) b.move(s * 0.095, 0.4, -0.01, () => b.roll(-s * 0.16, () => {
      b.use('#fffaf2', still).tube(s > 0 ? bent : up, s > 0 ? [0.045, 0.06, 0.066, 0.055, 0.04, 0.012] : [0.045, 0.06, 0.066, 0.05, 0.012], 10);
      b.use('#ff9dbd', still).tube([[0, 0.06, 0.046], [0, 0.14, 0.05], [0, 0.27, 0.046], [0, s > 0 ? 0.34 : 0.4, s > 0 ? 0.046 : 0.036]], [0.012, 0.028, 0.032, 0.01], 7);
    }));
  },
  daisy: (b) => b.move(0, 0.42, 0, () => b.pitch(0.28, () => {
    b.use('#4f9a48', still).tube([[0, -0.06, 0], [0.02, 0.06, 0], [0, 0.12, 0]], 0.022, 6);
    b.move(0, 0.14, 0, () => {
      for (let k = 0; k < 14; k++) b.turn((k / 14) * Math.PI * 2, () => b.use(k % 2 ? '#ffffff' : '#f3f0ff', still).move(0, 0, 0.21, () => b.pitch(k % 2 ? 0.05 : 0.2, () => b.ball(0.056, 0.012, 0.15, { detail: 2 }))));
      b.use('#ffc93c', { vary: 0.03, snow: 0 }).move(0, 0.02, 0, () => b.ball(0.105, 0.055, 0.105, { detail: 3, shape: (n) => 1 + 0.05 * Math.sin(n[0] * 22) * Math.sin(n[2] * 22) }));
    });
    for (const s of [-1, 1]) b.use('#6ab552', still).blade([0, 0.0, 0], [s, 0.3, -0.2], 0.24, 0.1, [0, 1, 0], 1, 0, 0.05);
  })),
  sombrero: (b) => b.move(0, 0.33, -0.01, () => {
    b.use('#e9c26a', { vary: 0.01, snow: 0.2 }).lathe([[0.2, -0.01], [0.42, -0.03], [0.58, 0.05], [0.6, 0.085], [0.57, 0.082], [0.42, 0.005], [0.215, 0.02], [0.19, 0.14], [0.11, 0.3], [0.05, 0.335], [0, 0.34]], 26);
    for (const [r, y, c] of [[0.3, 0.012, RED_BAND], [0.38, 0.012, '#3fa06a'], [0.46, 0.034, RED_BAND]] as const) b.use(c, still).tube(Array.from({ length: 27 }, (_, k) => at((k / 26) * Math.PI * 2, r, y)), 0.009, 4);
    b.use(RED_BAND, still).move(0, 0.03, 0, () => b.lathe([[0.216, 0], [0.222, 0.005], [0.208, 0.05], [0.2, 0.052]], 20));
    ring(18, 0.592, (x, z, _, k) => b.use(k % 2 ? RED_BAND : CREAM, still).move(x, 0.055, z, () => b.ball(0.026)));
    ring(8, 0.175, (x, z, a) => b.use('#3fa06a', still).move(x, 0.15, z, () => b.turn(a, () => b.pitch(-0.4, () => b.roll(Math.PI / 4, () => b.box(0.05, 0.05, 0.012, { bevel: 0, middle: true }))))));
  }),
  tricorn: (b) => b.move(0, 0.32, -0.01, () => b.pitch(-0.06, () => {
    const felt = { vary: 0, snow: 0.2 } as const;
    b.use('#3a2a3c', felt).lathe([[0.215, 0], [0.21, 0.08], [0.16, 0.14], [0, 0.155]], 20);
    // The brim turned up on three sides: a point in front, two behind.
    const rim = (up: boolean): Vec3[] => Array.from({ length: 37 }, (_, k) => { const a = (k / 36) * Math.PI * 2; const c = Math.max(0, Math.cos(a * 3)); return at(a, up ? 0.27 + 0.115 * c ** 1.4 : 0.215, up ? 0.155 - 0.1 * c : 0); });
    const [low, high] = [rim(false), rim(true)];
    for (let k = 0; k < 36; k++) { const q = [low[k], low[k + 1], high[k + 1], high[k]]; b.use('#463248', felt).face(q).face([...q].reverse(), 0.8); }
    b.use(GOLD, still).tube(high, 0.013, 5);
    // Two bones and a button, on one of the sides: a flag that means business.
    b.turn(1.05, () => b.move(0, 0.1, 0.262, () => b.pitch(-0.25, () => { for (const s of [-1, 1]) b.use(CREAM, still).tube([[-0.06, -0.045 * s, 0], [0.06, 0.045 * s, 0]], 0.012, 5); b.move(0, 0, 0.016, () => badge(b, 0.042)); })));
    b.use('#e4302a', still).blade([-0.2, 0.1, -0.05], [-0.5, 1, -0.7], 0.34, 0.09, [1, 0.3, 0.2], 1, 0.02, 0.06);
  })),
  viking: (b) => {
    b.use('#aeb8c2', { ...still, glow: 5 }).move(0, 0.28, -0.01, () => b.lathe([[0.236, 0], [0.24, 0.05], [0.2, 0.15], [0.1, 0.2], [0, 0.215]], 22));
    b.use('#8a5a2a', still).move(0, 0.275, -0.01, () => b.lathe([[0.238, 0], [0.252, 0.004], [0.252, 0.045], [0.238, 0.05]], 22));
    for (const a of [0, Math.PI / 2]) b.move(0, 0.28, -0.01, () => b.turn(a, () => b.use('#c9902c', still).tube(([[-0.242, 0.04], [-0.205, 0.15], [-0.1, 0.205], [0, 0.22], [0.1, 0.205], [0.205, 0.15], [0.242, 0.04]] as const).map(([x, y]): Vec3 => [x, y, 0]), 0.017, 5)));
    ring(10, 0.25, (x, z) => b.use(GOLD, still).move(x, 0.3, z - 0.01, () => b.ball(0.014)));
    for (const s of [-1, 1]) {
      b.use('#c9902c', still).move(s * 0.21, 0.37, -0.01, () => b.roll(-s * 1.25, () => b.cylinder(0.062, 0.056, 0.05, 12)));
      b.use('#fff3dd', still).tube([[s * 0.25, 0.38, -0.01], [s * 0.34, 0.405, -0.01], [s * 0.405, 0.47, -0.005], [s * 0.41, 0.56, 0.005], [s * 0.375, 0.635, 0.015]], [0.052, 0.047, 0.037, 0.022, 0.004], 10);
    }
  },
  wizard: (b) => b.move(0, 0.32, -0.01, () => b.pitch(-0.1, () => {
    b.use('#4a3a9a', { vary: 0.01, snow: 0.3 }).lathe([[0.2, -0.005], [0.39, -0.03], [0.4, -0.015], [0.22, 0.02], [0.2, 0.09]], 24);
    b.tube([[0, 0.05, 0], [0, 0.18, 0], [0.01, 0.31, -0.02], [0.05, 0.43, -0.05], [0.13, 0.51, -0.07], [0.2, 0.5, -0.07]], [0.205, 0.16, 0.115, 0.075, 0.04, 0.006], 18);
    b.use(GOLD, still).move(0, 0.025, 0, () => b.lathe([[0.213, 0], [0.219, 0.005], [0.206, 0.045], [0.198, 0.047]], 22));
    for (const [a, y, s] of [[0.2, 0.15, 1], [-0.75, 0.2, 0.8], [1.3, 0.22, 0.75], [2.6, 0.16, 1], [-2.1, 0.17, 0.9], [0.35, 0.29, 0.6]] as const) b.turn(a, () => b.move(0, y, 0.226 - y * 0.34, () => b.pitch(-0.32, () => star(b, 0.037 * s, 0.012, '#ffe27a'))));
  })),
  ducky: (b) => b.move(0, 0.4, -0.01, () => {
    b.use('#ffd42e', { ...still, glow: 5 }).ball(0.2, 0.115, 0.24, { detail: 3, shape: (n) => 1 + 0.25 * Math.max(0, -n[2]) * Math.max(0, n[1]) });
    b.move(0, 0.2, 0.1, () => {
      b.ball(0.125, 0.12, 0.125, { detail: 3 });
      b.use('#ff8a2e', still).move(0, -0.015, 0.125, () => { b.ball(0.055, 0.02, 0.05, { detail: 2 }); b.move(0, 0.018, -0.006, () => b.ball(0.048, 0.018, 0.045, { detail: 2 })); });
      for (const s of [-1, 1]) { b.use('#2c1d18', still).move(s * 0.062, 0.035, 0.1, () => b.ball(0.02, 0.026, 0.014, { detail: 2 })); b.use('#ffffff', still).move(s * 0.066, 0.045, 0.112, () => b.ball(0.007)); }
    });
    for (const s of [-1, 1]) b.use('#f5bd1a', still).move(s * 0.175, 0.03, -0.03, () => b.roll(s * 0.3, () => b.ball(0.035, 0.065, 0.12, { detail: 2 })));
    b.use('#ffd42e', still).move(0, 0.1, -0.23, () => b.pitch(0.7, () => b.ball(0.06, 0.02, 0.07, { detail: 2 })));
  }),
  afro: (b) => {
    for (let k = 0; k < 120; k++) {
      const y = 1 - (k / 120) * 1.5;
      const [r, a] = [Math.sqrt(Math.max(0, 1 - y * y)), k * 2.4];
      const z = Math.cos(a) * r;
      if (z > 0.3 && y < 0.32) continue;
      b.use(['#ff5fa8', '#ff8a4a', '#ffd84a', '#5fd0ff', '#a06aff'][Math.min(4, Math.floor(k / 21))], { vary: 0.05, snow: 0 }).move(Math.sin(a) * r * 0.3, 0.27 + y * 0.29, z * 0.285 - 0.025, () => b.ball(0.072, 0.07, 0.072, { detail: 1 }));
    }
    b.use('#8a3f9a', still).move(0, 0.27, -0.025, () => b.ball(0.275, 0.27, 0.26, { detail: 2, shape: (n) => (n[2] > 0.3 && n[1] < 0.35 ? 0.72 : 1) }));
    b.use('#e4302a', still).move(0, 0.33, 0.0, () => b.lathe([[0.232, -0.02], [0.25, -0.015], [0.25, 0.015], [0.232, 0.02]], 22));
  },
  astro: (b) => {
    // Open at the front, or nobody would know who it is.
    b.use('#eef2f6', { ...still, glow: 5 }).move(0, 0.21, -0.02, () => b.ball(0.305, 0.3, 0.295, { detail: 4, shape: (n) => (n[2] > 0 && Math.hypot(n[0] / 0.8, n[1] / 0.72) < 1 ? 0.62 : 1) }));
    const face = Array.from({ length: 25 }, (_, k): Vec3 => { const a = (k / 24) * Math.PI * 2; return [Math.cos(a) * 0.242, 0.21 + Math.sin(a) * 0.214, 0.168 - 0.016 * Math.cos(a * 2)]; });
    b.use('#ff8a3c', still).tube(face, 0.029, 8);
    for (const s of [-1, 1]) { b.use('#8b98a4', still).move(s * 0.29, 0.21, -0.02, () => b.roll((-s * Math.PI) / 2, () => b.cylinder(0.075, 0.062, 0.045, 14))); b.use('#e4302a', still).move(s * 0.335, 0.21, -0.02, () => b.ball(0.02, 0.035, 0.035, { detail: 2 })); }
    b.use('#8b98a4', still).tube([[0.335, 0.25, -0.02], [0.35, 0.5, -0.02]], 0.007, 5);
    bulb(b, 0.35, 0.52, -0.02, 0.026, '#ff5a4a');
    b.use('#c8d0d8', still).move(0, -0.055, 0, () => b.lathe([[0.17, 0], [0.21, 0.02], [0.21, 0.055], [0.17, 0.07]], 22));
  },
  tv: (b) => {
    const wood = '#b06a3a';
    for (const y of [0.0, 0.42]) box(b, wood, 0, y, -0.04, 0.62, 0.05, 0.56, 0.02);
    for (const s of [-1, 1]) box(b, wood, s * 0.29, 0.21, -0.04, 0.05, 0.42, 0.56, 0.02);
    // The back is what everybody running behind sees: room for the hair, a hump for the tube, and its vents.
    box(b, '#4a3040', 0, 0.21, -0.295, 0.56, 0.4, 0.04, 0.01);
    box(b, '#3a2636', 0, 0.21, -0.345, 0.38, 0.27, 0.08, 0.03);
    for (let k = 0; k < 4; k++) box(b, '#1c1220', 0, 0.285 - k * 0.05, -0.386, 0.26, 0.018, 0.008, 0);
    b.use('#e8d9b8', still).move(0.215, 0.06, -0.318, () => b.box(0.08, 0.05, 0.008, { bevel: 0, middle: true }));
    // One looks out through the screen: only its frame is there.
    for (const [x, y, w, h] of [[0, 0.385, 0.56, 0.05], [0, 0.03, 0.56, 0.05], [-0.25, 0.21, 0.05, 0.36], [0.225, 0.21, 0.1, 0.36]] as const) box(b, CREAM, x, y, 0.225, w, h, 0.05, 0.012);
    for (const [y, c] of [[0.3, '#e4302a'], [0.22, '#2c2430']] as const) b.use(c, still).move(0.227, y, 0.25, () => b.pitch(Math.PI / 2, () => b.cylinder(0.026, 0.022, 0.025, 10)));
    for (let k = 0; k < 3; k++) box(b, '#2c2430', 0.227, 0.14 - k * 0.022, 0.252, 0.05, 0.009, 0.01, 0);
    for (const s of [-1, 1]) { b.use('#c8d0d8', still).tube([[s * 0.03, 0.45, -0.02], [s * 0.19, 0.74, -0.04]], 0.009, 5); b.use(GOLD, still).move(s * 0.19, 0.745, -0.04, () => b.ball(0.022)); }
    b.use('#2c2430', still).move(0, 0.44, -0.02, () => b.ball(0.07, 0.035, 0.05, { detail: 2 }));
  },
  super: (b) => {
    // All upwards, and shining.
    const lock = { ...still, glow: 5 } as const;
    b.use('#ffd21f', lock).move(0, 0.235, -0.03, () => b.ball(0.245, 0.23, 0.225, { detail: 3, shape: (n) => (n[2] > 0.25 && n[1] < 0.4 ? 0.8 : 1) }));
    const spikes = [[0, 0.75, 0.1, 1.15], [0.45, 0.62, 0.06, 1], [-0.45, 0.62, 0.06, 1], [0.95, 0.4, 0, 0.92], [-0.95, 0.4, 0, 0.92], [0.2, 0.7, -0.5, 1.05], [-0.25, 0.68, -0.55, 1], [0.8, 0.35, -0.7, 0.85], [-0.8, 0.35, -0.7, 0.85], [0, 0.4, -1, 0.85]] as const;
    spikes.forEach(([x, y, z, s], k) => {
      const l = Math.hypot(x, y + 0.35, z);
      const n = [x / l, (y + 0.35) / l, z / l] as const;
      b.use(k % 2 ? '#ffc814' : '#ffde4a', lock).tube([[n[0] * 0.12, 0.27 + n[1] * 0.1, n[2] * 0.11 - 0.02], [n[0] * 0.23, 0.29 + n[1] * 0.2, n[2] * 0.2 - 0.02], [n[0] * 0.29 * s, 0.33 + n[1] * 0.33 * s, n[2] * 0.26 * s - 0.03], [n[0] * 0.27 * s, 0.4 + n[1] * 0.42 * s, n[2] * 0.25 * s - 0.05]], [0.1, 0.09, 0.05, 0.003], 8);
    });
    for (const [x, d] of [[-0.09, -0.05], [0.03, 0.03], [0.12, 0.06]] as const) b.use('#ffde4a', lock).tube([[x, 0.4, 0.13], [x + d * 0.5, 0.345, 0.225], [x + d, 0.27, 0.235]], [0.05, 0.035, 0.003], 7);
  },
  halo: (b) => {
    b.move(0, 0.62, -0.02, () => b.pitch(-0.16, () => b.use('#ffe88a', { ...still, glow: 2 }).tube(Array.from({ length: 33 }, (_, k) => at((k / 32) * Math.PI * 2, 0.19, 0)), 0.026, 9)));
    // Up close, one sees the wire.
    b.use('#d8b04a', still).tube([[0, 0.38, -0.2], [0, 0.52, -0.25], [0, 0.6, -0.21]], 0.007, 5);
  },
};
const RED_BAND = '#d8303a';
const star = (b: Builder, r: number, depth: number, color: string): void => {
  b.use(color, { ...still, glow: 2 }).slab(Array.from({ length: 10 }, (_, k): readonly [number, number] => { const a = (-k / 10) * Math.PI * 2; const q = k % 2 ? r * 0.43 : r; return [Math.sin(a) * q, Math.cos(a) * q]; }), depth);
};

// --------------------------------------------------------- the outfits

const neck = (b: Builder): void => { b.use('#ffffff', { tint: 2, vary: 0, snow: 0 }).move(0, 0.225, 0, () => b.lathe([[0.055, 0], [0.05, 0.06], [0, 0.065]], 9)); };
const BODY: ReadonlyArray<readonly [number, number]> = [[0, -0.045], [0.138, -0.06], [0.146, -0.05], [0.126, 0.07], [0.128, 0.14], [0.114, 0.2], [0.072, 0.245], [0, 0.255]];
/** Radius of that shape at a height, to sew things on it. */
const girth = (y: number): number => {
  for (let k = 2; k + 1 < BODY.length; k++) {
    const [[r0, y0], [r1, y1]] = [BODY[k], BODY[k + 1]];
    if (y <= y1) return r0 + ((r1 - r0) * Math.max(0, y - y0)) / (y1 - y0);
  }
  return 0.07;
};
const band = (b: Builder, y: number, h: number, color: string, grow = 0.004): void => {
  b.use(color, still).lathe([[girth(y) - 0.004, y], [girth(y) + grow, y + 0.002], [girth(y + h) + grow, y + h - 0.002], [girth(y + h) - 0.004, y + h]], 20);
};
const PLUM_CLOTH = '#8a2f6a';
const outfits: Record<number, (b: Builder) => void> = {
  // The croupier's: a waistcoat open on a white shirt, its back in the colour of whoever wears it.
  3: (b) => {
    b.use('#fffaf0', still).lathe(BODY, 18);
    for (let k = 0; k < 18; k++) {
      const [a0, a1] = [0, 1].map((e) => 0.12 + ((k + e) / 18) * (Math.PI * 2 - 0.24));
      const top = (a: number): number => 0.215 - (0.13 * Math.max(0, Math.cos(a) - 0.55)) / 0.45;
      const p = (a: number, y: number): Vec3 => at(a, girth(y) + 0.006, y);
      const back = Math.cos((a0 + a1) / 2) < 0;
      b.use(back ? '#ffffff' : '#2a2433', { ...still, tint: back ? 1 : 0 });
      b.face([p(a0, -0.05), p(a1, -0.05), p(a1, 0.03), p(a0, 0.03)]).face([p(a0, 0.03), p(a1, 0.03), p(a1, top(a1)), p(a0, top(a0))]);
    }
    band(b, -0.058, 0.022, GOLD, 0.01);
    for (const y of [-0.01, 0.03, 0.068]) b.move(0.02, y, girth(y) + 0.009, () => badge(b, 0.011));
    for (const s of [-1, 1]) b.use('#d8303a', still).move(s * 0.028, 0.196, 0.118, () => b.turn(s * 0.25, () => b.slab(s > 0 ? [[-0.024, -0.008], [0.026, -0.024], [0.026, 0.024], [-0.024, 0.008]] : [[-0.026, -0.024], [0.024, -0.008], [0.024, 0.008], [-0.026, 0.024]], 0.016)));
    b.move(0, 0.196, 0.122, () => b.ball(0.0125));
    b.use('#fffaf0', still).move(0, 0.21, 0, () => b.lathe([[0.108, -0.006], [0.112, 0], [0.084, 0.034], [0.068, 0.038]], 16));
    neck(b);
  },
  // The sailor's: stripes, a square collar behind, a scarf in the colour of whoever wears it.
  4: (b) => {
    b.use('#fffaf0', still).lathe(BODY, 18);
    for (let k = 0; k < 6; k++) band(b, -0.035 + k * 0.042, 0.018, '#2b4a8c', 0.0025);
    b.use('#2b4a8c', still).move(0, 0.16, -0.13, () => b.pitch(0.12, () => b.box(0.19, 0.13, 0.012, { bevel: 0.003, middle: true })));
    b.use('#ffffff', { ...still, tint: 1 }).move(0, 0.206, 0, () => b.lathe([[0.112, -0.012], [0.121, 0], [0.1, 0.03], [0.078, 0.038]], 16));
    b.move(0, 0.186, 0.12, () => { b.ball(0.02, 0.018, 0.014); for (const s of [-1, 1]) b.move(s * 0.02, -0.036, 0.002, () => b.roll(s * 0.4, () => b.box(0.026, 0.06, 0.009, { bevel: 0.003, middle: true }))); });
    neck(b);
  },
  // The dinosaur, with the tail that knocks everything over.
  5: (b) => {
    const skin = { vary: 0.01, snow: 0 } as const;
    b.use('#5fae4a', skin).lathe([[0, -0.07], [0.14, -0.085], [0.168, -0.05], [0.158, 0.05], [0.138, 0.14], [0.118, 0.2], [0.078, 0.25], [0, 0.26]], 18);
    b.use('#f3e39a', skin).move(0, 0.055, 0.045, () => b.ball(0.108, 0.128, 0.126, { detail: 3 }));
    for (let k = 0; k < 4; k++) {
      const y = -0.02 + k * 0.045;
      const r = Math.sqrt(Math.max(0, 1 - ((y - 0.055) / 0.128) ** 2));
      b.use('#dcc670', still).tube([-0.7, -0.35, 0, 0.35, 0.7].map((a): Vec3 => [Math.sin(a) * 0.108 * r, y, 0.047 + Math.cos(a) * 0.126 * r]), 0.0035, 4);
    }
    b.use('#5fae4a', skin).tube([[0, -0.02, -0.1], [0, -0.055, -0.21], [0, -0.095, -0.31], [0.02, -0.105, -0.41], [0.05, -0.075, -0.5]], [0.105, 0.085, 0.058, 0.034, 0.006], 12);
    for (const [y, z, lean, s] of [[0.19, -0.118, -1.2, 0.9], [0.115, -0.146, -1.45, 1.1], [0.035, -0.17, -1.2, 1.15], [0.022, -0.245, -0.35, 1], [-0.04, -0.33, -0.3, 0.8], [-0.074, -0.41, -0.1, 0.6]] as const) b.use('#ff9a3c', still).move(0, y, z, () => b.pitch(lean, () => b.turn(Math.PI / 2, () => b.slab([[-0.034 * s, -0.012], [0.034 * s, -0.012], [0, 0.062 * s]], 0.016))));
    for (const [a, y] of [[1.3, 0.12], [1.7, 0.03], [-1.4, 0.08], [-1.8, -0.01], [2.3, 0.14], [-2.4, 0.15]] as const) b.use('#4c9440', still).move(...at(a, y > 0.1 ? 0.14 : 0.155, y), () => b.turn(a, () => b.ball(0.02, 0.022, 0.008)));
    neck(b);
  },
  // The spaceman's: a panel that blinks, two tanks, and the pipe that comes round.
  6: (b) => {
    const suit = { ...still, glow: 5 } as const;
    b.use('#eef2f6', suit).lathe([[0, -0.06], [0.145, -0.075], [0.16, -0.05], [0.146, 0.05], [0.15, 0.13], [0.13, 0.2], [0.085, 0.24], [0, 0.25]], 18);
    b.use('#ff8a3c', still).move(0, -0.02, 0, () => b.lathe([[0.15, 0], [0.16, 0.004], [0.157, 0.026], [0.146, 0.03]], 18));
    b.use('#8b98a4', still).move(0, 0.208, 0, () => b.lathe([[0.115, 0], [0.132, 0.008], [0.13, 0.03], [0.095, 0.042]], 18));
    b.move(0, 0.095, 0.142, () => {
      box(b, '#c8d0d8', 0, 0, 0, 0.13, 0.085, 0.034, 0.008);
      ['#ff5a4a', '#ffd84a', '#5fe08a'].forEach((c, k) => bulb(b, -0.04 + k * 0.026, 0.02, 0.018, 0.009, c));
      box(b, '#2c3a52', 0.042, 0.012, 0.016, 0.03, 0.036, 0.008, 0);
      for (let k = 0; k < 3; k++) box(b, '#8b98a4', -0.022 + k * 0.022, -0.022, 0.018, 0.013, 0.013, 0.008, 0);
    });
    for (const s of [-1, 1]) {
      b.use('#c8d0d8', suit).move(s * 0.052, -0.02, -0.17, () => b.lathe([[0, 0], [0.034, 0.004], [0.046, 0.025], [0.046, 0.18], [0.034, 0.205], [0.014, 0.21], [0.014, 0.225], [0, 0.226]], 14));
      b.use('#ff8a3c', still).move(s * 0.052, 0.1, -0.17, () => b.lathe([[0.046, 0], [0.0485, 0.002], [0.0485, 0.022], [0.046, 0.024]], 14));
    }
    b.use('#8b98a4', still).tube([[0.052, 0.21, -0.17], [0.14, 0.2, -0.13], [0.165, 0.1, 0.02], [0.1, 0.07, 0.148], [0.06, 0.08, 0.158]], 0.011, 7);
    neck(b);
  },
  // The hero's: briefs over the trousers, as it should be, and the house button on a shield.
  7: (b) => {
    b.use('#ffffff', { ...still, tint: 1, glow: 5 }).lathe(BODY, 18);
    b.use('#e4302a', still).lathe([[0, -0.066], [0.14, -0.07], [0.152, -0.056], [0.14, 0.012], [0.13, 0.014]], 18);
    band(b, 0.004, 0.026, GOLD, 0.012);
    b.move(0, 0.017, 0.146, () => badge(b, 0.024));
    b.move(0, 0.128, 0.127, () => { b.use('#ffde4a', still).slab([[-0.05, -0.012], [0, -0.052], [0.05, -0.012], [0.055, 0.036], [-0.055, 0.036]], 0.012); b.move(0, -0.002, 0.01, () => badge(b, 0.026)); });
    // Its cape flies on its own: see `extra.ts`. Here are the two buttons that hold it.
    for (const s of [-1, 1]) b.move(s * 0.085, 0.215, 0.05, () => b.turn(s * 0.6, () => badge(b, 0.018)));
    neck(b);
  },
  // The golden coat: a frill, plum lapels, and as many buttons as would hold.
  8: (b) => {
    const cloth = { ...still, glow: 5 } as const;
    b.use('#f2b72a', cloth).lathe([[0, -0.08], [0.16, -0.105], [0.17, -0.09], [0.128, 0.05], [0.13, 0.14], [0.116, 0.2], [0.074, 0.245], [0, 0.255]], 20);
    for (let k = 0; k < 4; k++) b.use('#fffaf0', still).move(0, 0.175 - k * 0.034, 0.122 + k * 0.004, () => b.ball(0.034 - k * 0.004, 0.02, 0.016, { detail: 2 }));
    for (const s of [-1, 1]) {
      const lapel = [[-0.012, 0.09], [-0.026, -0.085], [0.03, 0.01], [0.034, 0.075]] as const;
      b.use(PLUM_CLOTH, cloth).move(s * 0.062, 0.12, 0.118, () => b.turn(s * 0.5, () => b.slab(s > 0 ? lapel : lapel.map(([x, y]) => [-x, y] as const).reverse(), 0.014)));
    }
    b.use(PLUM_CLOTH, cloth).move(0, -0.092, 0, () => b.lathe([[0.166, -0.012], [0.176, -0.006], [0.172, 0.012], [0.164, 0.014]], 20));
    for (let j = 0; j < 6; j++) for (let k = 0; k < 13; k++) {
      const a = ((k + (j % 2) * 0.5) / 13) * Math.PI * 2;
      if (Math.cos(a) > 0.8 && j > 1) continue;
      const y = -0.07 + j * 0.046;
      b.move(...at(a, y < 0.05 ? 0.171 - (y + 0.09) * 0.29 : girth(y) + 0.003, y), () => b.turn(a, () => badge(b, 0.0145)));
    }
    for (const s of [-1, 1]) {
      b.use('#f2b72a', cloth).move(s * 0.118, 0.2, 0, () => b.ball(0.052, 0.024, 0.056, { detail: 2 }));
      for (let k = 0; k < 5; k++) box(b, '#ffde6a', s * (0.16 - Math.abs(k - 2) * 0.004), 0.178, -0.034 + k * 0.017, 0.01, 0.036, 0.008, 0);
    }
    neck(b);
  },
};
/**
 * Sleeves and trousers are cut at the joints of `lib/assets/people.ts`: elbow 0.08 below the shoulder, knee 0.1 below the
 * hip, ankle 0.1 below the knee. Both sides of a joint end in a ball, one nested in the other: no bend opens a gap.
 */
const limb = (b: Builder, color: string, path: readonly (readonly [number, number])[], wide: number, stuff: object): void => {
  b.use(color, { ...still, ...stuff }).tube(path.map(([y]): Vec3 => [0, y, 0]), path.map(([, r]) => r * wide), 12);
};
const joint = (b: Builder, y: number, r: number): void => { b.move(0, y, 0, () => b.ball(r, r, r, { detail: 2 })); };
const upper = (b: Builder, color: string, wide = 1, stuff = {}): void => {
  limb(b, color, [[0, 0.045], [-0.04, 0.044], [-0.08, 0.0435]], wide, stuff);
  joint(b, 0, 0.045 * wide);
  joint(b, -0.08, 0.0435 * wide);
};
const lower = (b: Builder, color: string, wide = 1, stuff = {}): void => {
  limb(b, color, [[0, 0.043], [-0.03, 0.043], [-0.06, 0.046]], wide, stuff);
  joint(b, 0, 0.043 * wide);
};
const hand = (b: Builder, glove?: string): void => {
  if (glove) b.use(glove, still);
  else b.use('#ffffff', { tint: 2, vary: 0, snow: 0 });
  b.move(0, -0.094, 0.002, () => b.ball(glove ? 0.043 : 0.038, glove ? 0.045 : 0.041, glove ? 0.045 : 0.04, { detail: 2 }));
  b.move(0, -0.085, 0.033, () => b.ball(0.016, 0.02, 0.016));
};
/** A band around a limb, `y` its lower edge. */
const cuff = (b: Builder, y: number, h: number, color: string, r: number, deep = 0.006): void => { b.use(color, still).move(0, y, 0, () => b.lathe([[r - deep, 0], [r, 0.003], [r, h - 0.003], [r - deep, h]], 16)); };
const button = (b: Builder, x: number, y: number): void => { b.move(x, y, 0, () => b.turn(Math.PI / 2, () => badge(b, 0.011))); };
const arms: Record<number, (b: Builder) => void> = {
  3: (b) => { upper(b, '#fffaf0', 1.08); cuff(b, -0.052, 0.018, '#2a2433', 0.0525); },
  4: (b) => { upper(b, '#fffaf0'); for (const y of [-0.026, -0.058]) cuff(b, y, 0.014, '#2b4a8c', 0.0475); },
  5: (b) => upper(b, '#5fae4a', 1.12),
  6: (b) => { upper(b, '#eef2f6', 1.28, { glow: 5 }); cuff(b, -0.056, 0.018, '#ff8a3c', 0.061); },
  7: (b) => upper(b, '#ffffff', 1, { tint: 1, glow: 5 }),
  8: (b) => upper(b, '#f2b72a', 1.05, { glow: 5 }),
};
const forearms: Record<number, (b: Builder) => void> = {
  3: (b) => { lower(b, '#fffaf0', 1.08); cuff(b, -0.071, 0.026, '#fffaf0', 0.056); button(b, 0.055, -0.058); hand(b); },
  4: (b) => { lower(b, '#fffaf0'); for (const y of [-0.036, -0.068]) cuff(b, y, 0.014, '#2b4a8c', y < -0.05 ? 0.051 : 0.0475); hand(b); },
  5: (b) => { lower(b, '#5fae4a', 1.12); hand(b, '#5fae4a'); for (const x of [-0.026, 0, 0.026]) b.use(CREAM, still).move(x, -0.128, 0.02, () => b.pitch(2.7, () => b.cylinder(0.0105, 0, 0.034, 6))); },
  6: (b) => { lower(b, '#eef2f6', 1.28, { glow: 5 }); cuff(b, -0.074, 0.022, '#8b98a4', 0.063); hand(b, '#ff8a3c'); },
  7: (b) => { lower(b, '#ffffff', 1, { tint: 1, glow: 5 }); limb(b, '#e4302a', [[-0.026, 0.053], [-0.076, 0.046]], 1, {}); cuff(b, -0.036, 0.018, GOLD, 0.057, 0.014); hand(b, '#e4302a'); },
  8: (b) => { lower(b, '#f2b72a', 1.05, { glow: 5 }); cuff(b, -0.07, 0.036, PLUM_CLOTH, 0.057, 0.012); b.use('#fffaf0', still).move(0, -0.074, 0, () => b.ball(0.05, 0.014, 0.052, { detail: 2 })); for (const y of [-0.044, -0.06]) button(b, 0.058, y); hand(b); },
};
const trouser = (b: Builder, color: string, wide = 1, stuff = {}): void => { limb(b, color, [[0.03, 0.062], [-0.04, 0.0575], [-0.1, 0.053]], wide, stuff); joint(b, -0.1, 0.053 * wide); };
const thighs: Record<number, (b: Builder) => void> = {
  3: (b) => trouser(b, '#2a2433'),
  4: (b) => trouser(b, '#fffaf0', 1.05),
  5: (b) => trouser(b, '#5fae4a', 1.18),
  6: (b) => { trouser(b, '#eef2f6', 1.2, { glow: 5 }); cuff(b, -0.068, 0.02, '#ff8a3c', 0.074, 0.012); },
  7: (b) => trouser(b, '#ffffff', 1, { tint: 1, glow: 5 }),
  8: (b) => trouser(b, PLUM_CLOTH, 1.04, { glow: 5 }),
};
const calf = (b: Builder, color: string, wide = 1, stuff = {}): void => { limb(b, color, [[0, 0.0525], [-0.03, 0.054], [-0.075, 0.054]], wide, stuff); joint(b, 0, 0.0525 * wide); };
/** The top of a boot, down to the ankle, where the foot takes over. */
const boot = (b: Builder, color: string, big = 1, stuff = {}): void => { limb(b, color, [[-0.055, 0.055], [-0.1, 0.052]], big, stuff); joint(b, -0.1, 0.052 * big); };
const shins: Record<number, (b: Builder) => void> = {
  3: (b) => { calf(b, '#2a2433'); boot(b, '#1c1822', 1, { glow: 5 }); },
  4: (b) => { calf(b, '#fffaf0', 1.05); boot(b, '#2b4a8c'); limb(b, '#fffaf0', [[-0.045, 0.0575], [-0.088, 0.067]], 1, {}); cuff(b, -0.092, 0.008, '#fffaf0', 0.068, 0.016); },
  5: (b) => { calf(b, '#5fae4a', 1.18); boot(b, '#5fae4a', 1.12); },
  6: (b) => { calf(b, '#eef2f6', 1.2, { glow: 5 }); boot(b, '#8b98a4', 1.14); cuff(b, -0.066, 0.014, '#6d7a86', 0.068, 0.012); },
  7: (b) => { calf(b, '#ffffff', 1, { tint: 1, glow: 5 }); boot(b, '#e4302a'); limb(b, '#e4302a', [[-0.03, 0.065], [-0.075, 0.056]], 1, {}); cuff(b, -0.042, 0.018, GOLD, 0.069, 0.016); },
  8: (b) => { calf(b, PLUM_CLOTH, 1.04, { glow: 5 }); limb(b, '#fffaf0', [[-0.022, 0.0585], [-0.066, 0.0585]], 1, {}); cuff(b, -0.032, 0.018, GOLD, 0.0655, 0.014); boot(b, '#f2b72a', 1.03, { glow: 5 }); },
};
const shoe = (b: Builder, color: string, sole: string, big = 1, stuff = {}): void => {
  b.use(color, { ...still, ...stuff });
  joint(b, 0, 0.0525 * big);
  b.move(0, -0.012, 0.02, () => b.ball(0.055 * big, 0.038 * big, 0.08 * big, { detail: 2 }));
  b.use(sole, still).move(0, -0.04, 0.02, () => b.size(1, 1, 1.42, () => b.lathe([[0, -0.008], [0.052 * big, -0.008], [0.058 * big, 0], [0.056 * big, 0.01], [0, 0.01]], 14)));
};
const feet: Record<number, (b: Builder) => void> = {
  3: (b) => { shoe(b, '#1c1822', '#4a3a4a', 1, { glow: 5 }); b.use('#fffaf0', still).move(0, 0, 0.052, () => b.ball(0.034, 0.024, 0.03, { detail: 2 })); },
  4: (b) => shoe(b, '#2b4a8c', CREAM),
  5: (b) => { shoe(b, '#5fae4a', '#4c9440', 1.12); for (const x of [-0.034, 0, 0.034]) b.use(CREAM, still).move(x, -0.022, 0.1, () => b.pitch(1.45, () => b.cylinder(0.014, 0, 0.036, 6))); },
  6: (b) => shoe(b, '#8b98a4', '#4a5560', 1.14),
  7: (b) => shoe(b, '#e4302a', '#8a1f2c'),
  8: (b) => { shoe(b, '#f2b72a', '#8a5a12', 1.03, { glow: 5 }); b.move(0, 0.01, 0.084, () => b.pitch(-0.5, () => badge(b, 0.02))); },
};

// ----------------------------------------------------------- the items

const popper = (): MeshData => {
  const b = new Builder(1140);
  b.move(0, -0.16, 0, () => {
    b.use('#e4302a', still).lathe([[0, 0], [0.05, 0], [0.06, 0.02], [0.12, 0.3], [0.125, 0.32], [0.108, 0.32], [0.05, 0.1]], 18);
    for (let k = 0; k < 3; k++) b.use(k % 2 ? '#5fd0ff' : '#ffd84a', still).move(0, 0.05 + k * 0.085, 0, () => b.lathe([[0.066 + k * 0.0182, 0], [0.071 + k * 0.0182, 0.004], [0.078 + k * 0.0182, 0.036], [0.073 + k * 0.0182, 0.04]], 18));
    b.use(GOLD, still).move(0, 0.3, 0, () => b.lathe([[0.118, 0], [0.13, 0.005], [0.132, 0.026], [0.108, 0.03]], 18));
    for (let k = 0; k < 14; k++) b.use(FLASHY[k % 5], still).move(Math.sin(k * 2.4) * 0.06, 0.32 + (k % 3) * 0.014, Math.cos(k * 2.4) * 0.06, () => b.turn(k * 2.4, () => b.pitch(0.5 + (k % 4) * 0.3, () => b.box(0.045, 0.006, 0.045, { bevel: 0, middle: true }))));
    b.use(CREAM, still).tube([[0, 0, 0], [0.02, -0.06, 0.02], [-0.01, -0.11, 0.03]], 0.007, 5);
    b.move(-0.01, -0.13, 0.03, () => badge(b, 0.028));
  });
  return b.build(0.2);
};
const mooBox = (): MeshData => {
  const b = new Builder(1141);
  b.move(0, -0.13, 0, () => {
    b.use('#fffaf0', still).lathe([[0, 0], [0.155, 0], [0.16, 0.01], [0.16, 0.25], [0.155, 0.26], [0, 0.26]], 24);
    b.use('#2c2430', still);
    for (const [a, y, s] of [[0.9, 0.17, 1], [2.0, 0.09, 1.15], [3.3, 0.18, 0.9], [4.6, 0.1, 1.1], [5.5, 0.2, 0.8], [1.3, 0.05, 0.6]] as const) b.move(...at(a, 0.149, y), () => b.turn(a, () => b.ball(0.055 * s, 0.045 * s, 0.018, { detail: 2, rough: 0.12 })));
    b.use('#ff9dbd', still);
    for (const y of [0.003, 0.24]) b.move(0, y, 0, () => b.lathe([[0.158, 0], [0.167, 0.003], [0.167, 0.016], [0.158, 0.019]], 24));
    b.use('#8a4a5c', still);
    const hole = (x: number, z: number): void => { b.move(x, 0.261, z, () => b.lathe([[0.017, 0], [0, 0.001]], 8)); };
    ring(6, 0.075, hole);
    hole(0, 0);
    // A muzzle, or how would one know where it speaks.
    b.move(0, 0.1, 0.155, () => { b.use('#ffc0d2', still).ball(0.07, 0.045, 0.035, { detail: 2 }); b.use('#8a4a5c', still); for (const s of [-1, 1]) b.move(s * 0.026, 0.004, 0.032, () => b.ball(0.01, 0.013, 0.006)); });
    b.use('#2c1d18', still);
    for (const s of [-1, 1]) b.move(s * 0.05, 0.18, 0.152, () => b.ball(0.014, 0.018, 0.008));
  });
  return b.build(0.2);
};
/** Held by its handle, half a metre under the origin. */
const umbrella = (): MeshData => {
  const b = new Builder(1142);
  b.move(0, -0.5, 0, () => openUmbrella(b));
  return b.build(0.2);
};
const openUmbrella = (b: Builder): void => {
  b.use('#8a5a2a', still).tube([[0, 0.1, 0], [0, -0.05, 0], [0, -0.11, 0.03], [0, -0.13, 0.075], [0, -0.1, 0.115], [0, -0.07, 0.115]], 0.021, 8);
  // The handle ends as a parrot, which has opinions.
  b.use('#3fae6a', still).move(0, -0.06, 0.118, () => b.ball(0.035, 0.04, 0.038, { detail: 2 }));
  b.use('#ffb43c', still).move(0, -0.065, 0.145, () => b.pitch(1.9, () => b.cylinder(0.016, 0, 0.034, 7)));
  b.use('#cfd8e0', still).tube([[0, 0.08, 0], [0, 1.12, 0]], 0.012, 6);
  const n = 8;
  const rows = [[0.02, 1.08], [0.32, 1.0], [0.6, 0.84], [0.74, 0.68]] as const;
  // Between two ribs the cloth sinks a little, and its hem rises.
  const p = (half: number, r: number): Vec3 => at((half / 2 / n) * Math.PI * 2, rows[r][0] * (half % 2 ? 0.965 : 1), rows[r][1] + (half % 2 && r === 3 ? 0.06 : 0));
  for (let h = 0; h < n * 2; h++) for (let r = 1; r < rows.length; r++) {
    const q = [p(h, r), p(h + 1, r), p(h + 1, r - 1), p(h, r - 1)];
    const pale = Math.floor(h / 2) % 2;
    b.use(pale ? CREAM : '#3a4fb0', still).face(q);
    b.use(pale ? '#ead9b8' : '#2c3a86', still).face([...q].reverse());
  }
  ring(n, 1, (_, __, a) => { b.use('#cfd8e0', still).tube([at(a, 0.02, 0.85), at(a, 0.36, 0.97)], 0.005, 3); b.use(GOLD, still).move(...at(a, 0.74, 0.675), () => b.ball(0.016)); });
  b.use(GOLD, still).move(0, 1.08, 0, () => b.lathe([[0.03, 0], [0.012, 0.03], [0.01, 0.08], [0, 0.085]], 8));
};
const flute = (): MeshData => {
  const b = new Builder(1143);
  for (let k = 0; k < 7; k++) {
    const h = 0.42 - k * 0.04;
    b.use(k % 2 ? '#d9a65a' : '#c9904a', { vary: 0.03, snow: 0 }).move(-0.18 + k * 0.06, 0.16 - h, 0, () => b.lathe([[0, 0], [0.027, 0], [0.029, 0.01], [0.029, h], [0.02, h], [0.018, h - 0.05], [0, h - 0.05]], 10));
  }
  for (const [y, c] of [[0.06, '#d8303a'], [-0.03, '#3fa06a']] as const) for (const z of [-1, 1]) box(b, c, 0, y, z * 0.03, 0.42, 0.032, 0.012, 0.004);
  b.use('#6ab552', still).blade([0.2, 0.06, 0.03], [0.6, 0.7, 0.2], 0.12, 0.05, [0, 0.3, 1], 1, 0.02, 0.02);
  b.use('#ff8fb0', still).move(0.2, 0.06, 0.04, () => b.ball(0.026, 0.026, 0.016));
  return b.build(0.2);
};
/** As big as whoever carries it. */
const teddy = (): MeshData => {
  const b = new Builder(1144);
  const fur = { vary: 0.02, snow: 0 } as const;
  const [coat, pale] = ['#c98a4a', '#f3d9ae'] as const;
  b.move(0, -0.14, 0, () => {
    b.use(coat, fur).ball(0.27, 0.3, 0.22, { detail: 3, rough: 0.015 });
    b.use(pale, fur).move(0, -0.01, 0.07, () => b.ball(0.19, 0.21, 0.17, { detail: 3 }));
    b.move(0, 0.42, 0.02, () => {
      b.use(coat, fur).ball(0.23, 0.205, 0.2, { detail: 3, rough: 0.012 });
      for (const s of [-1, 1]) { b.use(coat, fur).move(s * 0.18, 0.165, -0.01, () => b.ball(0.08, 0.08, 0.05, { detail: 2 })); b.use(pale, fur).move(s * 0.18, 0.165, 0.028, () => b.ball(0.05, 0.05, 0.025, { detail: 2 })); }
      b.use(pale, fur).move(0, -0.05, 0.16, () => b.ball(0.095, 0.075, 0.07, { detail: 2 }));
      b.use('#4a2c22', still).move(0, -0.015, 0.225, () => b.ball(0.034, 0.024, 0.02, { detail: 2 }));
      b.tube([[-0.045, -0.085, 0.212], [-0.02, -0.1, 0.222], [0, -0.075, 0.23], [0.02, -0.1, 0.222], [0.045, -0.085, 0.212]], 0.007, 4);
      // One eye is a button. It always is.
      b.move(-0.085, 0.045, 0.185, () => b.turn(-0.35, () => badge(b, 0.034)));
      b.use('#2c1d18', still).move(0.085, 0.045, 0.178, () => b.ball(0.028, 0.032, 0.018, { detail: 2 }));
    });
    for (const s of [-1, 1]) {
      b.use(coat, fur).move(s * 0.29, 0.1, 0.06, () => b.roll(s * 0.8, () => b.ball(0.085, 0.17, 0.085, { detail: 2 })));
      b.move(s * 0.17, -0.25, 0.14, () => { b.use(coat, fur).ball(0.115, 0.105, 0.17, { detail: 2 }); b.use(pale, fur).move(0, 0, 0.13, () => b.ball(0.075, 0.075, 0.05, { detail: 2 })); });
      b.use('#d8303a', still).move(s * 0.075, 0.24, 0.185, () => b.roll(s * 0.25, () => b.slab(s > 0 ? [[-0.06, -0.012], [0.06, -0.055], [0.06, 0.055], [-0.06, 0.012]] : [[-0.06, -0.055], [0.06, -0.012], [0.06, 0.012], [-0.06, 0.055]], 0.035)));
    }
    b.move(0, 0.24, 0.2, () => b.ball(0.032));
  });
  return b.build(0.35);
};
const discoBall = (): MeshData => {
  const b = new Builder(1145);
  const [rows, r] = [11, 0.2];
  for (let j = 0; j < rows; j++) {
    const [p0, p1] = [(j / rows) * Math.PI, ((j + 1) / rows) * Math.PI];
    const n = Math.max(5, Math.round(Math.sin((p0 + p1) / 2) * 22));
    for (let k = 0; k < n; k++) {
      const [a0, a1] = [(k / n) * Math.PI * 2, ((k + 1) / n) * Math.PI * 2];
      const p = (a: number, q: number): Vec3 => at(a, Math.sin(q) * r, Math.cos(q) * r);
      const spark = (k * 7 + j * 5) % 11;
      const color = spark === 0 ? '#ffe27a' : spark === 3 ? '#ff9dd0' : spark === 6 ? '#8adfff' : k % 2 === j % 2 ? '#dfe8f2' : '#b8c6d6';
      b.use(color, { ...still, glow: spark % 3 === 0 && spark < 7 ? 2 : 5 });
      const q = [p(a0, p1), p(a1, p1), p(a1, p0), p(a0, p0)];
      if (j === 0) q.pop();
      else if (j === rows - 1) q.shift();
      b.face(q);
    }
  }
  b.use(GOLD, still).move(0, 0.185, 0, () => b.lathe([[0.05, 0], [0.05, 0.03], [0.02, 0.045], [0, 0.045]], 12));
  b.tube(Array.from({ length: 13 }, (_, k): Vec3 => { const a = (k / 12) * Math.PI * 2; return [Math.sin(a) * 0.03, 0.255 + Math.cos(a) * 0.03, 0]; }), 0.007, 5);
  return b.build(0);
};
const wand = (): MeshData => {
  const b = new Builder(1146);
  b.move(0, -0.26, 0, () => {
  b.use('#5a2f6a', { ...still, glow: 5 }).tube([[0, -0.12, 0], [0, 0.42, 0]], [0.02, 0.012], 8);
  b.use(CREAM, still).tube([[0, 0.36, 0], [0, 0.43, 0]], 0.0145, 8);
  b.use(GOLD, still).move(0, -0.13, 0, () => b.ball(0.026));
  b.move(0, 0.54, 0, () => star(b, 0.13, 0.045, '#ffe27a'));
  for (const [s, c] of [[-1, '#ff8fd0'], [1, '#8adfff']] as const) b.use(c, { ...still, sway: 0.02 }).tube([[0, 0.42, 0], [s * 0.05, 0.36, 0.02], [s * 0.03, 0.29, 0.03], [s * 0.08, 0.22, 0.02]], [0.012, 0.014, 0.012, 0.003], 5);
  });
  return b.build(0);
};
const bigButton = (): MeshData => { const b = new Builder(1147); badge(b, 0.42); return b.build(0.2); };

const each = (name: string, from: Record<string, (b: Builder) => void>, seed: number, ao: number): Record<string, () => MeshData> =>
  Object.fromEntries(Object.entries(from).map(([k, draw], n) => [`${name}${k}`, () => { const b = new Builder(seed + n); draw(b); return b.build(ao); }]));

export const LOTS: Record<string, () => MeshData> = {
  ...each('hat:', hats, 1150, 0.25), ...each('torso', outfits, 1170, 0.4), ...each('arm', arms, 1180, 0.2), ...each('forearm', forearms, 1190, 0.2),
  ...each('thigh', thighs, 1200, 0.2), ...each('shin', shins, 1210, 0.2), ...each('foot', feet, 1220, 0.2),
  popper, mooBox, umbrella, flute, teddy, discoBall, wand, bigButton,
};
