import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';

/**
 * Everything that can bite. Each one is a metre long, nose towards +z, centred
 * on the origin: the game gives it the size it was caught at.
 */

const still = { vary: 0, snow: 0 } as const;
const matte = { vary: 0.02, snow: 0 } as const;

type Band = readonly [from: number, color: string];
interface Swimmer {
  /** Half height, and how flat it is seen from the front. */
  h: number;
  w?: number;
  /** Where it is the thickest, 0 at the nose and 1 at the root of the tail. */
  hump?: number;
  /** Colours from the nose to the tail, each starting somewhere between 0 and 1. */
  skin: readonly Band[];
  belly?: string;
  fin: string;
  /** Length and half height of the tail, and how deeply it is forked. */
  tail?: readonly [number, number, number];
  /** Back fin: where it starts, how long, how high. */
  back?: readonly [number, number, number];
  /** Radius of the eyes, how many, and how high they sit. */
  eye?: number;
  eyes?: 0 | 2 | 3;
  up?: number;
  brow?: string;
  lips?: string;
  /** How far the nose stops from the front, to leave room for a horn. */
  nose?: number;
  glow?: 0 | 1 | 2;
}

const pair = (draw: (s: 1 | -1) => void): void => {
  draw(1);
  draw(-1);
};
const eyeball = (b: Builder, r: number, brow?: string): void => {
  b.use('#ffffff', still).ball(r * 0.7, r, r, { detail: 2 });
  b.use('#1f1a18', still).move(r * 0.45, 0, r * 0.18, () => b.ball(r * 0.4, r * 0.55, r * 0.5, { detail: 1 }));
  b.use('#ffffff', { ...still, glow: 1 }).move(r * 0.82, r * 0.26, r * 0.34, () => b.ball(r * 0.12, r * 0.17, r * 0.15, { detail: 1 }));
  if (brow) b.use(brow, still).move(r * 0.35, r * 0.95, r * 0.1, () => b.pitch(0.45, () => b.box(r * 0.9, r * 0.36, r * 2.1, { bevel: 0, middle: true })));
};
/** A flat fin standing in the plane of the body: x runs towards the nose, y up. */
const fin = (b: Builder, outline: ReadonlyArray<readonly [number, number]>, thick = 0.022): void => {
  b.turn(-Math.PI / 2, () => b.slab(outline, thick));
};

const swim = (b: Builder, o: Swimmer): { half: (t: number) => number; z: (t: number) => number; w: number } => {
  const [long, spread, fork] = o.tail ?? [0.2, 0.2, 0.5];
  const nose = 0.5 - (o.nose ?? 0);
  const root = -0.5 + long * 0.82;
  const hump = o.hump ?? 0.38;
  const w = o.w ?? 0.62;
  const z = (t: number): number => nose + (root - nose) * t;
  const half = (t: number): number => {
    const k = t < hump ? Math.sqrt(Math.max(0, 1 - ((hump - t) / hump) ** 2)) : 1 - 0.86 * ((t - hump) / (1 - hump)) ** 1.55;
    return o.h * Math.max(0, k);
  };
  const glow = o.glow ?? 0;
  o.skin.forEach(([from, color], k) => {
    const to = o.skin[k + 1]?.[0] ?? 1;
    const steps = Math.max(1, Math.ceil((to - from) * 15));
    // The wheel turns around y, which `pitch` lays towards the nose: the profile goes from the tail up.
    const rim = Array.from({ length: steps + 1 }, (_, s): readonly [number, number] => {
      const t = to + (from - to) * (s / steps);
      return [half(t), z(t)];
    });
    b.use(color, { ...matte, glow }).size(w, 1, 1, () => b.pitch(Math.PI / 2, () => b.lathe(rim, 18)));
  });
  if (o.belly) {
    const rim = Array.from({ length: 12 }, (_, s): readonly [number, number] => {
      const t = 0.9 - (s / 11) * 0.87;
      return [half(t) * 0.86, z(t)];
    });
    b.use(o.belly, { ...matte, glow }).move(0, -o.h * 0.19, 0, () => b.size(w * 0.94, 1, 1, () => b.pitch(Math.PI / 2, () => b.lathe([[0, z(0.92)], ...rim, [0, z(0.02)]], 18))));
  }
  b.use(o.fin, { ...matte, glow });
  const tip = -0.5;
  fin(b, [[root + 0.05, 0.02], [tip + long * 0.35, spread * 0.72], [tip, spread], [tip + long * fork, 0], [tip, -spread], [tip + long * 0.35, -spread * 0.72], [root + 0.05, -0.02]], 0.026);
  if (o.back) {
    const [at, run, high] = o.back;
    const a = z(at);
    const y = half(at) * 0.9;
    fin(b, [[a, y], [a - run * 0.35, y + high], [a - run, half(Math.min(1, at + run)) * 0.86]], 0.024);
    fin(b, [[a - run * 0.45, -half(at + run * 0.5) * 0.9], [a - run * 1.1, -half(at + run) - high * 0.55], [a - run * 1.05, -half(Math.min(1, at + run)) * 0.8]], 0.022);
  }
  // Small arms, which is what the side fins of a cartoon fish are.
  pair((s) => b.move(s * half(0.42) * w * 0.94, -o.h * 0.22, z(0.42), () => b.size(s, 1, 1, () => b.turn(-0.75, () => b.pitch(0.25, () => b.move(0, 0, -0.07, () => b.ball(0.012, o.h * 0.3, 0.085, { detail: 1 })))))));
  const r = o.eye ?? o.h * 0.27;
  const at = 0.17;
  if (o.eyes !== 0) {
    pair((s) => b.move(s * half(at) * w * 0.86, o.up ?? o.h * 0.2, z(at), () => b.size(s, 1, 1, () => b.turn(-0.3, () => eyeball(b, r, o.brow)))));
    if (o.eyes === 3) b.move(0, half(at) * 0.9 + r * 0.2, z(at + 0.04), () => b.turn(-Math.PI / 2, () => b.roll(0.5, () => eyeball(b, r))));
  }
  if (o.lips) b.use(o.lips, still).move(0, -o.h * 0.12, nose - 0.012, () => { b.move(0, 0.014, 0, () => b.ball(o.h * w * 0.34, 0.02, 0.026)); b.move(0, -0.016, -0.004, () => b.ball(o.h * w * 0.3, 0.02, 0.024)); });
  return { half, z, w };
};
const fishy = (seed: number, o: Swimmer, more?: (b: Builder, s: ReturnType<typeof swim>) => void): (() => MeshData) => () => {
  const b = new Builder(seed);
  const s = swim(b, o);
  more?.(b, s);
  return b.build(0.12);
};
/** Teeth along a mouth, pointing down or up. */
const teeth = (b: Builder, n: number, wide: number, size: number, up: boolean): void => {
  b.use('#fffaf0', still);
  for (let k = 0; k < n; k++) b.move((k / (n - 1) - 0.5) * wide, 0, -Math.abs(k / (n - 1) - 0.5) * wide * 0.9, () => b.size(1, up ? 1 : -1, 1, () => b.cylinder(size * 0.5, 0, size, 5)));
};
const lines = (b: Builder, color: string, paths: ReadonlyArray<readonly Vec3[]>, r: number): void => {
  b.use(color, still);
  for (const p of paths) b.tube(p, r, 5);
};

// ------------------------------------------------------------ in the sea

