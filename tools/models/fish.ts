import { clamp, smoothstep, sub, type Vec3 } from './lib/engine/math.ts';
import { Builder, mix, type MeshData } from './lib/engine/mesh.ts';
import {
  arms, belt, blot, coat, cover, curl, curve, dim, eye, eyes, fang, fin, gills, grin, gullet, INK, lift, limb, lips, lump, matte, pair, plate, ribbon,
  ring, scales, seat, spread, still, surface, thorn, through, trunk, web, wet, worm, write, type Outline, type Paint, type Point, type Trunk, type Web,
} from './lib/assets/anatomy.ts';
import { ancien, contrebandier, crabe, grenouille, manchot, poulpe, sousMarin, tortue } from './creatures.ts';
import { bouteille, canardBain, cartouche, cassette, piece } from './flotsam.ts';

/**
 * Everything that can bite. Each one is a metre long, nose towards +z, centred
 * on the origin: the game gives it the size it was caught at.
 */

interface Body extends Outline {
  paint: Paint;
  cuts?: readonly number[];
  slant?: (t: number, a: number) => number;
  rows?: number;
  around?: number;
  /** How much the tail swings aside. */
  bend?: number;
}
/** A fish: its skin, then whatever makes it that one. */
const fish = (seed: number, o: Body, more: (b: Builder, k: Trunk, paint: Paint) => void): (() => MeshData) => () => {
  const b = new Builder(seed);
  const k = trunk(o);
  b.use('#ffffff', wet);
  cover(b, k, o.paint, { rows: o.rows, around: o.around, cuts: o.cuts, slant: o.slant });
  more(b, k, o.paint);
  return curl(b.build(0.35), o.bend ?? 0.18);
};
/** The tail fin: its root stands `h` high around z, its tips go from the top one to the bottom one. */
const tail = (b: Builder, z: number, h: number, to: readonly Point[], n: number, o: Web): void => fin(b, [[z + 0.03, h], [z, 0], [z + 0.03, -h]], to, n, { thick: h * 0.7, ...o });
/** The small triangles that run down to the tail of a fast fish. */
const finlets = (b: Builder, k: Trunk, from: number, to: number, n: number, size: number, color: string): void => {
  b.use(color, wet);
  for (let q = 0; q < n; q++) for (const a of [0, Math.PI]) {
    const t = from + (q / (n - 1)) * (to - from);
    const [p, s] = [k.at(t, a, -0.004), a ? -1 : 1];
    b.move(0, p[1], p[2], () => b.turn(-Math.PI / 2, () => { const line: Point[] = [[size * 0.5, 0], [-size * 0.7, s * size], [-size * 0.35, 0]]; b.slab(s > 0 ? line : line.reverse(), size * 0.22); }));
  }
};
/** What is worn on the head: `t` along the back, leaning backwards by `lean`. */
const onHead = (b: Builder, k: Trunk, t: number, lean: number, draw: () => void): void => {
  const p = k.at(t, 0);
  b.move(0, p[1], p[2], () => b.pitch(-lean, draw));
};

// ------------------------------------------------------------ in the sea

const sardine = fish(1001, {
  line: [[0.5, 0.012, -0.03, 0.03], [0.42, 0.055, -0.066, 0.046], [0.3, 0.09, -0.1, 0.064], [0.1, 0.105, -0.128, 0.072], [-0.1, 0.086, -0.105, 0.058], [-0.25, 0.046, -0.05, 0.032], [-0.35, 0.026, -0.026, 0.014]],
  snub: 0.07, paint: coat('#2166a0', '#a9d3e2', '#fdf8ec', 0.4, -0.3, 0.2),
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.28, to: 0.94, size: 0.05, low: 2.1 });
  gills(b, k, 0.225, paint);
  for (const s of [1, -1]) for (let q = 0; q < 6; q++) blot(b, k, 0.31 + q * 0.09, s * 1.0, 0.012, 0.013, '#1b4270', { lift: 0.007, n: 7 });
  const f = { color: '#7fb0cf', edge: '#e2f0f2' };
  fin(b, [[0.07, 0.098], [-0.08, 0.082]], [[0, 0.2], [-0.05, 0.155], [-0.12, 0.115]], 6, f);
  fin(b, [[-0.16, -0.075], [-0.28, -0.035]], [[-0.2, -0.13], [-0.25, -0.09], [-0.32, -0.055]], 5, f);
  tail(b, -0.35, 0.026, [[-0.5, 0.165], [-0.455, 0.075], [-0.42, 0], [-0.455, -0.075], [-0.5, -0.165]], 9, f);
  arms(b, k, 0.28, 2.0, { root: 0.018, to: [[0.1, -0.02], [0.1, -0.06], [0.05, -0.05]], sweep: 1.20, droop: 0.5, n: 4 }, f);
  arms(b, k, 0.55, 2.7, { root: 0.012, to: [[0.05, -0.02], [0.05, -0.04], [0.02, -0.03]], sweep: 1.20, droop: 0.3, n: 3 }, f);
  // Quite pleased with that business at the port.
  eyes(b, k, 0.12, 1.24, 0.042, { iris: '#e0a838', lid: '#4f95bf', open: 0.62, pupil: 0.46 });
  lips(b, k, { y: -0.014, from: 0.4, wide: 1.2, smile: 0.018, r: 0.007, color: '#8fbcd0' });
});

const maquereau = ((): (() => MeshData) => {
  const [blue, cream] = ['#3f86d0', '#fff3dd'];
  const cuts = [0.2, 0.27, 0.34, 0.41, 0.48, 0.55, 0.62, 0.69, 0.76, 0.83, 0.9];
  const wash = coat('#1f5c9e', '#ffffff', '#ffffff', 0.7, -2, 0.35);
  return fish(1002, {
    line: [[0.5, 0.02, -0.035, 0.035], [0.41, 0.075, -0.08, 0.06], [0.28, 0.112, -0.12, 0.08], [0.08, 0.12, -0.135, 0.085], [-0.12, 0.088, -0.098, 0.062], [-0.27, 0.036, -0.038, 0.028], [-0.35, 0.02, -0.02, 0.016]],
    snub: 0.09, cuts, rows: 14, around: 26, bend: -0.16,
    slant: (t, a) => (t > 0.12 ? 0.018 * Math.sin(a * 4) * Math.min(1, (t - 0.12) * 8) * Math.max(0, Math.cos(a * 0.5) ** 2) : 0),
    paint: (t, a) => { const n = cuts.filter((c) => t > c).length; const c = n === 0 || n % 2 === 0 ? blue : cream; return n % 2 === 0 ? mix(c, wash(t, a), 0.16) : dim(c, 0.02); },
  }, (b, k) => {
    const f = { color: '#4a90d4', edge: cream };
    fin(b, [[0.13, 0.112], [0.02, 0.115]], [[0.1, 0.2], [0.05, 0.185], [0, 0.14]], 5, f);
    fin(b, [[-0.08, 0.09], [-0.16, 0.07]], [[-0.1, 0.155], [-0.14, 0.115], [-0.19, 0.085]], 4, f);
    finlets(b, k, 0.82, 0.96, 4, 0.024, blue);
    fin(b, [[-0.08, -0.1], [-0.16, -0.075]], [[-0.1, -0.16], [-0.14, -0.125], [-0.19, -0.09]], 4, f);
    tail(b, -0.35, 0.02, [[-0.5, 0.18], [-0.44, 0.08], [-0.405, 0], [-0.44, -0.08], [-0.5, -0.18]], 9, f);
    arms(b, k, 0.3, 1.85, { root: 0.02, to: [[0.1, -0.01], [0.11, -0.06], [0.05, -0.06]], sweep: 1.05, droop: 0.7, n: 4 }, f);
    // The collar of the pyjamas, piped in blue, and two buttons.
    b.use('#ffffff', still);
    belt(b, k, 0.2, 0.05, 0.012, (u) => (u < 0.1 || u > 0.9 ? '#e4572e' : '#fffaf0'), { tilt: 0.02 });
    for (const t of [0.36, 0.5]) for (const s of [1, -1]) { const [p, n] = [k.at(t, s * 2.35), k.out(t, s * 2.35)]; seat(b, p, n, [0, 0, 1], () => b.roll(-Math.PI / 2, () => b.use('#e4572e', still).lathe([[0.015, 0], [0.015, 0.006], [0.009, 0.009], [0, 0.007]], 9))); }
    // A nightcap, with its cuff and its pompom.
    b.use('#ffffff', still);
    onHead(b, k, 0.13, 0.35, () => {
      limb(b, [[0, -0.02, 0], [0, 0.04, -0.012], [0.01, 0.085, -0.06], [0.035, 0.075, -0.14], [0.06, 0.02, -0.18]], [0.062, 0.056, 0.04, 0.026, 0.01], '', { around: 10, n: 14, bands: ['#e4572e', '#fff3dd', '#e4572e', '#fff3dd', '#e4572e', '#fff3dd', '#e4572e'] });
      b.lathe([[0.058, -0.022], [0.072, -0.018], [0.075, 0], [0.068, 0.014], [0.054, 0.016]], 14);
      b.use('#fffaf0', still).move(0.066, 0, -0.186, () => b.ball(0.027, 0.027, 0.027, { detail: 1, rough: 0.08 }));
    });
    eyes(b, k, 0.115, 1.3, 0.04, { iris: '#7a5a34', lid: '#5b9ada', open: 0.28, under: 0.35, mood: -0.25, pupil: 0.44 });
    lips(b, k, { y: -0.02, from: 0.4, wide: 0.95, smile: -0.02, r: 0.009, color: '#8fc0ea' });
  });
})();

const clown = ((): (() => MeshData) => {
  const cuts = [0.27, 0.288, 0.385, 0.403, 0.58, 0.598, 0.69, 0.708, 0.9, 0.918];
  const [orange, black, white] = ['#ff7a1c', '#231a1c', '#fffaf2'];
  const base = coat('#ef5f12', orange, '#ffb04a', 0.5, -0.45, 0.3);
  return fish(1003, {
    line: [[0.5, 0.02, -0.07, 0.05], [0.43, 0.105, -0.13, 0.092], [0.3, 0.185, -0.195, 0.122], [0.1, 0.222, -0.22, 0.13], [-0.08, 0.185, -0.182, 0.108], [-0.22, 0.1, -0.1, 0.062], [-0.32, 0.07, -0.07, 0.03]],
    snub: 0.16, cuts, rows: 12, around: 28, bend: 0.22,
    slant: (t, a) => (t > 0.24 && t < 0.42 ? 0.035 * Math.sin(a) ** 2 : t > 0.55 && t < 0.74 ? 0.05 * Math.sin(a) ** 4 : 0),
    paint: (t, a) => { const n = cuts.filter((c) => t > c).length; return [base(t, a), black, white, black, base(t, a), black, white, black, base(t, a), black, white][n]; },
  }, (b, k, paint) => {
    const f = { color: '#ff8e2e', edge: black, rim: 0.13, notch: 0.03 };
    fin(b, [[0.2, 0.2], [0.02, 0.22], [-0.18, 0.13]], [[0.12, 0.29], [0.05, 0.3], [-0.03, 0.262], [-0.12, 0.29], [-0.22, 0.27], [-0.25, 0.18]], 11, f);
    fin(b, [[-0.03, -0.2], [-0.19, -0.12]], [[-0.07, -0.29], [-0.15, -0.3], [-0.23, -0.24], [-0.24, -0.16]], 7, f);
    tail(b, -0.32, 0.066, [[-0.42, 0.14], [-0.485, 0.1], [-0.51, 0], [-0.485, -0.1], [-0.42, -0.14]], 9, f);
    // One fin smaller than the other, and just as brave.
    arms(b, k, 0.42, 1.9, { root: 0.045, to: [[0.13, 0.05], [0.18, -0.02], [0.16, -0.08], [0.09, -0.11]], sweep: 1.15, droop: 0.35, n: 6 }, f, (s) => (s < 0 ? { root: 0.03, to: [[0.07, 0.03], [0.1, -0.01], [0.09, -0.04], [0.05, -0.06]] } : {}));
    arms(b, k, 0.4, 2.75, { root: 0.025, to: [[0.13, 0.0], [0.13, -0.05], [0.07, -0.07]], sweep: 1.00, droop: 0.2, n: 4 }, f);
    gills(b, k, 0.215, paint, { from: 0.8, to: 2.3, bulge: 0.045 });
    eyes(b, k, 0.13, 1.18, 0.068, { iris: '#b5561c', lid: '#ff8a30', open: 0.86, mood: -0.38, pupil: 0.5, look: [0.35, 0.16] });
    lips(b, k, { y: -0.055, from: 0.36, wide: 0.72, smile: -0.022, r: 0.014, color: '#ffa04e' });
  });
})();

const globe = fish(1004, {
  line: [[0.43, 0.02, -0.12, 0.08], [0.38, 0.13, -0.22, 0.2], [0.25, 0.27, -0.32, 0.31], [0.04, 0.35, -0.37, 0.37], [-0.16, 0.28, -0.3, 0.3], [-0.29, 0.13, -0.15, 0.14], [-0.37, 0.055, -0.06, 0.04]],
  snub: 0.1, rows: 24, around: 26, bend: 0,
  relief: (t, a) => 0.02 * Math.exp(-(((t - 0.16) / 0.08) ** 2) - ((Math.abs(((a + Math.PI) % (2 * Math.PI)) - Math.PI) - 1.75) / 0.4) ** 2),
  paint: coat('#c8791a', '#f8cb42', '#fff8e4', 0.45, -0.12, 0.22),
}, (b, k, paint) => {
  for (const [t, a, r] of [[0.3, 0.3, 0.05], [0.44, 0.75, 0.06], [0.42, 0.05, 0.05], [0.6, 0.35, 0.06], [0.63, 1.0, 0.045], [0.28, 0.85, 0.035], [0.53, 1.25, 0.03], [0.76, 0.6, 0.04], [0.74, 1.2, 0.03]] as const) for (const s of [1, -1]) blot(b, k, t, s * a, r, r * 0.8, '#9c5414', { rings: 3, lift: 0.004, edge: '#b56a1a' });
  // It swells, and so do its thorns.
  for (let q = 0; q < 96; q++) {
    const y = 0.97 - (q / 96) * 1.92;
    const [r, g] = [Math.sqrt(1 - y * y), q * 2.39996];
    const { t, a } = k.probe([0, 0, 0.03], [r * Math.sin(g), y, r * Math.cos(g)]);
    if (t < 0.24 && Math.abs(a) < 2.3) continue;
    const c = paint(t, a);
    thorn(b, k, t, a, 0.021, 0.085, dim(c, 0.18), { lean: 0.25, tip: '#fffaf0' });
  }
  const f = { color: '#efae2e', edge: '#fff0b0' };
  fin(b, [[-0.2, 0.25], [-0.29, 0.14]], [[-0.27, 0.35], [-0.35, 0.3], [-0.37, 0.18]], 5, f);
  fin(b, [[-0.21, -0.26], [-0.29, -0.15]], [[-0.27, -0.35], [-0.35, -0.3], [-0.37, -0.19]], 5, f);
  tail(b, -0.37, 0.05, [[-0.47, 0.1], [-0.51, 0.05], [-0.5, 0], [-0.51, -0.05], [-0.47, -0.1]], 6, f);
  arms(b, k, 0.46, 1.5, { root: 0.05, to: [[0.1, 0.09], [0.15, 0.04], [0.15, -0.04], [0.09, -0.09]], sweep: 1.05, droop: 0, n: 6 }, f);
  // Offended.
  eyes(b, k, 0.13, 1.02, 0.092, { iris: '#3f8f6a', lid: '#e0a02c', open: 0.6, mood: 0.42, under: 0.18, pupil: 0.4 }, { turn: 0.5 });
  b.use('#ffffff', still);
  for (const s of [1, -1]) blot(b, k, 0.19, s * 1.68, 0.04, 0.03, '#ff8f78', { rings: 2, lift: 0.006, edge: '#ffb878' });
  lips(b, k, { y: -0.06, from: 0.3, wide: 0.42, smile: -0.02, r: 0.02, color: '#e8806a' });
  b.use('#fffaf0', still);
  pair(b, () => b.move(0.015, -0.077, 0.428, () => b.box(0.027, 0.03, 0.02, { bevel: 0.005, middle: true })));
});

