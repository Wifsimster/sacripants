import { clamp, cross, sub, unit, type Vec3 } from '../engine/math.ts';
import { mix, sketching, type Builder } from '../engine/mesh.ts';
import { curve, dim, INK, lift, limb, lump, matte, seat, still, through, wet, type Point } from './anatomy.ts';

/**
 * What grows in the kitchen garden and in the orchard. Everything is centred on the origin: round things have the
 * radius `r`, long ones are `r` long and lie along z, the leaves ahead. `fine` is 1 for what is held in the hand,
 * around 0.5 for what lies in a heap.
 */
export type Green = (b: Builder, r: number, fine?: number) => void;

/** Below this, stalks and stars are a few plain triangles. */
const HEAP = 0.45;
const some = (n: number, fine: number, least: number): number => Math.max(least, Math.round(n * fine));
/** A narrow bump around `at`, 1 at its top. */
const bump = (x: number, at: number, wide: number): number => Math.exp(-(((x - at) / wide) ** 2));
const angle = (v: Vec3): number => Math.atan2(v[0], v[2]);

export interface Leafy {
  color: string;
  vein?: string;
  edge?: string;
  /** Which way its bright side looks. */
  up?: Vec3;
  /** How hollow it is, how crimped its edge, and with how many crimps. */
  cup?: number;
  wave?: number;
  crimps?: number;
  n?: number;
  across?: number;
}
/** A leaf laid along a path, seen from both sides. */
export function leaf(b: Builder, path: readonly Vec3[], wide: readonly number[], o: Leafy): void {
  const { color, vein = lift(color, 0.45), edge = lift(color, 0.18), up = [0, 1, 0.01], cup = 0.25, wave = 0, crimps = 3, n = 5, across = 4 } = o;
  const line = through(path, n);
  const w = curve(wide.map((r, k) => [k / (wide.length - 1), r]));
  const rows = line.map((p, k) => {
    const dir = unit(sub(line[Math.min(n - 1, k + 1)], line[Math.max(0, k - 1)]));
    const side = unit(cross(up, dir));
    const high = cross(dir, side);
    const [f, r] = [k / (n - 1), w(k / (n - 1))[0]];
    return Array.from({ length: across + 1 }, (_, j): Vec3 => {
      const u = 1 - (2 * j) / across;
      const rise = r * (cup * u * u + wave * Math.abs(u) * Math.sin(f * crimps * Math.PI * 2 + (u > 0 ? 0 : 2)));
      return [0, 1, 2].map((i) => p[i] + side[i] * u * r + high[i] * rise) as unknown as Vec3;
    });
  });
  const tone = (j: number): string => { const u = Math.abs(1 - (2 * j) / across); return u < 0.1 ? vein : u > 0.9 ? edge : color; };
  b.skin(rows, (_, j) => tone(j));
  b.skin(rows.map((r) => [...r].reverse()), (_, j) => dim(tone(across - j), 0.08));
}
/** Broad leaves on their stalks, springing from one point around z. */
const tuft = (b: Builder, z: number, n: number, long: number, wide: number, color: string, stalk: string, fine: number): void => {
  b.use('#ffffff', matte);
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2 + 0.5;
    const [x, y, l] = [Math.sin(a) * 0.4, Math.cos(a) * 0.4 + 0.08, long * (0.85 + 0.15 * Math.sin(k * 5.1 + 1))];
    const at = (f: number): Vec3 => [x * l * f, y * l * f - 0.16 * l * f * f, z + l * f * (1 - 0.1 * f)];
    leaf(b, [at(0), at(0.3), at(0.55), at(0.82), at(1)], [wide * 0.13, wide * 0.16, wide * 0.8, wide, wide * 0.16], { color: k % 2 ? color : lift(color, 0.14), vein: stalk, up: [x, y + 0.4, -0.5], wave: 0.1, n: fine < HEAP ? 4 : some(9, fine, 6), across: fine < HEAP ? 2 : 4 });
  }
};
/** Tops of a carrot: feathery fronds. */
const fronds = (b: Builder, z: number, n: number, long: number, color: string, fine: number): void => {
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2 + 0.3;
    const [x, y, l] = [Math.sin(a) * 0.36, Math.cos(a) * 0.36 + 0.06, long * (0.8 + 0.2 * Math.sin(k * 4.3))];
    const at = (f: number): Vec3 => [x * l * f, y * l * f - 0.16 * l * f * f, z + l * f];
    if (fine < HEAP) b.use('#8fc050', matte).tube([at(0), at(0.9)], long * 0.018, 3);
    else { b.use('#ffffff', matte); limb(b, [at(0), at(0.45), at(0.9)], [long * 0.03, long * 0.012], (f) => mix('#b4d468', color, f), { around: 4, n: 4 }); }
    b.use(k % 2 ? color : lift(color, 0.16), matte);
    const pairs = sketching() ? 1 : some(5, fine, 3);
    for (let q = 0; q < pairs; q++) {
      const f = 0.42 + (0.5 * q) / pairs;
      for (const s of [1, -1]) b.blade(at(f), [x + s * Math.cos(a) * 0.9, y - s * Math.sin(a) * 0.9, 0.75], l * (0.34 - 0.18 * (f - 0.4)), l * 0.15, [x, y + 0.3, -0.2], 1, 0);
    }
    b.blade(at(0.84), [x, y - 0.2, 1], l * 0.26, l * 0.15, [x, y + 0.3, -0.2], 1, 0);
  }
};
/** A body turned from its outline, from the foot to the top: smooth, painted, with a relief of its own. */
export const turned = (b: Builder, line: readonly Point[], paint: (f: number, a: number) => string, rows: number, around: number, relief: (f: number, a: number) => number = () => 1): void => {
  const p = through(line.map(([r, y]): Vec3 => [r, y, 0]), rows + 1);
  const a = (s: number): number => (s / around) * Math.PI * 2;
  b.skin(p.map(([r, y], q) => Array.from({ length: around + 1 }, (_, s): Vec3 => { const w = Math.max(0, r) * relief(q / rows, a(s)); return [Math.sin(a(s)) * w, y, Math.cos(a(s)) * w]; })), (q, s) => paint(q / rows, a(s)));
};
const stem = (b: Builder, path: readonly Vec3[], r: number, color = '#7a5a34', fine = 1): void => {
  if (fine < HEAP) { b.use(color, matte).tube([path[0], path[path.length - 1]], [r * 1.4, r * 0.4], 3); return; }
  b.use('#ffffff', matte);
  limb(b, path, [r * 1.25, r * 0.85, r], (f) => mix(color, lift(color, 0.35), f), { around: some(7, fine, 4), n: some(6, fine, 4) });
};
/** A green star, where the fruit held on to its plant: `n` pointed leaves of length `r` that start at the height `y`, rise by `up` and end `down` lower. */
const star = (b: Builder, y: number, n: number, r: number, color: string, fine: number, up = 0.1, down = 0.25): void => {
  b.use('#ffffff', matte);
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2 + 0.2;
    const [x, z] = [Math.sin(a), Math.cos(a)];
    if (fine < HEAP) { b.use(color, matte).blade([0, y + r * 0.14, 0], [x, 0.12, z], r, r * 0.36, [0, 1, 0], 1, 0, r * (0.2 + down)); continue; }
    leaf(b, [[x * r * 0.06, y, z * r * 0.06], [x * r * 0.5, y + r * up, z * r * 0.5], [x * r, y - r * down, z * r]], [r * 0.12, r * 0.15, r * 0.01], { color, n: some(6, fine, 4), across: 2, cup: -0.3 });
  }
};