const sardine = fishy(1001, { h: 0.115, skin: [[0, '#3f6f9e']], belly: '#dfeaf0', fin: '#6f97b8', tail: [0.16, 0.12, 0.62], back: [0.42, 0.13, 0.06], lips: '#c7d5de' }, (b, s) => {
  b.use('#24486b', still);
  for (let k = 0; k < 4; k++) pair((q) => b.move(q * s.half(0.4 + k * 0.12) * s.w * 0.9, 0.035, s.z(0.4 + k * 0.12), () => b.ball(0.008, 0.013, 0.013, { detail: 1 })));
});
const maquereau = fishy(1002, {
  h: 0.125,
  skin: [[0, '#4f86c6'], [0.24, '#fff3dd'], [0.31, '#4f86c6'], [0.39, '#fff3dd'], [0.46, '#4f86c6'], [0.54, '#fff3dd'], [0.61, '#4f86c6'], [0.69, '#fff3dd'], [0.76, '#4f86c6'], [0.84, '#fff3dd'], [0.9, '#4f86c6']],
  fin: '#3a68a0', tail: [0.18, 0.15, 0.6], back: [0.36, 0.16, 0.08], lips: '#fff3dd',
}, (b, s) => {
  // A nightcap, for the pyjamas.
  b.use('#e4572e', still).move(0, s.half(0.13) * 0.72, s.z(0.13), () => b.pitch(-0.5, () => { b.cylinder(0.062, 0.03, 0.09, 12); b.tube([[0, 0.085, 0], [0, 0.13, -0.03], [0, 0.11, -0.09]], [0.03, 0.02, 0.009], 8); }));
  b.use('#ffffff', still).move(0, s.half(0.13) * 0.72 + 0.058, s.z(0.13) - 0.125, () => b.ball(0.026));
});
const clown = fishy(1003, {
  h: 0.2, w: 0.56,
  skin: [[0, '#ff7a1f'], [0.27, '#1f1a18'], [0.29, '#ffffff'], [0.38, '#1f1a18'], [0.4, '#ff7a1f'], [0.6, '#1f1a18'], [0.62, '#ffffff'], [0.72, '#1f1a18'], [0.74, '#ff7a1f'], [0.93, '#1f1a18'], [0.95, '#ffffff']],
  fin: '#ff8f33', tail: [0.2, 0.14, 0.12], back: [0.3, 0.32, 0.09], eye: 0.06, lips: '#ffb06a',
});
const globe = (): MeshData => {
  const b = new Builder(1004);
  b.use('#f2c84b', matte).ball(0.38, 0.37, 0.4, { detail: 3 });
  b.use('#fff6dc', matte).move(0, -0.07, 0.015, () => b.ball(0.35, 0.33, 0.38, { detail: 3 }));
  b.use('#c98f24', still);
  for (let k = 0; k < 46; k++) {
    const y = 0.93 - (k / 46) * 1.7;
    const a = k * 2.39996;
    const r = Math.sqrt(Math.max(0, 1 - y * y));
    const [x, z] = [Math.sin(a) * r, Math.cos(a) * r];
    if (z > 0.55 && Math.abs(y) < 0.6) continue;
    b.move(x * 0.37, y * 0.36, z * 0.39, () => b.turn(Math.atan2(x, z), () => b.pitch(Math.acos(y), () => b.cylinder(0.02, 0, 0.1, 5))));
  }
  b.use('#e0a52e', matte);
  fin(b, [[-0.36, 0.03], [-0.5, 0.11], [-0.47, 0], [-0.5, -0.11], [-0.36, -0.03]]);
  pair((s) => b.move(s * 0.4, 0, 0.02, () => b.ball(0.03, 0.08, 0.1, { detail: 1 })));
  pair((s) => b.move(s * 0.17, 0.12, 0.31, () => b.size(s, 1, 1, () => b.turn(-0.6, () => eyeball(b, 0.095, '#c98f24')))));
  b.use('#e4695a', still).move(0, -0.05, 0.4, () => b.ball(0.055, 0.045, 0.04));
  b.use('#7c2f2a', still).move(0, -0.05, 0.425, () => b.ball(0.03, 0.022, 0.03));
  return b.build(0.1);
};
const crabe = (): MeshData => {
  const b = new Builder(1005);
  // The tin, its label and its lid.
  b.move(0, 0.02, -0.12, () => b.pitch(-0.35, () => {
    b.use('#c9d0d6', matte).lathe([[0.2, 0], [0.215, 0.02], [0.2, 0.04], [0.2, 0.36], [0.215, 0.38], [0.2, 0.4], [0, 0.4]], 22);
    b.use('#3f9e58', still).lathe([[0.204, 0.08], [0.204, 0.32]], 22);
    b.use('#bfe06a', still);
    for (const [a, y] of [[0.25, 0.2], [0, 0.22], [-0.25, 0.2], [0.12, 0.14], [-0.12, 0.14]] as const) b.move(Math.sin(a) * 0.2, y, Math.cos(a) * 0.2, () => b.ball(0.04, 0.04, 0.02));
    b.use('#dfe5ea', matte).move(0, 0.4, -0.2, () => b.pitch(-0.7, () => b.move(0, 0, -0.19, () => b.cylinder(0.19, 0.19, 0.015, 20))));
  }));
  b.use('#e4572e', matte).move(0, -0.04, 0.12, () => b.ball(0.2, 0.1, 0.16, { detail: 2 }));
  pair((s) => {
    for (let k = 0; k < 3; k++) b.use('#d1472a', matte).tube([[s * 0.13, -0.06, 0.16 - k * 0.09], [s * 0.3, 0.0, 0.18 - k * 0.14], [s * 0.38, -0.2, 0.2 - k * 0.17]], [0.03, 0.026, 0.01], 6);
    b.use('#e4572e', matte).tube([[s * 0.13, -0.02, 0.22], [s * 0.27, 0.04, 0.3], [s * 0.22, 0.05, 0.38]], [0.035, 0.035, 0.03], 7);
    b.move(s * 0.2, 0.06, 0.42, () => b.turn(-s * 0.4, () => { b.ball(0.07, 0.055, 0.085, { detail: 2 }); b.move(0.035, 0, 0.075, () => b.ball(0.022, 0.03, 0.05)); b.move(-0.035, 0, 0.075, () => b.ball(0.022, 0.03, 0.05)); }));
    b.use('#d1472a', matte).tube([[s * 0.06, 0.02, 0.22], [s * 0.075, 0.12, 0.26]], 0.014, 5);
    b.move(s * 0.075, 0.15, 0.265, () => b.size(s, 1, 1, () => b.turn(-1.3, () => eyeball(b, 0.05))));
  });
  return b.build(0.3);
};
const poulpe = (): MeshData => {
  const b = new Builder(1006);
  b.use('#b06ad0', matte).move(0, 0.16, -0.04, () => b.ball(0.25, 0.3, 0.27, { detail: 3 }));
  b.use('#c98ae4', still);
  for (const [x, y, z] of [[0.16, 0.34, 0.06], [-0.18, 0.28, 0.05], [0.05, 0.43, 0], [-0.08, 0.38, -0.2], [0.2, 0.2, -0.14]] as const) b.move(x, y, z, () => b.ball(0.035, 0.03, 0.035));
  for (let k = 0; k < 8; k++) {
    const a = (k / 8) * Math.PI * 2 + 0.39;
    const [x, z] = [Math.sin(a), Math.cos(a)];
    const lift = k % 2 ? 0.1 : -0.02;
    b.use(k % 2 ? '#a45cc6' : '#b06ad0', matte).tube([[x * 0.14, -0.02, z * 0.14], [x * 0.28, -0.17, z * 0.28], [x * 0.4, -0.2 + lift, z * 0.4], [x * 0.46, -0.12 + lift * 1.6, z * 0.46], [x * 0.41, -0.06 + lift * 1.6, z * 0.42]], [0.085, 0.062, 0.045, 0.03, 0.012], 8);
  }
  pair((s) => b.move(s * 0.1, 0.12, 0.2, () => b.size(s, 1, 1, () => b.turn(-1.1, () => eyeball(b, 0.075)))));
  b.use('#6d2f86', still).move(0, 0.0, 0.225, () => b.ball(0.04, 0.02, 0.02));
  // A bow tie: the concert is about to start.
  b.use('#1f1a18', still).move(0, -0.075, 0.23, () => { pair((s) => b.move(s * 0.05, 0, 0, () => b.roll(s * Math.PI / 2, () => b.cylinder(0.012, 0.045, 0.06, 4)))); b.ball(0.02); });
  return b.build(0.25);
};
const troisYeux = fishy(1007, { h: 0.2, hump: 0.42, skin: [[0, '#f0a63c']], belly: '#ffd98a', fin: '#d97f27', tail: [0.22, 0.19, 0.4], back: [0.44, 0.2, 0.09], eyes: 3, eye: 0.062, lips: '#e4695a' });
const thon = fishy(1008, { h: 0.19, w: 0.74, hump: 0.36, skin: [[0, '#2f4f8a']], belly: '#d7e2ec', fin: '#f2c23c', tail: [0.2, 0.24, 0.72], back: [0.34, 0.12, 0.13], brow: '#22386a', lips: '#b9c7d6' }, (b, s) => {
  // Biceps, where a tuna keeps them.
  b.use('#3d62a4', matte);
  pair((q) => b.move(q * s.half(0.42) * s.w * 0.95, 0.0, s.z(0.46), () => b.ball(0.05, 0.05, 0.065, { detail: 2 })));
  b.use('#f2c23c', matte);
  for (let k = 0; k < 4; k++) b.move(0, s.half(0.66 + k * 0.08) * 0.94, s.z(0.66 + k * 0.08), () => fin(b, [[0, 0], [-0.035, 0.03], [-0.03, 0]]));
});
const espadon = fishy(1009, { h: 0.115, w: 0.72, nose: 0.3, skin: [[0, '#3b5f86']], belly: '#d5dfe6', fin: '#2b4766', tail: [0.18, 0.2, 0.75], back: [0.26, 0.13, 0.17], eye: 0.036, brow: '#24405c' }, (b) => {
  b.use('#c3cad1', matte).tube([[0, 0, 0.16], [0, 0.012, 0.32], [0, 0.02, 0.5]], [0.032, 0.018, 0.004], 8);
  // The guard of a foil, and a thin moustache.
  b.use('#e0b24a', still).move(0, 0.0, 0.2, () => b.pitch(Math.PI / 2, () => b.lathe([[0.02, 0], [0.066, 0.01], [0.07, 0.024], [0.02, 0.03]], 16)));
  lines(b, '#2b2320', [[[0.02, -0.035, 0.195], [0.06, -0.045, 0.19], [0.09, -0.02, 0.175]], [[-0.02, -0.035, 0.195], [-0.06, -0.045, 0.19], [-0.09, -0.02, 0.175]]], 0.007);
});
const raie = (): MeshData => {
  const b = new Builder(1010);
  b.use('#6b7fa6', matte).move(0, 0, 0.1, () => b.ball(0.4, 0.075, 0.33, { detail: 3, shape: (v) => 1 - 0.34 * Math.abs(v[0]) * Math.abs(v[2]) * 2 + (v[2] > 0 ? 0.1 * v[2] : 0) }));
  b.use('#eef2f7', matte).move(0, -0.028, 0.1, () => b.ball(0.37, 0.06, 0.31, { detail: 3 }));
  b.use('#90a3c8', still);
  for (const [x, z] of [[0.17, 0.05], [-0.2, 0.1], [0.24, 0.18], [-0.12, -0.05], [0.07, -0.08], [-0.27, 0.2]] as const) b.move(x, 0.058, z, () => b.ball(0.034, 0.012, 0.034));
  b.use('#5a6d92', matte).tube([[0, 0.01, -0.18], [0, 0.03, -0.34], [0, 0, -0.5]], [0.03, 0.014, 0.005], 6);
  pair((s) => b.move(s * 0.085, 0.085, 0.27, () => b.size(s, 1, 1, () => b.turn(-1.0, () => eyeball(b, 0.042)))));
  b.use('#40506e', still).tube([[-0.05, 0.02, 0.445], [0, 0.008, 0.455], [0.05, 0.02, 0.445]], 0.007, 5);
  return b.build(0.1);
};
const lune = (): MeshData => {
  const b = new Builder(1011);
  b.use('#c9d3e6', { ...matte, glow: 1 }).move(0, 0, 0.04, () => b.ball(0.11, 0.36, 0.42, { detail: 3 }));
  b.use('#aab8d4', still);
  for (const [y, z, r] of [[0.16, -0.08, 0.06], [-0.12, -0.02, 0.045], [0.02, -0.22, 0.05], [0.22, 0.12, 0.035], [-0.2, 0.14, 0.04]] as const) pair((s) => b.move(s * 0.094, y, z, () => b.ball(0.02, r, r)));
  b.use('#96a6c8', matte);
  fin(b, [[-0.12, 0.3], [-0.28, 0.62], [-0.33, 0.22]], 0.04);
  fin(b, [[-0.12, -0.3], [-0.28, -0.62], [-0.33, -0.22]], 0.04);
  fin(b, [[-0.3, 0.24], [-0.44, 0.17], [-0.5, 0], [-0.44, -0.17], [-0.3, -0.24]], 0.04);
  pair((s) => b.move(s * 0.09, 0.07, 0.3, () => b.size(s, 1, 1, () => b.turn(-0.25, () => eyeball(b, 0.058)))));
  b.use('#e4a0a8', still).move(0, -0.02, 0.455, () => b.ball(0.03, 0.034, 0.022));
  return b.build(0.1);
};
const requin = fishy(1012, { h: 0.155, w: 0.85, hump: 0.36, skin: [[0, '#7d8ea3']], belly: '#f2f5f7', fin: '#69798d', tail: [0.2, 0.24, 0.6], back: [0.36, 0.17, 0.17], eye: 0.036, up: 0.045 }, (b, s) => {
  b.use('#8f3a3a', still).move(0, -0.062, s.z(0.12), () => b.ball(0.085, 0.024, 0.055, { detail: 2 }));
  b.move(0, -0.045, s.z(0.12) + 0.042, () => teeth(b, 7, 0.14, 0.028, false));
  // He blushes.
  b.use('#f2a0a0', still);
  pair((q) => b.move(q * 0.1, -0.005, s.z(0.16), () => b.ball(0.022, 0.018, 0.028)));
  b.use('#69798d', matte);
  pair((q) => b.move(q * 0.11, -0.05, s.z(0.42), () => b.roll(-q * 0.5, () => b.size(q, 1, 1, () => b.face([[0, 0, 0.06], [0.2, 0, -0.1], [0, 0, -0.06]], 1).face([[0, 0, -0.06], [0.2, 0, -0.1], [0, 0, 0.06]], 1)))));
});
const baudroie = (): MeshData => {
  const b = new Builder(1013);
  b.use('#5a4668', matte).move(0, 0, 0.06, () => b.ball(0.29, 0.29, 0.34, { detail: 3, rough: 0.02 }));
  b.use('#3a1c30', still).move(0, -0.06, 0.3, () => b.ball(0.2, 0.12, 0.12, { detail: 2 }));
  b.move(0, 0.035, 0.4, () => teeth(b, 7, 0.3, 0.08, false));
  b.move(0, -0.15, 0.39, () => teeth(b, 7, 0.28, 0.09, true));
  b.use('#6d567c', matte);
  fin(b, [[-0.2, 0.04], [-0.5, 0.18], [-0.42, 0], [-0.5, -0.18], [-0.2, -0.04]], 0.04);
  fin(b, [[-0.02, 0.27], [-0.16, 0.4], [-0.22, 0.2]], 0.03);
  pair((s) => b.move(s * 0.27, -0.06, 0.0, () => b.ball(0.02, 0.07, 0.09)));
  pair((s) => b.move(s * 0.14, 0.13, 0.3, () => b.size(s, 1, 1, () => b.turn(-0.8, () => eyeball(b, 0.055)))));
  // The street lamp.
  b.use('#3b2f45', matte).tube([[0, 0.26, 0.12], [0, 0.46, 0.2], [0, 0.5, 0.36], [0, 0.44, 0.44]], [0.022, 0.016, 0.014, 0.012], 7);
  b.use('#2b2430', still).move(0, 0.4, 0.45, () => b.cylinder(0.065, 0.02, 0.05, 10));
  b.use('#ffe58a', { ...still, glow: 2 }).move(0, 0.375, 0.45, () => b.ball(0.055, 0.055, 0.055, { detail: 2 }));
  return b.build(0.1);
};
const sousMarin = (): MeshData => {
  const b = new Builder(1014);
  b.use('#f7cf2f', matte).size(0.82, 1, 1, () => b.pitch(Math.PI / 2, () => b.lathe([[0, -0.4], [0.07, -0.38], [0.15, -0.26], [0.2, -0.08], [0.21, 0.14], [0.19, 0.32], [0.12, 0.45], [0, 0.5]], 22)));
  b.use('#e4572e', still).size(0.83, 1.01, 1, () => b.pitch(Math.PI / 2, () => { b.lathe([[0.2, -0.09], [0.213, -0.04]], 22); }));
  b.use('#f7cf2f', matte).move(0, 0.17, 0.04, () => b.size(0.7, 1, 1.3, () => b.lathe([[0.09, 0], [0.09, 0.12], [0.07, 0.15], [0, 0.155]], 16)));
  b.use('#e4572e', still).move(0, 0.3, 0.08, () => b.tube([[0, 0, 0], [0, 0.12, 0], [0, 0.13, 0.05]], 0.014, 6));
  for (const z of [-0.14, 0.04, 0.22]) pair((s) => b.move(s * 0.16, 0.03, z, () => b.roll(-s * Math.PI / 2, () => { b.use('#c8a020', still).cylinder(0.055, 0.052, 0.018, 14); b.use('#bfe6f5', { ...still, glow: 2 }).move(0, 0.012, 0, () => b.cylinder(0.038, 0.036, 0.012, 14)); })));
  b.use('#3f9ec4', matte);
  fin(b, [[-0.3, 0.08], [-0.46, 0.2], [-0.42, 0]], 0.03);
  fin(b, [[-0.3, -0.08], [-0.46, -0.2], [-0.42, 0]], 0.03);
  b.use('#e0b24a', still).move(0, 0, -0.44, () => { b.ball(0.026); for (let k = 0; k < 3; k++) b.roll((k * Math.PI * 2) / 3, () => b.move(0, 0.065, 0, () => b.turn(0.5, () => b.ball(0.026, 0.055, 0.009)))); });
  return b.build(0.15);
};
const ancien = (): MeshData => {
  const b = new Builder(1015);
  const skin = '#5b9a6a';
  b.use(skin, matte).move(0, -0.14, -0.03, () => b.ball(0.2, 0.23, 0.18, { detail: 3 }));
  b.use('#8cc490', still).move(0, -0.17, 0.05, () => b.ball(0.14, 0.17, 0.12, { detail: 2 }));
  b.use(skin, matte).move(0, 0.2, 0.02, () => b.ball(0.23, 0.24, 0.23, { detail: 3 }));
  for (let k = 0; k < 5; k++) {
    const x = (k - 2) * 0.062;
    b.use(k % 2 ? '#4f8a5e' : '#6aa878', matte).tube([[x * 0.9, 0.12, 0.2], [x * 1.25, 0, 0.26], [x * 1.4, -0.1, 0.25], [x * 1.7, -0.13, 0.31]], [0.036, 0.03, 0.021, 0.008], 7);
  }
  pair((s) => {
    b.move(s * 0.1, 0.23, 0.2, () => b.size(s, 1, 1, () => b.turn(-1.0, () => { b.use('#ffd84a', { ...still, glow: 2 }).ball(0.04, 0.062, 0.062, { detail: 2 }); b.use('#1f1a18', still).move(0.028, 0, 0.006, () => b.ball(0.02, 0.045, 0.014)); })));
    b.use(skin, matte).tube([[s * 0.16, -0.04, 0.02], [s * 0.27, -0.12, 0.08], [s * 0.22, -0.15, 0.17]], [0.05, 0.042, 0.03], 7);
    b.move(s * 0.11, -0.35, 0.05, () => b.ball(0.075, 0.05, 0.11, { detail: 2 }));
    b.use('#3f7450', matte).move(s * 0.13, 0.02, -0.17, () => b.turn(-s * 0.5, () => b.size(s, 1, 1, () => b.slab([[0, -0.08], [0.08, 0.06], [0.2, 0.2], [0.24, 0.07], [0.19, 0.02], [0.2, -0.05], [0.12, -0.06]], 0.02))));
  });
  return b.build(0.2);
};

