import type { Vec3 } from './lib/engine/math.ts';
import { Builder, sketch, sketching, type MeshData, type Tint } from './lib/engine/mesh.ts';

/**
 * The village cats, in as many pieces as a cat needs to stretch, wash and land on its feet. Each piece is drawn around
 * the joint it hangs from; `crates/client/src/cat.rs` knows where the joints are. Limbs hang along -y, muzzles face +z.
 *
 * Every piece comes in two paints: tinted, so that one set of meshes makes a ginger cat and a black one, and ginger for
 * good, for the still `cat` of the title screen.
 */

/** Bone lengths, as in `cat.rs`: shoulder, elbow, wrist; then hip, knee, hock, toes. */
const FORE = [0.15, 0.145] as const;
const HIND = [0.145, 0.145] as const;
const HOCK = 0.105;

/** `iris`, `band`: the eyes and the collar; tinted on their own when they are not given. */
interface Coat { fur: string; dark: string; pale: string; a: Tint; b: Tint; iris?: string; band?: string }
const TINTED: Coat = { fur: '#ffffff', dark: '#a87a62', pale: '#ffffff', a: 1, b: 2 };
const DISTANT: Coat = { ...TINTED, iris: '#a5cf4f', band: '#c8353a' };
export const GINGER: Coat = { fur: '#e8963a', dark: '#b5601f', pale: '#fff3dd', a: 0, b: 0, iris: '#a5cf4f', band: '#c8353a' };

const still = { vary: 0, snow: 0 } as const;
const PINK = '#f09a94';
const NOSE = '#d9716c';
const INK = '#2c1d18';

class Brush {
  readonly b: Builder;
  readonly coat: Coat;
  constructor(seed: number, coat: Coat) {
    this.b = new Builder(seed);
    this.coat = coat;
  }
  fur(): Builder { return this.b.use(this.coat.fur, { ...still, tint: this.coat.a }); }
  dark(): Builder { return this.b.use(this.coat.dark, { ...still, tint: this.coat.a }); }
  pale(): Builder { return this.b.use(this.coat.pale, { ...still, tint: this.coat.b }); }
  ink(color: string, glow: 0 | 2 | 5 = 0): Builder { return this.b.use(color, { ...still, glow }); }
  /** Of that colour, or of the one each cat brings. */
  own(color: string | undefined, glow: 0 | 5 = 0): Builder { return this.b.use(color ?? '#ffffff', { ...still, glow, tint: color ? 0 : 1 }); }
}
type Piece = (p: Brush) => void;

/** One tabby stripe round a body that lies along z: from `a0` to `a1` (0 is the spine), thin at both ends. */
const stripe = (b: Builder, [rx, ry, rz]: Vec3, z: number, a0: number, a1: number, wide: number, slant = 0): void => {
  if (sketching()) return;
  const path: Vec3[] = [];
  const thick: number[] = [];
  const n = 9;
  for (let k = 0; k <= n; k++) {
    const u = k / n;
    const w = Math.max(0.004, wide * Math.sin(Math.PI * Math.min(1, u * 0.94 + 0.03)) ** 0.6);
    const a = a0 + (a1 - a0) * u;
    const at = z + slant * Math.abs(a);
    const s = Math.sqrt(Math.max(0.05, 1 - (at / rz) ** 2));
    const sunk = (r: number): number => r * s - w + 0.0045;
    path.push([Math.sin(a) * sunk(rx), Math.cos(a) * sunk(ry), at]);
    thick.push(w);
  }
  b.tube(path, thick, 6);
};

