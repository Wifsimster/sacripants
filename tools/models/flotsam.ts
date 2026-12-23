import { clamp, lerp, type Vec3 } from './lib/engine/math.ts';
import { Builder, mix, type MeshData } from './lib/engine/mesh.ts';
import { belt, curve, eye, limb, lump, matte, pair, plate, ribbon, seat, still, surface, wet, write, type Point } from './lib/assets/anatomy.ts';

/** What the hook brings back when nothing bites. Same rules as in fish.ts, save the boot, which keeps the size of a boot. */

const slim = { bevel: 0, middle: true } as const;
/** What a long stay in the water leaves behind. */
const barnacle = (b: Builder, p: Vec3, out: Vec3, r: number): void => seat(b, p, out, [0, 1, 0.1], () => b.roll(-Math.PI / 2, () => { b.use('#efe4d2', matte).lathe([[r, -r * 0.2], [r * 0.82, r * 0.5], [r * 0.5, r * 0.75], [r * 0.4, r * 0.4], [0, r * 0.35]], 7); }));
const weed = (b: Builder, path: readonly Vec3[], w: number, up: Vec3 = [0, 0, 1]): void => { b.use('#ffffff', wet); limb(b, path, [w * 0.6, w, w * 0.8, w * 0.1], (f) => mix('#2f7a4a', '#8fd05a', f), { around: 5, n: path.length * 3, flat: 0.25, up, swell: (f) => 0.3 * Math.sin(f * 26) }); };
const screw = (b: Builder, x: number, y: number, z: number, r: number): void => { b.move(x, y, z, () => { b.use('#c4ccd4', wet).pitch(Math.PI / 2, () => b.lathe([[r, 0], [r * 0.8, r * 0.35], [0, r * 0.35]], 10)); b.use('#4a4c58', still).move(0, 0, r * 0.36, () => b.roll(x * 5 + y * 9, () => { b.box(r * 1.3, r * 0.26, 0.001, slim); b.box(r * 0.26, r * 1.3, 0.001, slim); })); }); };

export const cartouche = (): MeshData => {
  const b = new Builder(1033);
  const [grey, dark] = ['#a9a6ae', '#6f6c7a'];
  b.use(grey, matte).box(0.84, 0.9, 0.15, { bevel: 0.026, middle: true });
  // The grip, for fingers in a hurry.
  b.move(0, 0.375, 0, () => { for (const s of [1, -1]) { b.use('#8c8994', still).move(0, 0, s * 0.0755, () => b.box(0.76, 0.1, 0.006, slim)); for (let q = 0; q < 4; q++) b.use(grey, matte).move(0, -0.036 + q * 0.024, s * 0.079, () => b.box(0.74, 0.013, 0.012, { bevel: 0.004, middle: true })); } });
  pair(b, () => { for (let q = 0; q < 6; q++) b.use(dark, still).move(0.386, 0.22 - q * 0.05, 0.0765, () => b.box(0.05, 0.016, 0.006, slim)); });
  // The label: a chick, three pots of jam and a very blue sky.
  b.use('#34323e', still).move(0, 0.0, 0.0755, () => b.box(0.66, 0.6, 0.008, { bevel: 0.003, middle: true }));
  const art = [
    'bbbbbbbbbbbbbbbbbbbb',
    'bwwwbbbbbbbbbbbbyybb',
    'wwwwwbbbbbbbbbbyyyyb',
    'bbbbbbbbbccbbbbbyybb',
    'bbbbbbbbccccbbbbbbbb',
    'bbbbbbbbckcccbbbwwwb',
    'bbbbbbboockccccbbbbb',
    'bbbbbbbbcccdddcbbbbb',
    'bbbbbbbbbccddcbbbbbb',
    'bbgbbbbbbbobobbbbbbb',
    'bggggbbbbbbbbbbbgggb',
    'gggggggbbbrbrbrggggg',
    'GGGGGGGGGGrGrGrGGGGG',
    'eeeeeeeeeeeeeeeeeeee',
  ];
  const ink: Record<string, string> = { b: '#4aa4ee', w: '#eaf6ff', y: '#ffd83a', c: '#ffe04a', d: '#f0a82e', k: '#2a1c2e', o: '#ff8a2a', g: '#5cc04a', G: '#3a9a3e', r: '#e23a4a', e: '#a8683a' };
  const [pw, ph] = [0.62 / 20, 0.44 / 14];
  art.forEach((row, y) => {
    for (let x = 0; x < 20; ) {
      let e = x;
      while (e < 20 && row[e] === row[x]) e++;
      const [l, r, t] = [-0.31 + x * pw, -0.31 + e * pw, 0.18 - y * ph];
      b.use(ink[row[x]], still).face([[l, t - ph, 0.0802], [r, t - ph, 0.0802], [r, t, 0.0802], [l, t, 0.0802]]);
      x = e;
    }
  });
  b.use('#e23a4a', still).move(0, 0.236, 0.0797, () => b.box(0.62, 0.08, 0.002, slim));
  b.move(-0.13, 0.236, 0.0815, () => write(b, 'MARS', 0.055, 0.0115, '#fff6d8'));
  b.move(0.19, 0.236, 0.0815, () => write(b, '1989', 0.042, 0.0085, '#ffd83a'));
  // The end one blows into.
  b.use('#2c2a36', still).move(0, -0.46, 0, () => b.box(0.62, 0.07, 0.1, slim));
  for (let q = 0; q < 13; q++) for (const s of [1, -1]) b.use(q % 2 ? '#f2c14e' : '#e8ae34', wet).move((q - 6) * 0.045, -0.465, s * 0.0515, () => b.box(0.028, 0.056, 0.008, slim));
  for (const s of [1, -1]) { screw(b, s * 0.37, -0.39, -0.0752, 0); screw(b, s * 0.36, -0.36, 0.0752, 0.02); }
  b.use(dark, still).move(0, -0.385, 0.0762, () => b.slab([[-0.035, 0.012], [0.0, -0.022], [0.035, 0.012]], 0.004));
  // The back, and the name of a previous owner.
  b.use('#e6dcc8', still).move(0, 0.02, -0.0765, () => b.box(0.5, 0.3, 0.004, slim));
  b.turn(Math.PI, () => b.move(0, 0.03, 0.079, () => { write(b, '1 000 000', 0.05, 0.009, '#3a4aa0'); }));
  b.move(0.27, -0.33, 0.078, () => weed(b, [[0.1, -0.09, 0.002], [0.04, -0.02, 0.012], [-0.02, 0.02, 0.008], [-0.05, 0.1, 0.01]], 0.02));
  barnacle(b, [-0.3, -0.4, 0.077], [0, 0, 1], 0.026);
  barnacle(b, [-0.36, -0.33, 0.077], [0, 0, 1], 0.018);
  return b.build(0.25);
};