// ------------------------------------------------------------ where it is cold

const hareng = fishy(1016, { h: 0.12, skin: [[0, '#8fc4dc']], belly: '#f4fbff', fin: '#6ba8c6', tail: [0.18, 0.14, 0.6], back: [0.42, 0.13, 0.07], lips: '#cfe8f2' }, (b, s) => {
  b.use('#f8fdff', still);
  for (let k = 0; k < 7; k++) b.move(((k % 3) - 1) * 0.02, s.half(0.25 + k * 0.09) * 0.93, s.z(0.25 + k * 0.09), () => b.ball(0.035, 0.022, 0.045, { rough: 0.05 }));
  for (let k = 0; k < 4; k++) b.move(0, -s.half(0.34 + k * 0.12) * 1.12, s.z(0.34 + k * 0.12), () => b.size(1, -1, 1, () => b.cylinder(0.014, 0, 0.055 + (k % 2) * 0.03, 5)));
});
const saumon = fishy(1017, { h: 0.145, skin: [[0, '#e8836a']], belly: '#ffd9c4', fin: '#c4604c', tail: [0.17, 0.16, 0.45], back: [0.42, 0.14, 0.08], lips: '#f2b0a0' }, (b, s) => {
  // A climbing rope, a hat with a feather.
  b.use('#f2c23c', still);
  for (const t of [0.5, 0.545, 0.59]) b.size(s.w + 0.03, 1, 1, () => b.move(0, 0, s.z(t), () => b.pitch(Math.PI / 2, () => b.lathe([[s.half(t) * 0.99, -0.014], [s.half(t) * 1.07, 0], [s.half(t) * 0.99, 0.014]], 18))));
  b.use('#3f7a4a', still).move(0, s.half(0.14) * 0.74, s.z(0.14), () => b.pitch(-0.35, () => { b.lathe([[0, 0], [0.1, 0], [0.1, 0.014], [0.058, 0.02], [0.05, 0.085], [0, 0.095]], 16); }));
  b.use('#e4572e', still).move(0.05, s.half(0.14) * 0.74 + 0.04, s.z(0.14) - 0.02, () => b.pitch(-0.7, () => b.ball(0.008, 0.07, 0.02)));
});
const narval = fishy(1018, { h: 0.15, w: 0.84, nose: 0.3, hump: 0.4, skin: [[0, '#9fb2c8']], belly: '#f3f6f9', fin: '#8296ae', tail: [0.14, 0.15, 0.5], eye: 0.036, up: 0.01 }, (b, s) => {
  b.use('#7c90a8', still);
  for (const [t, y] of [[0.4, 0.08], [0.5, 0.05], [0.58, 0.08], [0.68, 0.03], [0.34, 0.1]] as const) pair((q) => b.move(q * s.half(t) * s.w * 0.72, y, s.z(t), () => b.ball(0.022, 0.018, 0.026)));
  // The horn turns on itself.
  b.use('#fff3dd', matte).tube([[0, 0.03, 0.17], [0, 0.06, 0.5]], [0.026, 0.003], 8);
  b.use('#e0c890', still);
  for (let k = 0; k < 7; k++) b.move(0, 0.033 + k * 0.0037, 0.19 + k * 0.04, () => b.pitch(0.35, () => b.pitch(Math.PI / 2, () => b.lathe([[0.024 - k * 0.0029, -0.005], [0.031 - k * 0.0031, 0], [0.024 - k * 0.0029, 0.005]], 9))));
  b.use('#40506e', still).tube([[-0.04, -0.055, 0.185], [0, -0.065, 0.196], [0.04, -0.055, 0.185]], 0.006, 5);
});
const omble = fishy(1019, { h: 0.14, skin: [[0, '#5e8f8a']], belly: '#f2b28a', fin: '#e07a4a', tail: [0.18, 0.15, 0.35], back: [0.42, 0.15, 0.08], lips: '#cfe0dc' }, (b, s) => {
  b.use('#ffd9b8', still);
  for (const [t, y] of [[0.36, 0.07], [0.46, 0.03], [0.52, 0.08], [0.62, 0.045], [0.7, 0.02], [0.4, 0.0]] as const) pair((q) => b.move(q * s.half(t) * s.w * 0.86, y, s.z(t), () => b.ball(0.012, 0.014, 0.016, { detail: 1 })));
  // A bobble scarf.
  b.use('#d8344a', still).size(s.w + 0.05, 1, 1, () => b.move(0, 0, s.z(0.32), () => b.pitch(Math.PI / 2, () => b.lathe([[s.half(0.32) * 0.98, -0.034], [s.half(0.32) * 1.09, -0.02], [s.half(0.32) * 1.09, 0.02], [s.half(0.32) * 0.98, 0.034]], 18))));
  b.move(0.095, -0.08, s.z(0.36), () => b.pitch(0.5, () => b.box(0.02, 0.15, 0.06, { bevel: 0.005, middle: true })));
});
const contrebandier = (): MeshData => {
  const b = new Builder(1020);
  b.use('#5d6670', matte).box(0.62, 1, 0.14, { bevel: 0.03, middle: true });
  b.use('#3e454d', still);
  pair((s) => { b.move(s * 0.31, 0, 0, () => b.box(0.05, 0.86, 0.17, { bevel: 0.01, middle: true })); for (let k = 0; k < 4; k++) b.use(['#e4572e', '#ffd84a', '#7ac74f', '#4fb4cf'][k], { ...still, glow: 2 }).move(s * 0.34, 0.24 - k * 0.14, 0.03, () => b.box(0.012, 0.06, 0.05, { bevel: 0, middle: true })); b.use('#3e454d', still); });
  // A little man in relief, both hands up, quite sure of himself.
  b.use('#76818c', matte).move(0, 0, 0.05, () => {
    b.move(0, 0.26, 0, () => { b.ball(0.12, 0.135, 0.08, { detail: 2 }); });
    b.move(0, -0.06, 0, () => b.ball(0.15, 0.2, 0.07, { detail: 2 }));
    pair((s) => {
      b.tube([[s * 0.13, 0.04, 0.01], [s * 0.2, 0.0, 0.04], [s * 0.17, 0.12, 0.06]], [0.04, 0.036, 0.03], 7);
      b.move(s * 0.165, 0.16, 0.065, () => b.ball(0.04, 0.05, 0.025));
      b.tube([[s * 0.07, -0.2, 0], [s * 0.075, -0.4, 0.01]], [0.055, 0.045], 7);
    });
  });
  b.use('#4a525b', still);
  pair((s) => b.move(s * 0.045, 0.275, 0.122, () => b.ball(0.022, 0.012, 0.012)));
  b.tube([[-0.04, 0.2, 0.12], [0.01, 0.188, 0.126], [0.05, 0.21, 0.118]], 0.007, 5);
  return b.build(0.35);
};
const manchot = (): MeshData => {
  const b = new Builder(1021);
  b.use('#2a2d3a', matte).ball(0.24, 0.4, 0.23, { detail: 3, shape: (v) => 1 - 0.12 * Math.max(0, v[1]) });
  b.use('#fffaf0', matte).move(0, -0.05, 0.05, () => b.ball(0.19, 0.31, 0.195, { detail: 3 }));
  b.use('#2a2d3a', matte).move(0, 0.32, 0, () => b.ball(0.175, 0.165, 0.17, { detail: 3 }));
  b.use('#fffaf0', still);
  pair((s) => b.move(s * 0.06, 0.315, 0.1, () => b.ball(0.07, 0.085, 0.07, { detail: 2 })));
  pair((s) => b.move(s * 0.062, 0.33, 0.155, () => { b.use('#1f1a18', still).ball(0.02, 0.028, 0.016); }));
  b.use('#f2a02e', still).move(0, 0.265, 0.17, () => b.pitch(Math.PI / 2, () => b.cylinder(0.04, 0.004, 0.085, 8)));
  pair((s) => { b.use('#2a2d3a', matte).tube([[s * 0.21, 0.12, 0], [s * 0.31, -0.04, 0.03], [s * 0.34, -0.16, 0.07]], [0.05, 0.05, 0.018], 7); b.use('#f2a02e', still).move(s * 0.1, -0.41, 0.08, () => b.ball(0.08, 0.03, 0.12, { detail: 2 })); });
  b.use('#d8344a', still).move(0, 0.165, 0.2, () => { pair((s) => b.move(s * 0.045, 0, 0, () => b.roll(s * Math.PI / 2, () => b.cylinder(0.012, 0.045, 0.055, 4)))); b.ball(0.02); });
  b.use('#1f1a18', still);
  for (const y of [0.05, -0.06]) b.move(0, y, 0.245, () => b.ball(0.014, 0.014, 0.01));
  return b.build(0.2);
};