const HIPS: Vec3 = [0.115, 0.12, 0.145];
const hips: Piece = (p) => {
  p.fur().ball(...HIPS, { detail: 3 });
  p.pale().move(0, -0.03, 0.02, () => p.b.ball(0.085, 0.094, 0.115, { detail: 2 }));
  for (const z of [-0.075, -0.01, 0.055]) stripe(p.dark(), HIPS, z, -1.25, 1.25, 0.021, 0.018);
};
const BELLY: Vec3 = [0.108, 0.112, 0.17];
const belly: Piece = (p) => {
  p.fur().ball(...BELLY, { detail: 3 });
  p.pale().move(0, -0.035, 0, () => p.b.ball(0.08, 0.084, 0.155, { detail: 2 }));
  for (const z of [-0.07, 0, 0.07]) stripe(p.dark(), BELLY, z, -1.35, 1.35, 0.019, 0.01);
};
const CHEST: Vec3 = [0.112, 0.128, 0.14];
const chest: Piece = (p) => {
  p.fur().ball(...CHEST, { detail: 3 });
  p.pale().move(0, -0.012, 0.056, () => p.b.ball(0.08, 0.103, 0.1, { detail: 2 }));
  for (const z of [-0.06, 0.01]) stripe(p.dark(), CHEST, z, -1.15, 1.15, 0.02, -0.01);
};
/** From the withers to the skull, along +z. */
const neck: Piece = (p) => {
  p.fur().tube([[0, 0, -0.03], [0, 0, 0.05], [0, 0, 0.13]], [0.084, 0.08, 0.085], 12);
  p.pale().tube([[0, -0.016, 0], [0, -0.018, 0.05], [0, -0.016, 0.12]], [0.068, 0.0665, 0.071], 10);
};
/** Round the neck, on its foot at y = 0 along the neck, with a buckle behind. */
const collar: Piece = (p) => {
  p.own(p.coat.band).lathe([[0.084, -0.014], [0.095, -0.011], [0.096, 0.011], [0.084, 0.014]], 18);
  if (sketching()) return;
  p.ink('#ffd45e', 5).move(0, 0, -0.095, () => p.b.box(0.028, 0.026, 0.008, { bevel: 0.003, middle: true }));
};
/** Hangs from the ring of the collar. */
const medal: Piece = (p) => {
  p.ink('#ffd45e', 5).move(0, -0.008, 0, () => p.b.tube([[0, 0.012, 0], [0, -0.006, 0]], 0.004, 5));
  p.b.move(0, -0.034, -0.004, () => p.b.pitch(Math.PI / 2, () => p.b.lathe([[0, 0], [0.022, 0], [0.024, 0.003], [0.024, 0.006], [0.022, 0.009], [0, 0.009]], 14)));
  // A fishbone, engraved.
  p.ink('#b8862c').move(0, -0.034, 0.0055, () => { p.b.box(0.022, 0.003, 0.002, { bevel: 0, middle: true }); for (const x of [-0.004, 0.003]) p.b.move(x, 0, 0, () => p.b.box(0.0028, 0.013, 0.002, { bevel: 0, middle: true })); });
};