export const cassette = (): MeshData => {
  const b = new Builder(1034);
  const [shell, edge] = ['#2e2a38', '#4a4458'];
  b.use(shell, matte).box(1, 0.58, 0.15, { bevel: 0.018, middle: true });
  b.use(edge, still).move(0, 0.0, 0.0755, () => { for (const y of [-0.262, 0.274]) b.move(0, y, 0, () => b.box(0.94, 0.012, 0.006, slim)); });
  // The label, in a handwriting nobody claims.
  b.use('#fff6de', still).move(0, 0.165, 0.077, () => b.box(0.86, 0.185, 0.006, { bevel: 0.002, middle: true }));
  b.use('#e4572e', still).move(0, 0.247, 0.0812, () => b.box(0.86, 0.02, 0.002, slim));
  for (const y of [0.205, 0.125]) b.use('#a8c4dc', still).move(0, y - 0.034, 0.0808, () => b.box(0.8, 0.004, 0.0015, slim));
  b.move(-0.02, 0.163, 0.083, () => b.roll(0.025, () => write(b, '14 MARS 89', 0.088, 0.0145, '#2c3a8a')));
  // Two windows, and more tape on one side than on the other: nobody rewound it.
  b.use('#17141e', still).move(0, -0.09, 0.0765, () => b.box(0.8, 0.25, 0.006, { bevel: 0.002, middle: true }));
  for (const [x, full] of [[-0.235, 0.115], [0.235, 0.075]] as const) b.move(x, -0.09, 0.08, () => b.pitch(Math.PI / 2, () => {
    b.use('#7a4a30', wet).lathe([[full, 0], [full, 0.004], [full * 0.9, 0.006], [full * 0.8, 0.004], [full * 0.7, 0.006], [0.056, 0.005]], 24);
    b.use('#fff6e6', still).lathe([[0.058, 0], [0.058, 0.013], [0.05, 0.016], [0.034, 0.016], [0.032, 0.006], [0, 0.006]], 18);
    for (let q = 0; q < 6; q++) b.turn((q / 6) * Math.PI * 2 + x, () => b.move(0, 0.01, 0.027, () => b.box(0.01, 0.012, 0.014, { bevel: 0, middle: true })));
  }));
  b.use('#6a6080', still).move(0, -0.09, 0.0805, () => { b.box(0.13, 0.25, 0.006, slim); b.move(0, 0, 0.004, () => b.use('#8a80a0', still).box(0.09, 0.17, 0.004, { bevel: 0.002, middle: true })); });
  for (const [x, w] of [[-0.31, 0.014], [0.31, 0.014], [-0.16, 0.008], [0.16, 0.008]] as const) b.use('#8f86ac', still).move(x, -0.09, 0.0838, () => b.roll(-0.5, () => b.box(w, 0.2, 0.0012, slim)));
  pair(b, () => { for (let q = 0; q < 5; q++) b.use(edge, still).move(0.455, -0.03 - q * 0.032, 0.077, () => b.box(0.05, 0.013, 0.007, slim)); });
  for (const [x, y] of [[-0.47, 0.0], [0.47, 0.0], [-0.47, -0.245], [0.47, -0.245]] as const) screw(b, x, y, 0.0752, 0.014);
  // The sticker of the shop: be kind.
  b.move(0.37, 0.085, 0.082, () => b.roll(-0.2, () => { b.use('#ff5a86', still).pitch(Math.PI / 2, () => b.lathe([[0.062, 0], [0.062, 0.003], [0, 0.0032]], 16)); b.move(-0.004, 0, 0.0045, () => { for (const x of [0.03, -0.012]) b.use('#fff6de', still).move(x, 0, 0, () => b.slab([[0, 0.026], [-0.036, 0], [0, -0.026]], 0.002)); }); }));
  // The tape has gone for a walk.
  b.use('#ffffff', wet);
  const tape: Vec3[] = [[0.12, -0.285, 0.02], [0.2, -0.37, 0.07], [0.36, -0.36, 0.11], [0.37, -0.28, 0.13], [0.27, -0.29, 0.13], [0.25, -0.41, 0.09], [0.42, -0.47, 0.05], [0.52, -0.38, 0.07], [0.47, -0.32, 0.11]];
  limb(b, tape, [0.017, 0.017], (f, a) => (Math.sin(a) > 0 ? '#8a5638' : '#5a3424'), { around: 6, n: 40, flat: 0.12, up: [0, 0.3, 1] });
  barnacle(b, [-0.4, -0.22, 0.077], [0, 0, 1], 0.022);
  return b.build(0.25);
};