// ------------------------------------------------------------ in the lake

const carpe = fishy(1022, { h: 0.225, w: 0.55, hump: 0.4, skin: [[0, '#e2502f']], belly: '#ffd2a0', fin: '#ffe6b0', tail: [0.24, 0.23, 0.35], back: [0.32, 0.26, 0.13], eye: 0.07, lips: '#ffc7a0' }, (b, s) => {
  lines(b, '#ffe6b0', [[[0.05, -0.05, 0.44], [0.16, -0.13, 0.42], [0.2, -0.24, 0.34]], [[-0.05, -0.05, 0.44], [-0.16, -0.13, 0.42], [-0.2, -0.24, 0.34]]], 0.011);
  b.use('#c83f22', still);
  for (let r = 0; r < 4; r++) for (let k = 0; k < 3; k++) pair((q) => b.move(q * s.half(0.42 + r * 0.1) * s.w * 0.93, 0.1 - k * 0.075 + (r % 2) * 0.035, s.z(0.42 + r * 0.1), () => b.ball(0.012, 0.03, 0.022, { detail: 1 })));
});
const brochet = fishy(1023, { h: 0.095, w: 0.78, hump: 0.42, skin: [[0, '#6f8a3c'], [0.3, '#8aa64c'], [0.37, '#6f8a3c'], [0.48, '#8aa64c'], [0.55, '#6f8a3c'], [0.66, '#8aa64c'], [0.73, '#6f8a3c']], belly: '#efe9b8', fin: '#a86a34', tail: [0.15, 0.13, 0.4], back: [0.68, 0.13, 0.09], eye: 0.03, up: 0.045, brow: '#465a24' }, (b) => {
  b.use('#7a2f2a', still).move(0, -0.012, 0.44, () => b.ball(0.06, 0.018, 0.085, { detail: 2 }));
  b.move(0, 0.0, 0.485, () => teeth(b, 7, 0.09, 0.03, false));
  b.move(0, -0.03, 0.48, () => teeth(b, 6, 0.08, 0.026, true));
});
const grenouille = (): MeshData => {
  const b = new Builder(1024);
  const skin = '#76b947';
  b.use(skin, matte).move(0, -0.08, -0.04, () => b.ball(0.3, 0.24, 0.32, { detail: 3 }));
  b.use('#e6f2b0', matte).move(0, -0.12, 0.05, () => b.ball(0.25, 0.19, 0.26, { detail: 3 }));
  b.use(skin, matte).move(0, 0.12, 0.13, () => b.ball(0.28, 0.17, 0.22, { detail: 3 }));
  pair((s) => {
    b.use(skin, matte).move(s * 0.15, 0.25, 0.16, () => b.ball(0.095, 0.095, 0.095, { detail: 2 }));
    b.move(s * 0.16, 0.26, 0.21, () => b.size(s, 1, 1, () => b.turn(-1.2, () => eyeball(b, 0.075))));
    b.use(skin, matte).move(s * 0.3, -0.18, -0.1, () => b.turn(s * 0.5, () => b.ball(0.1, 0.13, 0.22, { detail: 2 })));
    b.use('#649e3a', matte).move(s * 0.36, -0.31, 0.12, () => b.ball(0.13, 0.03, 0.16, { detail: 2 }));
    b.tube([[s * 0.2, -0.12, 0.18], [s * 0.24, -0.28, 0.26]], [0.045, 0.035], 7);
    b.move(s * 0.24, -0.31, 0.3, () => b.ball(0.075, 0.025, 0.085, { detail: 2 }));
  });
  b.use('#3f6b26', still).tube([[-0.19, 0.1, 0.29], [-0.09, 0.06, 0.345], [0.09, 0.06, 0.345], [0.19, 0.1, 0.29]], 0.011, 6);
  b.use('#f2c23c', { ...still, glow: 1 }).move(0, 0.26, 0.06, () => { b.lathe([[0.1, 0], [0.105, 0.05], [0.09, 0.05], [0.088, 0]], 16); for (let k = 0; k < 5; k++) b.turn((k * Math.PI * 2) / 5, () => b.move(0, 0.045, 0.097, () => { b.cylinder(0.026, 0, 0.08, 5); b.move(0, 0.085, 0, () => b.ball(0.014)); })); });
  return b.build(0.2);
};
const glouton = fishy(1025, { h: 0.2, w: 0.86, hump: 0.3, skin: [[0, '#4d5a4a']], belly: '#c9c2a0', fin: '#3a4638', tail: [0.15, 0.17, 0.15], back: [0.34, 0.15, 0.1], eye: 0.042, up: 0.09, brow: '#d9d4c0' }, (b, s) => {
  // Half the lake is behind that mouth.
  b.use('#5c2a2a', still).move(0, -0.045, 0.42, () => b.ball(0.15, 0.03, 0.08, { detail: 2 }));
  b.use('#8c9a82', matte).move(0, -0.012, 0.425, () => b.ball(0.165, 0.026, 0.085, { detail: 2 })).move(0, -0.082, 0.415, () => b.ball(0.15, 0.028, 0.08, { detail: 2 }));
  b.use('#fffaf0', still).move(0.06, -0.035, 0.492, () => b.box(0.028, 0.04, 0.012, { bevel: 0.003, middle: true }));
  const w = (x: number, y: number, l: number): Vec3[] => [[x * 0.13, y, 0.42], [x * (0.13 + l * 0.45), y + 0.02, 0.42 - l * 0.1], [x * (0.13 + l * 0.8), y - 0.06, 0.4 - l * 0.4], [x * (0.13 + l * 0.75), y - 0.14, 0.38 - l * 0.8]];
  lines(b, '#6b7862', [w(1, 0.01, 0.34), w(-1, 0.01, 0.34), w(1, -0.08, 0.2), w(-1, -0.08, 0.2)], 0.012);
  // Thirty years of other people's hooks.
  b.use('#c3cad1', still).tube([[0.15, -0.02, 0.4], [0.18, -0.07, 0.42], [0.155, -0.1, 0.44], [0.13, -0.07, 0.45]], 0.006, 5);
  b.use('#e4342e', still).move(0.15, -0.02, 0.4, () => b.ball(0.018));
  b.use('#a9b29a', still);
  for (const [t, y, a] of [[0.42, 0.06, 0.4], [0.47, 0.05, 0.4], [0.6, 0.02, -0.3]] as const) b.move(s.half(t) * s.w * 0.93, y, s.z(t), () => b.pitch(a, () => b.ball(0.01, 0.055, 0.007)));
});
const dragon = (): MeshData => {
  const b = new Builder(1026);
  const path: Vec3[] = [[0, 0.1, 0.34], [0.02, 0.0, 0.24], [0.05, -0.12, 0.12], [0.02, -0.12, -0.02], [-0.05, 0.02, -0.13], [-0.03, 0.12, -0.25], [0.03, 0.06, -0.36], [0.02, 0.0, -0.44]];
  b.use('#c8352a', matte).tube(path, [0.1, 0.105, 0.105, 0.1, 0.088, 0.07, 0.045, 0.02], 12);
  b.use('#ffd98a', still).tube(path.map((p): Vec3 => [p[0], p[1] - 0.022, p[2] + 0.012]), [0.085, 0.09, 0.09, 0.085, 0.074, 0.058, 0.035, 0.012], 12);
  b.use('#ffd84a', { ...still, glow: 1 });
  path.slice(0, 7).forEach((p, k) => { const q = path[k + 1]; for (const f of [0.2, 0.7]) b.move(p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f + 0.09 - k * 0.008, p[2] + (q[2] - p[2]) * f, () => b.pitch(-0.5, () => b.cylinder(0.028, 0, 0.09, 4))); });
  fin(b, [[-0.4, 0.02], [-0.47, 0.17], [-0.5, 0.02], [-0.47, -0.13]], 0.02);
  b.use('#d8402f', matte).move(0, 0.15, 0.36, () => { b.ball(0.13, 0.115, 0.13, { detail: 3 }); b.move(0, -0.025, 0.1, () => b.ball(0.095, 0.065, 0.075, { detail: 2 })); });
  b.use('#ffe6b0', still);
  pair((s) => {
    b.tube([[s * 0.06, 0.24, 0.32], [s * 0.1, 0.33, 0.27], [s * 0.09, 0.4, 0.2]], [0.022, 0.015, 0.004], 6);
    b.tube([[s * 0.075, 0.12, 0.48], [s * 0.19, 0.15, 0.47], [s * 0.24, 0.05, 0.4], [s * 0.3, 0.09, 0.32]], [0.011, 0.01, 0.008, 0.004], 5);
    b.move(s * 0.075, 0.19, 0.44, () => b.size(s, 1, 1, () => b.turn(-0.9, () => eyeball(b, 0.04, '#8f1f1a'))));
    b.use('#ffd84a', { ...still, glow: 1 }).move(s * 0.12, 0.13, 0.31, () => b.turn(s * 2.4, () => b.size(1, 1, 1, () => b.slab([[0, -0.06], [0.13, 0.07], [0.09, 0], [0.13, -0.06]], 0.014))));
    b.use('#ffe6b0', still);
  });
  b.move(0, 0.095, 0.5, () => teeth(b, 5, 0.11, 0.03, false));
  return b.build(0.15);
};