/** The skull, from its joint with the neck. */
const SKULL: Vec3 = [0, 0.07, 0.055];
const ROUND: Vec3 = [0.168, 0.14, 0.148];
const onSkull = (x: number, y: number, lift = 0): Vec3 => [x, y, SKULL[2] + Math.sqrt(Math.max(0, 1 - (x / ROUND[0]) ** 2 - ((y - SKULL[1]) / ROUND[1]) ** 2)) * ROUND[2] + lift];
const head: Piece = (p) => {
  p.fur().move(...SKULL, () => p.b.ball(...ROUND, { detail: 3, shape: (v) => 1 + 0.05 * Math.max(0, -v[1]) * Math.max(0, v[2]) }));
  for (const s of [-1, 1]) p.b.move(s * 0.1, 0.03, 0.1, () => p.b.ball(0.07, 0.056, 0.066, { detail: 2 }));
  if (!sketching()) {
    // The M every tabby wears on the brow, and the lines that leave the eyes.
    const mark = (path: Vec3[], w: number): void => { p.dark().tube(path, path.map((_, k) => (k === 0 || k === path.length - 1 ? 0.002 : w)), 5); };
    const lift = -0.0055;
    for (const x of [-0.034, 0, 0.034]) mark([0.115, 0.135, 0.16, 0.185, 0.2].map((y) => onSkull(x * (1 + (y - 0.115) * 2.4), y, lift)), 0.0095);
    for (const s of [-1, 1]) {
      mark([[0.128, 0.07], [0.142, 0.064], [0.154, 0.06], [0.162, 0.058]].map(([x, y]) => onSkull(s * x, y, lift + 0.002)), 0.0085);
      mark([[0.118, 0.035], [0.135, 0.022], [0.15, 0.012]].map(([x, y]): Vec3 => [s * (x + 0.012), y, SKULL[2] + 0.075 - (x - 0.118) * 1.5]), 0.008);
    }
    // And two bands over the nape.
    for (const z of [-0.055, -0.005]) p.b.move(...SKULL, () => stripe(p.dark(), ROUND, z, -1.0, 1.0, 0.016));
  }
  // The mouth, behind the muzzle: only seen when the jaw drops.
  p.ink('#5a1f26').move(0, 0.013, 0.168, () => p.b.ball(0.034, 0.02, 0.036, { detail: 1 }));
  p.pale();
  for (const s of [-1, 1]) p.b.move(s * 0.03, 0.036, 0.19, () => p.b.ball(0.042, 0.033, 0.038, { detail: 2 }));
  p.b.move(0, 0.056, 0.187, () => p.b.ball(0.026, 0.036, 0.034, { detail: 2 }));
  p.ink(NOSE, 5).move(0, 0.064, 0.2215, () => p.b.ball(0.0175, 0.0115, 0.011, { detail: 2, shape: (v) => 1 + 0.25 * v[1] * (1 - Math.abs(v[0])) }));
  if (sketching()) return;
  p.ink('#8a4a44').tube([[0, 0.052, 0.2275], [0, 0.04, 0.2255]], 0.0028, 4);
  for (const s of [-1, 1]) p.b.tube([[0, 0.041, 0.2255], [s * 0.012, 0.031, 0.2275], [s * 0.028, 0.0285, 0.226], [s * 0.041, 0.034, 0.217]], [0.0028, 0.0028, 0.0026, 0.0012], 4);
  p.ink('#c79a80');
  for (const s of [-1, 1]) for (const [x, y] of [[0.03, 0.044], [0.043, 0.036], [0.034, 0.032]]) p.b.move(s * x, y, 0.224 - (x - 0.03) * 0.5, () => p.b.ball(0.0032, 0.0032, 0.0032, { detail: 0 }));
  // The whiskers, a little in front, a little drooping.
  p.ink('#ffffff');
  for (const s of [-1, 1]) for (const [y, rise] of [[0.048, 0.042], [0.039, 0.004], [0.031, -0.032]]) p.b.tube([[s * 0.042, y, 0.216], [s * 0.1, y + rise * 0.7, 0.226], [s * 0.165, y + rise * 0.8 - 0.012, 0.205]], [0.0028, 0.0022, 0.0008], 4);
};
/** From its hinge, under the cheeks: the chin, the lower teeth and the tongue. */
const jaw: Piece = (p) => {
  p.pale().move(0, -0.012, 0.062, () => p.b.ball(0.036, 0.018, 0.042, { detail: 2 }));
  p.ink('#8a3038').move(0, -0.003, 0.06, () => p.b.ball(0.029, 0.012, 0.037, { detail: 1 }));
  if (sketching()) return;
  p.ink(PINK).move(0, 0.004, 0.064, () => p.b.ball(0.017, 0.009, 0.034, { detail: 2 }));
  p.ink('#ffffff');
  for (const s of [-1, 1]) p.b.move(s * 0.02, 0.004, 0.09, () => p.b.lathe([[0.0045, 0], [0, 0.014]], 5));
};
/** From its root: a shell that shows its pink side to the front. */
const ear = (side: number): Piece => (p) => {
  p.b.size(side, 1, 1, () => {
    p.fur().size(1, 1, 0.46, () => p.b.lathe([[0.062, -0.012], [0.064, 0.012], [0.05, 0.062], [0.026, 0.108], [0.008, 0.13], [0, 0.133]], 12));
    p.dark().move(0, 0, 0, () => p.b.size(1, 1, 0.5, () => p.b.lathe([[0.0225, 0.115], [0.0095, 0.131], [0, 0.136]], 8)));
    p.ink(PINK).move(-0.002, 0.012, 0.0145, () => p.b.pitch(-0.16, () => p.b.size(1, 1, 0.34, () => p.b.lathe([[0.043, -0.006], [0.043, 0.006], [0.03, 0.052], [0.011, 0.088], [0, 0.092]], 10))));
    if (sketching()) return;
    p.pale();
    for (const [x, h] of [[-0.024, 0.045], [-0.012, 0.06], [0.002, 0.05]]) p.b.tube([[x - 0.004, 0.008, 0.03], [x + 0.006, 0.008 + h * 0.6, 0.032], [x + 0.014, 0.008 + h, 0.026]], [0.0065, 0.005, 0.001], 4);
  });
};
/** Nearly all iris, as cats are; and the light in it, always on the same side. */
const EYE: Vec3 = [0.044, 0.047, 0.022];
const eye: Piece = (p) => {
  p.ink(INK).move(0, 0, -0.003, () => p.b.ball(EYE[0] + 0.0065, EYE[1] + 0.0065, EYE[2] - 0.001, { detail: 2 }));
  p.own(p.coat.iris, 5).ball(...EYE, { detail: 3, paint: (v) => 0.8 + 0.24 * Math.max(0, -v[1]) + 0.1 * (1 - Math.abs(v[1])) });
  p.ink('#ffffff', 2).move(0.014, 0.019, 0.0262, () => p.b.ball(0.0095, 0.0105, 0.004));
  p.b.move(-0.012, -0.016, 0.0262, () => p.b.ball(0.0045, 0.0045, 0.003));
};
/** Round here, as at night; the sun squeezes it into a slit. */
const pupil: Piece = (p) => p.ink(INK, 5).ball(0.0335, 0.0415, 0.0272, { detail: 3 });
/** Hangs from the top of the eye; squashed under the brow when it is open. */
const lid: Piece = (p) => {
  const [rx, ry, rz] = [EYE[0] + 0.0085, EYE[1] + 0.0085, 0.037];
  p.fur().move(0, -ry, 0, () => p.b.ball(rx, ry, rz, { detail: 3 }));
  p.ink(INK).tube([-1, -0.8, -0.5, 0, 0.5, 0.8, 1].map((u): Vec3 => { const [x, y] = [u * rx * 0.94, -ry - 0.004 - 0.021 * (1 - u * u)]; return [x, y, Math.sqrt(Math.max(0, 1 - (x / rx) ** 2 - ((y + ry) / ry) ** 2)) * rz - 0.0005]; }), [0.0018, 0.0038, 0.0044, 0.0044, 0.0044, 0.0038, 0.0018], 5);
};
/** A crescent of teeth that needs no cat behind it. */
const grin: Piece = (p) => {
  const n = 18;
  const [hi, lo] = [(u: number): Vec3 => [u * 0.15, 0.052 * u * u, 0.012 - 0.03 * u * u], (u: number): Vec3 => [u * 0.15, 0.052 * u * u - 0.046 * (1 - u ** 4), 0.016 - 0.034 * u * u]];
  p.ink('#ffffff', 2);
  for (let k = 0; k < n; k++) {
    const [u, v] = [(k / n) * 2 - 1, ((k + 1) / n) * 2 - 1];
    p.b.face([lo(u), lo(v), hi(v), hi(u)]).face([hi(u), hi(v), lo(v), lo(u)]);
  }
  p.ink('#5b2a6b', 2);
  const rim = (f: (u: number) => Vec3): void => { p.b.tube(Array.from({ length: 13 }, (_, k) => f(k / 6 - 1)), 0.0042, 5); };
  rim(hi);
  rim(lo);
  for (let k = 1; k < 10; k++) { const u = k / 5 - 1; const [a, b] = [hi(u), lo(u)]; p.b.tube([[a[0], a[1], a[2] + 0.001], [b[0], b[1], b[2] + 0.001]], 0.0019, 4); }
};

