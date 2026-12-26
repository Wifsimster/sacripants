import { clamp, cross, dice, dot, lerp, smoothstep, unit, type Vec3 } from './lib/engine/math.ts';
import { Builder, mix, sketch, sketching, type MeshData } from './lib/engine/mesh.ts';
import { cover, dim, lift, matte, pair, scales, still, trunk, wet, worm, type Paint, type Trunk } from './lib/assets/anatomy.ts';

/**
 * The farm: sheep, hens, goose, ducks and cow; and wilder ones, the gull and the rabbit. All in pieces, so that `crates/client/src/beasts` can move them.
 *
 * Every piece is drawn where it stands in the whole beast, on its feet, at rest: put them all together, untouched, and
 * the still model is there. A piece only has to say around which point it turns. Those points are baked along with the
 * meshes, into `joints.txt`, so that nothing is written twice.
 *
 * All of it is in metres; `scale` is what the game enlarges the model by.
 */

interface Piece {
  /** Around which point it turns. */
  at: Vec3;
  /** And around which line, for a lid. */
  axis?: Vec3;
  /** Nothing to draw: a place to remember, like where a hat sits. */
  draw?: (b: Builder) => void;
  /** How dark the hollows of this piece are. */
  ao?: number;
}
interface Beast { scale: number; seed: number; pieces: Record<string, Piece> }
/** Names: `neck0`, `neck1`… from the body up; `leg0a` the thigh of the first leg, `leg0b` its shin, `leg0c` its foot. */

const INK = '#231726';
const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
/** From a place that leans forward by `lean`, to the whole beast. */
const leant = (at: Vec3, lean: number, p: Vec3): Vec3 => {
  const [c, s] = [Math.cos(lean), Math.sin(lean)];
  return add(at, [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]);
};
/** Left then right: `k` is 0 at -x, 1 at +x. */
const SIDES = [[0, -1], [1, 1]] as const;

// ------------------------------------------------------------- stuff

/** Points spread evenly over a ball, each with its own size. */
const spots = (n: number, seed: number): { d: Vec3; tall: number }[] => {
  const r = dice(seed);
  return Array.from({ length: n }, (_, k) => {
    const y = 1 - (2 * k + 1) / n;
    const s = Math.sqrt(1 - y * y);
    const a = k * 2.39996 + (r() - 0.5) * 0.5;
    return { d: unit([Math.cos(a) * s, y + (r() - 0.5) * 0.12, Math.sin(a) * s]), tall: 0.8 + 0.4 * r() };
  });
};
/** A cloud of wool: puffs that press against one another, dark in between. */
function wool(b: Builder, radii: Vec3, n: number, seed: number, color: string, o: { puff?: number; detail?: number } = {}): void {
  const { puff = 0.15, detail = 4 } = o;
  const all = spots(n, seed);
  const wide = Math.sqrt((4 * Math.PI) / n) * 0.66;
  const swell = (v: Vec3): number => {
    let best = 0;
    for (const { d, tall } of all) {
      const q = Math.acos(clamp(dot(v, d), -1, 1)) / wide;
      if (q < 1) best = Math.max(best, Math.sqrt(1 - q * q) * tall);
    }
    return best;
  };
  b.use(color, { ...still, snow: 0.3 }).ball(...radii, { detail, carved: true, shape: (v) => 1 - puff + puff * swell(v), paint: (v) => 0.8 + 0.2 * Math.min(1, swell(v)) + 0.03 * v[1] });
}

/** An eye that looks along +z, with the light in it. */
function eye(b: Builder, r: number, o: { white?: string; pupil?: number; tall?: number; shine?: 1 | -1 } = {}): void {
  const { white = '#ffffff', pupil = 0.6, tall = 1, shine = 1 } = o;
  b.use(white, wet).ball(r, r * tall, r, { detail: 2 });
  b.use('#1b1218', wet).move(0, 0, r * 0.32, () => b.ball(r * pupil, r * pupil * 1.18 * tall, r * 0.74, { detail: 2 }));
  b.use('#ffffff', { ...still, glow: 2 }).move(shine * r * 0.22, r * 0.28 * tall, r * 0.98, () => b.ball(r * 0.17, r * 0.19, r * 0.09, { detail: 1 }));
}
/** The lid of such an eye, open: it turns around the eye to close. `drop` is how far it already hangs. */
function lid(b: Builder, r: number, color: string, drop = 0, tall = 1): void {
  const R = r * 1.1;
  const rows = 5;
  b.use(color, still).size(1, tall, 1, () => b.pitch(-1.05 + drop, () => b.lathe(Array.from({ length: rows + 1 }, (_, k) => { const a = (k / rows) * (Math.PI / 2); return [k === rows ? 0 : Math.cos(a) * R, Math.sin(a) * R] as const; }), 14)));
}
/** The line a lid turns around, for an eye that looks aside by `yaw` on a head that leans by `lean`. */
const hinge = (lean: number, yaw: number): Vec3 => leant([0, 0, 0], lean, [Math.cos(yaw), 0, -Math.sin(yaw)]);
/** Something flat and soft along a path: a feather, an ear. */
const flat = (b: Builder, path: readonly Vec3[], radii: readonly number[], thin: number, around = 8): void => { b.size(1, 1, thin, () => b.tube(path.map(([x, y, z]): Vec3 => [x, y, z / thin]), radii, around)); };

/** A limb seen from the side: a skin through circles, one colour melting into the next. */
const limb = (b: Builder, path: readonly Vec3[], radii: readonly number[], color: string | ((t: number) => string), around = 10, rows = 9): void => {
  const tone = typeof color === 'string' ? () => color : color;
  b.use('#ffffff', still);
  worm(path, radii).skin(b, (t) => tone(t), rows, around);
};

// ------------------------------------------------------------- sheep

interface Fleece { wool: string; skin: string; pale: string; hoof: string }
const WHITE: Fleece = { wool: '#fdf6e9', skin: '#5b4a52', pale: '#7d666c', hoof: '#2e2329' };
const BLACK: Fleece = { wool: '#4f4a48', skin: '#33302f', pale: '#5a5250', hoof: '#211d1c' };

/** Hip or shoulder, knee or hock, fetlock, on the +x side. */
type Leg = readonly [Vec3, Vec3, Vec3];
const legs = (all: readonly Leg[], draw: (b: Builder, leg: Leg, front: boolean, part: 0 | 1 | 2) => void): Record<string, Piece> =>
  Object.fromEntries(
    all.flatMap((leg, pair) => SIDES.flatMap(([k, s]) => ([0, 1, 2] as const).map((part): [string, Piece] => {
      const own = leg.map((p): Vec3 => [p[0] * s, p[1], p[2]]) as unknown as Leg;
      return [`leg${pair * 2 + k}${'abc'[part]}`, { at: own[part], draw: (b) => draw(b, own, pair === 0, part) }];
    }))),
  );

/** Two toes, on the ground, around the fetlock. */
const hoof = (b: Builder, [x, y, z]: Vec3, r: number, color: string): void => {
  b.use(color, wet);
  for (const s of [-1, 1]) b.move(x + s * r * 0.46, 0, z + r * 0.3, () => b.turn(-s * 0.1, () => b.pitch(0, () => b.size(0.62, 1, 1.12, () => b.lathe([[0, 0], [r * 0.98, 0], [r * 1.0, y * 0.16], [r * 0.74, y * 0.86], [r * 0.5, y * 1.1], [0, y * 1.12]], 9)))));
};

