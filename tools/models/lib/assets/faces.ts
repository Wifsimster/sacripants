import type { Vec3 } from '../engine/math.ts';
import { Builder, type MeshData } from '../engine/mesh.ts';
import { onFace } from './people.ts';

/**
 * Faces, in loose pieces the game moves, tilts and swaps every frame. Eyes,
 * pupils and brows have their origin on the skin, z outwards; mouths on the
 * middle of the lips; cheeks on the neck, like the head.
 *
 * Tint 1 is the colour of the brows, tint 2 the skin.
 */

const still = { vary: 0, snow: 0 };
const INK = '#2c1d18';
const LIP = '#5c1e1e';
const DEEP = '#6a1f26';
const TONGUE = '#ff8f86';
const TOOTH = '#fffaf0';
const row = (n: number): number[] => Array.from({ length: n + 1 }, (_, k) => (k / n) * 2 - 1);

/** Half-sizes of the white of an eye; the game keeps the pupils inside. */
const [W, H, D] = [0.037, 0.047, 0.013];
/** How many meshes from wide open to closed. */
export const LIDS = 7;
/** How far back the skin curves, away from the middle of an eye. */
const bend = (x: number, y: number): number => -(x * x + y * y) / 0.43;

export const eye = (k: number): MeshData => {
  const b = new Builder(801);
  const shut = k / (LIDS - 1);
  const [w, h, d] = [W + 0.004, H + 0.004, D + 0.0095];
  const over = (x: number, y: number): number => d * Math.sqrt(Math.max(0, 1 - (x / w) ** 2 - (y / h) ** 2));
  const top = (x: number): number => Math.sqrt(Math.max(0, 1 - x * x)) * h;
  const edge = (x: number): number => top(x) * (1 - shut) + (-0.3 * h - top(x) * 0.24) * shut;
  if (k < LIDS - 1) b.use(TOOTH, still).ball(W, H, D, { detail: 3 });
  const lid = { tint: 2 as const, ...still };
  if (k === LIDS - 1) b.use('#fff1ea', lid).ball(w, h, d * 0.8, { detail: 3 });
  else if (k > 0) {
    // The lid comes down like a blind, just proud of the pupil.
    const rows = [0, 0.25, 0.5, 0.75, 1].map((f) => row(12).map((x): Vec3 => { const y = edge(x) * (1 - f) + top(x) * f; return [x * w, y, over(x * w, y)]; }));
    b.use('#fff1ea', lid).skin(rows, () => '#fff1ea');
  }
  const deep = k === LIDS - 1 ? 0.8 : 1;
  b.use(INK, still).tube(row(10).map((x) => x * (0.86 + 0.11 * shut)).map((x): Vec3 => [x * w, edge(x), over(x * w, edge(x)) * deep + 0.0005]), row(10).map((x) => 0.0026 + 0.0028 * (1 - x * x)), 5);
  return b.build(0);
};
/** Eyes squeezed by joy, by pain, or gone round in circles. */
export const odd = (kind: 'joy' | 'tight' | 'dizzy'): MeshData => {
  const b = new Builder(802);
  if (kind === 'dizzy') {
    b.use(TOOTH, still).ball(W, W, D, { detail: 3 });
    b.use(INK, still).tube(Array.from({ length: 34 }, (_, k): Vec3 => {
      const [a, r] = [k * 0.42, 0.003 + (k / 33) * W * 0.86];
      return [Math.cos(a) * r, Math.sin(a) * r, D * Math.sqrt(1 - (r / W) ** 2)];
    }), 0.0036, 5);
    return b.build(0);
  }
  const path: Array<readonly [number, number]> =
    kind === 'joy' ? row(8).map((x) => [x * W, 0.017 - x * x * 0.03] as const) : [[W * 0.85, 0.027], [W * 0.1, 0.012], [-W * 0.75, 0], [W * 0.1, -0.012], [W * 0.85, -0.027]];
  b.use(INK, still).tube(path.map(([x, y]): Vec3 => [x, y, bend(x, y) + 0.004]), path.map((_, k) => 0.0045 + 0.003 * Math.sin((k / (path.length - 1)) * Math.PI)), 6);
  return b.build(0);
};
export const pupil = (): MeshData => {
  const b = new Builder(803);
  // Brown as a chestnut, lit from below as if the light went through.
  b.use('#3a2318', still).ball(0.0245, 0.032, 0.005, { detail: 3, paint: (n) => 0.62 + 1.5 * Math.max(0, -n[1] - 0.15) * n[2] });
  b.use('#ffffff', still).move(0.0075, 0.0125, 0.0036, () => b.ball(0.0085, 0.01, 0.0022, { detail: 2 }));
  b.move(-0.0085, -0.0135, 0.0032, () => b.ball(0.0042, 0.0048, 0.0022));
  return b.build(0);
};
export const brow = (): MeshData => {
  const b = new Builder(804);
  b.use('#ffffff', { tint: 1, ...still }).tube(row(6).map((x): Vec3 => [x * 0.032, (1 - x * x) * 0.007 - 0.003, bend(x * 0.032, 0) + 0.002]), [0.0035, 0.0062, 0.0078, 0.0083, 0.0076, 0.006, 0.0035], 6);
  return b.build(0);
};
/** What the cheeks gain when they rise: hidden inside the head until then. */
export const cheeks = (): MeshData => {
  const b = new Builder(805);
  b.use('#ff7d74', { tint: 2, ...still });
  for (const s of [-1, 1]) b.move(s * 0.131, 0.146, 0.169, () => b.turn(s * 0.68, () => b.pitch(0.25, () => b.ball(0.042, 0.03, 0.016, { detail: 2 }))));
  return b.build(0);
};