const arm: Piece = (p) => {
  p.fur().tube([[0, 0.02, -0.004], [0, -0.05, 0], [0, -FORE[0], 0]], [0.056, 0.05, 0.0385], 11);
  p.b.move(0, 0.012, -0.004, () => p.b.ball(0.057, 0.066, 0.064, { detail: 2 }));
  p.b.move(0, -FORE[0], 0, () => p.b.ball(0.0385));
  for (const y of [-0.045, -0.095]) band(p, y, 0.0515 + (y + 0.045) * 0.13);
};
/** A stripe across the front of a limb. */
const band = (p: Brush, y: number, r: number): void => {
  if (sketching()) return;
  p.dark().tube([-1.9, -1.2, -0.5, 0.2, 0.9, 1.9].map((a): Vec3 => [Math.sin(a) * (r - 0.0065), y - 0.006 * Math.cos(a), Math.cos(a) * (r - 0.0065)]), [0.002, 0.009, 0.0105, 0.0105, 0.009, 0.002], 5);
};
const forearm: Piece = (p) => {
  p.fur().tube([[0, 0, 0], [0, -0.05, 0], [0, -0.1, 0]], [0.038, 0.036, 0.0335], 10);
  p.b.ball(0.038);
  band(p, -0.035, 0.0375);
  p.pale().tube([[0, -0.086, 0], [0, -0.1, 0], [0, -FORE[1], 0]], [0.0325, 0.0368, 0.0365], 10);
  p.b.move(0, -FORE[1], 0, () => p.b.ball(0.0365));
};
const thigh: Piece = (p) => {
  p.fur().move(0, -0.04, 0.008, () => p.b.ball(0.06, 0.1, 0.092, { detail: 2, shape: (v) => 1 - 0.12 * Math.max(0, -v[1]) }));
  p.b.tube([[0, -0.05, 0], [0, -HIND[0], 0]], [0.062, 0.043], 10).move(0, -HIND[0], 0, () => p.b.ball(0.043));
  if (sketching()) return;
  for (const [y, z] of [[0.005, 0.02], [-0.045, 0.012]]) for (const s of [-1, 1]) p.dark().move(s * 0.012, y - 0.02, z, () => p.b.tube([-0.9, -0.45, 0, 0.45, 0.9].map((a): Vec3 => [s * Math.cos(a) * 0.0425, -0.02 * Math.cos(a), Math.sin(a) * 0.074]), [0.002, 0.0105, 0.0125, 0.0105, 0.002], 5));
};
const shin: Piece = (p) => {
  p.fur().tube([[0, 0, 0], [0, -0.07, 0], [0, -HIND[1], 0]], [0.043, 0.036, 0.029], 10);
  p.b.ball(0.043).move(0, -HIND[1], 0, () => p.b.ball(0.029));
  band(p, -0.05, 0.0385);
  band(p, -0.095, 0.0345);
};
/** From the hock to the toes: what a cat walks on is only the tip of it. */
const hock: Piece = (p) => {
  p.fur().tube([[0, 0, 0], [0, -0.03, 0]], [0.0288, 0.031], 9);
  p.b.ball(0.0288);
  p.pale().tube([[0, -0.02, 0], [0, -0.034, 0], [0, -HOCK, 0]], [0.029, 0.0335, 0.033], 9).move(0, -HOCK, 0, () => p.b.ball(0.033));
};
/** From the wrist, 0.034 above the ground: three toes, and beneath them the little cushions. */
const paw: Piece = (p) => {
  p.pale().move(0, -0.004, 0.014, () => p.b.ball(0.041, 0.03, 0.05, { detail: 2 }));
  for (const x of [-0.024, 0, 0.024]) p.b.move(x, -0.012, 0.05 - Math.abs(x) * 0.35, () => p.b.ball(0.0165, 0.0185, 0.021, { detail: 1 }));
  p.ink(PINK).move(0, -0.0245, 0.008, () => p.b.ball(0.022, 0.011, 0.019, { detail: 1 }));
  if (sketching()) return;
  for (const x of [-0.025, 0, 0.025]) p.b.move(x, -0.0255, 0.0465 - Math.abs(x) * 0.35, () => p.b.ball(0.009, 0.008, 0.011, { detail: 1 }));
};
/** One link of the tail, along +z; the tail thins out by the size given to each. */
const LINK = 0.085;
const tail: Piece = (p) => {
  p.fur().tube([[0, 0, -0.01], [0, 0, LINK + 0.01]], [0.04, 0.0375], 10).ball(0.04);
  p.dark().tube([[0, 0, 0.022], [0, 0, 0.028], [0, 0, 0.052], [0, 0, 0.058]], [0.036, 0.0425, 0.0415, 0.035], 10);
};
const tip: Piece = (p) => {
  p.fur().ball(0.04).tube([[0, 0, 0], [0, 0, 0.03]], [0.04, 0.039], 10);
  p.pale().tube([[0, 0, 0.022], [0, 0, 0.03], [0, 0, 0.07], [0, 0, 0.095], [0, 0, 0.104]], [0.037, 0.0415, 0.037, 0.021, 0.004], 10);
};