export const tomato: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  lump(b, [r, r * 0.86, r], (v) => mix(mix('#e23524', '#ff7a3c', clamp(v[1] * 1.3 - 0.35, 0, 0.75)), '#a81e2a', clamp(-v[1] * 0.6, 0, 0.45)), {
    rows: some(14, fine, 6), around: some(24, fine, 10),
    dent: (v) => 1 - 0.045 * Math.cos(angle(v) * 6) ** 2 * (1 - v[1] * v[1]) - 0.2 * bump(v[1], 1, 0.09),
  });
  star(b, r * 0.72, 6, r * 0.82, '#4f9a3a', fine, 0.16, 0.12);
  stem(b, [[0, r * 0.66, 0], [r * 0.03, r * 0.84, 0], [r * 0.12, r * 0.98, r * 0.03]], r * 0.055, '#4f8a34', fine);
};
export const apple = (b: Builder, r: number, fine = 1, [high, low]: readonly [string, string] = ['#d92f2c', '#f0c23c']): void => {
  b.use('#ffffff', wet);
  lump(b, [r, r * 0.96, r], (v) => {
    const streak = 0.5 + 0.5 * Math.sin(angle(v) * 9 + Math.sin(v[1] * 6) * 0.8);
    return mix(high, low, clamp(bump(v[1], 1, 0.22) * 0.9 + clamp(-v[1] * 0.7 + v[0] * 0.35 + v[2] * 0.2, 0, 1) * 0.62 + streak * 0.16, 0, 1));
  }, { rows: some(14, fine, 6), around: some(22, fine, 9), dent: (v) => 1 - 0.24 * bump(v[1], 1, 0.1) - 0.13 * bump(v[1], -1, 0.07) - 0.06 * clamp(-v[1], 0, 1) ** 2 * (1 + 0.4 * Math.cos(angle(v) * 5)) });
  stem(b, [[0, r * 0.7, 0], [r * 0.05, r * 1.0, 0], [r * 0.16, r * 1.3, r * 0.04]], r * 0.06, '#6b4a30', fine);
  b.use('#ffffff', matte);
  if (fine < HEAP) b.use('#5fa83e', matte).blade([r * 0.08, r * 1.1, 0], [1, 0.3, 0.3], r * 0.8, r * 0.44, [0, 1, 0], 1, 0, r * 0.1);
  else leaf(b, [[r * 0.06, r * 1.05, 0], [r * 0.42, r * 1.26, r * 0.12], [r * 0.86, r * 1.12, r * 0.26]], [r * 0.05, r * 0.26, r * 0.01], { color: '#5fa83e', n: some(7, fine, 4), cup: 0.2, up: [-0.2, 1, 0] });
};
export const orange: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  lump(b, [r, r * 0.95, r], (v) => mix('#ff9a1f', '#ffbe4a', clamp(v[1], 0, 1) * 0.6), { rows: some(12, fine, 6), around: some(20, fine, 9), dent: (v) => 1 - 0.1 * bump(v[1], 1, 0.07) });
  star(b, r * 0.88, 5, r * 0.2, '#6d9a3a', fine, 0.1, 0);
};
export const pear: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  turned(b, [[0, -r * 1.02], [r * 0.5, -r * 1.02], [r * 0.95, -r * 0.55], [r * 0.9, r * 0.05], [r * 0.5, r * 0.62], [r * 0.4, r * 1.05], [r * 0.22, r * 1.26], [0, r * 1.24]], (f, a) => mix(mix('#d2d24c', '#98b440', f), '#e0824a', clamp(Math.sin(a) * 0.8 - 0.15, 0, 0.6) * (1 - f)), some(16, fine, 8), some(18, fine, 9));
  stem(b, [[0, r * 1.2, 0], [r * 0.04, r * 1.45, 0], [r * 0.18, r * 1.65, 0]], r * 0.06, '#6b4a30', fine);
};
export const lemon: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  b.pitch(Math.PI / 2, () => lump(b, [r, r * 1.42, r], (v) => mix(mix('#ffd92e', '#fff08a', clamp(v[2] * -0.6, 0, 0.5)), '#9ac23c', bump(v[1], -1, 0.05) * 0.8), { rows: some(14, fine, 8), around: some(18, fine, 8), dent: (v) => 1 - 0.13 * bump(Math.abs(v[1]), 0.86, 0.1) }));
};
export const plum: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  lump(b, [r, r * 1.08, r], (v) => mix('#5a2f7e', '#a87ac0', clamp(v[1] * 0.6 + v[0] * 0.3, 0, 0.7)), { rows: some(12, fine, 6), around: some(16, fine, 8), dent: (v) => 1 - 0.09 * bump(angle(v), 0, 0.35) * (1 - v[1] * v[1]) - 0.1 * bump(v[1], 1, 0.1) });
};
export const strawberry: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  turned(b, [[0, -r], [r * 0.22, -r * 0.88], [r * 0.6, -r * 0.2], [r * 0.82, r * 0.42], [r * 0.6, r * 0.8], [0, r * 0.82]], (f) => mix('#d81f34', '#ff5a4a', clamp(f * 1.4 - 0.7, 0, 0.7)), some(12, fine, 7), some(16, fine, 8));
  // Seeds, on the outline above.
  const n = fine > 0.75 ? 7 : 5;
  if (fine > 0.4) for (const [y, q] of [[-0.55, 0.43], [-0.15, 0.64], [0.25, 0.79]] as const) for (let k = 0; k < n; k++) { const a = ((k + y * 5) / n) * Math.PI * 2; seat(b, [Math.sin(a) * r * q, r * y, Math.cos(a) * r * q], [Math.sin(a), -0.45, Math.cos(a)], [0, 1, 0], () => b.use('#ffd889', still).roll(-Math.PI / 2, () => b.lathe([[r * 0.045, 0], [0, r * 0.03]], 4))); }
  star(b, r * 0.9, 6, r * 0.8, '#58a83c', fine, 0.12, 0.2);
};