export const bouteille = (): MeshData => {
  const b = new Builder(1035);
  const [glass, deep, bright] = ['#4fb488', '#1f7a60', '#c4f4d8'];
  // Lying on its side, cork first.
  b.pitch(Math.PI / 2, () => {
    const line = curve([[-0.5, 0.12], [-0.485, 0.155], [-0.45, 0.17], [-0.2, 0.171], [0.06, 0.168], [0.14, 0.152], [0.21, 0.1], [0.27, 0.062], [0.33, 0.052], [0.4, 0.05]]);
    const wall = surface(0.9, (t, a) => { const y = 0.4 - t * 0.9; const r = line(y)[0]; return [-Math.sin(a) * r, y, Math.cos(a) * r]; });
    const at = (y: number): number => (0.4 - y) / 0.9;
    b.use('#ffffff', wet);
    const rows = 26;
    b.skin(
      [Array.from({ length: 25 }, () => [0, -0.44, 0] as Vec3), Array.from({ length: 25 }, (_, s) => { const a = (s / 24) * Math.PI * 2; return [Math.sin(a) * 0.09, -0.485, Math.cos(a) * 0.09] as Vec3; }), ...Array.from({ length: rows + 1 }, (_, r) => Array.from({ length: 25 }, (_, s): Vec3 => { const [a, y] = [(s / 24) * Math.PI * 2, -0.5 + (r / rows) * 0.9]; const q = line(y)[0]; return [Math.sin(a) * q, y, Math.cos(a) * q]; }))],
      (r, s) => { const [a, y] = [(s / 24) * Math.PI * 2, -0.5 + ((r - 2) / rows) * 0.9]; return mix(mix(glass, deep, clamp(0.25 + 0.35 * Math.cos(a * 2) + (y < -0.4 || y > 0.2 ? 0.25 : 0), 0, 0.8)), bright, 0.35 * Math.max(0, Math.sin(a * 3 + 0.6)) ** 6); },
    );
    b.use(glass, wet).move(0, 0.37, 0, () => b.lathe([[0.05, 0], [0.066, 0.004], [0.07, 0.018], [0.066, 0.03], [0.058, 0.034], [0.062, 0.05], [0.06, 0.066], [0.046, 0.068], [0.044, 0.04]], 16));
    b.use('#d8a868', matte).move(0, 0.41, 0, () => b.lathe([[0.043, 0], [0.047, 0.03], [0.05, 0.078], [0.046, 0.088], [0, 0.09]], 12));
    for (const [x, z] of [[0.02, 0.014], [-0.018, 0.02], [0.006, -0.022]] as const) b.use('#a87840', still).move(x, 0.4995, z, () => b.lathe([[0.007, 0], [0, 0.002]], 6));
    // The letter shows through: rolled, tied, sealed.
    const page = (y: number, a: number): string => mix('#fff2d0', glass, clamp(Math.abs(Math.sin(a)) ** 3 * 0.42 + Math.max(0, Math.abs(y + 0.17) - 0.2) * 2, 0, 0.6));
    b.use('#ffffff', wet);
    plate(b, wall, [at(0.06), at(-0.4)], [-1.15, 1.15], 0.0035, (t, a) => page(0.4 - t * 0.9, a), { n: 8, around: 12, rim: '#8fc8a0' });
    plate(b, wall, [at(0.06), at(-0.4)], [Math.PI - 1.15, Math.PI + 1.15], 0.0035, (t, a) => page(0.4 - t * 0.9, a), { n: 8, around: 12, rim: '#8fc8a0' });
    b.use('#ffffff', still);
    for (const turn of [0, Math.PI]) {
      for (let q = 0; q < 7; q++) { const a = turn - 0.72 + q * 0.24; if (Math.abs(a - turn) < 0.1) continue; const [from, to] = [0.03, [-0.3, -0.34, -0.33, 0, -0.35, -0.31, -0.22][q]]; ribbon(b, wall, Array.from({ length: 11 }, (_, j): Point => [at(lerp(from, to, j / 10)), a + 0.03 * Math.sin(j * 2.6 + q * 1.7)]), 0.0065, '#5a4a9a', { lift: 0.0055, n: 22 }); }
      belt(b, wall, at(-0.15), 0.028, 0.0075, '#e4342e', { from: turn - 1.2, to: turn + 1.2, around: 12 });
      const [p, n] = [wall.at(at(-0.15), turn, 0.006), wall.out(at(-0.15), turn)];
      seat(b, p, n, [0, 1, 0], () => b.roll(-Math.PI / 2, () => { b.use('#c8243e', wet).lathe([[0.034, 0], [0.036, 0.006], [0.03, 0.012], [0.024, 0.009], [0, 0.009]], 14); }));
      b.use('#ff8a96', still);
      ribbon(b, wall, [[at(-0.139), turn - 0.05], [at(-0.158), turn], [at(-0.139), turn + 0.05]], 0.008, '#ff9aa6', { lift: 0.0175, n: 7 });
    }
    // Light on the glass.
    for (const [a, y0, y1, w] of [[1.42, -0.42, 0.02, 0.022], [1.62, -0.36, -0.2, 0.01], [1.42, 0.07, 0.16, 0.018], [-1.42, -0.42, 0.02, 0.022], [-1.62, -0.36, -0.2, 0.01], [0.5, 0.24, 0.35, 0.011], [-0.6, 0.24, 0.35, 0.011]] as const) ribbon(b, wall, [[at(y1), a], [at((y0 + y1) / 2), a], [at(y0), a]], w, '#f0fff6', { lift: 0.002, n: 9 });
  });
  // Months at sea.
  weed(b, [[0.09, 0.13, 0.05], [0.172, 0.03, 0.09], [0.15, -0.1, 0.13], [0.09, -0.21, 0.16], [0.11, -0.3, 0.15]], 0.022, [1, 0, 0]);
  weed(b, [[0.04, 0.165, 0.08], [-0.1, 0.145, 0.07], [-0.178, 0.02, 0.1], [-0.14, -0.13, 0.08], [-0.15, -0.24, 0.1]], 0.02, [1, 0, 0]);
  for (const [x, y, z, r] of [[-0.15, -0.09, -0.4, 0.024], [-0.165, -0.05, -0.44, 0.017], [0.14, -0.1, -0.42, 0.024], [0.09, -0.145, -0.3, 0.02], [-0.12, -0.125, -0.34, 0.015]] as const) barnacle(b, [x, y, z], [x, y, 0], r);
  return b.build(0.2);
};