const sheep = (c: Fleece, seed: number): Beast => {
  const HEAD: Vec3 = [0, 0.79, 0.44];
  const LEAN = 0.42;
  const on = (p: Vec3): Vec3 => leant(HEAD, LEAN, p);
  const face = (draw: (b: Builder) => void) => (b: Builder): void => { b.move(...HEAD, () => b.pitch(LEAN, () => draw(b))); };
  // From the nose to the nape, the head lying along z.
  const skull = trunk({ line: [[0.33, 0.052, -0.05, 0.06], [0.29, 0.075, -0.064, 0.078], [0.22, 0.105, -0.07, 0.086], [0.14, 0.15, -0.075, 0.115], [0.05, 0.185, -0.075, 0.132], [-0.04, 0.17, -0.06, 0.12], [-0.09, 0.12, -0.03, 0.085]], snub: 0.16, square: 2.25 });
  const EYE: Vec3 = [0.093, 0.102, 0.142];
  const EAR: Vec3 = [0.108, 0.125, 0.0];
  const JAW: Vec3 = [0, -0.04, 0.1];
  const eyed = (s: number, draw: () => void) => (b: Builder): void => { b.move(s * EYE[0], EYE[1], EYE[2], () => b.turn(s * 0.52, () => b.pitch(-0.1, draw))); };
  return {
    scale: 3.3, seed,
    pieces: {
      trunk: { at: [0, 0.6, 0], ao: 0.4, draw: (b) => { b.move(0, 0.615, -0.03, () => wool(b, [0.345, 0.33, 0.475], 62, seed, c.wool)); } },
      neck0: { at: [0, 0.64, 0.26], draw: (b) => { b.move(0, 0.715, 0.35, () => b.pitch(0.35, () => wool(b, [0.185, 0.2, 0.2], 26, seed + 1, c.wool, { detail: 3 }))); } },
      head: {
        at: HEAD,
        draw: face((b) => {
          cover(b, skull, (t, a) => mix(mix(c.pale, c.skin, smoothstep(0.02, 0.4, t)), dim(c.skin, 0.25), smoothstep(0.2, -0.9, Math.cos(a)) * 0.7), { rows: 13, around: 20 });
          // The cap of wool, down to the brow.
          b.move(0, 0.165, -0.005, () => b.pitch(0.1, () => wool(b, [0.142, 0.105, 0.128], 17, seed + 2, c.wool, { detail: 3, puff: 0.2 })));
          for (const s of [-1, 1]) {
            b.move(s * EYE[0], EYE[1], EYE[2], () => b.turn(s * 0.52, () => b.pitch(-0.1, () => eye(b, 0.05, { shine: s as 1 | -1 }))));
            b.use(INK, still).move(s * 0.03, 0.026, 0.318, () => b.turn(s * 0.5, () => b.roll(s * 0.5, () => b.ball(0.0125, 0.0075, 0.007))));
          }
          if (sketching()) return;
          // The mouth: a line, that goes up a little at both ends.
          b.use(dim(c.skin, 0.62), still);
          for (const s of [-1, 1]) b.tube([[0, -0.002, 0.3285], [s * 0.004, -0.026, 0.322], [s * 0.035, -0.038, 0.3], [s * 0.064, -0.034, 0.262], [s * 0.078, -0.018, 0.235]], [0.003, 0.0035, 0.0035, 0.003, 0.001], 5);
        }),
      },
      crown: { at: [0, 1.045, 0.47] },
      muzzle: { at: on([0, -0.02, 0.33]) },
      jaw: { at: on(JAW), draw: face((b) => { b.use(mix(c.pale, c.skin, 0.4), still).move(0, -0.055, 0.215, () => b.ball(0.052, 0.03, 0.085, { detail: 2 })); }) },
      ...Object.fromEntries(SIDES.flatMap(([k, s]): [string, Piece][] => [
        [`ear${k}`, { at: on([s * EAR[0], EAR[1], EAR[2]]), draw: face((b) => {
          b.move(s * EAR[0], EAR[1], EAR[2], () => b.turn(s * 0.22, () => b.roll(-s * 0.32, () => {
            b.use(c.skin, still);
            flat(b, [[0, 0, 0], [s * 0.05, 0.005, 0], [s * 0.11, 0.002, 0], [s * 0.165, -0.008, 0], [s * 0.19, -0.014, 0]], [0.026, 0.046, 0.05, 0.03, 0.004], 0.42, 10);
            b.use(mix('#e79a9c', c.skin, 0.25), still).move(0, 0, 0.0125, () => flat(b, [[s * 0.03, 0.003, 0], [s * 0.07, 0.003, 0], [s * 0.12, -0.001, 0], [s * 0.16, -0.008, 0]], [0.012, 0.03, 0.03, 0.006], 0.36, 8));
          })));
        }) }],
        [`lid${k}`, { at: on([s * EYE[0], EYE[1], EYE[2]]), axis: hinge(LEAN, s * 0.52), draw: face((b) => eyed(s, () => lid(b, 0.05, lift(c.skin, 0.08)))(b)) }],
      ])),
      tail0: { at: [0, 0.72, -0.44], draw: (b) => { b.move(0, 0.655, -0.495, () => b.pitch(0.35, () => wool(b, [0.075, 0.125, 0.075], 14, seed + 3, c.wool, { detail: 3, puff: 0.2 }))); } },
      ...legs([[[0.15, 0.46, 0.23], [0.15, 0.25, 0.25], [0.15, 0.085, 0.225]], [[0.155, 0.48, -0.25], [0.155, 0.25, -0.325], [0.155, 0.085, -0.285]]], (b, [a, k, f], front, part) => {
        if (part === 0) {
          b.move(a[0] * 0.98, a[1] - 0.045, a[2] + (front ? 0 : -0.02), () => wool(b, [0.092, front ? 0.12 : 0.135, front ? 0.1 : 0.125], 16, seed + 4, c.wool, { detail: 3, puff: 0.18 }));
          limb(b, [a, k], [0.055, 0.041], c.skin, 9, 3);
          b.use(c.skin, still).move(...k, () => b.ball(0.042));
        } else if (part === 1) {
          b.use(c.skin, still).move(...k, () => b.ball(front ? 0.043 : 0.039, 0.043, 0.043, { detail: 2 }));
          limb(b, [k, [k[0], (k[1] + f[1]) / 2, (k[2] + f[2]) / 2], f], [0.04, 0.033, 0.036], (t) => mix(c.skin, dim(c.skin, 0.2), t), 9, 4);
          b.use(dim(c.skin, 0.2), still).move(...f, () => b.ball(0.037));
        } else {
          b.use(dim(c.skin, 0.2), still).move(f[0], f[1] - 0.012, f[2] + 0.004, () => b.ball(0.038, 0.034, 0.039));
          hoof(b, f, 0.046, c.hoof);
        }
      }),
    },
  };
};

// ------------------------------------------------------------- cow

/** A patch of another colour laid on a body, with a soft, wandering edge. */
function patch(b: Builder, k: Trunk, z: number, a: number, long: number, high: number, turn: number, color: string): void {
  const n = 26;
  const rings = 4;
  const t = k.t(z);
  const reach = Math.max(0.05, Math.hypot(...[0, 1, 2].map((i) => k.at(t, a + 0.05)[i] - k.at(t, a - 0.05)[i])) / 0.1);
  b.skin(
    Array.from({ length: rings + 1 }, (_, r) => Array.from({ length: n + 1 }, (_, s): Vec3 => {
      const f = (s / n) * Math.PI * 2;
      const q = (r / rings) * (1 + 0.16 * Math.sin(2 * f + turn) + 0.1 * Math.sin(3 * f + turn * 2.3));
      return k.at(clamp(t + (Math.cos(f) * q * long) / k.long, 0.003, 0.997), a + (Math.sin(f) * q * high) / reach, r === rings ? 0.007 : 0.012);
    })),
    () => color,
  );
}