// ------------------------------------------------------------ in the fountain and in the cave

const bulle = fishy(1027, { h: 0.22, w: 0.72, hump: 0.42, skin: [[0, '#ff8a2a']], belly: '#ffd27a', fin: '#ffb45a', tail: [0.32, 0.25, 0.55], back: [0.36, 0.22, 0.11], eye: 0.085, lips: '#ffcf9a' }, (b, s) => {
  // The mayor's fish wears the mayor's hat.
  b.use('#3a2a58', still).move(0, s.half(0.16) * 0.78, s.z(0.16), () => b.pitch(-0.3, () => { b.lathe([[0, 0], [0.11, 0], [0.11, 0.014], [0.07, 0.016], [0.075, 0.13], [0, 0.132]], 18); b.use('#e4572e', still).lathe([[0.0735, 0.02], [0.0745, 0.05]], 18); }));
});
const tortue = (): MeshData => {
  const b = new Builder(1028);
  const skin = '#7cb85a';
  b.use('#5b7a34', matte).move(0, 0.0, -0.06, () => b.ball(0.3, 0.2, 0.32, { detail: 3 }));
  b.use('#7a9a48', still);
  for (const [x, y, z] of [[0, 0.19, -0.06], [0.16, 0.14, 0.05], [-0.16, 0.14, 0.05], [0.16, 0.14, -0.18], [-0.16, 0.14, -0.18], [0, 0.13, 0.16], [0, 0.13, -0.28]] as const) b.move(x, y, z, () => b.ball(0.085, 0.03, 0.085, { detail: 1 }));
  b.use('#e8d08a', matte).move(0, -0.06, -0.05, () => b.ball(0.27, 0.15, 0.3, { detail: 3 }));
  b.use(skin, matte).move(0, 0.07, 0.34, () => b.ball(0.14, 0.135, 0.15, { detail: 3 }));
  // The band, its knot, and what it hides.
  b.use('#f08a24', still).move(0, 0.1, 0.34, () => b.lathe([[0.137, -0.032], [0.148, -0.02], [0.148, 0.02], [0.137, 0.032]], 20)).tube([[0.02, 0.1, 0.2], [0.08, 0.13, 0.12], [0.06, 0.17, 0.06]], [0.02, 0.018, 0.005], 5).tube([[-0.02, 0.1, 0.2], [-0.03, 0.15, 0.11], [-0.08, 0.16, 0.05]], [0.02, 0.018, 0.005], 5);
  pair((s) => {
    b.use('#ffffff', still).move(s * 0.055, 0.1, 0.475, () => b.ball(0.034, 0.024, 0.016));
    b.use('#1f1a18', still).move(s * 0.05, 0.1, 0.489, () => b.ball(0.012, 0.015, 0.008));
    b.use(skin, matte).move(s * 0.28, -0.08, 0.12, () => b.turn(s * 0.8, () => b.ball(0.07, 0.05, 0.13, { detail: 2 })));
    b.move(s * 0.24, -0.1, -0.28, () => b.turn(-s * 0.7, () => b.ball(0.07, 0.05, 0.11, { detail: 2 })));
  });
  b.use('#3f6b26', still).tube([[-0.05, 0.03, 0.47], [0.0, 0.015, 0.487], [0.06, 0.04, 0.465]], 0.007, 5);
  return b.build(0.25);
};
const aveugle = fishy(1029, { h: 0.16, hump: 0.34, skin: [[0, '#f2cfd0']], belly: '#fff0ee', fin: '#e0a8b0', tail: [0.22, 0.17, 0.4], back: [0.4, 0.2, 0.08], eyes: 0, lips: '#e4899a' }, (b, s) => {
  // Dark glasses, for style.
  b.use('#1f1a18', still);
  pair((q) => b.move(q * 0.062, 0.055, s.z(0.1), () => b.turn(q * 0.55, () => b.pitch(Math.PI / 2, () => b.cylinder(0.05, 0.05, 0.02, 14)))));
  b.tube([[-0.03, 0.065, s.z(0.075)], [0.03, 0.065, s.z(0.075)]], 0.009, 5);
  pair((q) => b.tube([[q * 0.095, 0.06, s.z(0.12)], [q * s.half(0.34) * s.w * 1.03, 0.055, s.z(0.34)]], 0.008, 5));
});
const cristal = fishy(1030, { h: 0.2, w: 0.56, skin: [[0, '#9fe6f2']], belly: '#e6fcff', fin: '#6fd0e8', tail: [0.24, 0.23, 0.5], back: [0.32, 0.25, 0.13], glow: 2 }, (b, s) => {
  b.use('#ffffff', { ...still, glow: 2 });
  for (const [t, y] of [[0.4, 0.1], [0.55, 0.02], [0.66, 0.08], [0.48, -0.06]] as const) pair((q) => b.move(q * s.half(t) * s.w * 0.95, y, s.z(t), () => b.roll(-q * 1.2, () => b.cylinder(0.022, 0, 0.05, 4))));
});
const traducteur = fishy(1031, { h: 0.15, w: 0.8, hump: 0.45, skin: [[0, '#f7e23c']], belly: '#fff6a8', fin: '#e8b820', tail: [0.18, 0.12, 0.25], eye: 0.07, lips: '#f2a02e' }, (b, s) => {
  // Speaks every language, preferably into a small horn.
  b.use('#e0b24a', still);
  pair((q) => b.move(q * s.half(0.3) * s.w * 0.9, 0.06, s.z(0.36), () => b.roll(-q * 1.1, () => b.lathe([[0.012, 0], [0.018, 0.05], [0.05, 0.1], [0.056, 0.1], [0.02, 0.05]], 12))));
});
const dore = fishy(1032, { h: 0.19, w: 0.58, skin: [[0, '#ffc928']], belly: '#fff0a0', fin: '#ffe27a', tail: [0.27, 0.23, 0.5], back: [0.32, 0.24, 0.12], glow: 1, lips: '#ffe9a8' }, (b, s) => {
  b.use('#ffffff', { ...still, glow: 2 });
  for (const [t, y] of [[0.4, 0.09], [0.6, 0.03], [0.74, 0.05]] as const) pair((q) => b.move(q * s.half(t) * s.w, y, s.z(t), () => b.ball(0.012, 0.018, 0.018, { detail: 1 })));
});