export const MOUTHS = ['smile', 'flat', 'sad', 'smirk', 'grin', 'a', 'o', 'i', 'wail', 'grit', 'yuck'] as const;
export type Mouth = (typeof MOUTHS)[number];
const LIPS = 0.115;
/** The jaw is a little fuller than the ball `onFace` believes in. */
const JAW = 0.0042;
export const mouth = (kind: Mouth): MeshData => {
  const b = new Builder(806);
  const mid = onFace(0, LIPS, 0);
  const at = (x: number, y: number, lift: number): Vec3 => { const p = onFace(x, LIPS + y, lift + JAW); return [p[0], p[1] - mid[1], p[2] - mid[2]]; };
  type Dot = readonly [number, number];
  const line = (path: readonly Dot[], r = 0.0058): void => { b.use(LIP, still).tube(path.map(([x, y]) => at(x, y, 0.003)), path.map((_, k) => r * (0.62 + 0.38 * Math.sin((k / (path.length - 1)) * Math.PI))), 6); };
  /** A shape laid on the skin, its outline turning anticlockwise. */
  const patch = (rim: readonly Dot[], color: string, lift: number): void => {
    const [cx, cy] = rim.reduce(([x, y], p) => [x + p[0] / rim.length, y + p[1] / rim.length], [0, 0]);
    const ring = [...rim, rim[0]];
    b.use(color, still).skin([1, 0.55, 0].map((f) => ring.map(([x, y]) => at(cx + (x - cx) * f, cy + (y - cy) * f, lift))), () => color);
  };
  const lips = (rim: readonly Dot[], r = 0.0042): void => { b.use(LIP, still).tube([...rim, rim[0], rim[1]].map(([x, y]) => at(x, y, 0.0025)), r, 5); };
  const oval = (w: number, h: number, y = 0, n = 18): Dot[] => Array.from({ length: n }, (_, k) => { const a = (k / n) * Math.PI * 2; return [Math.sin(a) * w, y - Math.cos(a) * h] as const; });
  /** Straight above, round below: `bow` is how high the corners climb. */
  const bowl = (w: number, h: number, bow: number, y = 0): Dot[] => {
    const up = (x: number): number => y + x * x * bow;
    return [...row(10).map((x) => [x * w, up(x) - Math.sqrt(1 - x * x) * h] as const), ...row(8).slice(1, -1).map((x) => [-x * w, up(x)] as const)];
  };
  const open = (rim: readonly Dot[]): void => { patch(rim, DEEP, 0.0018); lips(rim); };

  if (kind === 'smile') line(row(8).map((x) => [x * 0.038, 0.004 - (1 - x * x) * 0.018]));
  else if (kind === 'flat') line(row(6).map((x) => [x * 0.025, -0.004 - (1 - x * x) * 0.002]));
  else if (kind === 'sad') line(row(8).map((x) => [x * 0.032, -0.014 + (1 - x * x) * 0.015]));
  else if (kind === 'smirk') line(row(8).map((x) => [x * 0.034 + 0.004, -0.006 + (x + 1) ** 2 * 0.0058 - (1 - x * x) * 0.007]));
  else if (kind === 'grin') {
    open(bowl(0.05, 0.043, 0.01, 0.006));
    patch(oval(0.024, 0.012, -0.024, 12), TONGUE, 0.0028);
    patch([...row(8).map((x) => [x * 0.042, 0.006 + x * x * 0.0072 - 0.011 * Math.sqrt(1 - x ** 4)] as const), ...row(8).slice(1, -1).map((x) => [-x * 0.042, 0.006 + x * x * 0.0072] as const)], TOOTH, 0.0032);
  } else if (kind === 'a') {
    open(oval(0.028, 0.029, -0.006));
    patch(oval(0.018, 0.011, -0.021, 12), TONGUE, 0.0028);
  } else if (kind === 'o') open(oval(0.0165, 0.02, -0.004));
  else if (kind === 'i') {
    open(bowl(0.038, 0.02, 0.006, 0.003));
    patch([...row(8).map((x) => [x * 0.03, 0.003 + x * x * 0.004 - 0.008 * Math.sqrt(1 - x ** 4)] as const), ...row(8).slice(1, -1).map((x) => [-x * 0.03, 0.003 + x * x * 0.004] as const)], TOOTH, 0.0032);
  } else if (kind === 'wail') {
    // A bowl upside down, its lower lip trembling.
    open(bowl(0.046, 0.036, 0.008, 0.016).map(([x, y]) => [-x, -y - 0.002] as const));
    patch(oval(0.024, 0.009, -0.011, 12), TONGUE, 0.0028);
  } else if (kind === 'grit') {
    const box = (w: number, h: number): Dot[] => Array.from({ length: 20 }, (_, k) => { const a = (k / 20) * Math.PI * 2; const [s, c] = [Math.sin(a), -Math.cos(a)]; return [Math.sign(s) * Math.abs(s) ** 0.5 * w, Math.sign(c) * Math.abs(c) ** 0.5 * h - 0.004] as const; });
    patch(box(0.04, 0.0175), TOOTH, 0.0022);
    lips(box(0.041, 0.0185), 0.0045);
    b.use('#b9847c', still).tube(row(6).map((x) => at(x * 0.039, -0.004, 0.0024)), 0.0015, 4);
    for (const x of [-0.022, 0, 0.022]) b.tube([-0.02, -0.004, 0.012].map((y) => at(x, y, 0.0022)), 0.0014, 4);
  } else {
    line(row(12).map((x) => [x * 0.036, -0.003 + Math.sin(x * 7) * 0.0055]));
    b.use(TONGUE, still).move(0.012, -0.017, 0.0005, () => b.pitch(0.42, () => b.ball(0.0135, 0.018, 0.007, { detail: 2 })));
    b.use('#e0665f', still).tube([[0.012, -0.007, 0.012], [0.012, -0.024, 0.004]], 0.0016, 4);
  }
  return b.build(0);
};