const cow = (): Beast => {
  const [HIDE, DARK, PINK, HORN] = ['#fdf5e8', '#4a3a35', '#f7b1ae', '#eadcb8'];
  const HEAD: Vec3 = [0, 1.36, 0.9];
  const LEAN = 0.5;
  const BIG = 1.16;
  const on = (p: Vec3): Vec3 => leant(HEAD, LEAN, [p[0] * BIG, p[1] * BIG, p[2] * BIG]);
  const face = (draw: (b: Builder) => void) => (b: Builder): void => { b.move(...HEAD, () => b.pitch(LEAN, () => b.size(BIG, BIG, BIG, () => draw(b)))); };
  const body = trunk({ line: [[0.74, 1.24, 0.86, 0.17], [0.64, 1.34, 0.7, 0.29], [0.42, 1.43, 0.57, 0.4], [0.05, 1.4, 0.5, 0.5], [-0.35, 1.41, 0.54, 0.49], [-0.68, 1.45, 0.7, 0.42], [-0.9, 1.4, 0.86, 0.31], [-1.0, 1.28, 0.98, 0.17], [-1.02, 1.2, 1.06, 0.06]], snub: 0.1, square: 2.35 });
  const skull = trunk({ line: [[0.5, 0.06, -0.09, 0.12], [0.45, 0.095, -0.115, 0.155], [0.37, 0.1, -0.115, 0.152], [0.29, 0.11, -0.105, 0.125], [0.17, 0.16, -0.115, 0.155], [0.03, 0.2, -0.105, 0.172], [-0.08, 0.17, -0.06, 0.14], [-0.14, 0.1, 0.0, 0.08]], snub: 0.13, square: 2.3 });
  const EYE: Vec3 = [0.132, 0.112, 0.17];
  const EAR: Vec3 = [0.15, 0.115, -0.02];
  const NECK: Vec3 = [0, 1.12, 0.5];
  const eyed = (s: number, draw: () => void) => (b: Builder): void => { b.move(s * EYE[0], EYE[1], EYE[2], () => b.turn(s * 0.62, () => b.pitch(-0.12, draw))); };
  return {
    scale: 1, seed: 853,
    pieces: {
      trunk: {
        at: [0, 1.0, 0], ao: 0.35,
        draw: (b) => {
          b.use(HIDE, still);
          cover(b, body, (_, a) => mix(HIDE, '#e9d3cf', smoothstep(-0.3, -1, Math.cos(a)) * 0.8), { rows: 22, around: 30 });
          for (const [z, a, l, h, turn] of [[0.28, 0.95, 0.3, 0.3, 0.4], [-0.5, -1.15, 0.36, 0.34, 2.1], [-0.62, 0.62, 0.27, 0.3, 4.0], [0.2, -0.75, 0.22, 0.24, 5.2], [-0.12, 2.0, 0.17, 0.14, 1.2]] as const) patch(b, body, z, a, l, h, turn, DARK);
          b.use(PINK, still).move(0, 0.56, -0.42, () => b.ball(0.2, 0.15, 0.22, { detail: 3 }));
          for (const s of [-1, 1]) for (const z of [-0.5, -0.35]) b.tube([[s * 0.085, 0.46, z], [s * 0.09, 0.38, z], [s * 0.09, 0.355, z]], [0.03, 0.022, 0.008], 7);
        },
      },
      neck0: {
        at: NECK,
        draw: (b) => {
          const throat = worm([[0, 1.0, 0.3], [0, 1.12, 0.52], [0, 1.25, 0.74], [0, 1.37, 0.95]], [0.3, 0.285, 0.23, 0.185]);
          b.use('#ffffff', still);
          throat.skin(b, (_, a) => mix(HIDE, '#ecdad3', smoothstep(-0.2, -1, Math.cos(a)) * 0.7), 10, 20);
        },
      },
      collar: {
        at: NECK,
        draw: (b) => { b.use('#c23b34', still).move(0, 1.265, 0.77, () => b.pitch(1.02, () => b.lathe([[0.222, -0.035], [0.243, -0.03], [0.24, 0.03], [0.214, 0.035]], 22))); },
      },
      bell: {
        at: [0, 1.075, 0.9],
        draw: (b) => {
          b.move(0, 1.075, 0.9, () => {
            b.use('#e0b24a', wet).lathe([[0.0, -0.185], [0.075, -0.185], [0.098, -0.19], [0.092, -0.165], [0.074, -0.1], [0.062, -0.05], [0.035, -0.022], [0, -0.018]], 14);
            b.tube([[-0.022, -0.03, 0], [-0.02, 0.012, 0], [0.02, 0.012, 0], [0.022, -0.03, 0]], 0.008, 6);
            b.use('#8a5f22', still).move(0, -0.2, 0, () => b.ball(0.026));
          });
        },
      },
      head: {
        at: HEAD, ao: 0.15,
        draw: face((b) => {
          cover(b, skull, (t, a) => (t < 0.28 ? mix(PINK, dim(PINK, 0.12), smoothstep(0, -1, Math.cos(a))) : mix(HIDE, '#ecd9d2', smoothstep(-0.2, -1, Math.cos(a)) * 0.6)), { rows: 16, around: 24, cuts: [0.28], slant: (_, a) => 0.035 * Math.cos(a) });
          patch(b, skull, 0.14, 1.0, 0.115, 0.115, 0.8, DARK);
          for (const s of [-1, 1]) {
            b.move(s * EYE[0], EYE[1], EYE[2], () => b.turn(s * 0.62, () => b.pitch(-0.12, () => eye(b, 0.061, { pupil: 0.66, shine: s as 1 | -1 }))));
            b.use('#a9555c', still).move(s * 0.074, 0.028, 0.476, () => b.turn(s * 0.45, () => b.roll(s * 0.4, () => b.ball(0.026, 0.02, 0.014, { detail: 1 }))));
            // Horns, short, turned up.
            b.use('#ffffff', still);
            worm([[s * 0.09, 0.17, -0.05], [s * 0.16, 0.225, -0.06], [s * 0.215, 0.29, -0.045], [s * 0.225, 0.36, -0.005]], [0.042, 0.037, 0.026, 0.004]).skin(b, (t) => mix(HORN, '#6d5648', smoothstep(0.62, 0.95, t)), 8, 10);
          }
          // The forelock.
          b.use('#e9cfa6', still);
          for (const [x, l, r] of [[-0.05, 0.13, 0.03], [0.05, 0.12, 0.03], [0, 0.16, 0.036], [-0.09, 0.08, 0.024], [0.085, 0.08, 0.024]]) b.tube([[x * 0.6, 0.19, -0.075], [x * 0.9, 0.235, -0.02], [x * 1.1, 0.225, 0.045 + l * 0.2], [x * 1.2, 0.185, 0.04 + l * 0.75]], [r * 0.8, r, r * 0.8, 0.003], 7);
          if (sketching()) return;
          b.use('#a9555c', still);
          for (const s of [-1, 1]) b.tube([[0, -0.052, 0.494], [s * 0.05, -0.068, 0.477], [s * 0.115, -0.06, 0.42], [s * 0.147, -0.035, 0.35], [s * 0.15, -0.018, 0.32]], [0.0045, 0.005, 0.005, 0.0045, 0.0015], 5);
        }),
      },
      crown: { at: on([0, 0.2, -0.06]) },
      muzzle: { at: on([0, -0.03, 0.5]) },
      jaw: { at: on([0, -0.05, 0.12]), draw: face((b) => { b.use(mix(PINK, HIDE, 0.35), still).move(0, -0.085, 0.31, () => b.ball(0.1, 0.05, 0.14, { detail: 2 })); }) },
      ...Object.fromEntries(SIDES.flatMap(([k, s]): [string, Piece][] => [
        [`ear${k}`, { at: on([s * EAR[0], EAR[1], EAR[2]]), draw: face((b) => {
          b.move(s * EAR[0], EAR[1], EAR[2], () => b.turn(s * 0.25, () => b.roll(-s * 0.12, () => {
            b.use(DARK, still);
            flat(b, [[0, 0, 0], [s * 0.07, 0.008, 0], [s * 0.16, 0.0, 0], [s * 0.235, -0.02, 0], [s * 0.268, -0.034, 0]], [0.034, 0.066, 0.076, 0.045, 0.005], 0.4, 12);
            b.use('#e9a3a0', still).move(0, 0, 0.018, () => flat(b, [[s * 0.04, 0.004, 0], [s * 0.1, 0.004, 0], [s * 0.17, -0.003, 0], [s * 0.23, -0.02, 0]], [0.016, 0.044, 0.046, 0.008], 0.36, 10));
            if (s < 0) return;
            // Her number, like every cow.
            b.use('#ffcf3f', still).move(0.17, -0.055, 0.032, () => b.box(0.075, 0.07, 0.01, { bevel: 0.004, middle: true }));
            b.use(INK, still);
            for (const x of [-0.016, 0.012]) b.move(0.17 + x, -0.058, 0.0385, () => b.box(0.008, 0.034, 0.002, { bevel: 0, middle: true }));
          })));
        }) }],
        [`lid${k}`, { at: on([s * EYE[0], EYE[1], EYE[2]]), axis: hinge(LEAN, s * 0.62), draw: face((b) => eyed(s, () => lid(b, 0.061, s > 0 ? lift(DARK, 0.1) : dim(HIDE, 0.12)))(b)) }],
      ])),
      ...Object.fromEntries(([[[0, 1.33, -0.97], [0, 1.27, -1.07], [0, 1.04, -1.12]], [[0, 1.04, -1.12], [0, 0.9, -1.125], [0, 0.76, -1.115]], [[0, 0.76, -1.115], [0, 0.66, -1.11], [0, 0.5, -1.09]]] as const).map((path, k): [string, Piece] => [`tail${k}`, {
        at: path[0],
        draw: (b) => {
          b.use(HIDE, still).move(...path[0], () => b.ball([0.042, 0.03, 0.027][k]));
          b.tube(path, [[0.042, 0.036, 0.03], [0.03, 0.028, 0.027], [0.027, 0.03, 0.01]][k], 9);
          if (k < 2) return;
          b.use(DARK, still);
          for (const [x, z] of [[0, 0], [-0.018, 0.012], [0.018, 0.01], [0.004, -0.018]]) b.tube([[x * 0.4, 0.735, -1.113 + z * 0.4], [x * 1.4, 0.64, -1.11 + z * 1.6], [x * 1.6, 0.54, -1.1 + z * 1.6], [x * 0.6, 0.44, -1.085 + z]], [0.024, 0.036, 0.028, 0.002], 7);
        },
      }])),
      ...legs([[[0.25, 0.92, 0.42], [0.25, 0.5, 0.455], [0.25, 0.145, 0.42]], [[0.255, 0.98, -0.6], [0.265, 0.53, -0.77], [0.265, 0.145, -0.69]]], (b, [a, k, f], front, part) => {
        if (part === 0) {
          limb(b, front ? [[a[0] * 0.92, a[1] + 0.06, a[2]], [a[0], 0.74, a[2] + 0.015], k] : [[a[0] * 0.9, a[1] + 0.05, a[2] + 0.02], [a[0], 0.78, a[2] - 0.06], k], front ? [0.165, 0.13, 0.092] : [0.21, 0.165, 0.092], HIDE, 14, 8);
          b.use(HIDE, still).move(...k, () => b.ball(0.093, 0.093, 0.095, { detail: 2 }));
        } else if (part === 1) {
          b.use(HIDE, still).move(...k, () => b.ball(0.092, 0.092, 0.094, { detail: 2 }));
          limb(b, [k, [k[0], (k[1] + f[1]) / 2, (k[2] + f[2]) / 2], f], [0.088, 0.07, 0.08], (t) => mix(HIDE, '#ead6cd', t * 0.6), 13, 6);
          b.use('#ead9d0', still).move(...f, () => b.ball(0.081, 0.078, 0.081, { detail: 2 }));
        } else {
          b.use('#ead9d0', still).move(f[0], f[1] - 0.02, f[2] + 0.008, () => b.ball(0.083, 0.07, 0.085, { detail: 2 }));
          hoof(b, f, 0.098, DARK);
        }
      }),
    },
  };
};