const troisYeux = fish(1007, {
  line: [[0.5, 0.0, -0.08, 0.06], [0.44, 0.09, -0.14, 0.115], [0.3, 0.165, -0.2, 0.15], [0.1, 0.2, -0.215, 0.152], [-0.1, 0.15, -0.155, 0.108], [-0.25, 0.075, -0.075, 0.055], [-0.33, 0.055, -0.055, 0.026]],
  snub: 0.12, paint: coat('#e8641a', '#ff9630', '#ffd878', 0.5, -0.3, 0.26), bend: 0.2,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.34, to: 0.92, size: 0.062, low: 2.0, rim: 0.12 });
  gills(b, k, 0.27, paint, { bulge: 0.05 });
  // Perfectly normal little lights.
  for (const [t, a, r] of [[0.42, 0.7, 0.02], [0.5, 0.95, 0.012], [0.58, 0.62, 0.016], [0.68, 0.85, 0.011], [0.38, 1.15, 0.01]] as const) for (const s of [1, -1]) {
    b.use('#ffffff', wet);
    blot(b, k, t, s * a, r * 1.6, r * 1.6, '#c8a020', { lift: 0.0075, n: 9 });
    b.use('#ffffff', { ...still, glow: 2 });
    blot(b, k, t, s * a, r, r, '#5fae1e', { lift: 0.0095, n: 9 });
  }
  const f = { color: '#f07a22', edge: '#ffd070' };
  fin(b, [[0.12, 0.185], [-0.12, 0.13]], [[0.06, 0.3], [-0.02, 0.3], [-0.11, 0.25], [-0.18, 0.16]], 8, f);
  fin(b, [[-0.08, -0.155], [-0.21, -0.09]], [[-0.13, -0.25], [-0.21, -0.22], [-0.26, -0.13]], 5, f);
  tail(b, -0.33, 0.05, [[-0.5, 0.19], [-0.48, 0.09], [-0.44, 0], [-0.48, -0.09], [-0.5, -0.19]], 9, f);
  arms(b, k, 0.38, 2.0, { root: 0.032, to: [[0.13, 0.02], [0.16, -0.04], [0.12, -0.09], [0.06, -0.08]], sweep: 1.10, droop: 0.4, n: 5 }, f);
  arms(b, k, 0.5, 2.75, { root: 0.02, to: [[0.08, 0], [0.09, -0.04], [0.04, -0.05]], sweep: 1.10, droop: 0.2, n: 3 }, f);
  const gaze = { iris: '#7cc142', lid: '#ff8a28', open: 0.8, pupil: 0.34, size: 0.62 };
  eyes(b, k, 0.15, 1.12, 0.074, gaze, { sink: 0.2, turn: 0.35 });
  const top = k.at(0.13, 0, 0.026);
  seat(b, top, [0, 0.42, 1], [0, 1, 0], () => eye(b, 0.07, { ...gaze, back: gaze.lid, look: [0, 0.1], open: 0.86 }));
  lips(b, k, { y: -0.075, from: 0.34, wide: 0.85, smile: 0.03, r: 0.018, color: '#f0586a' });
});

const thon = fish(1008, {
  line: [[0.5, 0.02, -0.04, 0.045], [0.41, 0.105, -0.125, 0.105], [0.24, 0.178, -0.19, 0.152], [0.05, 0.188, -0.2, 0.158], [-0.14, 0.128, -0.135, 0.105], [-0.28, 0.05, -0.05, 0.042], [-0.37, 0.022, -0.022, 0.03]],
  snub: 0.1, paint: coat('#16356e', '#3f78c4', '#eef4f6', 0.38, -0.22, 0.2), bend: -0.2,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.36, to: 0.62, size: 0.05, low: 2.0, rim: 0.09 });
  gills(b, k, 0.285, paint, { bulge: 0.06, from: 0.9, to: 2.5 });
  for (const s of [1, -1]) ribbon(b, k, [[0.36, s * 1.0], [0.5, s * 1.25], [0.7, s * 1.4], [0.95, s * 1.57]], 0.007, '#9cc4ec', { lift: 0.008, n: 18 });
  const yellow = '#ffc82a';
  const blue = { color: '#2b5aa8', edge: '#7fb0e6' };
  const gold = { color: yellow, edge: '#fff0a0', ray: '#e09a18' };
  fin(b, [[0.16, 0.175], [-0.02, 0.17]], [[0.13, 0.3], [0.07, 0.26], [-0.03, 0.2]], 7, blue);
  fin(b, [[-0.06, 0.15], [-0.13, 0.12]], [[-0.16, 0.34], [-0.13, 0.23], [-0.15, 0.15]], 5, gold);
  fin(b, [[-0.08, -0.155], [-0.15, -0.12]], [[-0.19, -0.33], [-0.155, -0.22], [-0.17, -0.15]], 5, gold);
  finlets(b, k, 0.76, 0.96, 6, 0.03, yellow);
  tail(b, -0.36, 0.024, [[-0.5, 0.29], [-0.425, 0.14], [-0.395, 0], [-0.425, -0.14], [-0.5, -0.29]], 9, { ...blue, thick: 0.03 });
  b.use('#ffffff', wet);
  for (const s of [1, -1]) ribbon(b, k, [[0.86, s * 1.57], [0.94, s * 1.57], [0.995, s * 1.57]], 0.02, '#16356e', { lift: 0.016, n: 6 });
  // Biceps, where a tuna keeps them.
  pair(b, () => {
    const p = k.at(0.37, 1.85);
    limb(b, [[p[0] - 0.03, p[1], p[2]], [p[0] + 0.07, p[1] - 0.045, p[2] - 0.03], [p[0] + 0.13, p[1] + 0.02, p[2] + 0.02]], [0.036, 0.047, 0.034], (f) => mix('#3f78c4', '#2b5aa8', f), { around: 10, swell: (f, a) => (a < Math.PI ? 0.55 : 0.1) * Math.exp(-(((f - 0.45) / 0.2) ** 2)) });
    b.move(p[0] + 0.13, p[1] + 0.02, p[2] + 0.02, () => web(b, [[-0.028, 0, 0.005], [-0.01, 0.01, 0.01], [0.01, 0.01, 0.01], [0.028, 0, 0.005]], [[-0.045, 0.11, 0.02], [-0.012, 0.13, 0.03], [0.022, 0.12, 0.03], [0.05, 0.085, 0.02]], { ...gold, thick: 0.03 }));
  });
  // The sweatband, and the number of a runner.
  b.use('#ffffff', still);
  belt(b, k, 0.232, 0.05, 0.013, '#fffaf0', { tilt: -0.035, stripe: ['#e4342e', 0.36] });
  pair(b, () => {
    const rows = [0.44, 0.5, 0.56, 0.62].map((t) => [0.78, 0.98, 1.18, 1.38, 1.58].map((a) => k.at(t, a, 0.012)));
    b.use('#ffffff', still).skin(rows, (r, c) => (c === 0 ? '#e4342e' : '#fffaf0'));
  });
  for (const s of [1, -1]) { const n = k.out(0.53, s * 1.2); seat(b, k.at(0.53, s * 1.2, 0.0165), n, [0, 1, 0], () => b.turn(Math.PI / 2, () => write(b, '7', 0.075, 0.016, INK))); }
  eyes(b, k, 0.155, 1.25, 0.05, { iris: '#e8b030', lid: '#2b5aa8', open: 0.6, mood: 0.45, pupil: 0.42 });
  lips(b, k, { y: -0.035, from: 0.36, wide: 0.95, smile: -0.02, r: 0.012, color: '#a8c4dc' });
});

const espadon = fish(1009, {
  line: [[0.27, 0.0, -0.035, 0.03], [0.22, 0.045, -0.062, 0.05], [0.12, 0.1, -0.1, 0.078], [0.02, 0.112, -0.115, 0.084], [-0.12, 0.09, -0.095, 0.064], [-0.27, 0.036, -0.036, 0.03], [-0.37, 0.018, -0.018, 0.022]],
  snub: 0.1, paint: coat('#1c3a78', '#4f7fc0', '#eef0f0', 0.36, -0.2, 0.16), bend: 0.16,
}, (b, k, paint) => {
  gills(b, k, 0.24, paint, { from: 0.7, to: 2.4 });
  for (const s of [1, -1]) {
    ribbon(b, k, [[0.32, s * 1.2], [0.55, s * 1.4], [0.95, s * 1.55]], 0.006, '#a8ccf0', { n: 18 });
    for (let q = 0; q < 6; q++) ribbon(b, k, [[0.34 + q * 0.09, s * 0.35], [0.35 + q * 0.09, s * 0.8], [0.34 + q * 0.09, s * 1.15]], 0.012, '#2a5296', { n: 6 });
  }
  const f = { color: '#2f569c', edge: '#8fb8ec' };
  // A sail held high, a tail like a crescent.
  fin(b, [[0.15, 0.09], [-0.08, 0.1]], [[0.08, 0.35], [0.03, 0.26], [-0.04, 0.17], [-0.12, 0.14]], 9, { ...f, wave: 0.006 });
  fin(b, [[-0.2, 0.062], [-0.25, 0.045]], [[-0.24, 0.11], [-0.27, 0.08], [-0.28, 0.05]], 4, f);
  fin(b, [[-0.08, -0.105], [-0.17, -0.07]], [[-0.15, -0.21], [-0.16, -0.14], [-0.21, -0.085]], 5, f);
  tail(b, -0.365, 0.02, [[-0.5, 0.25], [-0.44, 0.12], [-0.405, 0], [-0.44, -0.12], [-0.5, -0.25]], 9, { ...f, thick: 0.026 });
  arms(b, k, 0.3, 2.1, { root: 0.022, to: [[0.17, -0.03], [0.14, -0.06], [0.07, -0.06]], sweep: 1.00, droop: 0.75, n: 5 }, f);
  // The sword itself: a bright blade, a cup guard, and a button at the tip, to hurt no one.
  b.use('#dfe7ee', wet);
  limb(b, [[0, -0.008, 0.24], [0, 0.006, 0.36], [0, 0.016, 0.49]], [0.022, 0.012, 0.0045], (_, a) => (Math.cos(a * 2) > 0 ? '#aebccb' : '#f4f8fa'), { around: 8, n: 9, flat: 0.55 });
  b.use('#e4342e', still).move(0, 0.0165, 0.493, () => b.ball(0.009));
  b.use('#eab53c', wet).move(0, -0.004, 0.262, () => b.pitch(Math.PI / 2, () => b.lathe([[0.016, -0.004], [0.038, -0.01], [0.05, -0.02], [0.054, -0.02], [0.053, -0.013], [0.04, 0.004], [0.022, 0.012], [0, 0.013]], 16)));
  // A musketeer's moustache.
  pair(b, () => limb(b, [[0.012, -0.028, 0.247], [0.05, -0.046, 0.236], [0.088, -0.03, 0.215], [0.098, 0.008, 0.2]], [0.007, 0.011, 0.008, 0.002], '#3a2420', { around: 6 }));
  eyes(b, k, 0.15, 1.2, 0.034, { iris: '#4fb0d8', lid: '#2f569c', open: 0.62, mood: 0.35, pupil: 0.46 });
  b.use('#3a2420', still);
  pair(b, () => { const p = k.at(0.16, 0.82); limb(b, [[p[0] + 0.012, p[1] + 0.0, p[2] + 0.034], [p[0] + 0.012, p[1] + 0.012, p[2]], [p[0] + 0.006, p[1] + 0.03, p[2] - 0.03]], [0.005, 0.0075, 0.002], '#3a2420', { around: 5 }); });
});

const raie = (): MeshData => {
  const b = new Builder(1010);
  // Across a wing: front edge, back edge, height, thickness.
  const wing = curve([[0, 0.4, -0.2, 0, 0.078], [0.16, 0.395, -0.205, 0.004, 0.072], [0.36, 0.33, -0.17, 0.02, 0.052], [0.62, 0.19, -0.11, 0.07, 0.03], [0.86, 0.02, -0.12, 0.155, 0.014], [1, -0.13, -0.17, 0.235, 0.004]]);
  const SPAN = 0.56;
  const at = (u: number, f: number): Vec3 => {
    const [ahead, back, y, thick] = wing(Math.abs(u));
    const c = Math.cos(f);
    return [u * SPAN, y + Math.sin(f) * thick * (0.72 + 0.28 * c), (ahead + back) / 2 + (c * (ahead - back)) / 2];
  };
  const [navy, sky] = ['#2b4a86', '#5f8fd0'];
  const around = 18;
  b.use('#ffffff', wet).skin(
    Array.from({ length: 27 }, (_, r) => Array.from({ length: around + 1 }, (_, s) => { const u = (r / 26) * 2 - 1; const p = at(u, (-s / around) * Math.PI * 2); return Math.abs(u) === 1 ? ([p[0], 0.235, -0.15] as Vec3) : p; })),
    (r, s) => {
      const [u, f] = [Math.abs((r / 26) * 2 - 1), (-s / around) * Math.PI * 2];
      const [up, front] = [Math.sin(f), Math.cos(f)];
      if (up < -0.05) return u > 0.8 ? '#a9b8d6' : '#fdf8ee';
      return mix(mix(navy, sky, Math.max(0, front * 0.5 + 0.25)), '#22386c', u ** 3);
    },
  );
  const top = surface(0.6, (t, a) => at(a, Math.acos(1 - 2 * Math.min(0.99, Math.max(0.01, t)))));
  // Two pale shoulders, and freckles no two mantas share.
  for (const s of [1, -1]) blot(b, top, 0.3, s * 0.3, 0.05, 0.1, '#dfeaf8', { n: 18, rings: 3, lift: 0.004, wobble: 0.06, lean: s * 0.5 });
  for (const [t, a, r] of [[0.55, 0.12, 0.017], [0.62, 0.24, 0.022], [0.72, 0.1, 0.014], [0.52, 0.42, 0.02], [0.7, 0.36, 0.013], [0.42, 0.56, 0.016], [0.6, 0.55, 0.012], [0.8, 0.2, 0.012], [0.45, 0.02, 0.013], [0.3, 0.72, 0.012]] as const) for (const s of [1, -1]) blot(b, top, t + (s < 0 ? 0.04 : 0), s * a, r, r, '#bcd4f2', { lift: 0.0035, n: 8 });
  const under = surface(0.6, (t, a) => at(-a, -Math.acos(1 - 2 * Math.min(0.99, Math.max(0.01, t)))));
  b.use('#ffffff', still);
  for (const s of [1, -1]) for (let q = 0; q < 5; q++) ribbon(b, under, [[0.3 + q * 0.07, s * (0.1 - q * 0.008)], [0.31 + q * 0.07, s * (0.2 - q * 0.018)]], 0.012, '#9aa6c4', { n: 5 });
  // Two horns that are really scoops, and the smile between them.
  b.use('#ffffff', wet);
  pair(b, () => {
    limb(b, [[0.115, 0.004, 0.35], [0.135, 0.002, 0.43], [0.118, -0.012, 0.49], [0.092, -0.022, 0.5]], [0.05, 0.036, 0.026, 0.012], (f, a) => (Math.sin(a) < -0.2 ? '#fdf8ee' : mix(navy, sky, f)), { around: 9, flat: 0.62, n: 9 });
    seat(b, [0.148, 0.022, 0.352], [1, 0.12, 0.62], [0, 1, 0], () => eye(b, 0.036, { iris: '#d89a3a', lid: '#3f68b0', open: 0.74, mood: -0.2, under: 0.12, pupil: 0.46 }));
  });
  b.use('#ffffff', still);
  limb(b, [[-0.098, 0.012, 0.392], [-0.05, -0.012, 0.401], [0, -0.018, 0.403], [0.05, -0.012, 0.401], [0.098, 0.012, 0.392]], [0.004, 0.009, 0.004], '#223058', { around: 5, n: 11 });
  b.use('#ffffff', wet);
  limb(b, [[0, 0.02, -0.15], [0, 0.028, -0.26], [0.02, 0.03, -0.38], [0.05, 0.045, -0.5]], [0.03, 0.013, 0.008, 0.003], (f) => mix(navy, '#1c2f5c', f), { around: 7 });
  fin(b, [[-0.14, 0.035], [-0.2, 0.024]], [[-0.17, 0.1], [-0.215, 0.085], [-0.235, 0.045]], 4, { color: '#3a5f9e', edge: '#8fb8ec' });
  return b.build(0.3);
};