// ------------------------------------------------------------ what other people lost

const cartouche = (): MeshData => {
  const b = new Builder(1033);
  b.use('#8d8f98', matte).box(0.84, 0.9, 0.16, { bevel: 0.03, middle: true });
  b.use('#6d6f7a', still);
  for (let k = 0; k < 5; k++) pair((s) => b.move(s * 0.36, 0.36 - k * 0.055, 0.082, () => b.box(0.1, 0.02, 0.012, { bevel: 0, middle: true })));
  b.use('#3b82c4', still).move(0, 0.06, 0.083, () => b.box(0.56, 0.56, 0.012, { bevel: 0, middle: true }));
  // On the label, a small hero no publisher would recognise.
  b.use('#9ae06a', still).move(0, -0.13, 0.092, () => b.box(0.56, 0.14, 0.008, { bevel: 0, middle: true }));
  const px = ['..rr..', '.rrrr.', '.ffff.', 'rrrrrr', '.r..r.'];
  px.forEach((l, y) => [...l].forEach((c, x) => { if (c !== '.') b.use(c === 'r' ? '#e4572e' : '#ffd9b8', still).move((x - 2.5) * 0.05, 0.17 - y * 0.05, 0.094, () => b.box(0.05, 0.05, 0.008, { bevel: 0, middle: true })); }));
  b.use('#2f2f38', still).move(0, -0.46, 0, () => b.box(0.62, 0.08, 0.1, { bevel: 0, middle: true }));
  b.use('#e0b24a', still);
  for (let k = 0; k < 9; k++) b.move((k - 4) * 0.06, -0.47, 0.052, () => b.box(0.035, 0.05, 0.01, { bevel: 0, middle: true }));
  return b.build(0.2);
};
const cassette = (): MeshData => {
  const b = new Builder(1034);
  b.use('#23212a', matte).box(1, 0.58, 0.15, { bevel: 0.02, middle: true });
  b.use('#fff3dd', still).move(0, 0.17, 0.078, () => b.box(0.84, 0.16, 0.01, { bevel: 0, middle: true }));
  for (const [y, c] of [[0.205, '#e4572e'], [0.135, '#4f86c6']] as const) b.use(c, still).move(0, y, 0.085, () => b.box(0.72, 0.018, 0.008, { bevel: 0, middle: true }));
  pair((s) => b.move(s * 0.22, -0.08, 0.07, () => b.pitch(Math.PI / 2, () => { b.use('#f1ead9', still).cylinder(0.1, 0.1, 0.02, 16); b.use('#23212a', still).move(0, 0.016, 0, () => { b.cylinder(0.045, 0.045, 0.01, 6); }); })));
  b.use('#6b4a3a', still).move(0, -0.08, 0.076, () => b.box(0.2, 0.13, 0.01, { bevel: 0, middle: true }));
  b.use('#5b3a2a', still).tube([[0.3, -0.27, 0], [0.42, -0.4, 0.06], [0.2, -0.42, 0.1], [0.36, -0.5, 0.02]], 0.014, 4);
  return b.build(0.2);
};
const bouteille = (): MeshData => {
  const b = new Builder(1035);
  b.pitch(Math.PI / 2, () => {
    b.use('#5fae8a', matte).lathe([[0, -0.5], [0.15, -0.5], [0.165, -0.46], [0.165, 0.08], [0.12, 0.2], [0.055, 0.28], [0.052, 0.4], [0.066, 0.41], [0.066, 0.44], [0.05, 0.44]], 20);
    b.use('#c99a5c', matte).move(0, 0.42, 0, () => b.cylinder(0.05, 0.056, 0.08, 10));
    // The letter shows through, rolled and tied.
    b.use('#fff3dd', still).lathe([[0.169, -0.36], [0.169, -0.02]], 20);
    b.use('#e4342e', still).lathe([[0.172, -0.21], [0.172, -0.17]], 20);
  });
  b.use('#7a5a3c', still);
  for (let k = 0; k < 3; k++) b.move(0.173, 0.05 - k * 0.045, -0.28, () => b.box(0.006, 0.014, 0.09 - k * 0.02, { bevel: 0, middle: true }));
  return b.build(0.15);
};
const canardBain = (): MeshData => {
  const b = new Builder(1036);
  const y = '#ffd92e';
  b.use(y, matte).move(0, -0.14, -0.04, () => b.ball(0.29, 0.22, 0.38, { detail: 3, shape: (v) => 1 + (v[2] < -0.5 && v[1] > 0 ? 0.24 * v[1] : 0) }));
  b.move(0, 0.2, 0.18, () => b.ball(0.21, 0.205, 0.21, { detail: 3 }));
  pair((s) => { b.move(s * 0.26, -0.1, -0.06, () => b.ball(0.05, 0.12, 0.2, { detail: 2 })); b.use('#1f1a18', still).move(s * 0.1, 0.25, 0.355, () => b.ball(0.026, 0.036, 0.018)); b.use(y, matte); });
  b.use('#f2762e', still).move(0, 0.16, 0.38, () => { b.ball(0.08, 0.026, 0.09, { detail: 2 }); b.move(0, -0.03, -0.01, () => b.ball(0.065, 0.02, 0.07, { detail: 2 })); });
  return b.build(0.2);
};
const piece = (): MeshData => {
  const b = new Builder(1037);
  b.pitch(Math.PI / 2, () => b.move(0, -0.05, 0, () => {
    b.use('#e8b83a', { ...still, glow: 1 }).lathe([[0, 0], [0.47, 0], [0.5, 0.03], [0.5, 0.07], [0.47, 0.1], [0.4, 0.1], [0.4, 0.085], [0, 0.085]], 30);
  }));
  b.use('#fff0a0', { ...still, glow: 1 }).move(0, 0, 0.05, () => {
    // Five kites make a star: a slab only fills convex outlines.
    for (let k = 0; k < 5; k++) b.roll((k * Math.PI * 2) / 5, () => b.slab([[0, 0], [0.071, 0.097], [0, 0.29], [-0.071, 0.097]], 0.05));
  });
  return b.build(0.1);
};