// ------------------------------------------------------------- birds

/** A feather lying in the plane of a wing: `u` runs backwards, `v` upwards. */
const feather = (b: Builder, from: readonly [number, number], to: readonly [number, number], width: number, color: string, out: number): void => {
  const at = (f: number, h = 0): Vec3 => [out + h, lerp(from[1], to[1], f), -lerp(from[0], to[0], f)];
  const long = Math.hypot(to[0] - from[0], to[1] - from[1]) || 1;
  const [nz, ny] = [(to[1] - from[1]) / long, (to[0] - from[0]) / long];
  const edge = lift(color, 0.16);
  const rows = ([[0, 0.45], [0.35, 0.95], [0.72, 1], [0.92, 0.66], [1, 0.12]] as const).map(([f, w]) => [-1, 0, 1].map((s): Vec3 => { const p = at(f, s ? 0 : width * 0.13); return [p[0], p[1] + s * ny * w * width * 0.5, p[2] + s * nz * w * width * 0.5]; }));
  const back = rows.map((r) => r.map(([x, y, z]): Vec3 => [x - width * 0.1, y, z]));
  b.skin(rows, (r, k) => (k !== 1 || r > 2 ? edge : dim(color, 0.06 * (4 - r))));
  b.skin([...back].reverse(), () => dim(color, 0.14));
};

type Gloss = typeof still | typeof wet;
interface Plumage {
  back: string; breast: string; belly: string; neck: string; head: string; wing: string; tips: string; tail: string;
  bill: string; leg: string; iris?: string;
}
/** Points of the neck, from the body to the skull; the head turns around the last one. */
interface Bird {
  scale: number; seed: number; c: Plumage; body: Trunk; gloss?: Gloss; tone?: Paint;
  /** The size of the feathers on her back; 0, and she is smooth. */
  feathers: number;
  neck: readonly Vec3[]; girth: readonly number[];
  head: (b: Builder) => void; jaw: (b: Builder) => void; hinge: Vec3; crown: Vec3; beak: number; eye: Vec3; gaze: number; round: number;
  wing: { at: Vec3; long: number; high: number; tilt: number; speculum?: string; ends?: string; out?: number };
  tail: { at: Vec3; draw: (b: Builder) => void };
  leg: Leg; thick: number; web: boolean; puff: number;
}

/** Four toes, or a web between three of them. The foot lies on the ground, around the joint above it. */
const claws = (b: Builder, [x, y, z]: Vec3, long: number, r: number, color: string, webbed: boolean): void => {
  const toes = [-0.55, 0, 0.55].map((a): Vec3 => [x + Math.sin(a) * long, r * 0.7, z + Math.cos(a) * long]);
  const root: Vec3 = [x, y, z];
  if (webbed) {
    const rim = [toes[0], [(toes[0][0] + toes[1][0]) / 2, r * 0.6, (toes[0][2] + toes[1][2]) / 2 - long * 0.07] as Vec3, toes[1], [(toes[1][0] + toes[2][0]) / 2, r * 0.6, (toes[1][2] + toes[2][2]) / 2 - long * 0.07] as Vec3, toes[2]];
    b.use('#ffffff', still).skin([rim.map(() => root), rim], (q) => (q ? lift(color, 0.08) : color));
    b.skin([rim.map((p): Vec3 => [p[0], 0.001, p[2]]), rim.map((): Vec3 => [x, 0.001, z])], () => dim(color, 0.3));
  }
  b.use(color, still);
  for (const t of toes) b.tube([root, [lerp(x, t[0], 0.5), r * 0.95, lerp(z, t[2], 0.5)], t, [lerp(x, t[0], 1.12), r * 0.35, lerp(z, t[2], 1.12)]], [r * 1.05, r * 0.8, r * 0.72, r * 0.2], 7);
  b.tube([root, [x, r * 0.8, z - long * 0.34], [x, r * 0.3, z - long * 0.5]], [r, r * 0.65, r * 0.15], 6);
};