/** A round hollow with a raised edge. */
const crater = (b: Builder, k: Trunk, t: number, a: number, r: number, tone: string): void => {
  const reach = Math.hypot(...sub(k.at(t, a + 0.02), k.at(t, a - 0.02))) / 0.04;
  blot(b, k, t, a, r, r, dim(tone, 0.2), { n: 12, rings: 1, wobble: 0.03, lift: 0.002, edge: dim(tone, 0.24) });
  ribbon(b, k, Array.from({ length: 13 }, (_, s): Point => { const f = (s / 12) * Math.PI * 2; return [t + (Math.cos(f) * r) / k.long, a + (Math.sin(f) * r) / reach]; }), r * 0.34, lift(tone, 0.35), { n: 14, taper: false, lift: 0.007, edge: dim(tone, 0.1) });
};
const lune = fish(1011, {
  line: [[0.48, 0.03, -0.075, 0.04], [0.42, 0.16, -0.19, 0.075], [0.28, 0.3, -0.32, 0.105], [0.06, 0.365, -0.38, 0.118], [-0.12, 0.34, -0.355, 0.104], [-0.25, 0.27, -0.28, 0.07], [-0.31, 0.24, -0.25, 0.022]],
  snub: 0.05, around: 28, rows: 16, bend: 0.12, paint: (t, a) => mix(coat('#8fa0c8', '#c3cfe8', '#f2f0ea', 0.62, -0.55, 0.4)(t, a), '#9fb0d4', Math.max(0, t - 0.75) * 2),
}, (b, k) => {
  const grey = '#bccae6';
  // That's no moon: one crater is a little too round, and there is a trench around the middle.
  for (const s of [1, -1]) {
    crater(b, k, 0.42, s * 0.92, 0.082, grey);
    b.use('#ffffff', still);
    blot(b, k, 0.42, s * 0.92, 0.024, 0.024, '#f4f7ff', { n: 10, lift: 0.006, wobble: 0 });
    b.use('#ffffff', wet);
    ribbon(b, k, [[0.3, s * 1.6], [0.6, s * 1.6], [0.96, s * 1.6]], 0.016, '#6f80aa', { n: 18, lift: 0.003, edge: '#e2eaf8' });
    for (const [t, a, r] of [[0.7, 1.1, 0.045], [0.55, 2.0, 0.05], [0.8, 2.05, 0.036], [0.34, 2.25, 0.03], [0.67, 0.62, 0.026], [0.86, 1.25, 0.022], [0.72, 2.45, 0.022], [0.24, 0.72, 0.024]] as const) crater(b, k, t + (s < 0 ? 0.015 : 0), s * a, r, grey);
  }
  const f = { color: '#93a5cd', edge: '#dfe8f8', thick: 0.035 };
  fin(b, [[-0.07, 0.33], [-0.24, 0.27]], [[-0.21, 0.62], [-0.26, 0.61], [-0.31, 0.45], [-0.31, 0.3]], 8, f);
  fin(b, [[-0.07, -0.345], [-0.24, -0.28]], [[-0.21, -0.63], [-0.26, -0.62], [-0.31, -0.46], [-0.31, -0.31]], 8, f);
  // It stops short: a frill where others have a tail.
  fin(b, [[-0.28, 0.255], [-0.305, 0], [-0.28, -0.265]], [[-0.36, 0.26], [-0.45, 0.17], [-0.485, 0], [-0.45, -0.18], [-0.36, -0.27]], 11, { ...f, notch: 0.22, wave: 0.008 });
  arms(b, k, 0.4, 1.72, { root: 0.045, to: [[0.08, 0.06], [0.13, 0.02], [0.13, -0.05], [0.07, -0.07]], sweep: 1.1, droop: 0, n: 6 }, { ...f, thick: 0.016 });
  eyes(b, k, 0.19, 1.18, 0.062, { iris: '#5f78c8', lid: '#a9b9dc', open: 0.6, mood: -0.3, under: 0.2, pupil: 0.5 });
  lips(b, k, { y: -0.03, from: 0.36, wide: 0.75, smile: -0.012, r: 0.016, color: '#e8a0b4' });
});

const requin = fish(1012, {
  line: [[0.5, 0.034, 0.0, 0.026], [0.44, 0.074, -0.028, 0.062], [0.32, 0.122, -0.086, 0.106], [0.14, 0.162, -0.142, 0.132], [-0.06, 0.138, -0.128, 0.108], [-0.24, 0.062, -0.06, 0.054], [-0.38, 0.026, -0.024, 0.026]],
  snub: 0.05, bend: -0.24, paint: coat('#4a6a92', '#6f93bc', '#fbf8f0', 0.55, -0.12, 0.09),
}, (b, k, paint) => {
  gills(b, k, 0.31, paint, { n: 4, gap: 0.028, from: 1.05, to: 1.85, bulge: 0.012, wide: 0.007 });
  const jaw = (d: number): Point[] => [[0.265 + d, 1.72], [0.2 + d, 2.1], [0.155 + d, 2.65], [0.145 + d, Math.PI], [0.155 + d, Math.PI * 2 - 2.65], [0.2 + d, Math.PI * 2 - 2.1], [0.265 + d, Math.PI * 2 - 1.72]];
  // Rows of teeth he would rather nobody noticed.
  b.use('#ffffff', still);
  ribbon(b, k, jaw(0), 0.034, '#8a2f48', { n: 21, lift: 0.004, edge: '#4a1a34' });
  grin(b, k, jaw(-0.014), 13, 0.022, [0, 0, -1]);
  grin(b, k, jaw(0.016), 11, 0.017, [0, 0, 1]);
  b.use('#ffffff', wet);
  ribbon(b, k, jaw(-0.021), 0.014, '#dfe4ea', { n: 19, lift: 0.009 });
  ribbon(b, k, jaw(0.022), 0.016, '#ffffff', { n: 19, lift: 0.01 });
  const f = { color: '#5f84ae', edge: '#3f5f88', ray: '#56789f', notch: 0.015, rim: 0.1 };
  fin(b, [[0.13, 0.15], [-0.05, 0.13]], [[-0.02, 0.335], [-0.055, 0.32], [-0.06, 0.22], [-0.09, 0.15]], 7, { ...f, thick: 0.03 });
  fin(b, [[-0.22, 0.062], [-0.28, 0.045]], [[-0.27, 0.105], [-0.3, 0.09], [-0.31, 0.05]], 4, f);
  fin(b, [[-0.2, -0.07], [-0.27, -0.05]], [[-0.26, -0.115], [-0.29, -0.1], [-0.3, -0.055]], 4, f);
  // The upper half of the tail does most of the work.
  fin(b, [[-0.33, 0.03], [-0.38, 0], [-0.34, -0.026]], [[-0.5, 0.29], [-0.475, 0.2], [-0.43, 0.07], [-0.42, 0.0], [-0.44, -0.08], [-0.455, -0.15]], 10, { ...f, thick: 0.03 });
  arms(b, k, 0.56, 2.6, { root: 0.03, to: [[0.1, -0.02], [0.09, -0.06], [0.04, -0.06]], sweep: 0.9, droop: 0.2, n: 4 }, f);
  // Both hands to his cheeks.
  pair(b, () => web(b, [[0.1, -0.075, 0.13], [0.108, -0.085, 0.1], [0.106, -0.095, 0.07], [0.1, -0.105, 0.04], [0.09, -0.11, 0.015]], [[0.128, -0.02, 0.33], [0.142, -0.05, 0.315], [0.15, -0.085, 0.28], [0.152, -0.115, 0.22], [0.14, -0.135, 0.15]], { ...f, thick: 0.026, bow: [0.035, -0.02, 0] }));
  b.use('#ffffff', still);
  for (const s of [1, -1]) blot(b, k, 0.215, s * 1.52, 0.036, 0.022, '#ff9aa0', { n: 12, lift: 0.004, edge: '#d99ab0', rings: 2 });
  eyes(b, k, 0.17, 1.02, 0.045, { iris: '#38608a', lid: '#4a6a92', open: 0.74, mood: -0.55, under: 0.15, pupil: 0.58, size: 0.9, look: [0.1, -0.12] });
  pair(b, () => b.use('#33496a', still).move(0.03, 0.045, 0.478, () => b.ball(0.006, 0.005, 0.009)));
});

const baudroie = (): MeshData => {
  const b = new Builder(1013);
  const skin = coat('#46306e', '#7b52a4', '#c79acb', 0.45, -0.45, 0.4);
  const k = trunk({
    line: [[0.3, 0.06, -0.21, 0.205], [0.26, 0.13, -0.25, 0.24], [0.15, 0.235, -0.3, 0.285], [-0.02, 0.25, -0.28, 0.275], [-0.17, 0.165, -0.19, 0.17], [-0.29, 0.07, -0.08, 0.07], [-0.36, 0.045, -0.05, 0.026]],
    snub: 0, relief: (t, a) => 0.007 * Math.sin(t * 31) * Math.sin(a * 5 + t * 9),
  });
  b.use('#ffffff', wet);
  cover(b, k, skin, { rows: 18, around: 26, open: true });
  b.use('#ffffff', still);
  gullet(b, k, 0.24, '#c4527a', '#3a1034', 26);
  // An enormous mouth, the lower jaw well ahead of the other.
  const lip = (a: number, ahead: number): Vec3 => { const p = k.at(0, a); return [p[0], p[1], p[2] + ahead]; };
  const [above, below] = [[1.85, 1.2, 0.6, 0, -0.6, -1.2, -1.85].map((a) => lip(a, 0.012)), [1.7, 2.1, 2.6, Math.PI, -2.6, -2.1, -1.7].map((a, j) => lip(a, 0.01 + 0.055 * Math.sin((j / 6) * Math.PI)))];
  b.use('#ffffff', wet);
  limb(b, above, [0.02, 0.03, 0.034, 0.03, 0.02], (f, a) => (Math.sin(a) < -0.3 ? '#b0608e' : '#7b52a4'), { around: 8, n: 17 });
  limb(b, below, [0.02, 0.042, 0.052, 0.042, 0.02], (f, a) => (Math.sin(a) > 0.4 ? '#c878a4' : '#8f62b4'), { around: 8, n: 19 });
  b.move(0, -0.17, 0.2, () => b.pitch(-0.12, () => lump(b, [0.1, 0.035, 0.13], (v) => (Math.abs(v[0]) < 0.15 ? '#d8557c' : '#f0799a'), { rows: 7, around: 12 })));
  // No two teeth agree.
  const along = (line: readonly Vec3[], n: number): Vec3[] => through(line, n + 2).slice(1, -1);
  along(above, 11).forEach((p, j) => { const h = [0.05, 0.085, 0.045, 0.11, 0.055, 0.04, 0.075, 0.12, 0.05, 0.09, 0.05][j]; fang(b, [p[0], p[1] - 0.012, p[2] + 0.01], [p[0] * 0.94, p[1] - 0.02 - h, p[2] + 0.02], 0.0115, '#fff6dc', [0, 0, 0.014]); });
  along(below, 10).forEach((p, j) => { const h = [0.06, 0.1, 0.05, 0.075, 0.12, 0.05, 0.1, 0.055, 0.09, 0.05][j]; fang(b, [p[0], p[1] + 0.03, p[2]], [p[0] * 0.95, p[1] + 0.042 + h, p[2] - 0.004], 0.0115, '#fff6dc', [0, 0, 0.014]); });
  b.use('#ffffff', wet);
  for (const [t, a, r] of [[0.3, 0.4, 0.016], [0.36, 0.9, 0.012], [0.45, 0.55, 0.018], [0.52, 1.1, 0.014], [0.6, 0.4, 0.012], [0.3, 1.35, 0.013], [0.42, 1.5, 0.017], [0.35, 2.0, 0.012], [0.24, 1.75, 0.01], [0.58, 1.6, 0.012], [0.68, 0.9, 0.012]] as const) for (const s of [1, -1]) thorn(b, k, t + s * 0.01, s * a, r, r * 1.3, '#8f62b4', { sides: 6, tip: '#e0a8dc' });
  const f = { color: '#8a5bb0', edge: '#e6a6d0', notch: 0.2, thick: 0.03 };
  fin(b, [[-0.02, 0.24], [-0.2, 0.13]], [[-0.1, 0.38], [-0.18, 0.37], [-0.24, 0.29], [-0.26, 0.18]], 6, f);
  fin(b, [[-0.13, -0.21], [-0.25, -0.1]], [[-0.2, -0.32], [-0.27, -0.27], [-0.3, -0.15]], 5, f);
  tail(b, -0.36, 0.045, [[-0.47, 0.19], [-0.5, 0.1], [-0.51, 0], [-0.5, -0.1], [-0.47, -0.19]], 8, f);
  arms(b, k, 0.5, 1.75, { root: 0.045, to: [[0.13, 0.05], [0.17, 0], [0.16, -0.06], [0.09, -0.1]], sweep: 1, droop: 0.3, n: 6 }, f);
  // Reading glasses, for the last chapter.
  const [t, a, r] = [0.2, 0.62, 0.066];
  eyes(b, k, t, a, r, { iris: '#e8a03a', lid: '#5e3f86', open: 0.6, mood: -0.3, under: 0.2, pupil: 0.44, look: [0, -0.18] }, { turn: 1.5, sink: 0.05 });
  const [p, n] = [k.at(t, a), k.out(t, a)];
  const face: Vec3 = [n[0] * 0.55, n[1] * 0.1, n[2] * 0.5 + 1.5];
  pair(b, () => {
    b.use('#f2c14e', wet);
    seat(b, [p[0] + 0.012, p[1] + 0.004, p[2] + 0.062], face, [0, 1, 0], () => ring(b, 0.064, 0.0065, 20));
    limb(b, [[p[0] + 0.074, p[1] + 0.012, p[2] + 0.048], [p[0] + 0.105, p[1] + 0.02, p[2] - 0.02], [p[0] + 0.105, p[1] - 0.01, p[2] - 0.09]], [0.0055, 0.005], '#f2c14e', { around: 5, n: 6 });
  });
  b.use('#f2c14e', wet);
  limb(b, [[-p[0] + 0.05, p[1] + 0.012, p[2] + 0.074], [0, p[1] + 0.034, p[2] + 0.095], [p[0] - 0.05, p[1] + 0.012, p[2] + 0.074]], [0.0055, 0.0055], '#f2c14e', { around: 5, n: 7 });
  // A proper lampshade, with its fringe and its little chain.
  const [y, z] = [0.43, 0.39];
  b.use('#ffffff', wet);
  limb(b, [[0, 0.24, 0.1], [0, 0.4, 0.12], [0, 0.49, 0.22], [0, 0.5, 0.33], [0, y, z]], [0.024, 0.016, 0.011, 0.008, 0.007], (q) => mix('#5e3f86', '#e6a6d0', q * q), { around: 7, n: 13 });
  b.move(0, y, z, () => {
    const around = 28;
    const hoop = (r: number, h: number, pleat = 0.035): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const g = (s / around) * Math.PI * 2; const q = r * (1 + (s % 2 ? pleat : -pleat)); return [Math.sin(g) * q, h, Math.cos(g) * q]; });
    const [cloth, trim] = ['#ffdf9a', '#e0486c'];
    b.use('#ffffff', still);
    b.skin([hoop(0.108, -0.122, 0), hoop(0.108, -0.106, 0), hoop(0.104, -0.106), hoop(0.05, 0.004), hoop(0.05, 0.004, 0), hoop(0.05, 0.014, 0), hoop(0, 0.02, 0)], (q, s) => (q < 2 || q > 3 ? trim : s % 2 ? lift(cloth, 0.35) : dim(cloth, 0.08)));
    for (let s = 0; s < 22; s++) { const g = (s / 22) * Math.PI * 2; b.move(Math.sin(g) * 0.106, -0.118, Math.cos(g) * 0.106, () => b.use(s % 2 ? trim : '#ffc85a', still).cylinder(0.0035, 0.0065, -0.022, 4)); }
    b.use('#ffffff', { ...still, glow: 2 }).skin([hoop(0.046, 0, 0), hoop(0.1, -0.104, 0), hoop(0.104, -0.12, 0)], (q) => ['#c88a2c', '#a8702a', '#7c4c22'][q]);
    b.use('#d8a03c', { ...still, glow: 2 }).move(0, -0.06, 0, () => b.ball(0.034, 0.042, 0.034, { detail: 2 }));
    b.use('#f2c14e', still);
    limb(b, [[0.03, -0.05, 0.03], [0.034, -0.13, 0.034], [0.034, -0.165, 0.034]], [0.003, 0.003], '#f2c14e', { around: 4, n: 4 });
    b.move(0.034, -0.172, 0.034, () => b.ball(0.009, 0.011, 0.009, { detail: 1 }));
  });
  return curl(b.build(0.35), 0.16);
};