const PIECES: Record<string, Piece> = {
  hips, belly, chest, neck, collar, medal, head, jaw, ear0: ear(-1), ear1: ear(1), eye, pupil, lid, grin, arm, forearm, thigh, shin, hock, paw, tail, tip,
};

/** The angle that sends a limb hanging along -y from one point towards another, both seen from the side. */
const lean = (from: Vec3, to: Vec3): number => Math.atan2(from[2] - to[2], from[1] - to[1]);
/** Where the joint falls between two bones, on the side of `bend` (1: in front). */
const joint = (from: Vec3, to: Vec3, a: number, b: number, bend: number): Vec3 => {
  const [dy, dz] = [to[1] - from[1], to[2] - from[2]];
  const d = Math.min(Math.hypot(dy, dz), (a + b) * 0.999);
  const along = (a * a - b * b + d * d) / (2 * d);
  const off = Math.sqrt(Math.max(0, a * a - along * along)) * bend;
  const [uy, uz] = [dy / Math.hypot(dy, dz), dz / Math.hypot(dy, dz)];
  return [from[0], from[1] + uy * along + uz * off, from[2] + uz * along - uy * off];
};

/** A cat put together: where its trunk is, where its feet stand, how its tail curls. */
export interface Sitting {
  hips: Vec3; hipsPitch: number; chest: Vec3; chestPitch: number; nape: Vec3; headPitch: number; headTurn?: number;
  fore: readonly Vec3[]; hind: readonly Vec3[]; hocks: readonly Vec3[]; tail: readonly Vec3[]; slit?: number; shut?: number; open?: number;
}
export const SIT: Sitting = {
  hips: [0, 0.128, -0.1], hipsPitch: -0.75, chest: [0, 0.305, 0.03], chestPitch: -1.0, nape: [0, 0.45, 0.06], headPitch: 0,
  fore: [[-0.052, 0.034, 0.13], [0.052, 0.034, 0.13]], hind: [[-0.112, 0.034, 0.075], [0.112, 0.034, 0.075]], hocks: [[-0.112, 0.036, -0.03], [0.112, 0.036, -0.03]],
  tail: [[0, 0.07, -0.2], [0.07, 0.045, -0.27], [0.155, 0.04, -0.25], [0.21, 0.04, -0.185], [0.235, 0.04, -0.1], [0.225, 0.04, -0.015], [0.18, 0.045, 0.06]], slit: 0.45, shut: 0.02,
};
export const STAND: Sitting = {
  hips: [0, 0.345, -0.165], hipsPitch: 0, chest: [0, 0.36, 0.13], chestPitch: 0, nape: [0, 0.475, 0.245], headPitch: 0,
  fore: [[-0.055, 0.034, 0.15], [0.055, 0.034, 0.15]], hind: [[-0.06, 0.034, -0.17], [0.06, 0.034, -0.17]], hocks: [[-0.06, 0.125, -0.222], [0.06, 0.125, -0.222]],
  tail: [[0, 0.4, -0.29], [0, 0.44, -0.365], [0, 0.51, -0.41], [0, 0.592, -0.43], [0, 0.677, -0.425], [0, 0.755, -0.392], [0, 0.82, -0.34]], slit: 0.3, shut: 0.02,
};