const bird = (o: Bird): Beast => {
  const { c, neck: line, gloss = still } = o;
  const top = line[line.length - 1];
  const skin: Paint = o.tone ?? ((t, a) => { const v = Math.cos(a); return mix(mix(c.back, c.breast, smoothstep(0.42, 0.12, t) * smoothstep(1.1, 0.2, v)), c.belly, smoothstep(-0.15, -0.75, v)); });
  const plumed = (b: Builder): void => {
    b.use('#ffffff', gloss);
    cover(b, o.body, skin, { rows: 16, around: 22 });
    if (!sketching() && o.feathers) scales(b, o.body, skin, { from: 0.1, to: 0.94, size: o.feathers, high: 0.2, low: 2.75, lift: o.feathers * 0.11, rim: 0.1 });
  };
  const eyed = (s: number, draw: () => void) => (b: Builder): void => { b.move(top[0] + s * o.eye[0], top[1] + o.eye[1], top[2] + o.eye[2], () => b.turn(s * o.gaze, draw)); };
  const { at: W, long, high, tilt, speculum, ends = c.tips, out = 0.06 } = o.wing;
  const winged = (draw: (b: Builder) => void) => (s: number) => (b: Builder): void => { b.size(s, 1, 1, () => b.move(...W, () => b.pitch(tilt, () => b.turn(-out, () => draw(b))))); };
  // The wrist, seen from the shoulder.
  const wrist: Vec3 = [0, 0, -long * 0.46];
  const arm = winged((b) => {
    b.use(c.wing, gloss).move(-high * 0.03, 0, -long * 0.22, () => b.ball(high * 0.13, high * 0.46, long * 0.28, { detail: 2 }));
    // The long ones first, then two rows over them.
    b.use('#ffffff', gloss);
    for (let k = 4; k >= 0; k--) feather(b, [long * (0.04 + k * 0.07), high * 0.12], [long * (0.4 + k * 0.105), high * (0.58 - k * 0.06)], high * 0.36, speculum && k > 1 ? speculum : mix(c.wing, c.tips, 0.35), high * (0.06 + 0.016 * (5 - k)));
    if (sketching()) return;
    for (let k = 4; k >= 0; k--) feather(b, [long * (0.0 + k * 0.065), high * 0.02], [long * (0.24 + k * 0.08), high * (0.3 - k * 0.03)], high * 0.32, mix(c.wing, c.tips, 0.12), high * (0.125 + 0.014 * (5 - k)));
    for (let k = 4; k >= 0; k--) feather(b, [long * (-0.03 + k * 0.06), -high * 0.13], [long * (0.12 + k * 0.075), high * (0.06 - k * 0.025)], high * 0.29, c.wing, high * (0.17 + 0.014 * (5 - k)));
  });
  const hand = winged((b) => {
    b.use(mix(c.wing, c.tips, 0.2), gloss).move(0, 0, -long * 0.5, () => b.ball(high * 0.1, high * 0.3, long * 0.13, { detail: 1 }));
    b.use('#ffffff', gloss);
    for (let k = 4; k >= 0; k--) feather(b, [long * (0.42 + k * 0.012), high * (0.08 - k * 0.075)], [long * (0.86 + 0.14 * Math.sin((k + 0.6) * 0.62)), high * (0.26 - k * 0.13)], high * 0.25, ends, high * (0.0 + 0.014 * (4 - k)));
  });
  return {
    scale: o.scale, seed: o.seed,
    pieces: {
      trunk: { at: [0, o.leg[0][1], o.leg[0][2]], ao: 0.25, draw: plumed },
      ...Object.fromEntries(line.slice(0, -1).map((p, k): [string, Piece] => {
        const q = line[k + 1];
        const [r0, r1] = [o.girth[k], o.girth[k + 1]];
        const tone = (f: number): string => mix(c.neck, k ? c.head : skin(0.25, 0.6), k ? smoothstep(0.2, 1, (k + f) / (line.length - 1)) : 1 - smoothstep(0, 0.8, f));
        return [`neck${k}`, {
          at: p,
          draw: (b) => {
            const last = k === line.length - 2;
            const tube = worm([p, q], [r0, r1]);
            b.use('#ffffff', gloss);
            tube.skin(b, tone, 6, 16);
            // Round at both ends, so that it bends without opening.
            for (const [v, r, f] of [[p, r0, 0], [q, r1, 1]] as const) b.use(tone(f), gloss).move(...v, () => b.ball(r * 0.985, r * 0.985, r * 0.985, { detail: 2 }));
            // The head turns in the last one: feathers there would come through the skull.
            if (!sketching() && o.feathers && o.feathers < 0.04) scales(b, tube, (t) => lift(tone(t), 0.05), { from: 0.06, to: last ? 0.5 : 0.96, size: o.feathers * 1.1, high: 0, low: 3.1, lift: o.feathers * 0.1, rim: 0.12, sharp: true });
          },
        }];
      })),
      head: { at: top, draw: (b) => {
        b.move(...top, () => o.head(b));
        for (const s of [-1, 1]) eyed(s, () => eye(b, o.round, { white: c.iris, pupil: c.iris ? 0.66 : 0.8, shine: s as 1 | -1 }))(b);
      } },
      crown: { at: add(top, o.crown) },
      muzzle: { at: add(top, [0, 0, o.beak]) },
      jaw: { at: add(top, o.hinge), draw: (b) => { b.move(...top, () => o.jaw(b)); } },
      ...Object.fromEntries(SIDES.flatMap(([k, s]): [string, Piece][] => [
        [`lid${k}`, { at: [top[0] + s * o.eye[0], top[1] + o.eye[1], top[2] + o.eye[2]], axis: hinge(0, s * o.gaze), draw: (b) => eyed(s, () => lid(b, o.round, lift(c.head, 0.1)))(b) }],
        [`wing${k}`, { at: [s * W[0], W[1], W[2]], draw: arm(s) }],
        [`tip${k}`, { at: [s * (W[0] + out * long * 0.46), W[1] + Math.sin(tilt) * long * 0.46, W[2] + wrist[2] * Math.cos(tilt)], draw: hand(s) }],
        [`leg${k}a`, { at: [s * o.leg[0][0], o.leg[0][1], o.leg[0][2]], draw: (b) => {
          const [a, h] = [o.leg[0], o.leg[1]];
          b.use('#ffffff', gloss);
          worm([[s * a[0] * 0.95, a[1] + o.puff * 0.5, a[2] + o.puff * 0.12], [s * a[0], (a[1] + h[1]) / 2 + o.puff * 0.1, (a[2] + h[2]) / 2 + o.puff * 0.1], [s * h[0], h[1] + o.thick, h[2]]], [o.puff * 0.86, o.puff * 0.85, o.thick * 1.5]).skin(b, () => mix(c.belly, c.breast, 0.4), 6, 12);
        } }],
        [`leg${k}b`, { at: [s * o.leg[1][0], o.leg[1][1], o.leg[1][2]], draw: (b) => {
          const [h, f] = [o.leg[1], o.leg[2]];
          b.use(c.leg, still).move(s * h[0], h[1], h[2], () => b.ball(o.thick * 1.3)).tube([[s * h[0], h[1], h[2]], [s * f[0], f[1], f[2]]], [o.thick * 1.1, o.thick], 8);
          if (!sketching() && !o.web) for (const u of [0.25, 0.45, 0.65, 0.85]) b.use(dim(c.leg, 0.16), still).move(s * lerp(h[0], f[0], u), lerp(h[1], f[1], u), lerp(h[2], f[2], u), () => b.ball(o.thick * 1.14, o.thick * 0.3, o.thick * 1.18));
        } }],
        [`leg${k}c`, { at: [s * o.leg[2][0], o.leg[2][1], o.leg[2][2]], draw: (b) => claws(b, [s * o.leg[2][0], o.leg[2][1], o.leg[2][2]], o.thick * (o.web ? 5.4 : 5), o.thick * (o.web ? 0.75 : 0.85), c.leg, o.web) }],
      ])),
      tail0: o.tail,
    },
  };
};

const hen = (c: Plumage, seed: number, gloss: Gloss = still): Beast => {
  const body = trunk({ line: [[0.165, 0.315, 0.2, 0.05], [0.14, 0.35, 0.155, 0.096], [0.07, 0.368, 0.125, 0.136], [-0.03, 0.35, 0.118, 0.146], [-0.12, 0.35, 0.145, 0.12], [-0.2, 0.375, 0.21, 0.08], [-0.25, 0.39, 0.27, 0.045]], snub: 0.2, square: 2 });
  const RED = '#e0332f';
  return bird({
    scale: 2.7, seed, c, body, gloss, feathers: 0.036,
    neck: [[0, 0.31, 0.085], [0, 0.4, 0.13], [0, 0.468, 0.142]], girth: [0.098, 0.07, 0.056],
    head: (b) => {
      b.use(c.head, gloss).move(0, 0.032, 0.008, () => b.ball(0.062, 0.062, 0.067, { detail: 3 }));
      // The comb, five points, and its shadow.
      for (const [z, y, r] of [[0.066, 0.083, 0.012], [0.042, 0.101, 0.0155], [0.014, 0.108, 0.017], [-0.016, 0.103, 0.0155], [-0.042, 0.088, 0.0125]]) b.use(RED, wet).move(0, y, z, () => b.pitch(-z * 2 - 0.15, () => b.ball(0.0095, r * 1.5, r, { detail: 1 })));
      b.use(dim(RED, 0.2), still).move(0, 0.082, 0.01, () => b.ball(0.0085, 0.017, 0.056, { detail: 1 }));
      b.use(RED, wet);
      for (const s of [-1, 1]) { b.move(s * 0.017, -0.026, 0.066, () => b.roll(s * 0.12, () => b.ball(0.0105, 0.0225, 0.012, { detail: 2 }))); b.move(s * 0.0455, 0.034, 0.036, () => b.turn(s * 0.95, () => b.ball(0.029, 0.033, 0.011, { detail: 2 }))); }
      b.use(c.bill, still);
      worm([[0, 0.028, 0.055], [0, 0.028, 0.082], [0, 0.017, 0.105], [0, 0.002, 0.113]], [0.021, 0.0165, 0.0085, 0.001]).skin(b, () => c.bill, 7, 10);
      b.use(dim(c.bill, 0.6), still);
      if (!sketching()) for (const s of [-1, 1]) b.move(s * 0.0125, 0.033, 0.083, () => b.ball(0.0025));
    },
    jaw: (b) => { b.use(dim(c.bill, 0.14), still); worm([[0, 0.012, 0.05], [0, 0.01, 0.075], [0, 0.004, 0.096]], [0.013, 0.0105, 0.001]).skin(b, () => dim(c.bill, 0.14), 5, 8); },
    hinge: [0, 0.014, 0.052], crown: [0, 0.095, 0.01], beak: 0.112, eye: [0.047, 0.043, 0.036], gaze: 0.98, round: 0.0165,
    wing: { at: [0.128, 0.285, 0.075], long: 0.255, high: 0.15, tilt: 0.14 },
    tail: {
      at: [0, 0.33, -0.19],
      draw: (b) => {
        b.use('#ffffff', gloss);
        // A fan, folded like a roof.
        for (const s of [-1, 1]) for (let k = 4; k >= 0; k--) {
          const a = 0.95 - k * 0.27;
          b.size(s, 1, 1, () => b.move(0.004 + 0.007 * (4 - k), 0.325, -0.175, () => b.turn(0.1 + 0.05 * k, () => feather(b, [0, 0], [Math.cos(a) * (0.17 - 0.012 * Math.abs(k - 1)), Math.sin(a) * (0.17 - 0.012 * Math.abs(k - 1))], 0.055, k % 2 ? c.tail : lift(c.tail, 0.07), 0))));
        }
        b.use(c.back, gloss).move(0, 0.335, -0.195, () => b.pitch(0.55, () => b.ball(0.05, 0.05, 0.062, { detail: 2 })));
      },
    },
    leg: [[0.056, 0.165, 0.0], [0.058, 0.108, -0.034], [0.06, 0.026, -0.002]], thick: 0.0115, web: false, puff: 0.056,
  });
};