// ------------------------------------------------------- in cold water

const hareng = fish(1021, {
  line: [[0.5, 0.0, -0.034, 0.03], [0.42, 0.048, -0.07, 0.05], [0.3, 0.086, -0.108, 0.068], [0.1, 0.1, -0.132, 0.074], [-0.1, 0.082, -0.108, 0.058], [-0.25, 0.042, -0.05, 0.03], [-0.35, 0.022, -0.024, 0.013]],
  snub: 0.08, paint: coat('#3f86b8', '#a8dcec', '#fbfaf4', 0.42, -0.3, 0.24), bend: -0.18,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.3, to: 0.94, size: 0.054, low: 2.1, rim: 0.2 });
  gills(b, k, 0.24, paint, { bulge: 0.045 });
  // Frost on his back, icicles underneath.
  b.use('#ffffff', still);
  for (const [t, a, rt, ra] of [[0.42, 0.12, 0.06, 0.04], [0.53, -0.3, 0.045, 0.03], [0.62, 0.2, 0.05, 0.03], [0.76, -0.1, 0.045, 0.024], [0.88, 0.1, 0.035, 0.018]] as const) blot(b, k, t, a, rt, ra, '#ffffff', { n: 12, rings: 2, lift: 0.014, wobble: 0.24, edge: '#d4f0fa' });
  b.use('#ffffff', wet);
  for (const [t, a, h] of [[0.42, 2.9, 0.06], [0.48, 3.3, 0.095], [0.54, 3.0, 0.05], [0.66, 3.2, 0.075], [0.72, 3.0, 0.045], [0.84, 3.14, 0.05]] as const) thorn(b, k, t, a, 0.011, h, '#8fd4ee', { sides: 6, tip: '#f4fdff' });
  const f = { color: '#79c0de', edge: '#f0fbff' };
  fin(b, [[0.03, 0.095], [-0.1, 0.078]], [[-0.02, 0.19], [-0.07, 0.16], [-0.14, 0.11]], 6, f);
  tail(b, -0.35, 0.023, [[-0.5, 0.17], [-0.45, 0.075], [-0.415, 0], [-0.45, -0.075], [-0.5, -0.17]], 9, f);
  arms(b, k, 0.31, 2.0, { root: 0.018, to: [[0.1, -0.02], [0.1, -0.06], [0.05, -0.05]], droop: 0.5, n: 4 }, f);
  arms(b, k, 0.55, 2.7, { root: 0.012, to: [[0.05, -0.02], [0.05, -0.04], [0.02, -0.03]], droop: 0.3, n: 3 }, f);
  // The game is afoot: a magnifying glass, a tweed cap with two peaks, and a pipe for bubbles.
  const [t, a] = [0.135, 1.2];
  eyes(b, k, t, a, 0.038, { iris: '#c88a3a', lid: '#6fb4d6', open: 0.55, mood: 0.2, pupil: 0.44 }, { each: (s) => (s < 0 ? { r: 0.05, open: 0.9, pupil: 0.36 } : {}) });
  const [p, n] = [k.at(t, -a, 0.034), k.out(t, -a)];
  b.use('#e8b440', wet);
  seat(b, p, [n[0], n[1] * 0.55, n[2] * 0.5 + 0.25], [0, 1, 0], () => {
    ring(b, 0.058, 0.0075, 20);
    limb(b, [[0, -0.062, -0.012], [0, -0.09, -0.02]], [0.007, 0.007], '#e8b440', { around: 6, n: 3 });
    limb(b, [[0, -0.088, -0.02], [0, -0.17, -0.044]], [0.01, 0.013], '#7a4a2c', { around: 7, n: 4 });
  });
  const tweed = (v: Vec3): string => { const [q, w] = [Math.round((Math.atan2(v[0], v[2]) / Math.PI) * 9), Math.round((Math.acos(v[1]) / Math.PI) * 10)]; return w % 3 === 0 ? (q % 3 ? '#8a5c38' : '#6a4028') : q % 3 ? '#d2a86c' : '#a8764a'; };
  onHead(b, k, 0.19, 0.16, () => {
    b.use('#ffffff', still);
    b.move(0, -0.006, 0, () => lump(b, [0.066, 0.062, 0.078], tweed, { rows: 10, around: 18 }));
    for (const s of [1, -1]) b.move(0, 0.0, s * 0.082, () => b.pitch(s * 0.32, () => lump(b, [0.045, 0.008, 0.045], '#7a5636', { rows: 5, around: 12 })));
    pair(b, () => b.move(0.058, 0.022, 0, () => b.roll(0.42, () => lump(b, [0.012, 0.042, 0.036], '#a07a4e', { rows: 6, around: 10 }))));
    b.move(0, 0.062, 0, () => { b.use('#e0486c', still).ball(0.01); pair(b, () => b.move(0.022, 0.003, 0, () => b.roll(0.25, () => b.ball(0.018, 0.007, 0.011, { detail: 1 })))); });
  });
  b.use('#ffffff', wet);
  limb(b, [[0.02, -0.026, 0.478], [0.045, -0.05, 0.5], [0.075, -0.085, 0.49]], [0.006, 0.007, 0.009], '#6a3a22', { around: 6, n: 7 });
  b.move(0.078, -0.09, 0.488, () => b.use('#a8623a', wet).lathe([[0, -0.012], [0.014, -0.008], [0.02, 0.008], [0.019, 0.026], [0.014, 0.026], [0.012, 0.018], [0, 0.017]], 12));
  b.use('#e8f8ff', wet);
  for (const [x, y, z, r] of [[0.08, -0.05, 0.488, 0.009], [0.09, -0.02, 0.482, 0.013], [0.082, 0.02, 0.488, 0.0075]] as const) b.move(x, y, z, () => b.ball(r));
  lips(b, k, { y: -0.018, from: 0.4, wide: 1.1, smile: 0.012, r: 0.007, color: '#8fcbe0' });
});

const saumon = fish(1022, {
  line: [[0.49, 0.014, -0.02, 0.024], [0.42, 0.056, -0.066, 0.052], [0.3, 0.108, -0.114, 0.076], [0.1, 0.132, -0.142, 0.088], [-0.1, 0.106, -0.114, 0.066], [-0.26, 0.05, -0.052, 0.034], [-0.35, 0.036, -0.036, 0.018]],
  snub: 0.08, paint: coat('#c23f3a', '#f4745c', '#ffe0c0', 0.46, -0.3, 0.26), bend: 0.24,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.32, to: 0.92, size: 0.066, low: 2.0, rim: 0.14 });
  gills(b, k, 0.245, paint, { bulge: 0.05 });
  for (const [t, a] of [[0.3, 0.55], [0.36, 0.3], [0.62, 0.35], [0.67, 0.75], [0.72, 0.4], [0.78, 0.7], [0.83, 0.35], [0.33, 0.9], [0.6, 0.95], [0.88, 0.65]] as const) for (const s of [1, -1]) blot(b, k, t, s * a, 0.011, 0.011, '#7c2436', { lift: 0.0078, n: 7 });
  const f = { color: '#e0564a', edge: '#ffd0a0' };
  fin(b, [[0.03, 0.128], [-0.11, 0.1]], [[-0.02, 0.24], [-0.08, 0.215], [-0.15, 0.14]], 7, f);
  fin(b, [[-0.24, 0.056], [-0.27, 0.047]], [[-0.29, 0.1], [-0.31, 0.085], [-0.3, 0.06]], 3, f);
  fin(b, [[-0.13, -0.1], [-0.24, -0.056]], [[-0.18, -0.18], [-0.24, -0.145], [-0.28, -0.075]], 5, f);
  tail(b, -0.35, 0.035, [[-0.5, 0.18], [-0.475, 0.09], [-0.455, 0], [-0.475, -0.09], [-0.5, -0.18]], 9, f);
  arms(b, k, 0.31, 2.0, { root: 0.022, to: [[0.12, -0.02], [0.12, -0.07], [0.06, -0.06]], droop: 0.5, n: 5 }, f);
  arms(b, k, 0.56, 2.65, { root: 0.016, to: [[0.07, -0.02], [0.07, -0.05], [0.03, -0.04]], droop: 0.3, n: 4 }, f);
  // The hooked jaw of those who swim up every river.
  b.use('#ffffff', wet);
  limb(b, [[0, -0.02, 0.43], [0, -0.018, 0.49], [0, 0.0, 0.515]], [0.026, 0.017, 0.007], (q) => mix('#f4886a', '#ffc49a', q), { around: 8, n: 6 });
  lips(b, k, { y: -0.004, from: 0.38, wide: 1.0, smile: -0.012, r: 0.009, color: '#f9a088' });
  // Roped up: there is a waterfall left, and it is Monday.
  b.use('#ffffff', still);
  for (const [t, tilt] of [[0.42, 0.016], [0.452, -0.012]] as const) belt(b, k, t, 0.026, 0.022, (u, a) => (Math.sin(a * 11 + u * 5) > 0 ? '#ffd35a' : '#e08a2c'), { around: 33, tilt, round: true });
  const side = k.at(0.45, -1.75, 0.024);
  b.use('#c8d2da', wet).move(...side, () => b.turn(0.1, () => { seat(b, [0, 0, 0], [1, 0, 0], [0, 1, 0], () => b.size(1, 1.35, 1, () => ring(b, 0.02, 0.0045, 14))); }));
  // His ice axe, along the flank.
  const [head, foot] = [k.at(0.5, -1.05, 0.03), k.at(0.82, -1.6, 0.03)];
  limb(b, [head, k.at(0.66, -1.3, 0.024), foot], [0.009, 0.009, 0.007], '#a8683a', { around: 6, n: 8 });
  b.use('#dfe7ee', wet);
  const pick: Vec3[] = [k.at(0.56, -0.62, 0.02), k.at(0.52, -0.8, 0.034), head, k.at(0.485, -1.4, 0.034), k.at(0.49, -1.62, 0.028)];
  limb(b, pick, [0.003, 0.01, 0.012, 0.012, 0.016], '#dfe7ee', { around: 6, n: 11, flat: 0.6 });
  // An alpine hat, its cord, its feather.
  onHead(b, k, 0.175, 0.2, () => {
    b.use('#3f8a52', still).move(0, -0.008, 0, () => {
      b.size(0.9, 1, 1.1, () => b.lathe([[0.04, -0.004], [0.088, 0.0], [0.092, 0.006], [0.086, 0.01], [0.06, 0.012], [0.057, 0.02], [0.05, 0.06], [0.038, 0.074], [0.02, 0.068], [0, 0.062]], 20));
      b.use('#f6d8a0', still).size(0.9, 1, 1.1, () => b.lathe([[0.058, 0.012], [0.063, 0.017], [0.0615, 0.026], [0.056, 0.029]], 20));
      b.use('#ffffff', still);
      const quill: Vec3[] = [[0.052, 0.02, -0.01], [0.062, 0.08, -0.03], [0.06, 0.15, -0.085]];
      limb(b, quill, [0.0025, 0.017, 0.013, 0.002], (q) => (q > 0.72 ? '#ffffff' : q > 0.62 ? '#3a5aa8' : '#e4402e'), { around: 6, n: 11, flat: 0.22, up: [1, 0.2, 0] });
    });
  });
  eyes(b, k, 0.13, 1.25, 0.04, { iris: '#4f8f5a', lid: '#e8604e', open: 0.7, mood: 0.3, pupil: 0.46, look: [0.4, 0.15] });
});

const narval = (): MeshData => {
  const b = new Builder(1023);
  const wash = coat('#7f9ed0', '#b9cdea', '#fdf9f4', 0.35, -0.3, 0.4);
  const k = trunk({ line: [[0.25, 0.05, -0.09, 0.07], [0.2, 0.115, -0.13, 0.115], [0.08, 0.148, -0.165, 0.148], [-0.08, 0.13, -0.145, 0.13], [-0.24, 0.06, -0.07, 0.066], [-0.36, 0.022, -0.026, 0.034], [-0.4, 0.012, -0.014, 0.034]], snub: 0.17 });
  b.use('#ffffff', wet);
  cover(b, k, wash, { rows: 18, around: 26 });
  for (const [t, a, r] of [[0.32, 0.35, 0.026], [0.4, 0.8, 0.02], [0.47, 0.2, 0.03], [0.5, 0.95, 0.016], [0.57, 0.55, 0.024], [0.65, 0.15, 0.018], [0.7, 0.8, 0.017], [0.77, 0.4, 0.014], [0.36, 1.2, 0.013], [0.6, 1.2, 0.012], [0.44, 1.35, 0.01]] as const) for (const s of [1, -1]) blot(b, k, t + s * 0.008, s * a, r, r * 0.8, '#6484be', { n: 11, wobble: 0.22, edge: '#7a98cc' });
  // A horn turned like a sugar stick, and the ring of a unicorn that has made it.
  const twist = (f: number, a: number): number => Math.cos(a * 2 - f * 46);
  limb(b, [[0, 0.03, 0.2], [0, 0.045, 0.36], [0, 0.065, 0.515]], [0.024, 0.017, 0.0025], (f, a) => (twist(f, a) > 0 ? mix('#fff0cc', '#ffffff', f) : mix('#e8a24c', '#f6cf86', f)), { around: 10, n: 36, swell: (f, a) => 0.13 * twist(f, a) });
  b.use('#f2c14e', wet).move(0, 0.032, 0.238, () => b.turn(-Math.PI / 2, () => ring(b, 0.03, 0.009, 16)));
  // Horizontal flukes: this one is no fish.
  const f = { color: '#8fabd8', edge: '#e2ecfa', thick: 0.026, notch: 0.02 };
  web(b, spread([[-0.03, -0.375], [0, -0.39], [0.03, -0.375]], 9).map(([x, z]): Vec3 => [x, 0, z]), spread([[-0.19, -0.475], [-0.1, -0.495], [0, -0.455], [0.1, -0.495], [0.19, -0.475]], 9).map(([x, z]): Vec3 => [x, 0.02 * Math.cos(x * 12), z]), f);
  arms(b, k, 0.38, 2.15, { root: 0.032, to: [[0.13, -0.01], [0.14, -0.05], [0.07, -0.07]], sweep: 0.9, droop: 0.4, twist: -1, n: 5 }, f);
  // The mane.
  const tones = ['#ff9ec4', '#ffc48a', '#ffe58a', '#a4e6b4', '#9ad4ff', '#c8a4f4'];
  b.use('#ffffff', still);
  for (let q = 0; q < 15; q++) {
    const s = [0, 1, -1][q % 3];
    const p = k.at(0.13 + q * 0.027, s * 0.16, -0.008);
    const l = 0.8 + 0.2 * Math.sin(q * 2.3);
    limb(b, [p, [p[0] + s * 0.012, p[1] + 0.055 * l, p[2] - 0.012], [p[0] + s * 0.034, p[1] + 0.066 * l, p[2] - 0.06 * l], [p[0] + s * 0.062, p[1] + 0.03, p[2] - 0.115 * l], [p[0] + s * 0.066, p[1] + 0.036, p[2] - 0.16 * l]], [0.014, 0.023, 0.023, 0.015, 0.001], (g) => mix(tones[q % 6], lift(tones[q % 6], 0.55), g), { around: 6, n: 8, flat: 0.8 });
  }
  for (const s of [1, -1]) {
    blot(b, k, 0.28, s * 1.75, 0.022, 0.016, '#ffb0c4', { n: 12, wobble: 0, edge: '#dcbfd8', rings: 2 });
    for (const [t, a, r] of [[0.62, 1.5, 0.026], [0.72, 1.25, 0.017]] as const) blot(b, k, t, s * a, r, r, '#ffe07a', { n: 10, wobble: 0, lift: 0.004 });
  }
  eyes(b, k, 0.2, 1.4, 0.046, { iris: '#8a62c8', lid: '#9ab4e0', open: 0.8, lash: 3, mood: -0.3, pupil: 0.5, look: [0.3, 0.2] });
  lips(b, k, { y: -0.055, from: 0.12, wide: 0.75, smile: 0.018, r: 0.008, color: '#a8bee4', thin: true });
  return curl(b.build(0.3), -0.2);
};