/** The whole face at once, for when it is only a few dots wide. */
export const FARS = ['calm', 'joy', 'cross', 'shut', 'cry'] as const;
export const far = (kind: (typeof FARS)[number]): MeshData => {
  const b = new Builder(807);
  for (const s of [-1, 1]) {
    const [x, y, z] = onFace(s * 0.078, 0.198);
    b.use(INK, still);
    if (kind === 'joy' || kind === 'shut') b.tube(row(4).map((k) => onFace(s * 0.078 + k * 0.034, 0.192 + (kind === 'joy' ? 0.017 - k * k * 0.026 : k * k * 0.014 - 0.012))), 0.0075, 4);
    else {
      b.use(TOOTH, still).move(x, y, z - 0.006, () => b.turn(s * 0.36, () => b.ball(W, H, 0.013, { detail: 1 })));
      b.use(INK, still).move(x, y, z - 0.001, () => b.turn(s * 0.36, () => b.ball(0.026, 0.033, 0.013, { detail: 1 })));
    }
    const tilt = kind === 'cross' ? 0.5 : kind === 'cry' ? -0.4 : 0;
    b.use('#ffffff', { tint: 1, ...still }).tube(row(2).map((k) => onFace(s * 0.082 + k * 0.032, 0.262 + (1 - k * k) * 0.007 + s * k * tilt * 0.034 - Math.abs(tilt) * 0.008)), 0.0085, 4);
  }
  if (kind === 'cry') b.use(DEEP, still).move(0, 0.108, onFace(0, 0.108)[2] - 0.005, () => b.pitch(0.35, () => b.ball(0.036, 0.026, 0.01)));
  else b.use(LIP, still).tube(row(4).map((k) => onFace(k * 0.038, 0.117 + (1 - k * k) * (kind === 'cross' ? 0.014 : -0.018) - (kind === 'cross' ? 0.014 : 0))), 0.008, 4);
  return b.build(0);
};