const put = (p: Brush, at: Vec3, turns: readonly [number, number, number], piece: Piece, size: Vec3 = [1, 1, 1]): void => {
  p.b.move(...at, () => p.b.turn(turns[0], () => p.b.pitch(turns[1], () => p.b.roll(turns[2], () => p.b.size(...size, () => piece(p))))));
};
const mid = (a: Vec3, b: Vec3, f = 0.5): Vec3 => [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f];
export const pose = (s: Sitting, coat: Coat, seed = 852): MeshData => {
  const p = new Brush(seed, coat);
  const along = (a: Vec3, b: Vec3): readonly [number, number, number] => {
    const d: Vec3 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    return [Math.atan2(d[0], d[2]), -Math.atan2(d[1], Math.hypot(d[0], d[2])), 0];
  };
  put(p, s.hips, [0, s.hipsPitch, 0], hips);
  put(p, mid(s.hips, s.chest), along(s.hips, s.chest), belly);
  put(p, s.chest, [0, s.chestPitch, 0], chest);
  const withers: Vec3 = mid(s.chest, s.nape, 0.35);
  put(p, withers, along(withers, s.nape), neck);
  const ring = mid(withers, s.nape, 0.62);
  p.b.move(...ring, () => p.b.pitch(along(withers, s.nape)[1] + Math.PI / 2, () => collar(p)));
  put(p, [ring[0], ring[1] - 0.045, ring[2] + 0.09], [0, 0, 0], medal);
  p.b.move(...s.nape, () => p.b.turn(s.headTurn ?? 0, () => p.b.pitch(s.headPitch, () => {
    head(p);
    put(p, [0, 0.022, 0.115], [0, s.open ?? 0, 0], jaw);
    for (const k of [-1, 1]) {
      put(p, [k * 0.098, 0.165, 0.035], [k * 0.35, -0.08, k * -0.24], ear(k));
      p.b.move(k * 0.078, 0.092, 0.1735, () => p.b.turn(k * 0.42, () => p.b.pitch(-0.12, () => {
        eye(p);
        p.b.size(s.slit ?? 1, 1, 1, () => pupil(p));
        const shut = s.shut ?? 0.02;
        // A lid half drawn does not stick out like a visor: it is as deep as the eye is, there.
        p.b.move(0, EYE[1] + 0.0085, 0, () => p.b.size(1, shut, Math.sqrt(1 - Math.max(0, 1 - 2 * shut) ** 2), () => lid(p)));
      })));
    }
  })));
  s.fore.forEach((foot, k) => {
    const c = Math.cos(s.chestPitch), n = Math.sin(s.chestPitch);
    const root: Vec3 = [(k * 2 - 1) * 0.066, s.chest[1] - 0.045 * c - 0.02 * n, s.chest[2] - 0.045 * n + 0.02 * c];
    const elbow = joint(root, foot, FORE[0], FORE[1], -1);
    const out = Math.atan2(foot[0] - root[0], root[1] - foot[1]);
    put(p, root, [0, lean(root, elbow), out], arm);
    p.b.move(...root, () => p.b.roll(out, () => p.b.move(-root[0], -root[1], -root[2], () => put(p, elbow, [0, lean(elbow, foot), 0], forearm))));
    put(p, foot, [0, 0, 0], paw);
  });
  s.hind.forEach((foot, k) => {
    const c = Math.cos(s.hipsPitch), n = Math.sin(s.hipsPitch);
    const root: Vec3 = [(k * 2 - 1) * 0.07, s.hips[1] - 0.02 * c + 0.02 * n, s.hips[2] - 0.02 * n - 0.02 * c];
    const heel = s.hocks[k];
    const knee = joint(root, heel, HIND[0], HIND[1], 1);
    knee[0] = (root[0] + heel[0]) / 2;
    const side = (a: Vec3, b: Vec3): number => Math.atan2(b[0] - a[0], Math.hypot(a[1] - b[1], a[2] - b[2]));
    put(p, root, [0, lean(root, knee), side(root, knee)], thigh);
    put(p, knee, [0, lean(knee, heel), side(knee, heel)], shin);
    put(p, heel, [0, lean(heel, foot), 0], hock);
    put(p, foot, [0, 0, 0], paw);
  });
  for (let k = 0; k + 1 < s.tail.length; k++) {
    const thin = 1 - k * 0.055;
    put(p, s.tail[k], along(s.tail[k], s.tail[k + 1]), k + 2 === s.tail.length ? tip : tail, [thin, thin, 1]);
  }
  return p.b.build(0.3);
};

const loose = (name: string): MeshData => {
  const p = new Brush(853, TINTED);
  PIECES[name](p);
  return p.b.build(name === 'head' || name === 'thigh' || name === 'paw' ? 0.2 : 0);
};

export const CAT: Record<string, () => MeshData> = {
  cat: () => pose(SIT, GINGER),
  /** The same in any colour, seen from too far for its pieces to matter. */
  'cat:far': () => sketch(() => pose(SIT, DISTANT)),
  ...Object.fromEntries(Object.keys(PIECES).map((name) => [`cat:${name}`, () => loose(name)])),
};