const omble = fish(1024, {
  line: [[0.5, 0.004, -0.03, 0.032], [0.42, 0.06, -0.074, 0.062], [0.3, 0.104, -0.12, 0.08], [0.1, 0.122, -0.14, 0.088], [-0.1, 0.096, -0.108, 0.064], [-0.26, 0.046, -0.05, 0.034], [-0.35, 0.034, -0.034, 0.018]],
  snub: 0.1, paint: coat('#1f6c72', '#3fa39a', '#ff9440', 0.4, -0.36, 0.22), bend: -0.2,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.42, to: 0.92, size: 0.052, low: 2.0, rim: 0.12 });
  for (const [t, a, r] of [[0.4, 0.75, 0.013], [0.46, 1.1, 0.011], [0.52, 0.6, 0.014], [0.57, 1.3, 0.012], [0.62, 0.9, 0.013], [0.68, 0.55, 0.01], [0.72, 1.15, 0.012], [0.79, 0.8, 0.01], [0.84, 1.2, 0.009], [0.9, 0.9, 0.008], [0.42, 1.5, 0.01]] as const) for (const s of [1, -1]) blot(b, k, t, s * a, r, r, '#ffe2b0', { lift: 0.0078, n: 9 });
  const f = { color: '#f07a2e', edge: '#fff8ea', rim: 0.18 };
  fin(b, [[0.03, 0.118], [-0.1, 0.092]], [[-0.02, 0.22], [-0.08, 0.2], [-0.14, 0.13]], 7, { ...f, color: '#2f8a88' });
  fin(b, [[-0.12, -0.1], [-0.23, -0.056]], [[-0.17, -0.18], [-0.23, -0.145], [-0.27, -0.075]], 5, f);
  tail(b, -0.35, 0.034, [[-0.5, 0.18], [-0.47, 0.09], [-0.445, 0], [-0.47, -0.09], [-0.5, -0.18]], 9, f);
  arms(b, k, 0.4, 2.35, { root: 0.022, to: [[0.12, -0.02], [0.12, -0.07], [0.06, -0.06]], droop: 0.6, n: 5 }, f);
  arms(b, k, 0.58, 2.7, { root: 0.016, to: [[0.07, -0.02], [0.07, -0.05], [0.03, -0.04]], droop: 0.3, n: 4 }, f);
  // A helmet with its visor up, a gorget, a plume: everything but the horse.
  const [steel, gold] = ['#b4c4d6', '#f2c14e'];
  b.use('#ffffff', wet);
  plate(b, k, [0.17, 0.32], [-2.0, 2.0], 0.018, (t, a) => mix(steel, '#e8f0f6', 0.5 + 0.5 * Math.cos(a * 3)), { n: 3, around: 20, rim: '#8fa2ba' });
  plate(b, k, [0.315, 0.385], [0, Math.PI * 2], 0.014, (t) => (t < 0.33 ? gold : steel), { n: 3, around: 26, rim: gold });
  ribbon(b, k, [[0.18, 0], [0.24, 0], [0.31, 0]], 0.02, gold, { lift: 0.028, taper: false, n: 6 });
  const hinge = k.at(0.2, 1.62, 0.02);
  b.move(0, hinge[1], hinge[2], () => b.pitch(-0.95, () => b.move(0, -hinge[1], -hinge[2], () => {
    plate(b, k, [0.03, 0.2], [-1.62, 1.62], 0.026, (t, a) => mix(steel, '#e8f0f6', 0.5 + 0.5 * Math.cos(a * 4)), { n: 5, around: 16, back: '#5a6c86', rim: gold });
    for (const s of [1, -1]) for (let q = 0; q < 3; q++) ribbon(b, k, [[0.085 + q * 0.026, s * 0.35], [0.085 + q * 0.026, s * 0.75], [0.09 + q * 0.026, s * 1.15]], 0.009, '#2c3650', { lift: 0.029, n: 7 });
  })));
  pair(b, () => { seat(b, [hinge[0] + 0.008, hinge[1], hinge[2]], [1, 0, 0], [0, 1, 0], () => b.roll(-Math.PI / 2, () => b.use(gold, wet).lathe([[0.017, 0], [0.017, 0.006], [0.01, 0.012], [0, 0.013]], 12))); });
  b.use('#ffffff', still);
  const top = k.at(0.3, 0, 0.02);
  for (let q = 0; q < 5; q++) limb(b, [top, [(q - 2) * 0.012, top[1] + 0.07 + 0.012 * (2 - Math.abs(q - 2)), top[2] - 0.03], [(q - 2) * 0.024, top[1] + 0.062, top[2] - 0.11], [(q - 2) * 0.03, top[1] - 0.012, top[2] - 0.17 - 0.012 * (q % 2)]], [0.007, 0.021, 0.02, 0.003], (g) => mix('#b81e3e', '#ff6a5a', g), { around: 6, n: 9 });
  // His arms: a fish, naturally, on a party shield.
  b.use('#ffffff', still);
  for (const s of [1, -1]) {
    const shield = (g: number, d: number, grow: number): Vec3 => { const [w, h] = [0.056 * grow, 0.066 * grow]; const e = d < 0.35 ? 1 : Math.sqrt(Math.max(0, 1 - ((d - 0.35) / 0.65) ** 1.7)); return k.at(0.5 + ((g * e * w) / k.long) * s, s * (1.32 + ((d - 0.45) * h * 2) / 0.12), 0.022 - 0.012 * (g * e) ** 2 + (grow < 1 ? 0.004 : 0)); };
    const put = (grow: number, tone: (g: number, d: number) => string): void => { const line = [0, 0.18, 0.36, 0.55, 0.74, 0.9, 1].map((d) => [-1, -0.5, -0.001, 0.001, 0.5, 1].map((g) => shield(g, d, grow))); b.skin(line.reverse(), (r, c) => tone([-1, -0.5, -0.01, 0.01, 0.5, 1][c], 1 - r / 6)); };
    put(1, () => gold);
    put(0.84, (g) => (g < 0 ? '#c8324a' : '#fff6e2'));
  }
  eyes(b, k, 0.125, 1.28, 0.042, { iris: '#c8782c', lid: '#2f8a88', open: 0.66, mood: 0.25, pupil: 0.46 });
  lips(b, k, { y: -0.03, from: 0.38, wide: 0.95, smile: 0.006, r: 0.01, color: '#ffb070' });
});

// ------------------------------------------------------------- the lake

const carpe = (): MeshData => {
  const b = new Builder(1041);
  const paint = coat('#c4341c', '#f2602c', '#ffcf8a', 0.5, -0.42, 0.26);
  const k = trunk({ line: [[0.42, -0.005, -0.085, 0.05], [0.38, 0.06, -0.125, 0.082], [0.27, 0.155, -0.175, 0.12], [0.08, 0.215, -0.205, 0.138], [-0.12, 0.155, -0.15, 0.1], [-0.26, 0.08, -0.08, 0.052], [-0.33, 0.062, -0.062, 0.026]], snub: 0 });
  b.use('#ffffff', wet);
  cover(b, k, paint, { rows: 18, around: 24, open: true });
  b.use('#ffffff', still);
  gullet(b, k, 0.13, '#f0808a', '#5a1a34', 24);
  // It has forgotten to close its mouth.
  const round = Array.from({ length: 13 }, (_, j) => k.at(0, (j / 12) * Math.PI * 2)).map((p): Vec3 => [p[0], p[1], p[2] + 0.008 - p[1] * 0.12]);
  b.use('#ffffff', wet);
  limb(b, round, [0.021, 0.021], (_, a) => (Math.sin(a) > 0 ? '#ffb48a' : '#f28a6a'), { around: 7, n: 19, up: [0, 0, 1] });
  scales(b, k, paint, { from: 0.31, to: 0.93, size: 0.082, low: 2.15, rim: 0.22 });
  gills(b, k, 0.265, paint, { bulge: 0.05 });
  const f = { color: '#ffd88a', edge: '#fff6da', ray: '#eaa84a', root: '#f0823c' };
  fin(b, [[0.15, 0.2], [-0.15, 0.13]], [[0.12, 0.34], [0.05, 0.3], [-0.03, 0.29], [-0.12, 0.27], [-0.21, 0.2]], 11, { ...f, notch: 0.12, wave: 0.008 });
  fin(b, [[-0.1, -0.15], [-0.22, -0.09]], [[-0.15, -0.26], [-0.21, -0.23], [-0.26, -0.13]], 5, f);
  tail(b, -0.33, 0.055, [[-0.5, 0.23], [-0.475, 0.11], [-0.42, 0], [-0.475, -0.11], [-0.5, -0.23]], 10, { ...f, wave: 0.01 });
  // Fins held out, as when one falls down the stairs.
  arms(b, k, 0.35, 1.85, { root: 0.035, to: [[0.13, 0.07], [0.19, 0.03], [0.19, -0.04], [0.12, -0.08]], sweep: 0.8, droop: -0.1, n: 6 }, f);
  arms(b, k, 0.5, 2.6, { root: 0.022, to: [[0.09, 0.01], [0.11, -0.04], [0.05, -0.06]], droop: 0.2, n: 4 }, f);
  pair(b, (s) => limb(b, [[0.05, -0.035, 0.4], [0.105, -0.075, 0.42], [0.125, -0.16, 0.4], [0.15, -0.215 - s * 0.012, 0.44]], [0.012, 0.01, 0.007, 0.002], (q) => mix('#ffb45a', '#fff0c0', q), { around: 6, n: 10 }));
  // One eye on each side of the question.
  eyes(b, k, 0.13, 1.1, 0.07, { white: '#fffdf4', iris: '#c8a03a', lid: '#e04a24', open: 0.98, pupil: 0.3, size: 0.52 }, { sink: 0.15, turn: 0.4, each: (s) => ({ look: s > 0 ? [0.1, 0.42] : [0.55, -0.32] }) });
  return curl(b.build(0.35), 0.26);
};

const brochet = fish(1042, {
  line: [[0.5, 0.0, -0.022, 0.034], [0.44, 0.012, -0.034, 0.046], [0.35, 0.03, -0.05, 0.048], [0.27, 0.062, -0.074, 0.06], [0.08, 0.088, -0.1, 0.074], [-0.14, 0.08, -0.09, 0.066], [-0.29, 0.044, -0.05, 0.036], [-0.38, 0.03, -0.03, 0.017]],
  snub: 0.05, paint: coat('#47682a', '#86a83c', '#f8efc4', 0.42, -0.42, 0.26), bend: 0.2, rows: 20,
}, (b, k, paint) => {
  // Light bars on a dark flank: he thinks he is a clump of reeds.
  for (const s of [1, -1]) for (let q = 0; q < 11; q++) for (let r = 0; r < 3; r++) blot(b, k, 0.33 + q * 0.055 + (r % 2) * 0.026, s * (0.62 + r * 0.42), 0.021 - r * 0.002, 0.011, '#e8e48a', { n: 8, wobble: 0.2, lift: 0.003 });
  gills(b, k, 0.265, paint, { from: 0.7, bulge: 0.045 });
  const f = { color: '#b8783a', edge: '#e4b05a', ray: '#7a4a22' };
  fin(b, [[-0.16, 0.075], [-0.3, 0.042]], [[-0.2, 0.19], [-0.27, 0.185], [-0.33, 0.12], [-0.33, 0.06]], 7, f);
  fin(b, [[-0.17, -0.085], [-0.3, -0.045]], [[-0.21, -0.18], [-0.27, -0.175], [-0.33, -0.12], [-0.33, -0.06]], 7, f);
  tail(b, -0.38, 0.028, [[-0.5, 0.16], [-0.47, 0.08], [-0.435, 0], [-0.47, -0.08], [-0.5, -0.16]], 9, f);
  arms(b, k, 0.33, 2.25, { root: 0.02, to: [[0.1, -0.01], [0.11, -0.05], [0.05, -0.05]], droop: 0.5, n: 5 }, f);
  arms(b, k, 0.6, 2.7, { root: 0.016, to: [[0.08, -0.01], [0.08, -0.05], [0.04, -0.04]], droop: 0.3, n: 4 }, f);
  // A long duck's bill, with a saw in it.
  const gape = (d: number): Point[] => [[0.235, 1.4 + d * 0.3], [0.17, 1.62 + d], [0.1, 1.68 + d], [0.035, 1.62 + d]];
  for (const s of [1, -1]) {
    const line = (d: number): Point[] => gape(d).map(([t, a]) => [t, s * a]);
    b.use('#ffffff', still);
    ribbon(b, k, line(0), 0.017, '#5a1a30', { lift: 0.003, n: 12 });
    grin(b, k, line(-0.13), 11, 0.013, [0, -1, 0], { jut: 0.5 });
    grin(b, k, line(0.14), 11, 0.014, [0, 1, 0], { jut: 0.5 });
    b.use('#ffffff', wet);
    ribbon(b, k, line(-0.24), 0.013, '#a8c454', { lift: 0.008, n: 12 });
    ribbon(b, k, line(0.28), 0.014, '#dfe08a', { lift: 0.008, n: 12 });
  }
  limb(b, [[-0.034, -0.016, 0.478], [-0.02, -0.014, 0.499], [0, -0.013, 0.506], [0.02, -0.014, 0.499], [0.034, -0.016, 0.478]], [0.0045, 0.0045], '#5a1a30', { around: 5, n: 8 });
  // Three hooks he never gave back, and the watch.
  const hook = (p: Vec3, turn: number): void => { b.move(...p, () => b.turn(turn, () => { limb(b, [[0, 0.012, 0], [0.006, -0.02, 0], [0.018, -0.034, 0], [0.03, -0.02, 0], [0.026, -0.008, 0]], [0.0035, 0.0035, 0.001], '#dfe6ee', { around: 5, n: 9 }); limb(b, [[0, 0.012, 0], [-0.01, 0.03, 0.004], [-0.004, 0.05, 0.02], [-0.02, 0.07, 0.024]], [0.0016, 0.0012], '#fff6e2', { around: 4, n: 6 }); })); };
  b.use('#ffffff', wet);
  hook(k.at(0.055, -1.3, 0.004), -1.2);
  hook(k.at(0.12, -1.25, 0.004), -1.5);
  hook(k.at(0.09, 1.25, 0.004), 1.4);
  const from = k.at(0.075, -1.85, 0.004);
  for (let q = 0; q < 7; q++) b.move(from[0] - 0.004 - q * 0.002, from[1] - 0.004 - q * 0.0125, from[2] - q * 0.001, () => b.turn(q % 2 ? Math.PI / 2 : 0, () => b.use('#f2c14e', wet).size(0.55, 1, 1, () => ring(b, 0.0065, 0.002, 7))));
  b.move(from[0] - 0.02, from[1] - 0.128, from[2] - 0.008, () => b.turn(-1.45, () => {
    b.use('#f2c14e', wet).move(0, 0.036, 0, () => b.ball(0.008, 0.01, 0.008, { detail: 1 }));
    b.pitch(Math.PI / 2, () => {
      b.lathe([[0, -0.012], [0.03, -0.01], [0.037, -0.004], [0.038, 0.004], [0.034, 0.01], [0.03, 0.0095]], 18);
      b.use('#fffaf0', still).lathe([[0.031, 0.008], [0, 0.008]], 18);
    });
    b.use(INK, still);
    for (const [x, y, l, a] of [[0, 0.0, 0.02, 0.5], [0, 0.0, 0.014, -1.1]] as const) b.move(x, y, 0.0095, () => b.roll(a, () => b.move(0, l / 2, 0, () => b.box(0.004, l, 0.002, { bevel: 0, middle: true }))));
    for (let q = 0; q < 4; q++) b.move(Math.sin(q * Math.PI / 2) * 0.025, Math.cos(q * Math.PI / 2) * 0.025, 0.0095, () => b.box(0.004, 0.004, 0.002, { bevel: 0, middle: true }));
  }));
  eyes(b, k, 0.215, 0.92, 0.032, { iris: '#f2b82c', lid: '#5a7c30', open: 0.5, mood: 0.6, under: 0.2, pupil: 0.4, look: [0.55, 0] }, { sink: 0.2 });
});