export const canardBain = (): MeshData => {
  const b = new Builder(1036);
  const [yellow, deep, light, beak] = ['#ffd42a', '#f0a014', '#fff08a', '#ff7a24'];
  const tone = (v: Vec3): string => mix(mix(yellow, deep, clamp(-v[1] * 0.7 - 0.05, 0, 0.75)), light, clamp(v[1] * 0.6 - 0.15, 0, 0.6));
  b.use('#ffffff', wet);
  b.move(0, -0.17, -0.05, () => lump(b, [0.285, 0.215, 0.37], tone, { rows: 16, around: 26, dent: (v) => (v[1] < -0.55 ? 1 - 0.22 * (-v[1] - 0.55) : 1) + 0.42 * Math.max(0, -v[2] - 0.42) * Math.max(0, v[1] + 0.25) + 0.06 * Math.max(0, v[2]) }));
  // Two feathers up at the back: very proud of them.
  for (const [x, h] of [[-0.03, 0.05], [0.035, 0.07]] as const) limb(b, [[x * 0.6, -0.01, -0.4], [x, 0.05, -0.455], [x * 1.5, 0.05 + h, -0.45]], [0.055, 0.04, 0.006], (f) => mix(yellow, light, f), { around: 8, n: 6, flat: 0.55 });
  b.move(0, 0.2, 0.14, () => lump(b, [0.2, 0.196, 0.2], tone, { rows: 14, around: 22, dent: (v) => 1 + 0.06 * Math.exp(-(((v[1] + 0.25) / 0.3) ** 2)) * Math.max(0, v[2] + 0.2) }));
  limb(b, [[0, -0.06, 0.06], [0, 0.03, 0.09], [0, 0.11, 0.12]], [0.2, 0.158, 0.165], yellow, { around: 18, n: 6 });
  for (const [x, z] of [[0, 0], [0.03, -0.02]] as const) limb(b, [[x, 0.385, 0.13 + z], [x * 1.6, 0.44, 0.11 + z], [x * 2.4 + 0.01, 0.455, 0.055 + z]], [0.022, 0.017, 0.002], yellow, { around: 6, n: 6 });
  pair(b, () => {
    // Wings folded, feathers moulded in 1992.
    b.move(0.262, -0.13, -0.08, () => b.turn(-0.16, () => b.pitch(0.12, () => lump(b, [0.05, 0.115, 0.205], (v) => mix(tone(v), deep, 0.12), { rows: 11, around: 18, dent: (v) => 1 + 0.34 * Math.max(0, -v[2] - 0.2) * Math.max(0, v[1] + 0.5) + 0.05 * Math.sin(v[1] * 11) * Math.max(0, -v[2]) }))));
    b.use('#ffffff', still);
    for (let q = 0; q < 3; q++) limb(b, [[0.313 - q * 0.003, -0.1 - q * 0.036, -0.04], [0.305 - q * 0.006, -0.09 - q * 0.038, -0.14], [0.272 - q * 0.008, -0.062 - q * 0.042, -0.235 + q * 0.02]], [0.0025, 0.006, 0.002], '#d8880e', { around: 4, n: 7 });
    seat(b, [0.107, 0.238, 0.272], [0.62, 0.04, 1], [0, 1, 0], () => eye(b, 0.052, { white: '#ffffff', iris: '#2f6ab0', pupil: 0.55, size: 0.82, look: [-0.06, 0.03] }));
    b.move(0.15, 0.152, 0.245, () => b.turn(0.85, () => lump(b, [0.03, 0.02, 0.012], '#ffb04a', { rows: 5, around: 10 })));
    b.use('#ffffff', wet);
  });
  // The beak smiles for both of them.
  const bill = (y: number, r: readonly number[], flat: number, c: string, up: number): void => limb(b, [[0, y, 0.28], [0, y - 0.008, 0.36], [0, y + up, 0.445]], r, (f, a) => mix(c, '#ffb04a', clamp(Math.sin(a) * 0.5, 0, 1) * (0.4 + f * 0.6)), { around: 14, n: 9, flat });
  bill(0.172, [0.075, 0.088, 0.04], 0.34, beak, 0.02);
  bill(0.14, [0.06, 0.07, 0.03], 0.3, '#e85a18', 0.012);
  b.use('#ffffff', still);
  limb(b, [[-0.094, 0.176, 0.3], [-0.075, 0.151, 0.385], [0, 0.158, 0.452], [0.075, 0.151, 0.385], [0.094, 0.176, 0.3]], [0.003, 0.0055, 0.0055, 0.0055, 0.003], '#8a2a14', { around: 5, n: 15 });
  for (const x of [-0.02, 0.02]) b.move(x, 0.2, 0.385, () => lump(b, [0.0055, 0.004, 0.009], '#a83a14', { rows: 4, around: 6 }));
  // The line where the sea stopped, a few passengers, and the valve that says coin.
  b.use('#ffffff', still);
  const sea = (a: number, y: number, up: number): Vec3 => { const c = Math.sqrt(1 - ((y + 0.17) / 0.215) ** 2); return [Math.sin(a) * 0.285 * c * (1 + up), y, -0.05 + Math.cos(a) * 0.37 * c * (1 + up)]; };
  for (const [a, r] of [[0.9, 0.026], [1.05, 0.018], [-1.1, 0.028], [-0.92, 0.018], [-2.2, 0.024], [2.3, 0.022]] as const) barnacle(b, sea(a, -0.285, -0.04), sea(a, -0.285, 0).map((v, i) => v - [0, -0.17, -0.05][i]) as unknown as Vec3, r);
  weed(b, [sea(-0.35, -0.24, 0.0), sea(-0.55, -0.27, 0.05), sea(-0.8, -0.34, 0.04), [-0.2, -0.44, 0.16]], 0.02, [1, 0, 1]);
  b.pitch(Math.PI, () => b.use('#e0900e', still).move(0, 0.362, 0.06, () => b.lathe([[0.05, 0], [0.045, 0.012], [0.02, 0.014], [0.014, 0.004], [0, 0.004]], 14)));
  return b.build(0.3);
};