export const carrot = (b: Builder, r: number, fine = 1, color = '#f27d1e'): void => {
  b.use('#ffffff', matte);
  const ring = (f: number): number => Math.sin(f * 39) * 0.5 + Math.sin(f * 23 + 2) * 0.5;
  limb(b, [[0, -r * 0.02, -r * 0.5], [r * 0.01, 0, -r * 0.2], [0, 0, r * 0.08], [0, 0, r * 0.2]], [r * 0.008, r * 0.075, r * 0.128, r * 0.1], (f) => mix(mix(dim(color, 0.12), color, clamp(ring(f) + 0.75, 0, 1)), '#ffc05a', clamp(0.35 - f, 0, 0.35)), { around: some(14, fine, 7), n: some(22, fine, 7), swell: (f) => 0.045 * ring(f) });
  fronds(b, r * 0.18, some(7, fine, 3), r * 0.42, '#58a63a', fine);
};
export const leek: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  limb(b, [[0, 0, -r * 0.5], [0, 0, -r * 0.44], [0, 0, -r * 0.1], [0, r * 0.01, r * 0.14]], [r * 0.03, r * 0.062, r * 0.05, r * 0.055], (f) => mix('#fffbe8', '#a8d06a', clamp(f * 1.7 - 0.55, 0, 1)), { around: some(12, fine, 7), n: some(9, fine, 5) });
  b.use('#ffffff', matte);
  if (fine > HEAP) for (let k = 0; k < 4; k++) limb(b, [[0, 0, -r * 0.5], [Math.sin(k * 1.6) * r * 0.03, Math.cos(k * 1.6) * r * 0.03, -r * 0.56]], [r * 0.007, r * 0.002], '#e8dcb8', { around: 3, n: 3 });
  for (let k = 0; k < 6; k++) {
    const s = k % 2 ? 1 : -1;
    const out = (0.1 + Math.floor(k / 2) * 0.16) * s;
    const at = (f: number): Vec3 => [out * r * f * f * 0.9, r * (0.012 * k + 0.05 * f - 0.05 * (k % 3) * f * f), r * (0.04 + 0.46 * f - Math.abs(out) * f * 0.35)];
    leaf(b, [at(0), at(0.35), at(0.75), at(1)], [r * 0.05, r * 0.062, r * 0.052, r * 0.008], { color: ['#4d8f4a', '#62a852', '#3f7f52'][k % 3], vein: '#b4dc8c', cup: 0.45, n: some(9, fine, 4), across: 2, up: [-s * 0.3, 1, 0.01] });
  }
};
export const eggplant: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  limb(b, [[0, 0, -r * 0.44], [0, r * 0.01, -r * 0.2], [0, r * 0.03, r * 0.12], [0, r * 0.07, r * 0.32]], [r * 0.085, r * 0.18, r * 0.13, r * 0.07], (f, a) => mix(mix('#4a2068', '#7a3c9a', clamp(Math.sin(a) * 0.8, 0, 0.7)), '#8a4a9a', clamp(f * 0.5 - 0.2, 0, 1)), { around: some(18, fine, 9), n: some(14, fine, 7) });
  b.use('#ffffff', matte);
  for (let k = 0; k < 5; k++) {
    const a = (k / 5) * Math.PI * 2;
    const at = (z: number, q: number): Vec3 => [Math.sin(a) * r * q, r * 0.06 + Math.cos(a) * r * q, r * z];
    leaf(b, [at(0.39, 0.015), at(0.34, 0.085), at(0.19, 0.142)], [r * 0.03, r * 0.055, r * 0.004], { color: '#5b8f3c', up: [Math.sin(a), Math.cos(a), 0.2], cup: -0.35, n: some(6, fine, 3), across: 2 });
  }
  stem(b, [[0, r * 0.065, r * 0.34], [0, r * 0.09, r * 0.44], [0, r * 0.14, r * 0.5]], r * 0.03, '#5b8f3c', fine);
};
export const zucchini: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  const around = some(14, fine, 9);
  limb(b, [[0, 0, -r * 0.46], [0, r * 0.01, -r * 0.1], [0, 0, r * 0.34]], [r * 0.07, r * 0.095, r * 0.07], (_, a) => (Math.round((a / Math.PI) * around * 0.5) % 2 ? '#3f7f3a' : '#6aa84a'), { around, n: some(9, fine, 5) });
  b.use('#ffffff', matte);
  limb(b, [[0, 0, r * 0.34], [0, r * 0.01, r * 0.44], [0, r * 0.03, r * 0.5]], [r * 0.05, r * 0.03, r * 0.036], '#a8c860', { around: 5, n: 4 });
};
export const pepper = (b: Builder, r: number, fine = 1, color = '#e8352c'): void => {
  b.use('#ffffff', wet);
  lump(b, [r * 0.86, r, r * 0.86], (v) => mix(color, lift(color, 0.4), clamp(v[1] * 0.5 + v[0] * 0.2, 0, 0.5)), { rows: some(14, fine, 7), around: some(24, fine, 12), dent: (v) => 1.06 - 0.17 * Math.abs(Math.cos(angle(v) * 2)) ** 4 * (1 - 0.6 * v[1] ** 2) - 0.32 * bump(v[1], 1, 0.16) - 0.16 * bump(v[1], -1, 0.12) - 0.1 * clamp(-v[1], 0, 1) });
  stem(b, [[0, r * 0.68, 0], [0, r * 0.98, 0], [r * 0.14, r * 1.2, 0]], r * 0.09, '#5b9a3c', fine);
};
export const cabbage = (b: Builder, r: number, fine = 1, color = '#8cc152'): void => {
  b.use('#ffffff', matte);
  const pale = lift(color, 0.5);
  lump(b, [r * 0.84, r * 0.8, r * 0.84], (v) => mix(lift(color, 0.28), pale, Math.abs(Math.sin(angle(v) * 4 + v[1] * 2.6)) > 0.93 ? 0.9 : 0.1), { rows: some(12, fine, 7), around: some(22, fine, 12), dent: (v) => 1 - 0.05 * Math.sin(angle(v) * 4 + v[1] * 2.6) ** 8 });
  // The outer leaves let go one after the other.
  const n = some(8, fine, 6);
  for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2 + (k % 2) * 0.2;
    const low = k % 2;
    const [x, z] = [Math.sin(a), Math.cos(a)];
    const at = (out: number, y: number): Vec3 => [x * r * out, r * y, z * r * out];
    leaf(b, low ? [at(0.2, -0.8), at(0.86, -0.5), at(1.1, 0.0), at(1.22, 0.36)] : [at(0.2, -0.78), at(0.84, -0.36), at(0.95, 0.2), at(0.72, 0.68)], [r * 0.16, r * 0.5, r * 0.58, r * 0.22], { color: low ? dim(color, 0.1) : color, vein: pale, edge: lift(color, 0.3), up: [-x, 0.35, -z], cup: 0.36, wave: 0.12, n: some(8, fine, 5) });
  }
};
export const lettuce = (b: Builder, r: number, fine = 1, color = '#9ed04a', tip = lift('#9ed04a', 0.4)): void => {
  b.use('#ffffff', matte);
  lump(b, [r * 0.42, r * 0.5, r * 0.42], lift(color, 0.4), { rows: some(8, fine, 5), around: some(12, fine, 8), dent: (v) => 1 + 0.12 * Math.sin(angle(v) * 5 + v[1] * 4) });
  for (const [n, out, high, wide, tone, spin] of [[7, 1.12, 0.0, 0.46, color, 0], [6, 0.84, 0.44, 0.42, lift(color, 0.12), 0.45], [5, 0.4, 0.68, 0.32, lift(color, 0.3), 0.2]] as const) {
    for (let k = 0; k < n; k++) {
      const a = (k / n) * Math.PI * 2 + spin;
      const [x, z] = [Math.sin(a), Math.cos(a)];
      const at = (q: number, y: number): Vec3 => [x * r * q, r * y, z * r * q];
      leaf(b, [at(0.08, -0.5), at(out * 0.6, -0.46 + high * 0.55), at(out * 0.92, high * 0.8), at(out * 1.04, high + 0.06)], [r * 0.14, r * wide * 0.7, r * wide, r * wide * 1.02, r * wide * 0.3], { color: tone, vein: '#eefac0', edge: tip, up: [-x * (0.4 + high), 0.8, -z * (0.4 + high)], cup: 0.26, wave: 0.17, crimps: 2.2, n: some(10, fine, 5), across: some(6, fine, 4) });
    }
  }
};
export const cauliflower: Green = (b, r, fine = 1) => {
  b.use('#ffffff', matte);
  // Florets, tight against one another.
  for (const [n, d, y, q] of [[1, 0, 0.36, 0.34], [6, 0.4, 0.2, 0.31], [9, 0.68, -0.08, 0.28]] as const) for (let k = 0; k < n; k++) {
    const a = (k / n) * Math.PI * 2 + n;
    b.move(Math.sin(a) * r * d, r * y, Math.cos(a) * r * d, () => lump(b, [r * q, r * q * 0.92, r * q], (v) => mix('#d9c48a', '#fff8e2', clamp(v[1] * 1.1 + 0.45, 0, 1)), { rows: some(9, fine, 5), around: some(12, fine, 7), dent: (v) => 1 + 0.07 * Math.sin(v[0] * 9 + k) * Math.sin(v[2] * 9 + k * 2) }));
  }
  for (let k = 0; k < 7; k++) {
    const a = (k / 7) * Math.PI * 2;
    const [x, z] = [Math.sin(a), Math.cos(a)];
    const at = (q: number, y: number): Vec3 => [x * r * q, r * y, z * r * q];
    leaf(b, [at(0.15, -0.66), at(0.8, -0.44), at(0.98, 0.02), at(1.06 + (k % 2) * 0.16, 0.42 - (k % 2) * 0.16)], [r * 0.16, r * 0.4, r * 0.42, r * 0.16], { color: k % 2 ? '#7fb551' : '#6aa348', vein: '#dcefb0', up: [-x, 0.4, -z], cup: 0.35, wave: 0.12, n: some(8, fine, 5) });
  }
};
export const pumpkin = (b: Builder, r: number, fine = 1, [skin, groove]: readonly [string, string] = ['#f58a22', '#c8541a'], ribs = 9): void => {
  b.use('#ffffff', wet);
  const rib = (v: Vec3): number => Math.abs(Math.cos((angle(v) * ribs) / 2));
  lump(b, [r, r * 0.8, r], (v) => mix(mix(groove, skin, clamp(rib(v) * 1.8, 0, 1)), lift(skin, 0.4), clamp(v[1] * 0.8 - 0.2, 0, 0.45) * rib(v)), { rows: some(16, fine, 8), around: ribs * (fine > 0.75 ? 6 : 4), dent: (v) => 1 - 0.13 * (1 - rib(v)) ** 1.6 * (1 - v[1] ** 6) - 0.24 * bump(v[1], 1, 0.12) - 0.12 * bump(v[1], -1, 0.1) });
  b.use('#ffffff', matte);
  limb(b, [[0, r * 0.58, 0], [r * 0.01, r * 0.78, 0], [r * 0.06, r * 0.98, r * 0.02], [r * 0.2, r * 1.13, r * 0.06]], [r * 0.2, r * 0.105, r * 0.09, r * 0.105], (f, a) => mix(Math.cos(a * 5) > 0 ? '#7f9a44' : '#5c7a34', '#c8b878', clamp(f * 1.5 - 0.8, 0, 0.8)), { around: some(15, fine, 7), n: some(8, fine, 5), swell: (_, a) => 0.12 * Math.cos(a * 5) });
};
export const butternut: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  limb(b, [[0, 0, -r * 0.4], [0, 0, -r * 0.16], [0, r * 0.01, r * 0.1], [0, r * 0.02, r * 0.34]], [r * 0.1, r * 0.22, r * 0.125, r * 0.115], (f, a) => mix('#e8a860', '#ffd79a', clamp(Math.sin(a) * 0.6 + 0.1 * Math.sin(f * 20), 0, 0.7)), { around: some(18, fine, 9), n: some(14, fine, 7) });
  stem(b, [[0, r * 0.02, r * 0.4], [0, r * 0.03, r * 0.47], [0, r * 0.05, r * 0.5]], r * 0.04, '#8a7a44', fine);
};
export const onion = (b: Builder, r: number, fine = 1, [skin, line]: readonly [string, string] = ['#e0923c', '#b8652a']): void => {
  b.use('#ffffff', wet);
  turned(b, [[0, -r * 0.94], [r * 0.34, -r * 0.9], [r * 0.92, -r * 0.42], [r * 0.98, r * 0.14], [r * 0.6, r * 0.68], [r * 0.2, r * 1.0], [r * 0.11, r * 1.4], [0, r * 1.46]], (f, a) => mix(mix(skin, line, Math.abs(Math.cos(a * 4)) ** 4 * 0.75), '#f6dca4', clamp(f * 3 - 2.05, 0, 0.75)), some(16, fine, 7), some(16, fine, 8));
  b.use('#ffffff', matte);
  if (fine > HEAP) for (let k = 0; k < 3; k++) limb(b, [[0, -r * 0.94, 0], [Math.sin(k * 2.1) * r * 0.16, -r * 1.1, Math.cos(k * 2.1) * r * 0.16]], [r * 0.03, r * 0.01], '#e8dcb8', { around: 3, n: 3 });
};
/** Onions plaited on a string of straw, hanging down from the origin. */
export const plait = (b: Builder, long: number, r: number, n: number, fine = 0.5): void => {
  b.use('#ffffff', matte);
  for (const s of fine < HEAP ? [0, 3.1] : [0, 2.1, 4.2]) limb(b, Array.from({ length: 9 }, (_, k): Vec3 => [Math.sin(k * 1.4 + s) * r * 0.22, (-k / 8) * long * 0.96, Math.cos(k * 1.4 + s) * r * 0.22]), [r * 0.17, r * 0.13], (f) => mix('#e4c878', '#b99448', (f * 7) % 1), { around: 4, n: 12 });
  for (let k = 0; k < n; k++) {
    const a = k * 2.3 + 0.4;
    b.move(Math.sin(a) * r * 0.85, -long * (0.24 + (0.74 * k) / (n - 1)), Math.cos(a) * r * 0.85, () => b.roll(-Math.sin(a) * 0.5, () => b.pitch(Math.cos(a) * 0.5, () => onion(b, r * (0.86 + 0.14 * Math.sin(k * 4)), fine, k % 4 === 2 ? ['#a8406a', '#7a2850'] : undefined))));
  }
};
export const potato = (b: Builder, r: number, fine = 1, k = 0): void => {
  b.use('#ffffff', matte);
  lump(b, [r * 0.86, r * 0.74, r * 1.12], (v) => mix('#d2a260', '#9a6c3a', clamp(0.35 * Math.sin(v[0] * 7 + k) * Math.sin(v[2] * 6 + k * 2) + 0.25 - v[1] * 0.3 + (Math.sin(v[0] * 13 + k * 3) * Math.sin(v[2] * 11 + v[1] * 9) > 0.8 ? 0.6 : 0), 0, 1)), { rows: some(12, fine, 6), around: some(16, fine, 8), dent: (v) => 1 + 0.09 * Math.sin(v[0] * 2.6 + k * 1.7) + 0.07 * Math.sin(v[2] * 3.4 + v[1] * 2 + k) });
};
export const radish: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  limb(b, [[0, 0, -r * 0.62], [0, 0, -r * 0.36], [0, 0, -r * 0.12], [0, 0, r * 0.08]], [r * 0.006, r * 0.05, r * 0.17, r * 0.09], (f) => mix('#fff4ee', '#ec2f66', clamp(f * 3.2 - 1.2, 0, 1)), { around: some(12, fine, 6), n: some(11, fine, 5) });
  tuft(b, r * 0.04, some(5, fine, 3), r * 0.6, r * 0.13, '#5fae3e', '#d4eea4', fine);
};
export const beet: Green = (b, r, fine = 1) => {
  b.use('#ffffff', matte);
  limb(b, [[0, 0, -r * 0.6], [0, 0, -r * 0.38], [0, 0, -r * 0.12], [0, 0, r * 0.1]], [r * 0.008, r * 0.06, r * 0.2, r * 0.09], (f) => mix('#7a1f4a', '#a83060', 0.5 + 0.5 * Math.sin(f * 30)), { around: some(12, fine, 7), n: some(12, fine, 6) });
  tuft(b, r * 0.06, some(5, fine, 3), r * 0.6, r * 0.13, '#4f9440', '#e0407a', fine);
};
export const garlic: Green = (b, r, fine = 1) => {
  b.use('#ffffff', matte);
  turned(b, [[0, -r * 0.8], [r * 0.4, -r * 0.8], [r * 0.95, -r * 0.4], [r * 0.9, r * 0.1], [r * 0.4, r * 0.62], [r * 0.14, r * 0.95], [r * 0.1, r * 1.4], [0, r * 1.44]], (f, a) => mix('#fff6e6', '#d09abf', Math.abs(Math.cos(a * 3.5)) ** 6 * 0.7 * (1 - f * 0.5)), some(15, fine, 7), fine < HEAP ? 14 : 21, (f, a) => 1 - 0.13 * Math.abs(Math.cos(a * 3.5)) ** 5 * clamp(3 - f * 4, 0, 1));
};
export const corn: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  const around = some(16, fine, 10);
  limb(b, [[0, 0, -r * 0.34], [0, 0, 0], [0, 0, r * 0.46]], [r * 0.1, r * 0.12, r * 0.03], (f, a) => ((Math.round(f * 14) + Math.round((a / Math.PI) * around * 0.5)) % 2 ? '#ffd23e' : '#ffb52a'), { around, n: some(16, fine, 9), swell: (f, a) => 0.05 * Math.sin(f * 44) * Math.cos((a * around) / 2) });
  b.use('#ffffff', matte);
  for (let k = 0; k < 5; k++) {
    const a = (k / 5) * Math.PI * 2 + 0.5;
    const at = (z: number, q: number): Vec3 => [Math.sin(a) * r * q, Math.cos(a) * r * q, r * z];
    leaf(b, [at(-0.44, 0.03), at(-0.24, 0.13), at(0.02, 0.16), at(0.2 + (k % 2) * 0.12, 0.24)], [r * 0.03, r * 0.09, r * 0.08, r * 0.005], { color: k % 2 ? '#9ac65a' : '#7fb24a', up: [Math.sin(a), Math.cos(a), 0], cup: -0.4, n: some(7, fine, 4), across: 2 });
  }
  stem(b, [[0, 0, -r * 0.4], [0, 0, -r * 0.5]], r * 0.035, '#a8c860', fine);
};
export const mushroom: Green = (b, r, fine = 1) => {
  b.use('#ffffff', matte);
  const line: readonly Point[] = [[0, -0.8], [0.32, -0.78], [0.27, -0.3], [0.3, 0.02], [0.94, -0.02], [1, 0.14], [0.86, 0.5], [0.5, 0.76], [0, 0.84]];
  b.use('#c98a52', matte).lathe(line.slice(4).map(([x, y]) => [x * r, y * r] as const), some(16, fine, 8));
  b.use('#fff0d8', matte).lathe(line.slice(0, 5).map(([x, y]) => [x * r, y * r] as const), some(16, fine, 8));
};
/** A bunch of grapes hanging from the origin along -y. */
export const grapes = (b: Builder, r: number, fine = 1, color = '#7a3f9a'): void => {
  b.use('#ffffff', wet);
  const rows = [5, 6, 5, 4, 2, 1];
  rows.forEach((n, q) => { for (let k = 0; k < n; k++) { const a = (k / n) * Math.PI * 2 + q * 0.7; const d = n > 1 ? r * (0.13 + n * 0.055) : 0; b.move(Math.sin(a) * d, -r * (0.2 + q * 0.3), Math.cos(a) * d, () => lump(b, [r * 0.2, r * 0.21, r * 0.2], (v) => mix(color, lift(color, 0.5), clamp(v[1] * 0.7, 0, 0.6)), { rows: some(8, fine, 5), around: some(10, fine, 6) })); } });
  stem(b, [[0, r * 0.2, 0], [0, 0, 0], [0, -r * 0.3, 0]], r * 0.05, '#7a5a34', fine);
};
export const bananas: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  for (let k = 0; k < 4; k++) b.move((k - 1.5) * r * 0.2, 0, 0, () => b.roll((1.5 - k) * 0.16, () => limb(b, [[0, r * 0.42, -r * 0.42], [0, r * 0.16, -r * 0.3], [0, -r * 0.06, 0], [0, r * 0.02, r * 0.34], [0, r * 0.2, r * 0.52]], [r * 0.035, r * 0.1, r * 0.13, r * 0.11, r * 0.03], (f) => (f < 0.08 || f > 0.96 ? '#5a4220' : mix('#ffd638', '#a8c23c', clamp(0.28 - f, 0, 0.25) * 2.4)), { around: some(10, fine, 5), n: some(12, fine, 7) })));
  b.use('#5a4220', matte).move(0, r * 0.45, -r * 0.44, () => lump(b, [r * 0.24, r * 0.08, r * 0.08], '#6b5228', { rows: 4, around: 6 }));
};
/** Half a watermelon, its flesh up; the rim is at y = 0. */
export const melon: Green = (b, r, fine = 1) => {
  b.use('#ffffff', wet);
  const around = some(28, fine, 14);
  const ring = (q: number, y: number): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const a = (s / around) * Math.PI * 2; return [Math.sin(a) * r * q, r * y, Math.cos(a) * r * q]; });
  b.skin([-1, -0.86, -0.5, -0.2, 0].map((y) => ring(Math.sqrt(1 - y * y), y)), (_, s) => (s % 4 < 2 ? '#2f7f3f' : '#7fc04f'));
  b.use('#ffffff', still);
  b.skin([ring(1, 0), ring(0.93, 0.012), ring(0.86, 0.01), ring(0.45, 0), ring(0, 0)], (q) => ['#4f9a44', '#f4f6d0', '#ff5a5a', '#f0394a', '#ff6a68'][q]);
  b.use(INK, wet);
  for (let k = 0; k < 9; k++) { const [a, d] = [k * 2.4, r * (0.28 + 0.4 * ((k * 0.37) % 1))]; b.move(Math.sin(a) * d, r * 0.012, Math.cos(a) * d, () => b.turn(a, () => lump(b, [r * 0.03, r * 0.02, r * 0.055], INK, { rows: 4, around: 5 }))); }
};
/** A round loaf of cheese with a slice taken out, `r` wide, standing on y = 0. */
export const cheese = (b: Builder, r: number, fine = 1, cut = 0.9): void => {
  const around = some(30, fine, 16);
  const high = r * 0.62;
  const side = curve([[0, 0.93], [0.1, 1], [0.9, 1], [1, 0.93]]);
  const angleAt = (s: number): number => cut / 2 + (s / around) * (Math.PI * 2 - cut);
  const ring = (f: number, q = side(f)[0]): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const a = angleAt(s); return [Math.sin(a) * r * q, high * f, Math.cos(a) * r * q]; });
  b.use('#ffffff', wet).skin([ring(0, 0), ring(0), ring(0.1), ring(0.5), ring(0.9), ring(1), ring(1, 0.6), ring(1, 0.58), ring(1, 0)], (q) => ['#d8952a', '#d8952a', '#f0b32e', '#ffc83e', '#ffd34e', '#ffdc6a', '#ffd34e', '#e0442e', '#e85a3a'][q]);
  b.use('#ffffff', matte);
  // Both sides of the cut, with their holes.
  for (const s of [1, -1]) b.turn((s * cut) / 2, () => {
    const face = (z: number, y: number, up = 0): Vec3 => [-s * up, y, z];
    const flat: Vec3[][] = [[face(0, 0), face(r * 0.93, 0)], [face(0, high * 0.1), face(r, high * 0.1)], [face(0, high * 0.9), face(r, high * 0.9)], [face(0, high), face(r * 0.93, high)]];
    b.skin(s > 0 ? flat : flat.map((p) => [...p].reverse()), () => '#fff0b0');
    for (const [z, y, q] of [[0.3, 0.62, 0.1], [0.62, 0.3, 0.13], [0.78, 0.72, 0.08], [0.45, 0.28, 0.06]] as const) seat(b, face(z * r, y * high, r * 0.004), [-s, 0, 0], [0, 1, 0], () => b.roll(-Math.PI / 2, () => b.use('#e8b84a', still).lathe([[q * r, 0], [q * r * 0.8, r * 0.004], [0, r * 0.003]], some(14, fine, 8))));
  });
};