const glouton = fish(1044, {
  line: [[0.46, 0.02, -0.075, 0.15], [0.42, 0.075, -0.125, 0.195], [0.31, 0.135, -0.17, 0.222], [0.14, 0.15, -0.185, 0.175], [-0.08, 0.1, -0.12, 0.1], [-0.28, 0.056, -0.066, 0.046], [-0.41, 0.036, -0.044, 0.018]],
  snub: 0.12, square: 2.3, paint: coat('#2c4038', '#527060', '#efdcae', 0.3, -0.42, 0.34), bend: 0.3, rows: 20, around: 26,
}, (b, k) => {
  // Marbled like the bottom of the lake.
  for (const [t, a, r] of [[0.3, 0.4, 0.05], [0.36, 1.0, 0.045], [0.46, 0.35, 0.055], [0.5, 1.15, 0.04], [0.58, 0.6, 0.045], [0.66, 1.2, 0.03], [0.7, 0.4, 0.034], [0.78, 0.9, 0.028], [0.86, 0.5, 0.022], [0.2, 0.25, 0.03], [0.43, 0.75, 0.026], [0.9, 1.3, 0.018]] as const) for (const s of [1, -1]) blot(b, k, t + s * 0.014, s * a, r, r * 0.62, '#7c9a72', { n: 11, wobble: 0.38, rings: 2, lift: 0.003, edge: '#5c7a66', lean: a * s });
  const f = { color: '#4c6a5c', edge: '#9ab48a', ray: '#2c4038', notch: 0.08 };
  fin(b, [[0.09, 0.145], [0.0, 0.125]], [[0.05, 0.27], [0.01, 0.25], [-0.03, 0.17]], 5, f);
  // One fin that runs all the way under him.
  fin(b, [[-0.02, -0.13], [-0.38, -0.05]], [[-0.05, -0.2], [-0.15, -0.21], [-0.28, -0.17], [-0.42, -0.1]], 15, { ...f, wave: 0.008 });
  tail(b, -0.41, 0.036, [[-0.46, 0.12], [-0.51, 0.08], [-0.52, 0], [-0.51, -0.08], [-0.46, -0.11]], 8, f);
  arms(b, k, 0.34, 1.9, { root: 0.045, to: [[0.15, 0.03], [0.2, -0.03], [0.17, -0.09], [0.09, -0.1]], sweep: 0.9, droop: 0.3, n: 6 }, { ...f, thick: 0.024 });
  arms(b, k, 0.55, 2.5, { root: 0.025, to: [[0.08, 0], [0.09, -0.05], [0.04, -0.06]], droop: 0.3, n: 4 }, f);
  // A mouth that goes all the way round, and one gold tooth.
  lips(b, k, { y: -0.018, from: 0.24, wide: 1.28, smile: 0.02, r: 0.023, color: '#8a9c74', under: '#d8bc8c' });
  const bite = (w: number, up: number): Vec3 => k.probe([0, -0.018 + 0.02 * (w / 1.28) ** 2, 0.24], [Math.sin(w), 0, Math.cos(w)]).p.map((v, i) => v + [Math.sin(w) * 0.02, up, Math.cos(w) * 0.024][i]) as unknown as Vec3;
  for (const [w, h] of [[-0.95, 0.034], [-0.42, 0.045], [0.2, 0.034], [0.75, 0.042]] as const) fang(b, bite(w, -0.004), bite(w, h * 1.35), 0.0155, w === -0.42 ? '#ffc92e' : '#fff4d6');
  // Whiskers like fishing rods.
  pair(b, (s) => {
    const p = k.at(0.075, 1.15);
    limb(b, [p, [p[0] + 0.08, p[1] + 0.055, p[2] + 0.035], [p[0] + 0.15, p[1] + 0.01, p[2] - 0.05], [p[0] + 0.17, p[1] - 0.09, p[2] - 0.17], [p[0] + 0.21, p[1] - 0.1 + s * 0.02, p[2] - 0.29]], [0.017, 0.013, 0.01, 0.007, 0.002], (q) => mix('#4c6a5c', '#c8c89a', q), { around: 7, n: 14 });
    for (const [x, l] of [[0.035, 0.13], [0.09, 0.17]] as const) { const q = k.probe([x, 0, 0.36], [0, -1, 0]).p; limb(b, [q, [q[0] + 0.015, q[1] - l * 0.5, q[2] + 0.02], [q[0] + 0.04, q[1] - l, q[2] - 0.02]], [0.01, 0.007, 0.002], (g) => mix('#d8bc8c', '#fff0c8', g), { around: 6, n: 7 }); }
  });
  // Forty years of Firmin: a scar, three hooks, the red and white float, a lure.
  b.use('#ffffff', still);
  ribbon(b, k, [[0.36, -0.55], [0.44, -0.95], [0.5, -1.5]], 0.014, '#e8b8a0', { lift: 0.007, n: 14 });
  for (let q = 0; q < 5; q++) { const [t, a] = [0.375 + q * 0.027, -0.62 - q * 0.19]; ribbon(b, k, [[t - 0.018, a - 0.07], [t + 0.018, a + 0.07]], 0.008, '#e8b8a0', { lift: 0.0085, n: 5 }); }
  b.use('#ffffff', wet);
  const hook = (p: Vec3, turn: number, more?: () => void): void => { b.move(...p, () => b.turn(turn, () => { limb(b, [[0, 0.016, 0], [0.006, -0.03, 0], [0.024, -0.05, 0], [0.042, -0.03, 0], [0.036, -0.012, 0]], [0.005, 0.005, 0.0015], '#b8c4cc', { around: 5, n: 9 }); more?.(); })); };
  hook(bite(-1.12, 0.016), -1.1);
  hook(bite(0.98, 0.016), 1.2);
  hook(bite(-0.72, 0.02), -0.8, () => {
    limb(b, [[0, 0.016, 0], [-0.03, 0.05, 0.02], [-0.05, 0.02, 0.04], [-0.052, -0.07, 0.04]], [0.002, 0.002], '#fff6e2', { around: 4, n: 8 });
    b.move(-0.052, -0.09, 0.04, () => { b.use('#ffffff', wet); lump(b, [0.024, 0.029, 0.024], (v) => (v[1] > 0.12 ? '#e4342e' : '#fffaf0'), { rows: 9, around: 10 }); limb(b, [[0, 0.02, 0], [0, 0.046, 0]], [0.0035, 0.0035], INK, { around: 5, n: 3 }); });
  });
  const lure = k.at(0.25, -0.75, 0.006);
  seat(b, lure, k.out(0.25, -0.75), [0, 1, 0], () => { b.use('#ffffff', wet).pitch(0.5, () => { lump(b, [0.013, 0.018, 0.04], (v) => (v[2] > 0.2 ? '#e4342e' : '#ffd84a'), { rows: 6, around: 10 }); }); });
  // Weed on his back.
  b.use('#7cae4a', still);
  for (const [t, a, h] of [[0.3, 0.1, 0.05], [0.33, -0.14, 0.07], [0.36, 0.12, 0.045], [0.52, -0.1, 0.05], [0.55, 0.08, 0.06]] as const) { const p = k.at(t, a, -0.004); limb(b, [p, [p[0] + a * 0.1, p[1] + h * 0.6, p[2] - 0.015], [p[0] + a * 0.3, p[1] + h, p[2] - 0.05]], [0.008, 0.011, 0.001], (q) => mix('#4c7a34', '#a4cc5c', q), { around: 5, n: 5, flat: 0.35 }); }
  eyes(b, k, 0.16, 0.92, 0.036, { iris: '#ffd23a', lid: '#3a5246', open: 0.52, mood: 0.45, under: 0.25, pupil: 0.36, look: [0.6, -0.05] }, { sink: 0.1 });
});

const dragon = (): MeshData => {
  const b = new Builder(1045);
  const [red, deep, gold, cream] = ['#e8362a', '#a81a30', '#ffc02e', '#ffe9b0'];
  // From the neck to the tail.
  const k = worm([[0, 0.135, 0.235], [0, 0.03, 0.165], [-0.045, -0.09, 0.1], [-0.05, -0.13, -0.01], [0, -0.05, -0.12], [0.05, 0.1, -0.2], [0.03, 0.15, -0.31], [0, 0.07, -0.41]], [0.058, 0.066, 0.086, 0.092, 0.08, 0.062, 0.042, 0.02]);
  const paint = coat(deep, red, '#ff7a3a', 0.6, -0.5, 0.3);
  b.use('#ffffff', wet);
  k.skin(b, paint, 26, 10);
  scales(b, k, paint, { from: 0.03, to: 0.97, size: 0.076, high: 0.45, low: 2.0, rim: 0.2, lift: 0.0085 });
  // Belly plates, each one tucked under the next.
  const plates = 15;
  b.use('#ffffff', still);
  b.skin(Array.from({ length: plates * 2 }, (_, r) => { const t = 0.015 + (Math.floor((r + 1) / 2) / plates) * 0.96; return [2.2, 2.45, 2.8, Math.PI, 3.48, 3.83, 4.08].map((a, s) => k.at(t, a, s === 0 || s === 6 ? 0.002 : r % 2 ? 0.015 : 0.005)); }), (r) => (r % 2 ? cream : '#e8a84a'));
  // Flames down the spine.
  const rays = 13;
  b.use('#ffffff', still);
  web(b, Array.from({ length: rays }, (_, q) => k.at(0.03 + (q / (rays - 1)) * 0.95, 0, -0.006)), Array.from({ length: rays }, (_, q) => { const t = 0.03 + (q / (rays - 1)) * 0.95; return k.at(clamp(t + 0.03, 0, 1), 0, 0.062 * (1 - 0.35 * t)); }), { color: '#ff9a2a', edge: '#ffe27a', ray: '#e8622a', thick: 0.016, notch: 0.42, rim: 0.3 });
  // The tail of the carp it used to be, only grander.
  const end = k.at(1, 0);
  web(b, spread([[0.028, -0.395], [0, -0.425], [-0.028, -0.395]], 9).map(([y, z]): Vec3 => [end[0], end[1] - 0.02 + y, z]), spread([[0.17, -0.44], [0.12, -0.5], [0.04, -0.485], [-0.05, -0.5], [-0.12, -0.42]], 9).map(([y, z]): Vec3 => [end[0], end[1] - 0.01 + y, z]), { color: '#ff9a2a', edge: '#ffe99a', ray: '#e8622a', wave: 0.014, notch: 0.12 });
  // Four paws, and claws to sign treaties with.
  const paw = (hip: Vec3, knee: Vec3, foot: Vec3, r: number, s: number, hold = false): void => {
    b.use('#ffffff', wet);
    limb(b, [hip, knee, foot], [r, r * 0.8, r * 0.52], (q) => mix(red, deep, q * 0.6), { around: 7, n: 6, swell: (q, a) => 0.35 * Math.exp(-(((q - 0.25) / 0.2) ** 2)) * (0.6 + 0.4 * Math.sin(a)) });
    limb(b, [knee, [knee[0] + s * 0.02, knee[1] + 0.03, knee[2] - 0.045], [knee[0] + s * 0.03, knee[1] + 0.02, knee[2] - 0.085]], [r * 0.55, r * 0.5, 0.002], (q) => mix('#ff9a2a', '#ffe27a', q), { around: 5, n: 5 });
    for (const [x, z] of [[-0.6, 0.8], [0, 1], [0.6, 0.8], [0, -0.8]] as const) {
      const [dx, dz] = [x * 0.045, z * 0.045];
      const up = hold ? 0.03 : 0;
      limb(b, [foot, [foot[0] + dx, foot[1] - 0.002 + up * 0.4, foot[2] + dz], [foot[0] + dx * 1.5, foot[1] - 0.026 + up * 1.2, foot[2] + dz * 1.5]], [r * 0.42, r * 0.36, 0.002], (q) => (q > 0.6 ? '#fff6dc' : mix(deep, red, q)), { around: 4, n: 4 });
    }
  };
  paw([-0.07, -0.1, 0.06], [-0.16, -0.15, 0.09], [-0.15, -0.23, 0.15], 0.034, -1);
  paw([0.03, -0.09, 0.09], [0.13, -0.1, 0.14], [0.13, -0.03, 0.245], 0.034, 1, true);
  paw([-0.04, -0.02, -0.14], [-0.13, -0.06, -0.17], [-0.125, -0.16, -0.12], 0.032, -1);
  paw([0.07, -0.02, -0.15], [0.16, -0.05, -0.18], [0.16, -0.15, -0.14], 0.032, 1);
  // The pearl. Nobody asks where it comes from.
  b.use('#ffffff', wet).move(0.13, 0.03, 0.262, () => lump(b, [0.04, 0.04, 0.04], (v) => mix('#8fd8e8', '#ffffff', clamp(0.5 + v[1] * 0.6 - v[0] * 0.2, 0, 1)), { rows: 9, around: 14 }));
  // The head: a camel's, says the book, with the jaws of a crocodile.
  b.move(0, 0.165, 0.25, () => b.pitch(-0.08, () => {
    const skull = trunk({ line: [[0.25, 0.028, -0.012, 0.042], [0.2, 0.046, -0.016, 0.054], [0.13, 0.04, -0.018, 0.048], [0.07, 0.075, -0.024, 0.068], [0.0, 0.085, -0.045, 0.075], [-0.07, 0.05, -0.05, 0.055]], snub: 0.12, square: 2.3 });
    const tan = coat(deep, red, '#ff9a5a', 0.5, -0.6, 0.3);
    b.use('#ffffff', wet);
    cover(b, skull, tan, { rows: 9, around: 18 });
    b.move(0, -0.018, 0.03, () => b.pitch(0.42, () => {
      const jaw = trunk({ line: [[0.19, 0.004, -0.024, 0.036], [0.13, 0.006, -0.03, 0.042], [0.05, 0.01, -0.036, 0.05], [-0.04, 0.012, -0.036, 0.05]], snub: 0.1, square: 2.6 });
      cover(b, jaw, (t, a) => (Math.cos(a) > 0.35 ? '#8a1a3a' : mix(red, '#ffb46a', smoothstep(0.1, -0.8, Math.cos(a)))), { rows: 6, around: 14 });
      b.use('#ffffff', still);
      limb(b, [[0, 0.008, -0.01], [0, 0.028, 0.07], [0, 0.016, 0.14], [0.008, 0.044, 0.2]], [0.018, 0.02, 0.016, 0.004], '#ff7a92', { around: 7, n: 9, flat: 0.45 });
      pair(b, () => { for (const [x, z, h] of [[0.027, 0.166, 0.042], [0.036, 0.13, 0.022], [0.037, 0.1, 0.024], [0.04, 0.07, 0.02]] as const) fang(b, [x, 0.002, z], [x * 1.05, h, z + 0.004], 0.0068, '#fffaea', [0, 0, 0], 4); });
      b.use('#ffffff', still);
      for (let q = 0; q < 5; q++) { const x = (q - 2) * 0.016; limb(b, [[x, -0.024, 0.13 - Math.abs(x)], [x * 1.4, -0.06, 0.12], [x * 1.8, -0.1 + Math.abs(x), 0.075]], [0.011, 0.012, 0.001], (g) => mix('#ff9a2a', '#fff0a0', g), { around: 5, n: 5 }); }
    }));
    pair(b, () => {
      for (const [x, z, h] of [[0.03, 0.225, 0.05], [0.042, 0.19, 0.026], [0.043, 0.16, 0.024], [0.042, 0.13, 0.022]] as const) fang(b, [x, -0.008, z], [x * 1.05, -0.012 - h, z + 0.003], 0.0072, '#fffaea', [0, 0, 0], 4);
      b.use('#ffffff', wet);
      b.move(0.026, 0.038, 0.222, () => lump(b, [0.017, 0.015, 0.019], (v) => (v[2] > 0.5 && v[1] > -0.4 ? '#4a1024' : red), { rows: 7, around: 9 }));
      // Whiskers, brows, ears, antlers.
      limb(b, [[0.036, 0.024, 0.225], [0.1, 0.05, 0.245], [0.15, 0.0, 0.2], [0.17, -0.06, 0.1], [0.22, -0.055, 0.0]], [0.0095, 0.008, 0.006, 0.0045, 0.001], (q) => mix(gold, '#fff6c8', q), { around: 5, n: 11 });
      for (let q = 0; q < 3; q++) limb(b, [[0.034 + q * 0.014, 0.066 - q * 0.003, 0.085 - q * 0.02], [0.06 + q * 0.016, 0.105 - q * 0.008, 0.07 - q * 0.03], [0.07 + q * 0.024, 0.112 - q * 0.012, 0.02 - q * 0.035]], [0.009, 0.012, 0.001], (g) => mix('#ff9a2a', '#fff0a0', g), { around: 5, n: 5 });
      limb(b, [[0.068, 0.03, -0.01], [0.115, 0.05, -0.03], [0.15, 0.04, -0.07]], [0.012, 0.022, 0.002], (q, a) => (Math.sin(a) > 0.3 ? '#ffa07a' : red), { around: 6, n: 6, flat: 0.45 });
      limb(b, [[0.03, 0.07, -0.01], [0.055, 0.14, -0.05], [0.07, 0.2, -0.11], [0.06, 0.24, -0.19]], [0.014, 0.012, 0.0095, 0.002], (q) => mix('#d8a45a', '#fff2cc', q), { around: 6, n: 10 });
      limb(b, [[0.06, 0.155, -0.062], [0.088, 0.195, -0.035], [0.092, 0.225, -0.02]], [0.009, 0.007, 0.0015], (q) => mix('#e0b46a', '#fff2cc', q), { around: 5, n: 5 });
      limb(b, [[0.068, 0.205, -0.12], [0.1, 0.235, -0.13], [0.11, 0.265, -0.125]], [0.008, 0.006, 0.0015], (q) => mix('#e8c07a', '#fff2cc', q), { around: 5, n: 5 });
    });
    // The mane, blowing backwards even indoors.
    b.use('#ffffff', still);
    for (let q = 0; q < 13; q++) {
      const a = ((q - 6) / 6) * 2.3;
      const p = skull.at(0.84 - (q % 2) * 0.08, a, -0.006);
      const [x, y] = [Math.sin(a), Math.cos(a)];
      const l = 1 + 0.25 * (q % 2);
      limb(b, [p, [p[0] + x * 0.045, p[1] + y * 0.045, p[2] - 0.045], [p[0] + x * 0.06, p[1] + y * 0.045 + 0.01, p[2] - 0.1 * l], [p[0] + x * 0.095, p[1] + y * 0.06 + 0.02, p[2] - 0.155 * l]], [0.02, 0.022, 0.014, 0.001], (g) => mix(q % 2 ? '#ff7a24' : '#ffa62e', '#fff0a0', g), { around: 5, n: 6 });
    }
    eyes(b, skull, 0.53, 0.98, 0.027, { white: '#fff3b8', iris: '#38b06a', lid: deep, open: 0.6, mood: 0.55, pupil: 0.62, slit: 0.4, look: [0.5, 0] }, { sink: 0.1, turn: 0.6 });
  }));
  return b.build(0.35);
};