// ------------------------------------------------------------ what it takes to catch them

const bobber = (): MeshData => {
  const b = new Builder(1040);
  b.use('#ffffff', still).move(0, -0.02, 0, () => b.lathe([[0, -0.12], [0.075, -0.09], [0.11, 0]], 16));
  b.use('#e4342e', { ...still, glow: 1 }).move(0, -0.02, 0, () => b.lathe([[0.11, 0], [0.085, 0.08], [0.03, 0.11], [0, 0.115]], 16));
  b.use('#fff3dd', still).move(0, 0.08, 0, () => b.cylinder(0.014, 0.01, 0.13, 7));
  b.use('#e4342e', { ...still, glow: 1 }).move(0, 0.21, 0, () => b.ball(0.026));
  return b.build(0);
};
/**
 * A fishing rod, one unit from the hand to the tip: straight, or bowed by whatever is at the other end.
 * The game asks for the place of its tip: `rod_tip` in rig.rs follows the same curve.
 */
const rod = (bend: number) => (): MeshData => {
  const b = new Builder(1043);
  const N = 14;
  const line: Vec3[] = [[0, 0, 0]];
  for (let k = 1; k <= N; k++) {
    const a = bend * ((k - 0.5) / N) ** 2;
    const p = line[k - 1];
    line.push([0, p[1] + Math.cos(a) / N, p[2] + Math.sin(a) / N]);
  }
  // Cork handle, on both sides of the hand.
  b.use('#d9a86a', { vary: 0.05, snow: 0 }).move(0, -0.13, 0, () => b.lathe([[0, 0], [0.017, 0.004], [0.019, 0.03], [0.015, 0.12], [0.017, 0.2], [0.011, 0.215], [0, 0.216]], 10));
  b.use('#3a3040', still).move(0, -0.137, 0, () => b.lathe([[0, 0], [0.018, 0.002], [0.018, 0.012], [0, 0.013]], 10));
  // The reel, under the hand, with its little red crank.
  b.use('#dfe5ea', still).move(0, 0.015, 0.036, () => b.roll(Math.PI / 2, () => b.move(0, -0.02, 0, () => b.lathe([[0, 0], [0.032, 0.001], [0.032, 0.007], [0.021, 0.01], [0.021, 0.03], [0.032, 0.033], [0.032, 0.04], [0, 0.041]], 14))));
  b.use('#8b939b', still).box(0.008, 0.05, 0.03, { bevel: 0.002, middle: true });
  b.use('#8b939b', still).tube([[0.02, 0.015, 0.036], [0.034, 0.015, 0.036], [0.036, 0.034, 0.05]], 0.0032, 5);
  b.use('#e4342e', still).move(0.044, 0.034, 0.05, () => b.ball(0.0085));
  // The blank: red, then ivory towards the tip.
  const width = (k: number): number => 0.0105 - 0.0078 * (k / N);
  const cut = 9;
  b.use('#c9372f', still).tube(line.slice(1, cut + 1), line.slice(1, cut + 1).map((_, k) => width(k + 1)), 7);
  b.use('#fff3dd', still).tube(line.slice(cut), line.slice(cut).map((_, k) => width(k + cut)), 7);
  b.use('#ffc22e', still).tube(line.slice(cut - 1, cut + 1), [width(cut) + 0.0022, width(cut) + 0.0022], 7);
  // Line guides.
  for (const k of [4, 7, 10, 12, 14]) {
    const p = line[k];
    const r = 0.011 - k * 0.0005;
    const ring: Vec3[] = [];
    for (let n = 0; n <= 8; n++) { const a = (n / 8) * Math.PI * 2; ring.push([Math.sin(a) * r, p[1], p[2] + r + 0.004 + Math.cos(a) * r]); }
    b.use('#dfe5ea', still).tube(ring, 0.0022, 4);
  }
  return b.build(0);
};
/** A hole sawn through the ice, with the saw left beside it. */
const iceHole = (): MeshData => {
  const b = new Builder(1041);
  b.use('#1f5f80', still).move(0, 0.066, 0, () => b.lathe([[1.0, 0], [0, 0.002]], 28));
  b.use('#3f8fb4', still).move(0, 0.07, 0, () => b.lathe([[1.02, 0], [0.8, 0.001]], 28));
  for (let k = 0; k < 18; k++) { const a = (k / 18) * Math.PI * 2; b.use('#f8fdff', { vary: 0.03, snow: 0 }).move(Math.sin(a) * 1.1, 0.06, Math.cos(a) * 1.1, () => b.ball(0.2 + (k % 3) * 0.05, 0.1 + (k % 2) * 0.04, 0.18, { rough: 0.08 })); }
  b.move(1.6, 0.1, 0.5, () => b.turn(0.8, () => { b.use('#c3cad1', still).slab([[-0.6, -0.02], [0.35, -0.1], [0.35, 0.1], [-0.6, 0.05]], 0.02); b.use('#b8482f', matte).move(0.45, 0, 0, () => b.box(0.22, 0.2, 0.06, { bevel: 0.02, middle: true })); }));
  return b.build(0.2);
};
/** Firmin's slate, where he chalks up what he is after. */
const slate = (): MeshData => {
  const b = new Builder(1042);
  b.pitch(-0.12, () => {
    b.use('#a9744a', matte);
    pair((s) => b.move(s * 0.72, 0, 0, () => b.box(0.12, 2.15, 0.1, { bevel: 0.02 })));
    b.move(0, 0.62, 0, () => b.box(1.56, 0.11, 0.12, { bevel: 0.02 })).move(0, 2.0, 0, () => b.box(1.56, 0.12, 0.12, { bevel: 0.02 }));
    b.use('#2f4a44', still).move(0, 1.36, 0, () => b.box(1.36, 1.3, 0.06, { bevel: 0, middle: true }));
    b.use('#f4f1e4', still);
    // A chalk fish, a question mark, and lines nobody can read from here.
    b.move(-0.14, 1.62, 0.036, () => b.tube([[-0.36, 0.1, 0], [-0.24, 0, 0], [0, -0.1, 0], [0.24, -0.02, 0], [0.3, 0.02, 0], [0.24, 0.06, 0], [0, 0.13, 0], [-0.24, 0.02, 0], [-0.36, -0.08, 0], [-0.36, 0.1, 0]], 0.012, 4));
    b.move(0.42, 1.62, 0.036, () => { b.tube([[-0.07, 0.07, 0], [-0.03, 0.14, 0], [0.05, 0.13, 0], [0.07, 0.06, 0], [0, 0, 0], [0, -0.05, 0]], 0.014, 4); b.move(0, -0.11, 0, () => b.ball(0.02, 0.02, 0.01)); });
    for (let k = 0; k < 4; k++) b.move(-0.06 + (k % 2) * 0.05, 1.32 - k * 0.12, 0.034, () => b.box(1.0 - (k % 3) * 0.16, 0.022, 0.01, { bevel: 0, middle: true }));
    b.use('#c9965c', matte).move(0, 0.7, 0.1, () => b.box(1.2, 0.05, 0.16, { bevel: 0.01 }));
    b.use('#ffffff', still).move(0.3, 0.77, 0.12, () => b.roll(Math.PI / 2, () => b.cylinder(0.02, 0.02, 0.12, 7)));
  });
  b.use(WOODEN, matte);
  pair((s) => b.move(s * 0.6, 0, -0.75, () => b.pitch(0.36, () => b.box(0.09, 1.85, 0.08, { bevel: 0.015 }))));
  // A bucket of rods, for whoever feels like it.
  b.move(1.25, 0, 0.1, () => {
    b.use('#5d8fb0', matte).lathe([[0.2, 0], [0.27, 0.5], [0.25, 0.5], [0.19, 0.06], [0, 0.06]], 18);
    b.use('#b98a52', matte);
    for (const [x, z] of [[0.12, 0.05], [-0.1, 0.1], [0.02, -0.14]] as const) b.tube([[x * 0.6, 0.06, z * 0.6], [x * 2.2, 1.2, z * 2.2], [x * 3.4, 1.9, z * 3.4 + 0.1]], [0.022, 0.016, 0.007], 6);
  });
  return b.build(0.35);
};
const WOODEN = '#8a5f3c';