const goose = (): Beast => {
  const c: Plumage = { back: '#ffffff', breast: '#ffffff', belly: '#f1ebe6', neck: '#ffffff', head: '#ffffff', wing: '#fbfaf8', tips: '#dfe1e6', tail: '#f6f5f3', bill: '#f28a2a', leg: '#ee8128' };
  const body = trunk({ line: [[0.37, 0.56, 0.42, 0.07], [0.31, 0.62, 0.29, 0.16], [0.14, 0.66, 0.215, 0.225], [-0.08, 0.655, 0.205, 0.245], [-0.28, 0.635, 0.26, 0.2], [-0.42, 0.635, 0.38, 0.13], [-0.52, 0.645, 0.5, 0.06]], snub: 0.18, square: 2.1 });
  return bird({
    scale: 1, seed: 850, c, body, feathers: 0.075,
    neck: [[0, 0.54, 0.22], [0, 0.68, 0.325], [0, 0.82, 0.335], [0, 0.95, 0.305], [0, 1.07, 0.32]], girth: [0.15, 0.092, 0.074, 0.067, 0.068],
    head: (b) => {
      b.use(c.head, still).move(0, 0.035, 0.035, () => b.ball(0.088, 0.086, 0.112, { detail: 3 }));
      const beak = trunk({ line: [[0.285, 0.016, -0.008, 0.036], [0.25, 0.024, -0.008, 0.049], [0.19, 0.042, -0.007, 0.047], [0.13, 0.072, -0.012, 0.055], [0.09, 0.085, -0.016, 0.056]], snub: 0.2, square: 2.1 });
      cover(b, beak, () => c.bill, { rows: 9, around: 16 });
      b.use(lift(c.bill, 0.14), wet).move(0, 0.068, 0.137, () => b.ball(0.03, 0.026, 0.034, { detail: 2 }));
      b.use('#fbe3c4', still).move(0, 0.006, 0.277, () => b.ball(0.02, 0.011, 0.013, { detail: 1 }));
      b.use(dim(c.bill, 0.6), still);
      if (!sketching()) for (const s of [-1, 1]) b.move(s * 0.029, 0.038, 0.195, () => b.ball(0.004, 0.005, 0.01));
    },
    jaw: (b) => { b.use(dim(c.bill, 0.16), still).move(0, -0.013, 0.165, () => b.ball(0.041, 0.013, 0.098, { detail: 2 })); if (!sketching()) b.use('#c8484c', still).move(0, -0.004, 0.17, () => b.ball(0.024, 0.009, 0.075, { detail: 1 })); },
    hinge: [0, 0.0, 0.08], crown: [0, 0.118, 0.03], beak: 0.285, eye: [0.066, 0.062, 0.076], gaze: 0.95, round: 0.025,
    wing: { at: [0.205, 0.56, 0.17], long: 0.62, high: 0.28, tilt: 0.06 },
    tail: {
      at: [0, 0.59, -0.42],
      draw: (b) => {
        b.use('#ffffff', still);
        for (const s of [-1, 1]) for (let k = 3; k >= 0; k--) b.size(s, 1, 1, () => b.move(0.004, 0.595 + 0.008 * (3 - k), -0.4, () => b.turn(-0.06 - k * 0.17, () => b.roll(1.35, () => feather(b, [0, 0], [0.24 - 0.018 * k, 0.075 - 0.01 * k], 0.085, k % 2 ? c.tail : lift(c.tail, 0.2), 0)))));
        b.use(c.back, still).move(0, 0.575, -0.42, () => b.pitch(0.3, () => b.ball(0.1, 0.07, 0.13, { detail: 2 })));
      },
    },
    leg: [[0.1, 0.29, -0.03], [0.105, 0.175, -0.075], [0.11, 0.035, -0.02]], thick: 0.021, web: true, puff: 0.085,
  });
};

/** A drake in his best clothes, or a duck in her own. */
const duck = (c: Plumage, seed: number, drake: boolean): Beast => {
  const body = trunk({ line: [[0.22, 0.26, 0.17, 0.05], [0.18, 0.3, 0.1, 0.11], [0.07, 0.315, 0.066, 0.163], [-0.06, 0.305, 0.062, 0.174], [-0.17, 0.295, 0.1, 0.142], [-0.25, 0.305, 0.18, 0.085], [-0.3, 0.325, 0.25, 0.04]], snub: 0.18, square: 2.15 });
  const plain: Paint = (t, a) => {
    const v = Math.cos(a);
    const flank = mix(c.back, c.belly, smoothstep(0.75, 0.2, v));
    return mix(mix(c.breast, flank, smoothstep(0.24, 0.34, t)), c.tail, smoothstep(0.8, 0.88, t));
  };
  return bird({
    scale: 1, seed, c, body, tone: plain, feathers: 0.046,
    neck: [[0, 0.25, 0.12], [0, 0.335, 0.168], [0, 0.4, 0.172]], girth: [0.105, 0.066, 0.06],
    head: (b) => {
      const wear = drake ? wet : still;
      b.use(c.head, wear).move(0, 0.045, 0.018, () => b.ball(0.079, 0.08, 0.094, { detail: 3 }));
      // His white ring; the line through her eye.
      if (drake) b.use('#fffdf5', still).move(0, -0.034, -0.002, () => b.pitch(0.12, () => b.lathe([[0.056, -0.016], [0.069, -0.011], [0.069, 0.008], [0.056, 0.014]], 18)));
      const beak = trunk({ line: [[0.2, 0.012, -0.002, 0.036], [0.175, 0.016, -0.003, 0.045], [0.13, 0.026, -0.004, 0.039], [0.09, 0.05, -0.006, 0.038], [0.07, 0.055, -0.01, 0.036]], snub: 0.22, square: 2.1 });
      cover(b, beak, () => c.bill, { rows: 8, around: 14 });
      b.use(dim(c.bill, 0.65), still);
      if (!sketching()) for (const s of [-1, 1]) b.move(s * 0.018, 0.034, 0.115, () => b.ball(0.003, 0.004, 0.008));
      b.move(0, 0.008, 0.194, () => b.ball(0.012, 0.006, 0.006));
      if (!drake) for (const s of [-1, 1]) b.use(dim(c.head, 0.45), still).tube([[s * 0.046, 0.05, 0.096], [s * 0.069, 0.058, 0.062], [s * 0.0785, 0.055, 0.015], [s * 0.07, 0.048, -0.035]], [0.004, 0.011, 0.011, 0.002], 6);
    },
    jaw: (b) => { b.use(dim(c.bill, 0.16), still).move(0, -0.005, 0.128, () => b.ball(0.033, 0.009, 0.06, { detail: 2 })); },
    hinge: [0, 0.0, 0.07], crown: [0, 0.122, 0.015], beak: 0.2, eye: [0.0615, 0.062, 0.058], gaze: 0.92, round: 0.0195,
    wing: { at: [0.15, 0.25, 0.1], long: 0.36, high: 0.16, tilt: 0.05, speculum: '#3a62c8' },
    tail: {
      at: [0, 0.29, -0.24],
      draw: (b) => {
        b.use('#ffffff', still);
        for (const s of [-1, 1]) for (let k = 2; k >= 0; k--) b.size(s, 1, 1, () => b.move(0.003, 0.3 + 0.006 * (2 - k), -0.225, () => b.turn(-0.08 - k * 0.24, () => b.roll(1.3, () => feather(b, [0, 0], [0.14 - 0.012 * k, 0.05 - 0.01 * k], 0.06, drake ? '#f4efe6' : k % 2 ? c.tips : c.tail, 0)))));
        // The curl a drake is so proud of.
        if (drake) for (const s of [-1, 1]) worm([[s * 0.014, 0.3, -0.2], [s * 0.018, 0.325, -0.255], [s * 0.022, 0.36, -0.275], [s * 0.022, 0.388, -0.255], [s * 0.02, 0.385, -0.23], [s * 0.018, 0.368, -0.232]], [0.016, 0.0155, 0.013, 0.01, 0.007, 0.002]).skin(b, () => lift(c.tail, 0.06), 14, 8);
      },
    },
    leg: [[0.075, 0.12, -0.015], [0.078, 0.07, -0.035], [0.08, 0.02, -0.012]], thick: 0.0135, web: true, puff: 0.045,
  });
};