// ------------------------------------------------- the fountain, the cave

const bulle = (): MeshData => {
  const b = new Builder(1051);
  const paint = coat('#f0561c', '#ff9430', '#ffe2a0', 0.5, -0.42, 0.3);
  const k = trunk({ line: [[0.44, 0.0, -0.085, 0.07], [0.39, 0.085, -0.15, 0.13], [0.26, 0.165, -0.22, 0.182], [0.09, 0.2, -0.25, 0.195], [-0.05, 0.14, -0.18, 0.135], [-0.15, 0.068, -0.075, 0.062], [-0.2, 0.05, -0.05, 0.03]], snub: 0.14 });
  b.use('#ffffff', wet);
  cover(b, k, paint, { rows: 16, around: 24 });
  scales(b, k, paint, { from: 0.42, to: 0.94, size: 0.076, low: 2.0, rim: 0.16 });
  gills(b, k, 0.34, paint, { bulge: 0.06 });
  const f = { color: '#ffa648', edge: '#fff2cc', ray: '#f0782a', root: '#f46a20' };
  fin(b, [[0.12, 0.19], [-0.1, 0.1]], [[0.07, 0.34], [-0.03, 0.35], [-0.14, 0.27], [-0.18, 0.16]], 8, { ...f, notch: 0.08, wave: 0.01 });
  // Four veils for a tail: he has them ironed.
  pair(b, (s) => {
    for (const [up, w] of [[1, 0.012], [-1, 0.03]] as const) web(b, through([[0.018, up * 0.048, -0.175], [0.018, 0, -0.2]], 7), through([[0.06, up * 0.23, -0.34], [0.1 + w, up * 0.235, -0.45], [0.13 + w, up * 0.13, -0.51], [0.1 + w, up * 0.03, -0.43]], 7), { ...f, thick: 0.02, wave: 0.016, bow: [0.03, up * 0.02, 0], notch: 0.05 });
    fin(b, [[0.0, -0.21], [-0.1, -0.13]], [[-0.07, -0.33], [-0.15, -0.31], [-0.17, -0.2]], 5, f, 0.03 + s * 0.002);
  });
  arms(b, k, 0.42, 1.8, { root: 0.035, to: [[0.13, 0.02], [0.17, -0.04], [0.14, -0.1], [0.07, -0.09]], sweep: 0.9, droop: 0.35, n: 6 }, { ...f, wave: 0.006 });
  // The colours of the Republic, knotted by the mayor himself.
  b.use('#ffffff', still);
  belt(b, k, 0.5, 0.075, 0.015, (u) => (u < 0.5 ? '#2c50b0' : '#e2342e'), { around: 26, tilt: 0.1, stripe: ['#ffffff', 0.34] });
  const knot = k.at(0.52, -2.2, 0.014);
  b.move(...knot, () => { b.use('#f2c14e', wet).ball(0.022, 0.022, 0.018, { detail: 1 }); for (const x of [-0.016, 0.016]) for (let q = 0; q < 3; q++) b.use(['#f2c14e', '#ffe08a', '#e8a838'][q], still).move(x + (q - 1) * 0.009, -0.035, -x * 0.4, () => b.box(0.008, 0.042, 0.007, { bevel: 0, middle: true })); });
  // Top hat, monocle, and an opinion.
  onHead(b, k, 0.24, 0.26, () => {
    b.use('#4a3272', wet).move(0, -0.012, 0, () => b.lathe([[0.05, -0.006], [0.1, -0.002], [0.107, 0.006], [0.102, 0.012], [0.066, 0.01], [0.062, 0.02], [0.06, 0.06], [0.067, 0.118], [0.072, 0.124], [0.068, 0.13], [0, 0.13]], 22));
    b.use('#ff7a3a', still).move(0, -0.012, 0, () => b.lathe([[0.063, 0.012], [0.066, 0.016], [0.0645, 0.04], [0.0605, 0.044]], 22));
    b.use('#ffc42e', wet).move(-0.066, 0.016, 0, () => seat(b, [0, 0, 0], [-1, 0, 0], [0, 1, 0], () => b.roll(-Math.PI / 2, () => b.lathe([[0.016, 0], [0.016, 0.004], [0.008, 0.008], [0, 0.008]], 10))));
  });
  const [t, a, r] = [0.17, 1.12, 0.07];
  eyes(b, k, t, a, r, { iris: '#9a5a2a', lid: '#f87a28', open: 0.56, mood: -0.2, under: 0.12, pupil: 0.42, look: [0.35, 0.06] }, { turn: 0.45, each: (s) => (s < 0 ? { open: 0.78 } : {}) });
  const [p, n] = [k.at(t, -a, 0.035), k.out(t, -a)];
  b.use('#f2c14e', wet);
  seat(b, p, [n[0], n[1] * 0.55, n[2] * 0.5 + 0.45], [0, 1, 0], () => ring(b, 0.066, 0.008, 20));
  limb(b, [[p[0] + 0.0, p[1] - 0.066, p[2] - 0.01], [p[0] - 0.012, p[1] - 0.13, p[2] - 0.05], k.at(0.42, -2.0, 0.008), k.at(0.49, -2.1, 0.02)], [0.0035, 0.0035], '#f2c14e', { around: 5, n: 12 });
  lips(b, k, { y: -0.055, from: 0.32, wide: 0.55, smile: -0.02, r: 0.018, color: '#ffc08a' });
  // His own bubbles.
  b.use('#dff4ff', wet);
  for (const [x, y, z, q] of [[0.03, 0.03, 0.47, 0.016], [0.05, 0.075, 0.48, 0.011]] as const) b.move(x, y, z, () => b.ball(q));
  return curl(b.build(0.35), 0.2);
};

const aveugle = fish(1052, {
  line: [[0.47, 0.03, -0.06, 0.06], [0.41, 0.095, -0.1, 0.1], [0.28, 0.135, -0.13, 0.122], [0.08, 0.115, -0.115, 0.098], [-0.12, 0.066, -0.07, 0.056], [-0.27, 0.032, -0.034, 0.028], [-0.35, 0.022, -0.022, 0.014]],
  snub: 0.15, paint: coat('#e88ca0', '#f9bcc0', '#fff2ea', 0.5, -0.35, 0.34), bend: 0.3,
}, (b, k, paint) => {
  gills(b, k, 0.27, paint, { bulge: 0.055 });
  // What he has instead: a line of pearls that hears everything.
  b.use('#ffffff', wet);
  for (const s of [1, -1]) for (let q = 0; q < 13; q++) { const t = 0.33 + q * 0.047; blot(b, k, t, s * (1.25 + 0.12 * Math.sin(q * 0.7)), 0.0085, 0.0085, '#fffaf4', { n: 7, wobble: 0, lift: 0.004 }); }
  for (const s of [1, -1]) for (let q = 0; q < 7; q++) ribbon(b, k, [[0.42 + q * 0.07, s * 0.5], [0.44 + q * 0.07, s * 0.85], [0.42 + q * 0.07, s * 1.15]], 0.008, '#f0a2b0', { n: 6, lift: 0.002 });
  const f = { color: '#f8b8c0', edge: '#fff4f0', ray: '#e8849c', root: '#f09aaa', thick: 0.012 };
  fin(b, [[0.17, 0.125], [-0.05, 0.09]], [[0.08, 0.32], [0.01, 0.27], [-0.06, 0.2], [-0.12, 0.13]], 9, { ...f, notch: 0.22, wave: 0.01 });
  fin(b, [[-0.06, -0.085], [-0.18, -0.052]], [[-0.13, -0.2], [-0.19, -0.16], [-0.23, -0.08]], 6, { ...f, notch: 0.2 });
  tail(b, -0.35, 0.022, [[-0.5, 0.2], [-0.505, 0.1], [-0.44, 0], [-0.505, -0.1], [-0.5, -0.2]], 10, { ...f, notch: 0.16, wave: 0.01 });
  // Long feelers, to read the walls.
  pair(b, (s) => {
    const p = k.at(0.36, 1.95);
    for (let q = 0; q < 4; q++) limb(b, [p, [p[0] + 0.08 + q * 0.012, p[1] - 0.05 - q * 0.012, p[2] + 0.04 - q * 0.035], [p[0] + 0.15, p[1] - 0.12 - q * 0.012, p[2] - 0.03 - q * 0.06], [p[0] + 0.165 + q * 0.01, p[1] - 0.16 + q * 0.012 + s * 0.01, p[2] - 0.13 - q * 0.07]], [0.012, 0.007, 0.005, 0.0015], (g) => mix('#f09aaa', '#fff2ee', g), { around: 5, n: 9 });
    limb(b, [[0.03, -0.075, 0.44], [0.075, -0.13, 0.47], [0.1, -0.2, 0.45], [0.14, -0.24, 0.47]], [0.008, 0.006, 0.0045, 0.0015], (g) => mix('#f09aaa', '#fff2ee', g), { around: 5, n: 9 });
    limb(b, [[0.03, 0.05, 0.46], [0.07, 0.11, 0.49], [0.11, 0.17, 0.47], [0.13, 0.24, 0.49]], [0.007, 0.006, 0.0045, 0.0015], (g) => mix('#f09aaa', '#fff2ee', g), { around: 5, n: 9 });
  });
  // Dark glasses. In a cave. That is confidence.
  const [t, a] = [0.12, 1.02];
  const [p, n] = [k.at(t, a, 0.012), k.out(t, a)];
  const face: Vec3 = [n[0] * 0.9, n[1] * 0.35, n[2] * 0.5 + 0.55];
  pair(b, () => {
    seat(b, p, face, [0, 1, 0], () => {
      b.use('#33203c', wet).roll(-Math.PI / 2, () => b.lathe([[0, -0.012], [0.058, -0.014], [0.062, -0.004], [0.06, 0.008], [0.054, 0.012]], 20));
      b.use('#563468', wet).roll(-Math.PI / 2, () => b.lathe([[0.055, 0.011], [0.03, 0.017], [0, 0.019]], 20));
    });
    seat(b, p, face, [0, 1, 0], () => { for (const [z, w] of [[-0.012, 0.012], [0.01, 0.006]] as const) b.use('#c8a8e8', still).move(0.0195, 0.006, z, () => b.pitch(0.6, () => b.box(0.002, 0.05, w, { bevel: 0, middle: true }))); });
    limb(b, [[p[0] + 0.03, p[1] + 0.02, p[2] - 0.05], k.at(0.24, 1.18, 0.012), k.at(0.33, 1.32, 0.004)], [0.007, 0.006], '#33203c', { around: 5, n: 7 });
  });
  b.use('#33203c', wet);
  limb(b, [[-p[0] + 0.03, p[1] + 0.02, p[2] + 0.03], [0, p[1] + 0.034, p[2] + 0.05], [p[0] - 0.03, p[1] + 0.02, p[2] + 0.03]], [0.0075, 0.0075], '#33203c', { around: 6, n: 7 });
  lips(b, k, { y: -0.035, from: 0.36, wide: 0.75, smile: 0.024, r: 0.012, color: '#f08098' });
});