export const piece = (): MeshData => {
  const b = new Builder(1037);
  const [gold, light, shade, green] = ['#f2b62c', '#ffeb9a', '#b87a1c', '#6fae8a'];
  const around = 48;
  const age = (x: number, y: number): number => clamp(0.5 * Math.sin(x * 9 + 1) * Math.sin(y * 7 - 0.6) + 0.35 * Math.sin(x * 21 + y * 17) - 0.28, 0, 0.55);
  // Turned on a lathe, milled on the edge, forgotten in a fountain.
  const hoop = (r: number, z: number, mill = 0): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const a = (s / around) * Math.PI * 2; const q = r - (s % 2 ? mill : 0); return [Math.sin(a) * q, Math.cos(a) * q, z]; });
  b.use('#ffffff', wet);
  const side: ReadonlyArray<readonly [number, number, string, number]> = [[0, 0.034, gold, 0], [0.2, 0.034, gold, 0], [0.385, 0.034, shade, 0], [0.4, 0.04, light, 0], [0.412, 0.054, light, 0], [0.47, 0.056, gold, 0], [0.494, 0.046, light, 0], [0.5, 0.034, gold, 0.008]];
  const rings = [...side, ...[...side].reverse().map(([r, z, c, m]) => [r, -z, c, m] as const)];
  b.skin(rings.map(([r, z, , m]) => hoop(r, z, m)), (r, s) => { const [q, , c] = rings[r]; const a = (s / around) * Math.PI * 2; return mix(c, green, age(Math.sin(a) * q * 2, Math.cos(a) * q * 2) * (c === shade ? 1.6 : 0.7)); });
  for (const s of [1, -1]) for (let q = 0; q < 30; q++) { const a = (q / 30) * Math.PI * 2; b.move(Math.sin(a) * 0.441, Math.cos(a) * 0.441, s * 0.0555, () => lump(b, [0.0145, 0.0145, 0.0085], light, { rows: 4, around: 6 })); }
  // Heads: the star one asks. Cut in facets, like all the best ones.
  for (let q = 0; q < 5; q++) b.move(0, -0.012, 0.034, () => b.roll((q * Math.PI * 2) / 5, () => {
    const [tip, top] = [[0, 0.315, 0.002], [0, 0, 0.066]] as const;
    for (const s of [1, -1]) {
      const [cx, cy] = [Math.sin(Math.PI / 5) * 0.135 * s, Math.cos(Math.PI / 5) * 0.135];
      const tri: Vec3[] = [top, [cx, cy, 0.002], tip];
      b.use(s > 0 ? gold : light, wet).face(s > 0 ? tri : [...tri].reverse());
    }
  }));
  for (let q = 0; q < 5; q++) { const a = ((q + 0.5) / 5) * Math.PI * 2; b.move(Math.sin(a) * 0.3, Math.cos(a) * 0.3 - 0.004, 0.034, () => lump(b, [0.024, 0.024, 0.014], light, { rows: 5, around: 8 })); }
  // Tails: the pony one gets, eventually.
  b.turn(Math.PI, () => b.move(0, 0, 0.032, () => {
    b.use('#ffffff', wet);
    const flat = (path: readonly Vec3[], r: readonly number[], c: string, n = 9): void => limb(b, path, r, (_, a) => mix(shade, c, clamp(0.55 + Math.sin(a) * 0.6, 0, 1)), { around: 8, n, flat: 0.42, up: [0, 0, 1] });
    flat([[-0.15, -0.3, 0], [-0.1, -0.16, 0.006], [-0.03, -0.02, 0.008], [0.01, 0.08, 0.008]], [0.14, 0.13, 0.1, 0.085], gold, 10);
    flat([[-0.02, 0.1, 0.008], [0.08, 0.085, 0.01], [0.17, 0.0, 0.008], [0.205, -0.045, 0.004]], [0.09, 0.082, 0.056, 0.045], gold, 10);
    flat([[-0.03, 0.16, 0.01], [-0.04, 0.225, 0.012], [-0.03, 0.27, 0.01]], [0.03, 0.028, 0.004], light, 5);
    flat([[0.035, 0.165, 0.012], [0.05, 0.225, 0.014], [0.07, 0.262, 0.01]], [0.028, 0.026, 0.004], light, 5);
    for (let q = 0; q < 6; q++) flat([[-0.03 - q * 0.022, 0.18 - q * 0.066, 0.022], [-0.11 - q * 0.02, 0.165 - q * 0.066, 0.024], [-0.165 - q * 0.02, 0.09 - q * 0.06, 0.012]], [0.03, 0.034, 0.004], q % 2 ? light : '#ffd860', 6);
    flat([[0.03, 0.17, 0.036], [0.075, 0.15, 0.044], [0.09, 0.1, 0.038]], [0.026, 0.026, 0.004], light, 5);
    b.move(0.095, 0.075, 0.046, () => lump(b, [0.017, 0.02, 0.008], '#6a3a14', { rows: 5, around: 8 }));
    b.move(0.21, -0.05, 0.022, () => lump(b, [0.009, 0.011, 0.006], '#6a3a14', { rows: 4, around: 6 }));
  }));
  return b.build(0.25);
};