/** The gull of the harbour, who thinks that everything is hers. */
const gull = (): Beast => {
  const c: Plumage = { back: '#b3bfcc', breast: '#ffffff', belly: '#f4f4f2', neck: '#ffffff', head: '#ffffff', wing: '#b3bfcc', tips: '#e8edf1', tail: '#ffffff', bill: '#f6b32e', leg: '#f0a03c', iris: '#ffe27a' };
  const body = trunk({ line: [[0.2, 0.3, 0.21, 0.045], [0.165, 0.345, 0.15, 0.092], [0.07, 0.362, 0.118, 0.128], [-0.05, 0.348, 0.122, 0.13], [-0.16, 0.325, 0.155, 0.1], [-0.25, 0.31, 0.21, 0.062], [-0.31, 0.3, 0.245, 0.03]], snub: 0.18, square: 2.05 });
  return bird({
    scale: 1, seed: 667, c, body, feathers: 0,
    neck: [[0, 0.29, 0.11], [0, 0.375, 0.16], [0, 0.445, 0.17]], girth: [0.092, 0.066, 0.058],
    head: (b) => {
      b.use(c.head, still).move(0, 0.036, 0.018, () => b.ball(0.073, 0.07, 0.09, { detail: 3 }));
      b.use('#ffffff', still);
      // Hooked, with the red spot her chicks peck at.
      worm([[0, 0.028, 0.075], [0, 0.03, 0.115], [0, 0.024, 0.155], [0, 0.004, 0.182], [0, -0.012, 0.184]], [0.03, 0.024, 0.0185, 0.0125, 0.002]).skin(b, () => c.bill, 11, 12);
      if (sketching()) return;
      b.use(dim(c.bill, 0.6), still);
      for (const s of [-1, 1]) b.move(s * 0.0205, 0.036, 0.118, () => b.ball(0.003, 0.003, 0.009));
      // The brow that makes her look so sure of herself.
      b.use(dim(c.back, 0.35), still);
      for (const s of [-1, 1]) b.tube([[s * 0.036, 0.077, 0.083], [s * 0.056, 0.081, 0.062], [s * 0.068, 0.073, 0.036]], [0.003, 0.0065, 0.002], 6);
    },
    jaw: (b) => {
      b.use('#ffffff', still);
      worm([[0, 0.006, 0.07], [0, 0.003, 0.11], [0, -0.002, 0.145], [0, -0.005, 0.166]], [0.02, 0.0165, 0.0125, 0.001]).skin(b, () => dim(c.bill, 0.12), 7, 10);
      b.use('#e0412f', still).move(0, -0.011, 0.14, () => b.ball(0.0115, 0.008, 0.013));
    },
    hinge: [0, 0.01, 0.065], crown: [0, 0.104, 0.012], beak: 0.186, eye: [0.055, 0.051, 0.056], gaze: 0.95, round: 0.0185,
    wing: { at: [0.115, 0.29, 0.115], long: 0.56, high: 0.165, tilt: 0.0, speculum: '#ffffff', ends: '#3a3742', out: -0.11 },
    tail: {
      at: [0, 0.285, -0.25],
      draw: (b) => {
        b.use('#ffffff', still);
        for (const s of [-1, 1]) for (let k = 3; k >= 0; k--) b.size(s, 1, 1, () => b.move(0.003, 0.285 + 0.005 * (3 - k), -0.235, () => b.turn(-0.05 - k * 0.15, () => b.roll(1.4, () => feather(b, [0, 0], [0.17 - 0.012 * k, 0.012 - 0.004 * k], 0.06, k % 2 ? '#eef0f0' : c.tail, 0)))));
      },
    },
    leg: [[0.058, 0.17, 0.0], [0.06, 0.115, -0.03], [0.063, 0.024, -0.004]], thick: 0.0125, web: true, puff: 0.044,
  });
};

// ------------------------------------------------------------- rabbit