export const FISH = {
  'fish:sardine': sardine, 'fish:maquereau': maquereau, 'fish:clown': clown, 'fish:crabe': crabe, 'fish:globe': globe, 'fish:poulpe': poulpe, 'fish:troisYeux': troisYeux,
  'fish:thon': thon, 'fish:espadon': espadon, 'fish:raie': raie, 'fish:lune': lune, 'fish:requin': requin, 'fish:baudroie': baudroie, 'fish:sousMarin': sousMarin, 'fish:ancien': ancien,
  'fish:hareng': hareng, 'fish:saumon': saumon, 'fish:narval': narval, 'fish:omble': omble, 'fish:contrebandier': contrebandier, 'fish:manchot': manchot,
  'fish:carpe': carpe, 'fish:brochet': brochet, 'fish:grenouille': grenouille, 'fish:glouton': glouton, 'fish:dragon': dragon,
  'fish:bulle': bulle, 'fish:tortue': tortue, 'fish:aveugle': aveugle, 'fish:cristal': cristal, 'fish:traducteur': traducteur, 'fish:dore': dore,
  'fish:cartouche': cartouche, 'fish:cassette': cassette, 'fish:bouteille': bouteille, 'fish:canard': canardBain, 'fish:piece': piece,
  bobber, iceHole, slate, rod: rod(0.12), rodBent: rod(2.1),
};