/** Size 42. There are two of them; only the left one ever bites. */
export const oldBoot = (): MeshData => {
  const b = new Builder(863);
  b.move(0, 0.046, 0, () => b.size(0.84, 0.84, 0.84, () => booted(b)));
  return b.build(0.35);
};
const booted = (b: Builder): void => {
  const [hide, worn, dark] = ['#9a5f34', '#c98e54', '#5a3220'];
  const leather = (t: number, a: number): string => mix(mix(hide, dark, clamp(0.35 - 0.35 * Math.cos(a) + 0.25 * Math.sin(t * 23 + a * 2), 0, 0.55)), worn, clamp(0.45 * Math.sin(t * 15 + 1) * Math.sin(a * 3 + 1) - 0.1, 0, 0.5));
  // Leg and foot in one skin, from the cuff to the toe; it sags where the ankle was.
  const path: ReadonlyArray<readonly [number, number, number, number, number]> = [[0.255, -0.085, 0.108, 0.118, 0.1], [0.2, -0.08, 0.102, 0.112, 0.04], [0.12, -0.087, 0.098, 0.106, 0], [0.07, -0.082, 0.104, 0.11, 0], [0.03, -0.09, 0.095, 0.104, -0.05], [-0.02, -0.083, 0.102, 0.112, -0.15], [-0.065, -0.06, 0.1, 0.116, -0.4], [-0.095, -0.015, 0.1, 0.1, -0.8], [-0.115, 0.05, 0.103, 0.082, -1.15], [-0.128, 0.115, 0.108, 0.072, -1.4], [-0.135, 0.17, 0.106, 0.068, -1.5], [-0.142, 0.215, 0.082, 0.056, -1.57], [-0.15, 0.24, 0.045, 0.034, -1.57]];
  const around = 18;
  const ring = ([y, z, rx, rz, tilt]: readonly number[], k = 1): Vec3[] => Array.from({ length: around + 1 }, (_, s) => { const a = (s / around) * Math.PI * 2; const [x, d] = [Math.sin(a) * rx * k, Math.cos(a) * rz * k]; return [x, Math.max(-0.2, y - Math.sin(tilt) * d), z + Math.cos(tilt) * d]; });
  const wrinkle = (k: number): number => (k === 3 || k === 5 ? 1.05 : k === 4 ? 0.95 : 1);
  b.use('#ffffff', matte);
  const shaft = path.map((p, k) => ring(p, wrinkle(k)));
  const [cy, cz] = [-0.15, 0.25];
  b.skin([Array.from({ length: around + 1 }, () => [0, cy, cz] as Vec3), ...[...shaft].reverse()], (r, s) => leather(1 - r / 13, (s / around) * Math.PI * 2 - Math.PI));
  // Inside it is dark, and there is a fold at the top.
  const [lip, inner] = [[0.262, -0.085, 0.118, 0.128, 0.1], [0.262, -0.085, 0.092, 0.1, 0.1]];
  b.skin([ring([0.215, -0.082, 0.112, 0.122, 0.06]), ring([0.222, -0.082, 0.122, 0.132, 0.06]), ring([0.256, -0.085, 0.122, 0.132, 0.1]), ring(lip), ring(inner), ring([0.12, -0.085, 0.085, 0.09, 0]), ring([0.1, -0.085, 0.0, 0.0, 0])], (r) => [dark, worn, worn, worn, dark, '#2c1820', '#2c1820'][r]);
  // The sole, coming off at the front: it has things to say.
  const print = (z: number): number => { const f = (z + 0.19) / 0.45; return 0.078 + 0.032 * Math.sin(clamp(f * 1.25 - 0.32, 0, 1) * Math.PI) - 0.012 * Math.exp(-(((f - 0.42) / 0.12) ** 2)); };
  const edge = (grow: number, y: (z: number) => number): Vec3[] => Array.from({ length: 29 }, (_, s) => { const a = (s / 28) * Math.PI * 2; const z = 0.032 + Math.cos(a) * (0.222 + grow); return [Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** 0.75 * (print(z) + grow), y(z), z]; });
  const flop = (z: number): number => -0.09 * Math.max(0, z - 0.13) ** 1.25 * 4;
  b.use('#ffffff', still);
  b.skin([edge(-0.3, (z) => -0.238 + flop(z)).map((p): Vec3 => [0, p[1], 0.032]), edge(0.0, (z) => -0.238 + flop(z)), edge(0.012, (z) => -0.226 + flop(z)), edge(0.012, (z) => -0.198 + flop(z)), edge(0.012, (z) => -0.194 + flop(z)), edge(0.01, (z) => -0.172 + flop(z)), edge(-0.004, (z) => -0.158 + flop(z)), edge(-0.3, (z) => -0.165 + flop(z)).map((p): Vec3 => [0, p[1], 0.032])], (r) => ['#3a2430', '#3a2430', '#4a3038', '#4a3038', '#e8c090', '#e8c090', '#c8965e', '#7a4c30'][r]);
  b.use('#4a3038', still).move(0, -0.268, -0.12, () => b.box(0.142, 0.05, 0.125, { bevel: 0.012 }));
  // Laces undone, eyelets, a patch, and somebody's toe through the hole.
  const front = (y: number, x: number): Vec3 => { const f = clamp((0.19 - y) / 0.27, 0, 1); return [x, y, lerp(0.034, 0.072, f * f) - Math.abs(x) * 0.35]; };
  for (let q = 0; q < 4; q++) {
    const y = 0.16 - q * 0.066;
    for (const s of [1, -1]) { b.move(...front(y, s * 0.045), () => b.pitch(Math.PI / 2 - 0.2, () => b.use('#f2c14e', wet).lathe([[0.0125, 0], [0.0105, 0.006], [0.005, 0.003], [0, 0.003]], 8))); if (q < 3) limb(b, [front(y, s * 0.045), [0, y - 0.033, front(y - 0.033, 0)[2] + 0.017], front(y - 0.066, -s * 0.045)], [0.0075, 0.0075], '#fff0cc', { around: 5, n: 6 }); }
  }
  limb(b, [front(0.16, 0.045), [0.09, 0.15, 0.06], [0.125, 0.06, 0.04], [0.118, -0.05, 0.02], [0.15, -0.13, 0.05]], [0.0075, 0.0075, 0.0075, 0.006], '#fff0cc', { around: 5, n: 14 });
  limb(b, [front(0.16, -0.045), [-0.09, 0.175, 0.07], [-0.12, 0.12, 0.05], [-0.112, 0.045, 0.02]], [0.0075, 0.0075, 0.0075, 0.006], '#fff0cc', { around: 5, n: 11 });
  for (const s of [1, -1]) b.move(s * 0.1, 0.075, -0.088, () => b.turn((s * Math.PI) / 2, () => { b.roll(0.15, () => { b.use('#4f86c6', matte).box(0.072, 0.08, 0.012, { bevel: 0.004, middle: true }); for (let q = 0; q < 8; q++) { const [x, y] = [[-0.034, -0.02], [-0.034, 0.02], [0.034, -0.02], [0.034, 0.02], [-0.02, 0.037], [0.02, 0.037], [-0.02, -0.037], [0.02, -0.037]][q]; b.use('#fff0cc', still).move(x, y, 0.007, () => b.roll(q < 4 ? 0 : Math.PI / 2, () => b.box(0.018, 0.0045, 0.003, slim))); } }); }));
  b.move(-0.035, -0.082, 0.205, () => { b.use('#ffffff', still); lump(b, [0.034, 0.018, 0.026], '#2c1820', { rows: 6, around: 10 }); b.move(0.002, 0.006, 0.01, () => lump(b, [0.0235, 0.021, 0.027], '#ffc4a4', { rows: 6, around: 10 })); });
  weed(b, [[0.06, 0.27, -0.06], [0.112, 0.25, 0.0], [0.128, 0.15, 0.03], [0.11, 0.06, 0.03]], 0.014, [1, 0, 0]);
  barnacle(b, [0.075, -0.12, 0.14], [0.8, 0.5, 0.2], 0.017);
  barnacle(b, [-0.105, -0.06, -0.09], [-1, 0, 0], 0.016);
  barnacle(b, [-0.1, -0.1, -0.06], [-1, 0, 0], 0.011);
};