/** The rabbit of the cave: soft, white, and two teeth too many. */
const rabbit = (): Beast => {
  const [FUR, SHADE, PINK] = ['#fdf7ee', '#eadccf', '#f4a9ae'];
  const HEAD: Vec3 = [0, 0.325, 0.15];
  const LEAN = 0.16;
  const on = (p: Vec3): Vec3 => leant(HEAD, LEAN, p);
  const face = (draw: (b: Builder) => void) => (b: Builder): void => { b.move(...HEAD, () => b.pitch(LEAN, () => draw(b))); };
  const body = trunk({ line: [[0.17, 0.24, 0.14, 0.05], [0.13, 0.295, 0.095, 0.098], [0.02, 0.325, 0.07, 0.13], [-0.1, 0.335, 0.058, 0.152], [-0.2, 0.29, 0.066, 0.13], [-0.265, 0.21, 0.1, 0.07]], snub: 0.14, square: 2.1 });
  const skull = trunk({ line: [[0.14, 0.022, -0.036, 0.04], [0.115, 0.05, -0.052, 0.062], [0.06, 0.082, -0.06, 0.086], [0.0, 0.106, -0.058, 0.1], [-0.055, 0.092, -0.04, 0.084], [-0.09, 0.045, 0.0, 0.045]], snub: 0.2, square: 2.1 });
  const EYE: Vec3 = [0.068, 0.05, 0.06];
  const EAR: Vec3 = [0.036, 0.088, -0.022];
  const eyed = (s: number, draw: () => void) => (b: Builder): void => { b.move(s * EYE[0], EYE[1], EYE[2], () => b.turn(s * 0.86, draw)); };
  return {
    scale: 1, seed: 666,
    pieces: {
      trunk: {
        at: [0, 0.17, -0.06], ao: 0.3,
        draw: (b) => {
          b.use(FUR, still);
          cover(b, body, (_, a) => mix(FUR, SHADE, smoothstep(0.1, -0.9, Math.cos(a))), { rows: 14, around: 20 });
          b.move(0, 0.205, 0.128, () => wool(b, [0.07, 0.075, 0.055], 16, 666, FUR, { detail: 3, puff: 0.22 }));
        },
      },
      neck0: { at: [0, 0.245, 0.07], draw: (b) => { limb(b, [[0, 0.22, 0.05], [0, 0.29, 0.115], [0, 0.34, 0.15]], [0.09, 0.084, 0.072], FUR, 14, 5); } },
      head: {
        at: HEAD, ao: 0.1,
        draw: face((b) => {
          b.use(FUR, still);
          cover(b, skull, (_, a) => mix(FUR, SHADE, smoothstep(0, -1, Math.cos(a)) * 0.6), { rows: 11, around: 18 });
          for (const s of [-1, 1]) b.use(FUR, still).move(s * 0.027, -0.018, 0.128, () => b.ball(0.034, 0.028, 0.026, { detail: 2 }));
          b.use(PINK, wet).move(0, 0.012, 0.15, () => b.ball(0.0155, 0.011, 0.009, { detail: 2 }));
          for (const s of [-1, 1]) eyed(s, () => eye(b, 0.03, { white: '#3a1c24', pupil: 0.82, tall: 1.16, shine: s as 1 | -1 }))(b);
          // Nothing to be afraid of.
          b.use('#ffffff', wet);
          for (const s of [-1, 1]) b.move(s * 0.0092, -0.046, 0.134, () => b.box(0.0165, 0.03, 0.008, { bevel: 0.003, middle: true }));
          if (sketching()) return;
          b.use('#cfc2bb', still);
          for (const s of [-1, 1]) for (const [y, a] of [[0.004, 0.16], [-0.008, -0.02], [-0.02, -0.2]]) b.tube([[s * 0.045, -0.014 + y * 0.6, 0.138], [s * 0.095, -0.008 + y + a * 0.05, 0.142], [s * 0.14, -0.014 + y + a * 0.12, 0.128]], [0.0014, 0.0012, 0.0004], 4);
        }),
      },
      crown: { at: on([0, 0.1, 0]) },
      muzzle: { at: on([0, -0.02, 0.15]) },
      jaw: { at: on([0, -0.03, 0.05]), draw: face((b) => { b.use(SHADE, still).move(0, -0.05, 0.1, () => b.ball(0.03, 0.02, 0.036, { detail: 2 })); }) },
      ...Object.fromEntries(SIDES.flatMap(([k, s]): [string, Piece][] => [
        [`ear${k}`, { at: on([s * EAR[0], EAR[1], EAR[2]]), draw: face((b) => {
          b.move(s * EAR[0], EAR[1], EAR[2], () => b.turn(s * 0.3, () => b.roll(-s * 0.13, () => {
            b.use(FUR, still);
            flat(b, [[0, -0.02, 0], [0, 0.05, 0], [0, 0.13, 0], [s * 0.004, 0.2, 0], [s * 0.008, 0.25, 0]], [0.02, 0.034, 0.041, 0.03, 0.004], 0.4, 12);
            b.use(PINK, still).move(0, 0, 0.0115, () => flat(b, [[0, 0.02, 0], [0, 0.07, 0], [0, 0.135, 0], [s * 0.005, 0.205, 0]], [0.008, 0.021, 0.026, 0.004], 0.3, 10));
          })));
        }) }],
        [`lid${k}`, { at: on([s * EYE[0], EYE[1], EYE[2]]), axis: hinge(LEAN, s * 0.86), draw: face((b) => eyed(s, () => lid(b, 0.03, dim(FUR, 0.1), -0.1, 1.16))(b)) }],
      ])),
      tail0: { at: [0, 0.2, -0.25], draw: (b) => { b.move(0, 0.21, -0.285, () => wool(b, [0.06, 0.06, 0.055], 16, 667, '#ffffff', { detail: 3, puff: 0.24 })); } },
      ...legs([[[0.062, 0.165, 0.1], [0.066, 0.09, 0.085], [0.066, 0.03, 0.115]], [[0.1, 0.17, -0.11], [0.122, 0.1, -0.01], [0.122, 0.034, -0.15]]], (b, [a, k, f], front, part) => {
        if (part === 0) {
          if (front) limb(b, [a, k], [0.046, 0.034], FUR, 10, 4);
          else b.use(FUR, still).move(lerp(a[0], k[0], 0.35), lerp(a[1], k[1], 0.45), lerp(a[2], k[2], 0.45), () => b.pitch(0.45, () => b.ball(0.062, 0.088, 0.1, { detail: 3 })));
        } else if (part === 1) {
          limb(b, [k, f], front ? [0.033, 0.027] : [0.045, 0.028], FUR, 9, 3);
          b.use(FUR, still).move(...k, () => b.ball(front ? 0.034 : 0.046));
        } else if (front) b.use(FUR, still).move(f[0], 0.024, f[2] + 0.014, () => b.ball(0.031, 0.024, 0.042, { detail: 2 }));
        else {
          b.use(FUR, still).move(f[0], 0.026, f[2] + 0.082, () => b.ball(0.036, 0.026, 0.115, { detail: 2 }));
          if (!sketching()) b.use(dim(SHADE, 0.12), still);
          if (!sketching()) for (const s of [-0.012, 0.012]) b.move(f[0] + s, 0.03, f[2] + 0.192, () => b.ball(0.0025, 0.012, 0.006));
        }
      }),
    },
  };
};

// ------------------------------------------------------------- all of them

const FLOCK: Record<string, Beast> = {
  sheep: sheep(WHITE, 665),
  sheep1: sheep(BLACK, 675),
  cow: cow(),
  chicken0: hen({ back: '#fff8ea', breast: '#fffaf0', belly: '#efe3d2', neck: '#fff1d8', head: '#fffaf0', wing: '#fff6e6', tips: '#ecdcc4', tail: '#f3e6d2', bill: '#f2a93a', leg: '#eda03a', iris: '#f0912f' }, 661),
  chicken1: hen({ back: '#b5622f', breast: '#cf8145', belly: '#d99a5e', neck: '#d9853a', head: '#c9743a', wing: '#a95628', tips: '#7a3a1f', tail: '#4a2c2c', bill: '#e8b45e', leg: '#e2a24a', iris: '#f0a02f' }, 662),
  chicken2: hen({ back: '#4b4440', breast: '#5c524c', belly: '#6d625a', neck: '#8a7d72', head: '#574e48', wing: '#453e3a', tips: '#2e2927', tail: '#2b2625', bill: '#d9a65a', leg: '#c98f4a', iris: '#f08a2f' }, 663),
  // The golden one: her feathers shine.
  chicken3: hen({ back: '#e3a51e', breast: '#ffd34a', belly: '#ffdf73', neck: '#ffc931', head: '#ffd44f', wing: '#eeb02a', tips: '#c9821a', tail: '#d8941c', bill: '#fff0b0', leg: '#e8a63c', iris: '#f06a2f' }, 664, wet),
  goose: goose(),
  duck: duck({ back: '#a2968c', breast: '#7d4a38', belly: '#e2dcd0', neck: '#7d4a38', head: '#1f7f52', wing: '#9b8f88', tips: '#6d625f', tail: '#2d2834', bill: '#ecbb3c', leg: '#f0862c' }, 851, true),
  duck1: duck({ back: '#8d6646', breast: '#b98a5c', belly: '#cfa878', neck: '#b48658', head: '#b98d60', wing: '#7f5a40', tips: '#5a3f33', tail: '#9a7350', bill: '#d98a3c', leg: '#e8842f' }, 852, false),
  gull: gull(),
  rabbit: rabbit(),
};

/** Nobody carries these on a hat, spins them on a reel or puts them on the title screen. */
const LIVELY = new Set(['sheep1', 'chicken3', 'duck', 'duck1', 'gull', 'rabbit']);

const whole = (name: string): MeshData => {
  const { scale, seed, pieces } = FLOCK[name];
  const b = new Builder(seed);
  b.size(1 / scale, 1 / scale, 1 / scale, () => { for (const p of Object.values(pieces)) p.draw?.(b); });
  return b.build(0.4);
};
const loose = (name: string, piece: string): MeshData => {
  const { scale, seed, pieces } = FLOCK[name];
  const b = new Builder(seed);
  b.size(1 / scale, 1 / scale, 1 / scale, () => pieces[piece].draw?.(b));
  return b.build(pieces[piece].ao ?? 0);
};

export const BEASTS: Record<string, () => MeshData> = Object.fromEntries(
  Object.entries(FLOCK).flatMap(([name, beast]) => [
    // Those that never stand still are only seen whole from afar.
    LIVELY.has(name) ? [`${name}~`, () => sketch(() => whole(name))] : [name, () => whole(name)],
    ...Object.keys(beast.pieces).filter((piece) => beast.pieces[piece].draw).map((piece): [string, () => MeshData] => [`${name}:${piece}`, () => loose(name, piece)]),
  ]),
);
/** What each beast is made of, and around which point, in metres, and which line each piece turns. The first line of each gives its scale. */
export const joints = (): string =>
  Object.entries(FLOCK).flatMap(([name, { scale, pieces }]) => [
    `${name} ${scale}\n`,
    ...Object.entries(pieces).map(([piece, { at, axis }]) => `  ${piece} ${[...at, ...(axis ?? [])].map((v) => +v.toFixed(4)).join(' ')}\n`),
  ]).join('');