/** A splinter of crystal from one point to another, its faces cut flat. */
const shard = (b: Builder, p: Vec3, q: Vec3, r: number, colors: readonly string[], sides = 5): void => {
  const long = Math.hypot(...sub(q, p));
  seat(b, p, sub(q, p), Math.abs(q[1] - p[1]) > 0.9 * long ? [0, 0, 1] : [0, 1, 0], () => {
    const at = (x: number, k: number, s: number): Vec3 => { const a = (s / sides) * Math.PI * 2; return [x * long, Math.cos(a) * r * k, Math.sin(a) * r * k]; };
    for (let s = 0; s < sides; s++) {
      b.use(colors[s % colors.length], wet).face([at(0, 0.7, s), at(0, 0.7, s + 1), at(0.68, 1, s + 1), at(0.68, 1, s)]);
      b.use(colors[(s + 1) % colors.length], wet).face([at(0.68, 1, s), at(0.68, 1, s + 1), at(1, 0, s)]);
    }
  });
};
const cristal = (): MeshData => {
  const b = new Builder(1053);
  const k = trunk({ line: [[0.47, 0.0, -0.05, 0.035], [0.41, 0.07, -0.095, 0.075], [0.28, 0.155, -0.165, 0.112], [0.08, 0.2, -0.2, 0.125], [-0.12, 0.145, -0.145, 0.088], [-0.26, 0.07, -0.07, 0.045], [-0.33, 0.052, -0.052, 0.022]], snub: 0.1 });
  const ice = ['#bff2fa', '#8fdff2', '#d8f8ff', '#74cbe8', '#a6e8f6'];
  // Cut like a gem, one flat face at a time.
  b.use('#ffffff', wet);
  const marks = [0, 0.03, 0.1, 0.2, 0.31, 0.42, 0.53, 0.64, 0.76, 0.88, 1];
  const around = 12;
  const at = (r: number, s: number): Vec3 => k.at(marks[r], ((s + (r % 2) * 0.5) / around) * Math.PI * 2);
  for (let r = 1; r < marks.length; r++) for (let s = 0; s < around; s++) {
    const [p, q, u, v] = [at(r - 1, s), at(r - 1, s + 1), at(r, s), at(r, s + 1)];
    const [low, tone] = [Math.cos(((s + 0.5) / around) * Math.PI * 2) < -0.4, (c: number): string => ice[Math.abs((r * 7 + s * 5 + c * 3) % 5)]];
    const pick = (c: number): string => (low ? lift(tone(c), 0.45) : tone(c));
    for (const [c, tri] of (r % 2 ? [[0, [p, q, u]], [1, [q, v, u]]] : [[0, [p, q, v]], [1, [p, v, u]]]) as Array<[number, Vec3[]]>) if (Math.hypot(...sub(tri[0], tri[1])) > 1e-5 && Math.hypot(...sub(tri[1], tri[2])) > 1e-5) b.use(pick(c), wet).face(tri);
  }
  b.use('#ffffff', wet);
  b.skin([Array.from({ length: 13 }, (_, s) => k.at(1, (s / 12) * Math.PI * 2)), Array.from({ length: 13 }, () => [0, 0, k.z(1)] as Vec3)], () => ice[1]);
  // Nothing to hide: a spine, ribs, a heart in the right place, and yesterday's reading.
  b.use('#ffffff', still);
  for (const s of [1, -1]) {
    const [bone, gap] = ['#ffffff', '#3796c4'];
    ribbon(b, k, [[0.24, s * 1.32], [0.5, s * 1.42], [0.75, s * 1.5], [0.98, s * 1.57]], 0.021, bone, { lift: 0.008, n: 18, edge: gap });
    for (let q = 0; q < 9; q++) { const [t, h] = [0.32 + q * 0.068, 1 - Math.abs(q - 2.5) * 0.11]; ribbon(b, k, [[t, s * 1.36], [t + 0.022, s * (1.36 - 0.42 * h)], [t + 0.055, s * (1.36 - 0.78 * h)]], 0.014, bone, { lift: 0.007, n: 6, edge: gap }); ribbon(b, k, [[t, s * 1.46], [t + 0.022, s * (1.46 + 0.42 * h)], [t + 0.055, s * (1.46 + 0.8 * h)]], 0.014, bone, { lift: 0.007, n: 6, edge: gap }); }
    for (const [dt, da] of [[-0.011, 0], [0.011, 0]] as const) blot(b, k, 0.3 + dt, s * (2.0 + da), 0.014, 0.016, '#ff5a7a', { n: 9, wobble: 0, lift: 0.009, rings: 1 });
    blot(b, k, 0.3, s * 2.12, 0.013, 0.015, '#ff5a7a', { n: 4, wobble: 0, lift: 0.0085, rings: 1 });
  }
  // Fins like frost flowers, and crystals growing on the back.
  const tones = ['#9be6f6', '#e2fbff', '#6cc6e6', '#c4f2fc', '#86d8f0'];
  b.use('#ffffff', wet);
  for (const [z, y, dz, dy, r] of [[0.16, 0.17, -0.01, 0.13, 0.026], [0.1, 0.18, -0.04, 0.19, 0.032], [0.04, 0.18, -0.06, 0.15, 0.028], [-0.03, 0.16, -0.07, 0.12, 0.024], [-0.1, 0.13, -0.07, 0.075, 0.02]] as const) shard(b, [0, y, z], [0.012 * Math.sin(z * 40), y + dy, z + dz], r, tones);
  for (const [y, dz, dy, r] of [[0.035, -0.15, 0.2, 0.026], [0.024, -0.17, 0.12, 0.024], [0.012, -0.15, 0.05, 0.02], [-0.012, -0.15, -0.05, 0.02], [-0.024, -0.17, -0.12, 0.024], [-0.035, -0.15, -0.2, 0.026]] as const) shard(b, [0, y, -0.31], [0, y + dy, -0.31 + dz], r, tones);
  for (const [z, dz, dy] of [[-0.1, -0.05, -0.11], [-0.15, -0.06, -0.08]] as const) shard(b, [0, -0.12 - (z + 0.1) * 0.7, z], [0, -0.13 + dy, z + dz], 0.02, tones);
  pair(b, () => { const p = k.at(0.36, 1.95, -0.01); for (const [x, y, z, r] of [[0.11, -0.03, -0.03, 0.02], [0.1, -0.07, -0.07, 0.018], [0.05, -0.08, -0.09, 0.015]] as const) shard(b, p, [p[0] + x, p[1] + y, p[2] + z], r, tones); });
  eyes(b, k, 0.15, 1.2, 0.05, { iris: '#2f8fc8', lid: '#8fdcf0', open: 0.72, mood: -0.2, pupil: 0.46 });
  lips(b, k, { y: -0.035, from: 0.36, wide: 0.75, smile: 0.012, r: 0.011, color: '#d8f8ff' });
  return curl(b.build(0.25), 0.2);
};

const traducteur = (): MeshData => {
  const b = new Builder(1054);
  const paint = coat('#e8a014', '#ffd83a', '#fff6c0', 0.5, -0.4, 0.3);
  const k = trunk({ line: [[0.4, 0.045, -0.115, 0.085], [0.36, 0.115, -0.16, 0.135], [0.24, 0.185, -0.205, 0.185], [0.06, 0.195, -0.2, 0.19], [-0.12, 0.125, -0.13, 0.115], [-0.25, 0.06, -0.06, 0.05], [-0.33, 0.045, -0.045, 0.024]], snub: 0 });
  b.use('#ffffff', wet);
  cover(b, k, paint, { rows: 17, around: 24, open: true });
  b.use('#ffffff', still);
  gullet(b, k, 0.16, '#e0607c', '#4a1430', 24);
  b.use('#ffffff', wet);
  // Talking, in at least two languages.
  limb(b, Array.from({ length: 13 }, (_, j) => k.at(0, (j / 12) * Math.PI * 2)).map((p): Vec3 => [p[0], p[1], p[2] + 0.006 + Math.max(0, -p[1] - 0.05) * 0.25]), [0.018, 0.018], (_, a) => (Math.sin(a) > 0 ? '#ffb05a' : '#f08a3a'), { around: 7, n: 19, up: [0, 0, 1] });
  b.move(0, -0.085, 0.36, () => b.pitch(-0.3, () => lump(b, [0.05, 0.02, 0.075], (v) => (Math.abs(v[0]) < 0.16 ? '#e05a80' : '#ff8aa4'), { rows: 7, around: 11 })));
  for (const s of [1, -1]) for (let q = 0; q < 3; q++) ribbon(b, k, [[0.62 + q * 0.11, s * 0.35], [0.65 + q * 0.11, s * 1.0], [0.62 + q * 0.11, s * 1.8]], 0.024 - q * 0.004, '#f08a2a', { n: 11, lift: 0.004 });
  gills(b, k, 0.4, paint, { bulge: 0.04, from: 1.5, to: 2.4 });
  const f = { color: '#ffb82e', edge: '#fff2a8', ray: '#e8861e' };
  fin(b, [[0.05, 0.19], [-0.12, 0.12]], [[0.0, 0.3], [-0.07, 0.31], [-0.15, 0.24], [-0.17, 0.15]], 7, f);
  fin(b, [[-0.08, -0.14], [-0.19, -0.08]], [[-0.13, -0.23], [-0.2, -0.2], [-0.23, -0.11]], 5, f);
  tail(b, -0.33, 0.04, [[-0.44, 0.13], [-0.5, 0.09], [-0.49, 0], [-0.5, -0.09], [-0.44, -0.13]], 9, f);
  // Fins that talk with him.
  arms(b, k, 0.48, 1.8, { root: 0.035, to: [[0.1, 0.09], [0.17, 0.05], [0.18, -0.02], [0.11, -0.07]], sweep: 0.6, droop: -0.35, n: 6 }, f);
  // Headphones on, and never without a towel.
  b.use('#ffffff', still);
  belt(b, k, 0.33, 0.045, 0.02, '#3a4468', { from: -1.35, to: 1.35, around: 14 });
  belt(b, k, 0.33, 0.02, 0.026, '#ff6a4a', { from: -0.6, to: 0.6, around: 8, round: true });
  pair(b, () => {
    const [p, n] = [k.at(0.33, 1.42, 0.004), k.out(0.33, 1.42)];
    seat(b, p, n, [0, 1, 0], () => b.roll(-Math.PI / 2, () => {
      b.use('#2a3050', still).lathe([[0.05, -0.012], [0.062, -0.006], [0.066, 0.006], [0.06, 0.018]], 18);
      b.use('#3a4468', wet).lathe([[0.056, 0.014], [0.058, 0.026], [0.05, 0.036], [0.034, 0.04]], 18);
      b.use('#ff6a4a', wet).lathe([[0.036, 0.039], [0.034, 0.045], [0, 0.047]], 18);
    }));
  });
  const ear = k.at(0.33, -1.42, 0.03);
  b.use('#3a4468', still);
  limb(b, [[ear[0], ear[1] - 0.03, ear[2] + 0.02], [ear[0] + 0.0, ear[1] - 0.13, ear[2] + 0.1], [-0.13, -0.12, 0.41], [-0.055, -0.13, 0.455]], [0.007, 0.006], '#3a4468', { around: 6, n: 12 });
  b.move(-0.045, -0.13, 0.458, () => lump(b, [0.026, 0.02, 0.02], (v) => (Math.round((v[1] + v[0] * 0.6) * 5) % 2 ? '#2a3050' : '#4c5880'), { rows: 8, around: 12 }));
  b.use('#ffffff', matte);
  plate(b, k, [0.55, 0.78], [-1.35, 1.2], 0.014, '#fffaf0', { n: 4, around: 14 });
  for (const a of [-1.24, -1.02, -0.4, 0.3, 0.86, 1.08]) plate(b, k, [0.553, 0.777], [a - 0.05, a + 0.05], 0.0165, '#3f9ad0', { n: 4, around: 1 });
  for (const [a, s] of [[-1.35, -1], [1.2, 1]] as const) for (let q = 0; q < 8; q++) { const t = 0.56 + q * 0.03; const [p, o] = [k.at(t, a, 0.008), k.at(t, a + s * 0.13, 0.012)]; limb(b, [p, o], [0.005, 0.002], '#3f9ad0', { around: 4, n: 2 }); }
  eyes(b, k, 0.13, 0.86, 0.066, { iris: '#3a8ad0', lid: '#f2ae1e', open: 1, mood: -0.12, pupil: 0.44, look: [0.35, 0.18] }, { turn: 0.5, sink: 0.15 });
  return curl(b.build(0.35), 0.2);
};

const dore = fish(1055, {
  line: [[0.46, 0.005, -0.055, 0.045], [0.4, 0.075, -0.11, 0.085], [0.28, 0.145, -0.165, 0.122], [0.1, 0.18, -0.185, 0.135], [-0.06, 0.135, -0.14, 0.098], [-0.19, 0.07, -0.074, 0.052], [-0.26, 0.052, -0.052, 0.026]],
  snub: 0.12, paint: coat('#e8901a', '#ffc62a', '#fff2a8', 0.5, -0.4, 0.3), bend: 0.24,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.36, to: 0.94, size: 0.07, low: 2.0, rim: 0.26 });
  gills(b, k, 0.285, paint, { bulge: 0.05 });
  const f = { color: '#ffd552', edge: '#fffbe0', ray: '#f0a020', root: '#f4a41e', thick: 0.02 };
  // Fins for grand occasions.
  fin(b, [[0.18, 0.165], [-0.1, 0.11]], [[0.14, 0.33], [0.04, 0.42], [-0.08, 0.4], [-0.19, 0.29], [-0.2, 0.17]], 12, { ...f, notch: 0.06, wave: 0.014, bow: [0, 0, -0.012] });
  fin(b, [[-0.02, -0.155], [-0.14, -0.095]], [[-0.08, -0.33], [-0.17, -0.32], [-0.23, -0.24], [-0.2, -0.13]], 7, { ...f, wave: 0.01, bow: [0, 0, -0.012] });
  fin(b, [[-0.23, 0.052], [-0.265, 0.02], [-0.265, 0]], [[-0.34, 0.27], [-0.46, 0.3], [-0.52, 0.2], [-0.42, 0.02]], 9, { ...f, wave: 0.02, bow: [0, 0.02, 0] });
  fin(b, [[-0.265, 0], [-0.265, -0.02], [-0.23, -0.052]], [[-0.42, -0.02], [-0.52, -0.2], [-0.46, -0.3], [-0.34, -0.27]], 9, { ...f, wave: 0.02, bow: [0, -0.02, 0] });
  arms(b, k, 0.4, 1.95, { root: 0.032, to: [[0.15, 0], [0.22, -0.06], [0.2, -0.13], [0.09, -0.11]], sweep: 0.9, droop: 0.4, n: 7 }, { ...f, thick: 0.014, bow: [0, 0.01, 0] });
  arms(b, k, 0.5, 2.7, { root: 0.02, to: [[0.13, -0.01], [0.15, -0.06], [0.06, -0.07]], droop: 0.2, n: 4 }, f);
  // The jewel wishes used to come from, and the two buttons that are left.
  const top = k.at(0.17, 0, 0.004);
  b.use('#f2a01e', wet);
  seat(b, top, k.out(0.17, 0), [0, 0, 1], () => {
    b.roll(-Math.PI / 2, () => { b.use('#ffe27a', wet).lathe([[0.034, -0.006], [0.036, 0.006], [0.028, 0.012]], 14); b.use('#ff5a8a', wet).lathe([[0.029, 0.01], [0.022, 0.024], [0.011, 0.028], [0, 0.029]], 7); });
  });
  for (const s of [1, -1]) for (const t of [0.47, 0.62]) {
    seat(b, k.at(t, s * 1.45, 0.006), k.out(t, s * 1.45), [0, 1, 0], () => b.roll(-Math.PI / 2, () => {
      b.use('#fff0a8', wet).lathe([[0.034, 0], [0.034, 0.008], [0.029, 0.012], [0.025, 0.008], [0, 0.008]], 16);
      b.use('#a8621a', still);
      for (const [x, z] of [[0.009, 0.009], [-0.009, 0.009], [0.009, -0.009], [-0.009, -0.009]] as const) b.move(x, 0.0082, z, () => b.lathe([[0.0048, 0], [0, 0.0012]], 7));
    }));
  }
  // It twinkles, whatever the weather.
  b.use('#ffffff', still);
  const twinkle = (p: Vec3, r: number): void => { b.use('#fffce8', still); for (const turn of [0, Math.PI / 2]) b.move(...p, () => b.turn(turn, () => b.slab(Array.from({ length: 8 }, (_, q): Point => { const [g, w] = [(q / 8) * Math.PI * 2, q % 2 ? 0.24 : 1]; return [Math.cos(g) * r * w * (q % 4 === 0 ? 0.7 : 1), Math.sin(g) * r * w]; }), r * 0.16))); };
  twinkle([0.075, 0.17, 0.33], 0.034);
  twinkle([-0.13, 0.13, 0.2], 0.042);
  twinkle([-0.12, -0.14, 0.33], 0.026);
  twinkle([0.12, 0.09, -0.1], 0.03);
  eyes(b, k, 0.16, 1.2, 0.056, { iris: '#3aa0a8', lid: '#f0a41e', open: 0.76, lash: 3, mood: -0.15, pupil: 0.46, look: [0.3, 0.1] });
  lips(b, k, { y: -0.04, from: 0.34, wide: 0.7, smile: 0.014, r: 0.014, color: '#ff9a7a' });
});

/** The one that lies on a stall and flies across the square: plump, eighty centimetres, still wondering. */
export const freshFish = fish(862, {
  line: [[0.34, 0.012, -0.036, 0.036], [0.27, 0.086, -0.094, 0.072], [0.13, 0.15, -0.158, 0.1], [-0.03, 0.152, -0.162, 0.1], [-0.18, 0.09, -0.096, 0.06], [-0.29, 0.04, -0.044, 0.028]],
  snub: 0.12, paint: coat('#2a78ad', '#7cc6e4', '#fff4dc', 0.42, -0.25, 0.22), rows: 16, around: 20,
}, (b, k, paint) => {
  scales(b, k, paint, { from: 0.38, to: 0.92, size: 0.062, low: 2.0 });
  gills(b, k, 0.3, paint, { bulge: 0.05 });
  const f = { color: '#3f93c4', edge: '#cdeaf4' };
  fin(b, [[0.09, 0.142], [-0.13, 0.108]], [[0.04, 0.235], [-0.05, 0.24], [-0.17, 0.16]], 6, f);
  fin(b, [[-0.08, -0.14], [-0.2, -0.082]], [[-0.13, -0.21], [-0.2, -0.17], [-0.24, -0.11]], 4, f);
  tail(b, -0.29, 0.042, [[-0.46, 0.17], [-0.42, 0.08], [-0.39, 0], [-0.42, -0.08], [-0.46, -0.17]], 8, f);
  arms(b, k, 0.42, 2.0, { root: 0.026, to: [[0.1, 0.01], [0.12, -0.04], [0.08, -0.08]], sweep: 1.1, droop: 0.45, n: 4 }, f);
  eyes(b, k, 0.16, 1.16, 0.052, { iris: '#e8a93a', open: 1, pupil: 0.5 }, { sink: 0.25, turn: 0.2 });
  lips(b, k, { y: -0.03, from: 0.22, wide: 0.9, smile: -0.02, r: 0.011, color: '#f0a090' });
});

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
    for (const s of [1, -1]) b.move(s * 0.72, 0, 0, () => b.box(0.12, 2.15, 0.1, { bevel: 0.02 }));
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
  for (const s of [1, -1]) b.move(s * 0.6, 0, -0.75, () => b.pitch(0.36, () => b.box(0.09, 1.85, 0.08, { bevel: 0.015 })));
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
