import { clamp, smoothstep, type Vec3 } from './lib/engine/math.ts';
import { Builder, mix, type MeshData } from './lib/engine/mesh.ts';
import {
  arms, belt, blot, cover, curve, dim, eye, fang, fin, INK, lift, limb, lump, matte, pair, ribbon, ring, seat, still, surface, through, trunk, web, wet,
  worm, write, type Point,
} from './lib/assets/anatomy.ts';

/** Those that bite without being fish: shells, tentacles, one submarine and a few passers-by. Same rules as in fish.ts. */

const spin = (n: number, draw: (a: number, q: number) => void, from = 0): void => { for (let q = 0; q < n; q++) draw(from + (q / n) * Math.PI * 2, q); };

export const crabe = (): MeshData => {
  const b = new Builder(1005);
  const [red, dark, pale] = ['#ee5a30', '#b8321e', '#ffd9a0'];
  // His house: a tin of peas, still quite fresh.
  b.move(0, 0.03, -0.09, () => b.pitch(-0.32, () => b.size(0.88, 0.84, 0.88, () => {
    b.use('#d5dde4', wet).lathe([[0, -0.004], [0.17, -0.004], [0.202, 0], [0.206, 0.012], [0.195, 0.02], [0.195, 0.05], [0.2, 0.056], [0.195, 0.062]], 22);
    b.lathe([[0.195, 0.334], [0.2, 0.34], [0.195, 0.346], [0.195, 0.372], [0.207, 0.38], [0.207, 0.39], [0.196, 0.394], [0.188, 0.386]], 22);
    b.use('#4a5260', still).lathe([[0.188, 0.39], [0.18, 0.31], [0, 0.31]], 20);
    b.use('#2f9a52', still).lathe([[0.1955, 0.06], [0.199, 0.064], [0.199, 0.332], [0.1955, 0.336]], 22);
    b.use('#ffeec2', still).lathe([[0.1995, 0.096], [0.2015, 0.1], [0.2015, 0.116], [0.1995, 0.12]], 22);
    b.lathe([[0.1995, 0.276], [0.2015, 0.28], [0.2015, 0.296], [0.1995, 0.3]], 22);
    const round = surface(0.4, (t, a) => [-Math.sin(a) * 0.199, 0.33 - t * 0.27, Math.cos(a) * 0.199]);
    // On the label, a pod and what is left of its family. On every side: one never knows from where it will be read.
    for (const turn of [-0.35, -2.4, 1.75]) {
      blot(b, round, 0.5, -turn, 0.1, 0.075, '#ffeec2', { n: 16, wobble: 0, rings: 2, lift: 0.0035 });
      b.use('#ffffff', still);
      b.turn(turn, () => b.move(0, 0.195, 0.2, () => b.roll(0.35, () => {
        lump(b, [0.074, 0.026, 0.014], (v) => (v[1] < 0 ? '#4c9a30' : '#7cc244'), { rows: 6, around: 10 });
        for (const x of [-0.036, 0, 0.036]) b.move(x, 0.008, 0.009, () => lump(b, [0.0185, 0.0185, 0.0155], (v) => mix('#8fd04a', '#eaffb0', clamp(v[1] * 0.5 + 0.4, 0, 1)), { rows: 5, around: 8 }));
        limb(b, [[0.07, 0.004, 0], [0.09, 0.02, 0.002], [0.088, 0.036, 0.004]], [0.005, 0.003, 0.002], '#4c9a30', { around: 5, n: 5 });
      })));
    }
    // The lid, opened by hand, and its ring.
    b.use('#e6ecf0', wet).move(0, 0.39, -0.19, () => b.pitch(-1.75, () => b.move(0, 0.004, 0.185, () => {
      b.lathe([[0, -0.003], [0.07, -0.003], [0.08, -0.009], [0.09, -0.003], [0.145, -0.003], [0.155, -0.009], [0.165, -0.003], [0.18, -0.004], [0.186, 0.002], [0.18, 0.008], [0.158, 0.004], [0.15, 0.008], [0, 0.008]], 24);
      b.move(0, 0.016, 0.1, () => { b.pitch(0.25, () => b.roll(Math.PI / 2, () => ring(b, 0.03, 0.006, 14))); b.move(0, -0.004, -0.045, () => b.ball(0.012, 0.007, 0.012, { detail: 1 })); });
    })));
    for (const [a, r] of [[0.4, 0.05], [1.8, 0.09], [3.1, 0.06], [4.2, 0.1], [5.3, 0.07]] as const) b.move(Math.sin(a) * r, 0.312, Math.cos(a) * r, () => lump(b, [0.028, 0.028, 0.028], '#a4dc5a', { rows: 5, around: 8 }));
  })));
  // The tenant.
  b.use('#ffffff', wet);
  b.move(0, -0.045, 0.13, () => lump(b, [0.2, 0.095, 0.15], (v) => (v[1] < -0.25 ? pale : mix(red, dark, clamp(-v[2] * 0.8 + 0.1, 0, 1))), { rows: 10, around: 20, dent: (v) => 1 + 0.06 * Math.cos(Math.atan2(v[0], v[2]) * 5) * (1 - v[1] ** 2) + 0.05 * Math.exp(-((v[0] / 0.2) ** 2)) * Math.max(0, v[1]) }));
  for (const [x, z, r] of [[0.07, 0.17, 0.016], [-0.07, 0.17, 0.016], [0.12, 0.12, 0.013], [-0.12, 0.12, 0.013], [0, 0.2, 0.014]] as const) b.move(x, 0.03 - Math.abs(x) * 0.12, z, () => lump(b, [r, r * 0.6, r], '#ff9a6a', { rows: 4, around: 7 }));
  pair(b, (s) => {
    // Three legs on each side, all of them going sideways.
    b.use('#ffffff', wet);
    for (let q = 0; q < 3; q++) {
      const z = 0.17 - q * 0.1;
      const knee: Vec3 = [0.31 + (q === 1 ? 0.03 : 0), 0.03, z + 0.03 - q * 0.05];
      const shin: Vec3 = [0.385 + (q === 1 ? 0.03 : 0), -0.1, z + 0.045 - q * 0.075];
      limb(b, [[0.14, -0.06, z], [0.23, 0.005, z + 0.015 - q * 0.025], knee], [0.03, 0.036, 0.026], (g) => mix(dark, red, g), { around: 7, n: 5, flat: 1.2 });
      limb(b, [knee, shin], [0.028, 0.02], (g, a) => (Math.sin(a) > 0.2 ? '#ff7a48' : red), { around: 6, n: 3 });
      limb(b, [shin, [shin[0] + 0.03, -0.18, shin[2]], [shin[0] + 0.015, -0.25, shin[2] + 0.012]], [0.02, 0.014, 0.002], (g) => mix(red, '#4a1a2c', g), { around: 5, n: 4 });
    }
    // One claw to cut, one to crush.
    const big = s < 0 ? 1.18 : 0.96;
    limb(b, [[0.14, -0.045, 0.22], [0.25, 0.0, 0.28], [0.225, 0.03, 0.345]], [0.036, 0.04, 0.032], (g) => mix(dark, red, g), { around: 9, n: 7 });
    b.move(0.21, 0.045, 0.375, () => b.turn(-0.35, () => b.pitch(-0.25, () => b.size(big, big, big, () => {
      lump(b, [0.066, 0.056, 0.075], (v) => mix(red, '#ff9a6a', clamp(v[1] * 0.7, 0, 1)), { rows: 8, around: 12 });
      limb(b, [[0.03, -0.004, 0.045], [0.056, 0.0, 0.1], [0.018, 0.004, 0.145]], [0.034, 0.029, 0.003], (g) => mix(red, '#fff0d0', clamp(g * 1.7 - 0.6, 0, 1)), { around: 8, n: 8 });
      limb(b, [[-0.03, 0.006, 0.045], [-0.062, 0.012, 0.09], [-0.03, 0.012, 0.13]], [0.026, 0.021, 0.003], (g) => mix(red, '#fff0d0', clamp(g * 1.7 - 0.6, 0, 1)), { around: 7, n: 7 });
      for (let q = 0; q < 3; q++) b.move(0.022 - q * 0.003, 0.002, 0.078 + q * 0.02, () => lump(b, [0.0095, 0.009, 0.0095], '#fff0d0', { rows: 4, around: 6 }));
      for (const [x, y, z] of [[0.02, 0.05, 0.01], [-0.015, 0.053, -0.01], [0.0, 0.05, 0.035]] as const) b.move(x, y, z, () => lump(b, [0.01, 0.007, 0.01], '#ffb48a', { rows: 4, around: 6 }));
    }))));
    b.use('#ffffff', wet);
    limb(b, [[0.055, 0.01, 0.235], [0.066, 0.07, 0.262], [0.078, 0.115, 0.268]], [0.02, 0.014, 0.018], (g) => mix(red, '#ff9a6a', g), { around: 7, n: 6 });
    b.move(0.08, 0.148, 0.27, () => seat(b, [0, 0, 0], [0.42, 0.05, 1], [0, 1, 0], () => eye(b, 0.05, { back: red, iris: '#3a8a6a', lid: red, open: s < 0 ? 0.86 : 0.66, mood: 0.15, under: 0.1, pupil: 0.4, look: [s < 0 ? -0.35 : 0.35, 0.02], flat: 0.95 })));
    limb(b, [[0.03, 0.0, 0.27], [0.05, 0.05, 0.36], [0.09, 0.07, 0.43]], [0.007, 0.004, 0.001], dark, { around: 5, n: 7 });
  });
  b.use('#ffffff', still);
  limb(b, [[-0.06, -0.045, 0.268], [-0.025, -0.062, 0.282], [0.025, -0.06, 0.282], [0.065, -0.036, 0.266]], [0.004, 0.008, 0.004], '#5a1a24', { around: 5, n: 9 });
  return b.build(0.35);
};

export const poulpe = (): MeshData => {
  const b = new Builder(1006);
  const [skin, dark, pale] = ['#a85ad8', '#6a34a8', '#f2c0ec'];
  b.use('#ffffff', wet);
  b.move(0, 0.13, -0.045, () => b.pitch(-0.22, () => lump(b, [0.215, 0.25, 0.225], (v) => mix(mix(skin, dark, clamp(-v[2] * 0.7 - 0.1 + v[1] * 0.25, 0, 1)), '#cc86ea', clamp(v[2] * 0.5 - 0.1, 0, 1)), { rows: 14, around: 22, dent: (v) => 1 - 0.13 * Math.exp(-(((v[1] + 0.55) / 0.25) ** 2)) + 0.05 * Math.max(0, v[1]) })));
  for (const [x, y, z, r] of [[0.19, 0.2, -0.05, 0.028], [-0.2, 0.17, -0.06, 0.03], [0.17, 0.1, -0.17, 0.024], [-0.17, 0.26, -0.13, 0.024], [0.06, 0.12, -0.27, 0.03], [-0.09, 0.2, -0.27, 0.026], [-0.205, 0.08, 0.01, 0.018], [0.2, 0.09, 0.02, 0.018]] as const) b.move(x, y, z, () => b.use(dark, wet).ball(r, r, r, { detail: 1 }));
  // Eight arms: two for the crystal ball, six to applaud himself.
  const arm = (path: readonly Vec3[], r: number): void => {
    const w = worm(path, [r, r * 0.82, r * 0.58, r * 0.36, r * 0.1]);
    b.use('#ffffff', wet);
    w.skin(b, (t, a) => mix(mix(skin, dark, 0.35 * (1 - t)), pale, smoothstep(-0.25, -0.75, Math.cos(a))), 13, 7);
    for (let q = 0; q < 6; q++) { const t = 0.2 + q * 0.125; const size = r * (0.42 - q * 0.04); seat(b, w.at(t, Math.PI + (q % 2 ? 0.42 : -0.42), -0.002), w.out(t, Math.PI + (q % 2 ? 0.42 : -0.42)), [0, 1, 0.1], () => b.roll(-Math.PI / 2, () => b.use('#ffe0f2', still).lathe([[size, 0], [size * 0.85, size * 0.45], [0, size * 0.12]], 6))); }
  };
  for (const [a, reach, up, side] of [[0.95, 0.4, 0.0, 0.1], [-0.95, 0.42, 0.06, -0.1], [1.75, 0.44, 0.12, 0.12], [-1.75, 0.42, -0.02, -0.12], [2.6, 0.42, 0.02, 0.1], [-2.6, 0.44, 0.09, -0.12]] as const) {
    const at = (r: number, y: number, turn = 0): Vec3 => [Math.sin(a + turn) * r, y, Math.cos(a + turn) * r];
    arm([at(0.1, -0.02), at(0.22, -0.15), at(reach * 0.82, -0.215, side), at(reach, -0.17 + up, side * 2.2), at(reach * 0.94, -0.09 + up * 1.3, side * 3.4), at(reach * 0.8, -0.1 + up * 1.2, side * 3.1)], 0.074);
  }
  pair(b, (s) => arm([[0.08, -0.03, 0.09], [0.15, -0.15, 0.2], [0.13, -0.215, 0.32], [0.09 + s * 0.006, -0.16, 0.405], [0.105, -0.07, 0.42], [0.135, -0.05, 0.4]], 0.068));
  // The score, as seen in the ball.
  b.move(0, -0.085, 0.34, () => {
    b.use('#f2c14e', wet).move(0, -0.115, 0, () => b.lathe([[0, -0.012], [0.066, -0.012], [0.07, -0.002], [0.05, 0.012], [0.046, 0.024], [0.058, 0.036], [0.05, 0.04]], 16));
    b.use('#ffffff', wet);
    lump(b, [0.092, 0.092, 0.092], (v) => { const m = v[1] * 0.5 + 0.5 + 0.12 * Math.sin(v[0] * 7 + v[2] * 5); return mix(mix('#5a7ae0', '#a8e4ff', clamp(m, 0, 1)), '#ffffff', clamp((v[1] - 0.72) * 3, 0, 1)); }, { rows: 12, around: 18 });
    b.move(0, 0.004, 0.0935, () => write(b, '3 1', 0.052, 0.0095, '#fffbe0'));
    b.move(0, 0.004, 0.094, () => b.use('#fffbe0', still).box(0.012, 0.008, 0.001, { bevel: 0, middle: true }));
  });
  // Turban, gem, feather: one has to look the part.
  b.move(0, 0.29, -0.095, () => b.pitch(-0.3, () => {
    b.use('#ffffff', still);
    lump(b, [0.17, 0.12, 0.17], (v) => (Math.round(Math.atan2(v[0], v[2]) * 3.8) % 2 ? '#1f9a94' : '#38bcae'), { rows: 8, around: 24 });
    for (const [y, r, tilt, c] of [[-0.012, 0.185, 0.22, '#25a8a0'], [0.012, 0.18, -0.24, '#f4b83a'], [0.045, 0.165, 0.18, '#25a8a0'], [0.078, 0.128, -0.14, '#38bcae']] as const) b.move(0, y, 0, () => b.roll(tilt, () => { b.use(c, still).lathe([[r - 0.02, -0.03], [r + 0.008, -0.02], [r + 0.016, 0], [r + 0.006, 0.02], [r - 0.025, 0.03], [r - 0.02, -0.03]], 22); }));
    b.move(0, 0.035, 0.19, () => { b.use('#f4b83a', wet).pitch(Math.PI / 2, () => b.lathe([[0, -0.01], [0.038, -0.008], [0.042, 0.002], [0.034, 0.012]], 16)); b.use('#ff3f74', wet).move(0, 0, 0.008, () => lump(b, [0.03, 0.03, 0.02], (v) => (v[1] + v[0] * 0.5 > 0.35 ? '#ff9ab8' : '#e82a62'), { rows: 6, around: 10 })); });
    limb(b, [[0, 0.06, 0.19], [0.012, 0.15, 0.19], [0.03, 0.215, 0.13], [0.06, 0.2, 0.06]], [0.004, 0.026, 0.03, 0.004], (g) => mix('#ffd86a', '#fffbe8', g), { around: 6, n: 10, flat: 0.25, up: [1, 0, 0.2] });
  }));
  pair(b, () => {
    seat(b, [0.092, 0.075, 0.135], [0.5, 0.02, 1], [0, 1, 0], () => eye(b, 0.07, { back: '#8a48c0', iris: '#ffb52e', lid: '#8a48c0', open: 0.6, mood: -0.18, under: 0.12, pupil: 0.44, look: [-0.12, -0.12] }));
    b.move(0.16, 0.0, 0.13, () => b.use('#e88ad0', still).ball(0.022, 0.014, 0.012, { detail: 1 }));
  });
  b.use('#ffffff', still);
  limb(b, [[-0.045, -0.022, 0.163], [0, -0.034, 0.172], [0.05, -0.014, 0.162]], [0.004, 0.008, 0.004], '#4a1a5a', { around: 5, n: 8 });
  return b.build(0.35);
};

export const sousMarin = (): MeshData => {
  const b = new Builder(1014);
  const [yellow, deep, red, blue] = ['#ffcf24', '#e89a12', '#ee4a32', '#2f8fd0'];
  const k = trunk({ line: [[0.48, 0.03, -0.05, 0.05], [0.43, 0.105, -0.125, 0.12], [0.29, 0.165, -0.185, 0.178], [0.08, 0.18, -0.2, 0.19], [-0.14, 0.158, -0.178, 0.168], [-0.32, 0.082, -0.102, 0.09], [-0.42, 0.036, -0.056, 0.04]], snub: 0.13 });
  b.use('#ffffff', wet);
  cover(b, k, (t, a) => (Math.cos(a) < -0.52 ? '#fff4d8' : mix(yellow, deep, clamp((-Math.cos(a) + 0.1) * 0.5, 0, 0.6))), { rows: 16, around: 26 });
  belt(b, k, 0.24, 0.03, 0.01, red, { around: 28 });
  belt(b, k, 0.78, 0.03, 0.01, red, { around: 28 });
  for (const s of [1, -1]) ribbon(b, k, [[0.06, s * 2.12], [0.5, s * 2.12], [0.95, s * 2.12]], 0.02, red, { n: 20, lift: 0.005 });
  // Rivets, counted twice.
  for (const t of [0.2, 0.74]) spin(16, (a) => seat(b, k.at(t, a), k.out(t, a), [0, 0, 1], () => b.roll(-Math.PI / 2, () => b.use('#fff0a0', wet).lathe([[0.009, 0], [0, 0.0065]], 6))), 0.16);
  // Four portholes, four mops of hair.
  const hair = ['#3a2418', '#2a1c1c', '#5a3820', '#1f1a28'];
  pair(b, (s) => [0.315, 0.425, 0.535, 0.645].forEach((t, q) => {
    const a = 1.36;
    seat(b, k.at(t, a, -0.006), k.out(t, a), [0, 1, 0], () => {
      b.use('#e8a030', wet);
      ring(b, 0.047, 0.0095, 14);
      b.use('#7fd4f4', { ...still, glow: 1 }).move(0.004, 0, 0, () => b.roll(-Math.PI / 2, () => b.lathe([[0.046, 0], [0, 0.0005]], 14)));
      const lean = [0.12, -0.08, 0.1, -0.12][s < 0 ? 3 - q : q];
      b.pitch(lean, () => {
        b.use('#ffffff', still);
        b.move(0.006, -0.007, 0, () => lump(b, [0.012, 0.025, 0.022], '#ffd2a6', { rows: 5, around: 8 }));
        b.move(0.007, 0.007, 0, () => lump(b, [0.015, 0.0185, 0.027], hair[s < 0 ? 3 - q : q], { rows: 5, around: 10, dent: (v) => (v[1] < -0.1 ? (Math.abs(v[2]) > 0.72 ? 1.05 : 0.55) : 1) }));
        for (const z of [-0.008, 0.008]) b.use(INK, still).face([[0.0184, -0.0115, z + 0.0022], [0.0184, -0.0115, z - 0.0022], [0.0186, -0.0055, z - 0.0022], [0.0186, -0.0055, z + 0.0022]]);
        limb(b, [[0.0165, -0.018, -0.006], [0.0175, -0.0205, 0], [0.0165, -0.018, 0.006]], [0.0014, 0.0014], '#b8483a', { around: 3, n: 3 });
      });
    });
  }));
  // The tower, its periscope that looks at you, and two chimneys.
  b.use('#ffffff', wet);
  const tower = (y: number, w: number, l: number): Vec3[] => Array.from({ length: 21 }, (_, q) => { const a = (q / 20) * Math.PI * 2; return [Math.sin(a) * w, y, 0.05 + Math.cos(a) * l * (Math.cos(a) > 0 ? 1.1 : 1)]; });
  b.skin([tower(0.14, 0.085, 0.13), tower(0.285, 0.07, 0.108), tower(0.298, 0.075, 0.113), tower(0.31, 0.075, 0.113), tower(0.312, 0.062, 0.1), tower(0.3, 0.056, 0.094), tower(0.3, 0, 0)], (r) => [deep, yellow, red, red, red, deep, deep][r]);
  b.use('#e8a030', wet);
  limb(b, [[0, 0.29, 0.08], [0, 0.4, 0.08], [0, 0.432, 0.1], [0, 0.436, 0.15]], [0.017, 0.017, 0.019, 0.024], red, { around: 9, n: 11 });
  seat(b, [0, 0.436, 0.152], [0, 0, 1], [0, 1, 0], () => { b.use('#f2c14e', wet); ring(b, 0.024, 0.006, 14); b.use('#7fd4f4', { ...still, glow: 1 }).move(0.004, 0, 0, () => b.roll(-Math.PI / 2, () => b.lathe([[0.024, 0], [0, 0.007]], 12))); });
  for (const [z, h] of [[-0.01, 0.36], [-0.045, 0.34]] as const) { b.use(blue, wet).move(0, 0.29, z, () => b.lathe([[0.014, 0], [0.014, h - 0.31], [0.02, h - 0.305], [0.02, h - 0.292], [0.012, h - 0.29], [0.011, h - 0.31]], 12)); }
  pair(b, () => { b.use('#7fd4f4', { ...still, glow: 1 }); seat(b, [0.0765, 0.225, 0.06], [1, 0.1, 0], [0, 1, 0], () => b.roll(-Math.PI / 2, () => b.lathe([[0.022, 0], [0, 0.002]], 14))); b.use('#e8a030', wet); seat(b, [0.0765, 0.225, 0.06], [1, 0.1, 0], [0, 1, 0], () => ring(b, 0.023, 0.006, 14)); });
  // Rudders and a propeller with four petals.
  const f = { color: blue, edge: '#a8e0ff', ray: '#2676b0', thick: 0.028, notch: 0 };
  fin(b, [[-0.26, 0.11], [-0.38, 0.04]], [[-0.33, 0.235], [-0.42, 0.235], [-0.425, 0.12]], 4, f);
  fin(b, [[-0.26, -0.13], [-0.38, -0.06]], [[-0.33, -0.225], [-0.42, -0.225], [-0.425, -0.12]], 4, f);
  arms(b, k, 0.82, 1.6, { root: 0.05, to: [[0.13, -0.02], [0.14, -0.08], [0.06, -0.09]], sweep: 0.2, droop: 0, twist: -0.1, n: 4 }, f);
  b.use('#e8a030', wet);
  limb(b, [[0, -0.01, -0.41], [0, -0.01, -0.475]], [0.024, 0.012], '#e8a030', { around: 9, n: 3 });
  spin(4, (a) => b.move(0, -0.01, -0.455, () => b.roll(a, () => b.move(0, 0.058, 0, () => b.turn(0.6, () => lump(b, [0.032, 0.052, 0.007], '#f2c14e', { rows: 6, around: 8 }))))), 0.4);
  // A lamp, a smile of an anchor, and one flower.
  b.move(0, -0.03, 0.482, () => { b.use('#e8a030', wet).pitch(Math.PI / 2, () => b.lathe([[0.036, -0.02], [0.04, 0.004], [0.034, 0.01]], 16)); b.use('#fff2b0', { ...still, glow: 1 }).pitch(Math.PI / 2, () => b.lathe([[0.034, 0.006], [0.02, 0.016], [0, 0.019]], 14)); });
  const spot = k.at(0.15, -1.3, 0.003);
  seat(b, spot, k.out(0.15, -1.3), [0, 1, 0], () => { spin(6, (a) => b.move(0, Math.sin(a) * 0.02, Math.cos(a) * 0.02, () => lump(b, [0.005, 0.0125, 0.0125], '#ff7ab0', { rows: 4, around: 6 }))); b.use('#ffffff', still).ball(0.008, 0.011, 0.011, { detail: 1 }); });
  return b.build(0.35);
};

export const ancien = (): MeshData => {
  const b = new Builder(1015);
  const [skin, dark, pale] = ['#4fae6e', '#1f6a52', '#d6e89a'];
  const tone = (v: Vec3): string => mix(mix(skin, dark, clamp(-v[2] * 0.6 + 0.1 - v[1] * 0.1, 0, 1)), pale, 0);
  b.use('#ffffff', wet);
  // Pocket size, sitting up in bed.
  b.move(0, -0.24, -0.02, () => lump(b, [0.185, 0.2, 0.17], (v) => (v[2] > 0.35 && v[1] < 0.75 ? mix(skin, pale, smoothstep(0.35, 0.6, v[2])) : tone(v)), { rows: 13, around: 22 }));
  b.move(0, 0.17, -0.01, () => b.pitch(-0.12, () => lump(b, [0.225, 0.245, 0.225], (v) => mix(tone(v), '#7cc87c', clamp(v[1] * 0.5 + v[2] * 0.2, 0, 1)), { rows: 16, around: 24, dent: (v) => 1 + 0.07 * Math.max(0, v[1]) - 0.1 * Math.max(0, -v[1]) + 0.022 * Math.cos(Math.atan2(v[0], v[2]) * 6) * Math.max(0, v[1]) ** 2 })));
  for (const [x, y, z, r] of [[0.1, 0.36, 0.06, 0.022], [-0.06, 0.39, 0.02, 0.026], [-0.15, 0.32, 0.05, 0.02], [0.03, 0.4, -0.08, 0.02], [0.17, 0.27, 0.05, 0.016], [-0.19, 0.24, 0.02, 0.018]] as const) b.move(x, y, z, () => b.use('#2f8a62', wet).ball(r, r * 0.7, r, { detail: 1 }));
  // The yawn, and the beard politely parted around it.
  b.use('#ffffff', still);
  b.move(0, 0.055, 0.183, () => { lump(b, [0.055, 0.062, 0.04], (v) => (v[2] > 0.2 ? '#4a1434' : '#2f8a62'), { rows: 9, around: 14 }); b.move(0, -0.026, 0.024, () => lump(b, [0.034, 0.024, 0.022], '#f0789a', { rows: 6, around: 10 })); });
  for (let q = 0; q < 9; q++) {
    const s = (q - 4) / 4;
    const gap = Math.sign(s) * 0.045;
    const l = 0.24 - 0.06 * Math.abs(s) + 0.03 * Math.sin(q * 2.4);
    const root: Vec3 = q === 4 ? [0, 0.12, 0.215] : [gap + s * 0.07, 0.115 - Math.abs(s) * 0.02, 0.2 - Math.abs(s) * 0.05];
    const mid: Vec3 = q === 4 ? [0.055, 0.115, 0.27] : [gap + s * 0.13, 0.02, 0.265 - Math.abs(s) * 0.05];
    const w = worm([root, mid, [mid[0] * 1.12 + (q === 4 ? 0.03 : 0), mid[1] - l * 0.5, mid[2] - 0.01], [mid[0] * 1.2 + 0.02 * Math.sin(q * 3), mid[1] - l * 0.85, mid[2] + 0.03], [mid[0] * 1.2 + 0.045 * (q % 2 ? 1 : -1), mid[1] - l * 0.9, mid[2] + 0.055]], [0.034, 0.031, 0.024, 0.015, 0.003]);
    b.use('#ffffff', wet);
    w.skin(b, (t, a) => mix(mix('#3f9c66', skin, t), pale, 0.55 * smoothstep(-0.2, -0.8, Math.cos(a)) + 0.12 * (Math.sin(t * 40) > 0 ? 1 : 0)), 12, 7);
  }
  pair(b, (s) => {
    // Bat wings, unfolded for the stretch.
    const ribs: Vec3[] = [[0.16, 0.13, -0.3], [0.27, 0.04, -0.31], [0.24, -0.09, -0.29], [0.13, -0.17, -0.24]];
    web(b, [[0.06, -0.06, -0.16], [0.065, -0.1, -0.17], [0.06, -0.15, -0.17], [0.05, -0.2, -0.16]], ribs, { color: '#2f8a6a', edge: '#a4dc9a', ray: '#1f5a4a', notch: 0.22, thick: 0.03, bow: [0.02, 0.03, 0] });
    limb(b, [[0.05, -0.08, -0.15], [0.1, 0.06, -0.24], [0.17, 0.145, -0.305]], [0.022, 0.018, 0.012], '#1f5a4a', { around: 6, n: 7 });
    fang(b, [0.165, 0.14, -0.3], [0.185, 0.185, -0.3], 0.01, '#f4e8b0');
    // Arms: one stretches, one hugs a very small squid.
    if (s < 0) {
      limb(b, [[0.13, -0.14, 0.04], [0.26, -0.1, 0.06], [0.3, 0.03, 0.05]], [0.05, 0.045, 0.036], (g) => mix(dark, skin, g + 0.3), { around: 9, n: 8 });
      for (const [x, y, z] of [[0.05, 0.045, 0.02], [0.02, 0.07, 0.0], [-0.025, 0.06, 0.02], [0.0, 0.02, 0.055]] as const) { limb(b, [[0.3, 0.04, 0.05], [0.3 + x * 0.8, 0.04 + y * 0.8, 0.05 + z]], [0.022, 0.015], skin, { around: 6, n: 3 }); fang(b, [0.3 + x * 0.75, 0.04 + y * 0.75, 0.05 + z], [0.3 + x * 1.35, 0.04 + y * 1.4, 0.05 + z * 1.2], 0.0115, '#f4e8b0'); }
    } else {
      limb(b, [[0.13, -0.14, 0.05], [0.235, -0.22, 0.12], [0.13, -0.25, 0.2]], [0.05, 0.045, 0.036], (g) => mix(dark, skin, g + 0.3), { around: 9, n: 8 });
      for (let q = 0; q < 3; q++) { const y = -0.225 - q * 0.027; limb(b, [[0.135, y, 0.205], [0.088, y, 0.232]], [0.021, 0.014], skin, { around: 6, n: 3 }); fang(b, [0.09, y, 0.231], [0.062, y - 0.004, 0.234], 0.0105, '#f4e8b0'); }
      b.move(0.09, -0.235, 0.185, () => b.roll(0.4, () => { b.use('#ffffff', matte); lump(b, [0.042, 0.055, 0.036], (v) => (v[1] > 0 ? '#ff9ac0' : '#ffc4da'), { rows: 7, around: 10 }); for (let q = 0; q < 4; q++) limb(b, [[(q - 1.5) * 0.018, -0.045, 0], [(q - 1.5) * 0.026, -0.085, 0.012]], [0.0105, 0.008], '#ff9ac0', { around: 5, n: 3 }); for (const x of [-0.014, 0.014]) b.move(x, 0.012, 0.034, () => b.use(INK, still).ball(0.005, 0.006, 0.004, { detail: 1 })); }));
    }
    // Feet, too short to reach the ground.
    b.move(0.105, -0.405, 0.075, () => { b.use('#ffffff', wet); lump(b, [0.07, 0.05, 0.098], (v) => mix(skin, pale, clamp(-v[1] * 0.8, 0, 1)), { rows: 8, around: 12 }); for (const x of [-0.035, 0, 0.035]) fang(b, [x, -0.004, 0.08 - Math.abs(x) * 0.5], [x * 1.2, -0.012, 0.128 - Math.abs(x) * 0.5], 0.014, '#f4e8b0'); });
    // He would so much rather sleep.
    seat(b, [0.107, 0.215, 0.157], [0.5, 0.06, 1], [0, 1, 0], () => eye(b, 0.064, { white: '#fff0a0', iris: '#e8862a', lid: '#3f9c66', open: s < 0 ? 0.5 : 0.36, mood: -0.3, under: 0.42, pupil: 0.55, slit: 0.4, look: [0.05, -0.05] }));
  });
  return b.build(0.35);
};

export const contrebandier = (): MeshData => {
  const b = new Builder(1025);
  // A relief, height by height: a scoundrel caught at the worst moment.
  const dome = (x: number, y: number, cx: number, cy: number, rx: number, ry: number, h: number): number => {
    const d = 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2;
    return d > 0 ? h * Math.sqrt(d) : 0;
  };
  const bar = (x: number, y: number, p: Point, q: Point, r: number, h: number): number => {
    const [dx, dy] = [q[0] - p[0], q[1] - p[1]];
    const f = clamp(((x - p[0]) * dx + (y - p[1]) * dy) / (dx * dx + dy * dy), 0, 1);
    const d = 1 - (Math.hypot(x - p[0] - f * dx, y - p[1] - f * dy) / r) ** 2;
    return d > 0 ? h * Math.sqrt(d) : 0;
  };
  const relief = (x: number, y: number): number => {
    const m = Math.abs(x);
    let h = Math.max(
      dome(x, y, 0, 0.2, 0.108, 0.132, 0.1), bar(x, y, [0, 0.1], [0, 0.02], 0.055, 0.06),
      dome(x, y, 0, -0.1, 0.13, 0.17, 0.082), bar(m, y, [0.03, 0.02], [0.12, -0.015], 0.05, 0.07),
      bar(m, y, [0.125, -0.02], [0.19, -0.14], 0.038, 0.062), bar(m, y, [0.19, -0.14], [0.172, -0.01], 0.034, 0.09),
      dome(m, y, 0.168, 0.035, 0.048, 0.052, 0.12),
      bar(m, y, [0.056, -0.24], [0.068, -0.4], 0.056, 0.066), dome(m, y, 0.074, -0.41, 0.056, 0.036, 0.085),
    );
    // Hands up: four fingers and a thumb each.
    for (let q = 0; q < 4; q++) h = Math.max(h, bar(m, y, [0.137 + q * 0.0205, 0.06], [0.131 + q * 0.0245, 0.142 - Math.abs(q - 1.4) * 0.011], 0.0105, 0.112));
    h = Math.max(h, bar(m, y, [0.132, 0.035], [0.105, 0.075], 0.013, 0.108));
    // The face: a fringe, brows, a nose, shut eyes, and the mouth of someone who had one last thing to say.
    if (y > 0.262 - 0.03 * Math.sin(x * 34 + 1.2) && h > 0.04 && m < 0.115) h += 0.016 + 0.004 * Math.sin(x * 130 + y * 30);
    h += dome(x, y, 0, 0.192, 0.019, 0.042, 0.034) + dome(m, y, 0.046, 0.236 + (x > 0 ? 0.006 : 0), 0.036, 0.012, 0.02) + dome(m, y, 0.045, 0.202, 0.026, 0.017, 0.016) - bar(m, y, [0.025, 0.197], [0.066, 0.197], 0.0065, 0.014);
    h += dome(x, y, 0.004, 0.126, 0.05, 0.036, 0.012) - dome(x, y, 0.004, 0.124, 0.034, 0.023, 0.05);
    // An open waistcoat, a belt, a buckle, and folds.
    if (y < 0.0 && y > -0.205 && m < 0.125) h += m > 0.03 - y * 0.16 ? 0.016 : 0.003 * Math.sin(y * 110);
    if (y < -0.2 && y > -0.24 && m < 0.122) h = Math.max(h, 0.062) + 0.014 + (m < 0.026 ? 0.012 : 0);
    if (y < -0.26 && y > -0.38) h += 0.004 * Math.sin(y * 85 + m * 50);
    return h;
  };
  const [w, h, cols, rows] = [0.245, 0.445, 42, 64];
  const spot = (r: number, c: number): Point => [((c / cols) * 2 - 1) * w, ((r / rows) * 2 - 1) * h];
  b.use('#ffffff', wet);
  b.skin(
    Array.from({ length: rows + 1 }, (_, r) => Array.from({ length: cols + 1 }, (_, c): Vec3 => { const [x, y] = spot(r, c); const edge = Math.min(1, (w - Math.abs(x)) * 30, (h - Math.abs(y)) * 30); return [x, y, 0.03 + relief(x, y) * edge + 0.003 * Math.sin(x * 60 + y * 31) * Math.sin(y * 47) * edge]; })),
    (r, c) => {
      const [x, y] = spot(r, c);
      const here = relief(x, y);
      // Dark in the hollows, pale on the ridges: carbonite keeps no secrets.
      const near = [[0.016, 0], [-0.016, 0], [0, 0.016], [0, -0.016]].reduce((q, [u, v]) => q + relief(x + u, y + v) / 4, 0);
      const k = clamp(here / 0.12 + (here - near) * 16, 0, 1);
      const frost = clamp((Math.abs(y) - 0.35) * 6 + (Math.abs(x) - 0.17) * 6 + 0.25 * Math.sin(x * 50 + y * 23), 0, 0.75);
      return mix(mix('#39445a', '#9aa6b4', k ** 0.7), '#dff6ff', frost * (1 - k * 0.7));
    },
  );
  // The slab around it, its lights, its hoses. Handle with care, this side up.
  const [iron, edge] = ['#4c5870', '#76859c'];
  b.use(iron, wet).move(0, 0, -0.025, () => b.box(0.62, 0.98, 0.1, { bevel: 0.02, middle: true }));
  for (const s of [1, -1]) {
    b.use(edge, wet).move(s * 0.268, 0, 0.034, () => b.box(0.05, 0.94, 0.05, { bevel: 0.012, middle: true }));
    b.use(edge, wet).move(0, s * 0.46, 0.034, () => b.box(0.5, 0.034, 0.05, { bevel: 0.01, middle: true }));
    b.use('#39445a', wet).move(s * 0.335, 0, -0.012, () => b.box(0.07, 0.86, 0.13, { bevel: 0.018, middle: true }));
    for (const y of [-0.41, 0.41]) b.use('#c8d4e0', wet).move(s * 0.268, y, 0.058, () => b.pitch(Math.PI / 2, () => b.lathe([[0.014, 0], [0.01, 0.006], [0, 0.007]], 8)));
    // The panel: colours that mean something to somebody.
    b.use('#28304a', still).move(s * 0.366, 0.12, -0.005, () => b.box(0.018, 0.44, 0.09, { bevel: 0.004, middle: true }));
    ['#c23a34', '#c88a22', '#3f9a3a', '#2f7fb8', '#c23a34', '#3f9a3a'].forEach((c, q) => b.use(c, { ...still, glow: 2 }).move(s * 0.376, 0.3 - q * 0.07, q % 2 ? -0.02 : 0.014, () => b.box(0.008, 0.034, 0.03, { bevel: 0.003, middle: true })));
    b.use('#c8d4e0', wet).move(s * 0.372, -0.2, 0, () => b.turn((s * Math.PI) / 2, () => b.pitch(Math.PI / 2, () => b.lathe([[0.036, 0], [0.036, 0.01], [0.028, 0.013], [0.024, 0.007], [0, 0.007]], 14))));
    b.use('#e4342e', still).move(s * 0.381, -0.193, 0.006, () => b.pitch(0.7, () => b.box(0.003, 0.03, 0.005, { bevel: 0, middle: true })));
    b.use('#ffffff', still);
    limb(b, [[s * 0.36, -0.3, -0.03], [s * 0.41, -0.35, -0.02], [s * 0.4, -0.42, 0.0], [s * 0.33, -0.44, -0.02]], [0.013, 0.013], '#e8a030', { around: 7, n: 10 });
  }
  // Ice on the top edge, and what hangs from it.
  b.use('#ffffff', still);
  for (const [x, l] of [[-0.23, 0.07], [-0.19, 0.045], [-0.155, 0.09], [-0.1, 0.05], [0.02, 0.04], [0.1, 0.075], [0.14, 0.05], [0.19, 0.1], [0.235, 0.055]] as const) limb(b, [[x, 0.452, 0.066], [x, 0.44 - l * 0.4, 0.07], [x, 0.44 - l, 0.068]], [0.017, 0.012, 0.001], (g) => mix('#ffffff', '#9adcf4', g), { around: 6, n: 4 });
  limb(b, [[-0.3, 0.478, 0.03], [-0.17, 0.492, 0.036], [0, 0.484, 0.032], [0.16, 0.494, 0.036], [0.3, 0.48, 0.03]], [0.026, 0.033, 0.024, 0.034, 0.024], '#ffffff', { around: 8, n: 16, flat: 0.7 });
  return b.build(0.45);
};

export const manchot = (): MeshData => {
  const b = new Builder(1026);
  const [suit, shine, shirt, orange] = ['#262c4a', '#46507c', '#fffaf0', '#ff9a2a'];
  const body = trunk({ line: [[0.33, 0.115, -0.13, 0.12], [0.24, 0.125, -0.145, 0.135], [0.14, 0.13, -0.15, 0.15], [-0.05, 0.19, -0.19, 0.215], [-0.24, 0.2, -0.19, 0.225], [-0.37, 0.13, -0.13, 0.15], [-0.43, 0.06, -0.06, 0.07]], snub: 0.17, square: 2.1 });
  b.use('#ffffff', wet);
  // Standing: his length is his height, and his back becomes his front.
  const front = (t: number): number => (t < 0.36 ? 0.1 + ((t - 0.32) / 0.04) * 0.5 : clamp(0.6 + (t - 0.36) * 2.2, 0, 1.12) * (t > 0.86 ? Math.sqrt(Math.max(0, (1 - t) / 0.14)) : 1));
  b.pitch(-Math.PI / 2, () => b.roll(Math.PI, () => {
    cover(b, body, (t, a) => mix(suit, shine, 0.4 * Math.max(0, Math.sin(a * 2)) ** 2), { rows: 22, around: 24 });
    // A white shirt front, cut with scissors.
    b.use('#ffffff', still);
    const rows = Array.from({ length: 17 }, (_, r) => 0.33 + (r / 16) * 0.64);
    b.skin(rows.map((t) => Array.from({ length: 9 }, (_, c) => body.at(t, front(t) * (c / 4 - 1), c === 0 || c === 8 || t > 0.95 ? 0.001 : 0.006))), (r, c) => (c === 0 || c === 8 ? '#e8dcd0' : shirt));
    // Lapels.
    for (const s of [1, -1]) {
      const cut = curve([[0.335, 0.3, 0.1], [0.4, 0.55, 0.16], [0.47, 0.9, 0.32], [0.54, 1.02, 0.62], [0.62, 1.04, 1.0]]);
      const lap = Array.from({ length: 10 }, (_, q) => { const t = 0.335 + (q / 9) * 0.285; const [out, inn] = cut(t); return [inn, (inn * 2 + out) / 3, (inn + 2 * out) / 3, out].map((a, c) => body.at(t, s * a, c === 0 || c === 3 ? 0.008 : 0.017)); });
      b.skin(lap.map((row) => (s > 0 ? row : row.reverse())), (r, c) => (c === (s > 0 ? 0 : 3) ? '#7a88be' : '#3a4470'));
    }
    for (const t of [0.52, 0.62, 0.72]) seat(b, body.at(t, 0, 0.005), body.out(t, 0), [0, 0, 1], () => b.roll(-Math.PI / 2, () => b.use(INK, wet).lathe([[0.0145, 0], [0.012, 0.006], [0, 0.008]], 10)));
  }));
  // The face: a white mask, a raised eyebrow, a beak that never says too much.
  b.use('#ffffff', still);
  pair(b, (s) => {
    b.move(0.052, 0.232, 0.088, () => b.turn(0.42, () => lump(b, [0.062, 0.08, 0.034], shirt, { rows: 8, around: 14 })));
    seat(b, [0.058, 0.248, 0.108], [0.36, 0.02, 1], [0, 1, 0], () => eye(b, 0.038, { iris: '#3f8fd0', lid: '#3a4470', open: s < 0 ? 0.74 : 0.5, mood: 0.12, pupil: 0.48, look: [-0.1, 0.02] }));
    limb(b, s < 0 ? [[0.024, 0.302, 0.134], [0.062, 0.328, 0.126], [0.1, 0.308, 0.09]] : [[0.024, 0.292, 0.136], [0.062, 0.296, 0.13], [0.1, 0.284, 0.096]], [0.006, 0.01, 0.003], INK, { around: 5, n: 6 });
  });
  b.use('#ffffff', wet);
  limb(b, [[0, 0.206, 0.118], [0, 0.198, 0.178], [0, 0.182, 0.213]], [0.034, 0.024, 0.004], (g, a) => (Math.sin(a) > 0.1 ? '#ffb23a' : '#f0821e'), { around: 10, n: 7, flat: 0.72 });
  limb(b, [[0, 0.188, 0.122], [0, 0.178, 0.164], [0, 0.17, 0.184]], [0.027, 0.017, 0.003], '#e06a1a', { around: 8, n: 5, flat: 0.5 });
  // Slicked back, one lock out of place.
  for (const [x, l] of [[0.012, 1], [-0.012, 0.8], [0.03, 0.7]] as const) limb(b, [[x, 0.318, 0.05], [x * 1.6, 0.36 + l * 0.018, 0.05], [x * 2.6, 0.366 + l * 0.02, 0.0]], [0.016, 0.013, 0.001], shine, { around: 6, n: 6 });
  // The bow tie, tied by hand.
  b.move(0, 0.118, 0.158, () => {
    b.use('#ffffff', wet);
    pair(b, () => limb(b, [[0.008, 0, 0], [0.034, 0.002, 0.006], [0.066, 0.006, -0.004]], [0.012, 0.026, 0.036], (g) => mix('#a81a34', '#f0405a', g), { around: 8, n: 5, flat: 0.42, up: [0, 0, 1] }));
    lump(b, [0.014, 0.017, 0.014], '#d82a48', { rows: 6, around: 8 });
  });
  // Flippers: one behind the back, one holding a glass of herring juice. Shaken.
  const wing = (path: readonly Vec3[], r: readonly number[]): void => limb(b, path, r, (_, a) => (Math.sin(a) < -0.2 ? '#6a78ae' : mix(suit, shine, 0.3)), { around: 10, n: 11, flat: 0.32, up: [0.25, 0.1, 1] });
  b.use('#ffffff', wet);
  wing([[0.17, 0.09, 0], [0.26, -0.03, -0.01], [0.275, -0.17, 0.02], [0.25, -0.26, 0.045]], [0.05, 0.075, 0.062, 0.012]);
  wing([[-0.17, 0.09, 0.0], [-0.27, -0.01, 0.05], [-0.285, 0.0, 0.17], [-0.25, 0.07, 0.24]], [0.05, 0.072, 0.056, 0.014]);
  b.move(-0.24, 0.07, 0.262, () => b.roll(0.1, () => {
    b.use('#dff2fa', wet).lathe([[0, -0.062], [0.036, -0.06], [0.036, -0.055], [0.006, -0.048], [0.005, 0.012], [0.03, 0.044], [0.066, 0.084], [0.063, 0.085], [0.026, 0.048], [0, 0.03]], 16);
    b.use('#ff9a7a', wet).lathe([[0.053, 0.0745], [0, 0.0755]], 16);
    // Not an olive.
    b.move(0.006, 0.085, 0.0, () => b.roll(-0.5, () => { b.use('#ffffff', wet); lump(b, [0.012, 0.036, 0.0085], (v) => (v[0] > 0 ? '#3f86b8' : '#d8f0f8'), { rows: 7, around: 8 }); fin(b, [[0.006, 0.03], [-0.006, 0.03]], [[0.022, 0.062], [0.004, 0.05], [-0.022, 0.062]], 4, { color: '#5aa8cc', thick: 0.006 }); }));
    limb(b, [[0.03, 0.055, 0.02], [0.062, 0.13, 0.03]], [0.0028, 0.0028], '#f2c14e', { around: 5, n: 2 });
  }));
  // Feet, polished; tails, pressed.
  pair(b, () => {
    b.move(0.09, -0.432, 0.075, () => { b.use('#ffffff', wet); lump(b, [0.062, 0.026, 0.07], (v) => mix(orange, '#ffca6a', clamp(v[1], 0, 1)), { rows: 6, around: 12 }); for (const x of [-0.036, 0, 0.036]) limb(b, [[x * 0.8, 0, 0.03], [x * 1.15, -0.004, 0.09], [x * 1.3, -0.012, 0.115]], [0.022, 0.019, 0.006], (g) => mix(orange, '#e8701a', g), { around: 7, n: 5 }); });
    limb(b, [[0.06, -0.24, -0.185], [0.075, -0.38, -0.21], [0.08, -0.48, -0.25]], [0.05, 0.05, 0.012], (g) => mix(suit, shine, g * 0.4), { around: 8, n: 7, flat: 0.3, up: [0, 0, 1] });
  });
  return b.build(0.35);
};

export const grenouille = (): MeshData => {
  const b = new Builder(1043);
  const [skin, dark, pale] = ['#6cc83c', '#2f8a34', '#f4f2b0'];
  b.use('#ffffff', wet);
  // A throne would suit this body.
  b.move(0, -0.13, -0.09, () => b.pitch(-0.5, () => lump(b, [0.235, 0.2, 0.29], (v) => mix(mix(skin, dark, clamp(-v[2] * 0.6 + v[1] * 0.25, 0, 1)), pale, smoothstep(-0.05, -0.55, v[1] - v[2] * 0.35)), { rows: 12, around: 20 })));
  b.move(0, 0.09, 0.11, () => lump(b, [0.235, 0.15, 0.2], (v) => mix(mix(skin, dark, clamp(-v[2] * 0.6 + v[1] * 0.2, 0, 1)), pale, smoothstep(-0.1, -0.35, v[1])), { rows: 13, around: 22, dent: (v) => 1 + 0.05 * Math.max(0, -v[1]) }));
  // A mouth from one ear to the other, and the mark of a hopeful prince.
  const jaw = (w: number, y: number, out = 0): Vec3 => { const r = Math.sqrt(1 - (y / 0.15) ** 2); return [Math.sin(w) * (0.235 * r + out), 0.09 + y, 0.11 + Math.cos(w) * (0.2 * r + out)]; };
  const grins = (wide: number, y: number): Vec3[] => Array.from({ length: 13 }, (_, q) => { const w = (q / 6 - 1) * wide; return jaw(w, y + 0.032 * (w / 1.36) ** 4, 0.001); });
  b.use('#ffffff', still);
  limb(b, grins(1.36, -0.022), [0.004, 0.0085, 0.0095, 0.0085, 0.004], '#2a5a28', { around: 5, n: 17 });
  b.use('#ffffff', wet);
  limb(b, grins(1.3, -0.038), [0.005, 0.014, 0.016, 0.014, 0.005], '#d8e88a', { around: 6, n: 15 });
  seat(b, jaw(-0.98, 0.022, 0.003), [Math.sin(-0.98), 0.1, Math.cos(-0.98)], [0, 1, 0], () => b.pitch(0.35, () => {
    b.use('#ffffff', still);
    limb(b, [[0, 0.004, -0.036], [0, 0.015, -0.014], [0, 0.009, 0], [0, 0.015, 0.014], [0, 0.004, 0.036]], [0.003, 0.009, 0.007, 0.009, 0.003], '#ee3a5e', { around: 5, n: 11 });
    limb(b, [[0, -0.003, -0.034], [0, -0.014, 0], [0, -0.003, 0.034]], [0.003, 0.0105, 0.003], '#ee3a5e', { around: 5, n: 8 });
  }));
  b.use('#ffffff', wet);
  const warts = (p: Vec3, size: Vec3, lean: number, list: ReadonlyArray<readonly [number, number, number]>): void => { b.move(...p, () => b.pitch(lean, () => { for (const [a, e, r] of list) b.move(Math.sin(a) * Math.sin(e) * size[0] * 0.98, Math.cos(e) * size[1] * 0.98, Math.cos(a) * Math.sin(e) * size[2] * 0.98, () => lump(b, [r, r * 0.7, r], '#4aa83a', { rows: 4, around: 7 })); })); };
  warts([0, -0.13, -0.09], [0.235, 0.2, 0.29], -0.5, [[2.2, 1.0, 0.034], [2.75, 1.25, 0.03], [-2.3, 0.95, 0.036], [-2.8, 1.3, 0.028], [3.14, 0.8, 0.032], [1.8, 1.35, 0.026], [-1.85, 1.3, 0.03]]);
  warts([0, 0.09, 0.11], [0.235, 0.15, 0.2], 0, [[2.6, 0.75, 0.022], [-2.5, 0.8, 0.024], [0.35, 0.72, 0.014], [-0.5, 0.75, 0.016]]);
  pair(b, (s) => {
    // Eyes on the roof.
    b.use('#ffffff', wet).move(0.125, 0.205, 0.1, () => lump(b, [0.082, 0.085, 0.08], (v) => mix(skin, dark, clamp(-v[2] * 0.5 + 0.1, 0, 1)), { rows: 9, around: 14 }));
    seat(b, [0.137, 0.22, 0.118], [0.62, 0.08, 1], [0, 1, 0], () => eye(b, 0.075, { white: '#fff8d8', iris: '#f0b42a', lid: '#58b434', open: s < 0 ? 0.68 : 0.58, mood: 0.05, under: 0.16, pupil: 0.44, slit: 1.45, size: 0.88, look: [-0.05, 0.02] }));
    b.move(0.026, 0.145, 0.297, () => lump(b, [0.007, 0.005, 0.005], '#2f7a30', { rows: 4, around: 6 }));
    // Hands flat, elbows out: royal posture.
    b.use('#ffffff', wet);
    limb(b, [[0.15, -0.05, 0.1], [0.255, -0.14, 0.14], [0.235, -0.27, 0.2], [0.24, -0.345, 0.24]], [0.066, 0.056, 0.04, 0.034], (g, a) => mix(skin, dark, 0.3 * (1 - g) + (Math.sin(a) > 0.6 ? 0.2 : 0)), { around: 9, n: 10 });
    const foot = (at: Vec3, turn: number, size: number, fan: readonly number[]): void => { b.move(...at, () => b.turn(turn, () => b.size(size, size, size, () => {
      const tips = fan.map((a): Vec3 => [Math.sin(a) * 0.115, -0.006, Math.cos(a) * 0.115]);
      b.use('#ffffff', wet);
      web(b, fan.map((a): Vec3 => [Math.sin(a) * 0.012, 0.012, Math.cos(a) * 0.012]), tips.map((p): Vec3 => [p[0] * 0.86, p[1], p[2] * 0.86]), { color: '#a4d85a', edge: '#d8f08a', ray: '#6cc83c', notch: 0.3, thick: 0.012 });
      for (const p of tips) { limb(b, [[0, 0.014, 0], [p[0] * 0.55, 0.012, p[2] * 0.55], p], [0.019, 0.0125, 0.012], (g) => mix(dark, skin, g), { around: 5, n: 4 }); b.move(...p, () => lump(b, [0.02, 0.014, 0.02], '#a4e05a', { rows: 4, around: 6 })); }
    }))); };
    foot([0.24, -0.36, 0.245], 0.25, 0.92, [-0.85, -0.28, 0.28, 0.85]);
    // And knees up to here.
    b.use('#ffffff', wet).move(0.225, -0.185, -0.12, () => b.roll(-0.25, () => b.pitch(0.35, () => lump(b, [0.095, 0.15, 0.19], (v) => mix(mix(skin, dark, clamp(v[1] * 0.4 - v[2] * 0.3, 0, 0.8)), pale, 0.4 * clamp(-v[1], 0, 1)), { rows: 9, around: 13 }))));
    limb(b, [[0.25, -0.27, 0.02], [0.3, -0.33, -0.12], [0.27, -0.35, -0.03]], [0.05, 0.045, 0.036], (g) => mix(dark, skin, g), { around: 8, n: 7 });
    foot([0.29, -0.362, 0.0], 0.55, 1.3, [-0.7, -0.24, 0.24, 0.7]);
  });
  // The crown: velvet, pearls, and stones of every colour.
  b.move(0, 0.232, 0.06, () => b.pitch(-0.14, () => b.roll(-0.07, () => {
    const [gold, light, shade] = ['#f8c22e', '#fff0a0', '#d8941c'];
    b.use('#ffffff', wet);
    const n = 30;
    const wall = (r: number, y: (q: number) => number): Vec3[] => Array.from({ length: n + 1 }, (_, q) => { const a = (q / n) * Math.PI * 2; return [Math.sin(a) * r, y(q), Math.cos(a) * r]; });
    const peak = (q: number): number => 0.078 + 0.062 * Math.max(0, 1 - Math.abs((q % 6) - 3) / 2);
    b.skin([wall(0.094, () => 0), wall(0.099, () => 0.006), wall(0.099, () => 0.022), wall(0.094, () => 0.028), wall(0.106, peak), wall(0.098, peak), wall(0.08, () => 0.02)], (r) => [gold, light, light, gold, light, light, shade][r]);
    lump(b, [0.077, 0.09, 0.077], (v) => mix('#a01a44', '#e23a62', clamp(v[1] * 1.4 - 0.4, 0, 1)), { rows: 8, around: 14 });
    for (let q = 0; q < 5; q++) {
      const a = ((q * 6 + 3) / n) * Math.PI * 2;
      b.move(Math.sin(a) * 0.105, 0.148, Math.cos(a) * 0.105, () => lump(b, [0.0135, 0.0135, 0.0135], light, { rows: 5, around: 7 }));
      b.move(Math.sin(a) * 0.1, 0.056, Math.cos(a) * 0.1, () => b.turn(a, () => lump(b, [0.0135, 0.018, 0.009], ['#ff4a7a', '#3fb0f0', '#58d07a', '#ff9a3a', '#b07af0'][q], { rows: 5, around: 8 })));
    }
    for (let q = 0; q < 15; q++) { const a = (q / 15) * Math.PI * 2; b.move(Math.sin(a) * 0.1, 0.014, Math.cos(a) * 0.1, () => lump(b, [0.007, 0.007, 0.007], '#fffaf0', { rows: 4, around: 5 })); }
  })));
  return b.build(0.35);
};

export const tortue = (): MeshData => {
  const b = new Builder(1028);
  const [skin, dark, pale, orange] = ['#74c054', '#3a8a48', '#e4eea0', '#ff8a1e'];
  const dome = (t: number, a: number): Vec3 => { const e = clamp(t, 0, 1) * 1.62; const [r, y] = [Math.sin(e), Math.cos(e)]; return [-Math.sin(a) * r * 0.3, 0.005 + y * 0.215, -0.07 + Math.cos(a) * r * 0.335]; };
  const shell = surface(0.45, dome);
  // Where a spot of the shell is, given from above as shares of its width and length.
  const over = (x: number, z: number, up: number): Vec3 => shell.at(Math.max(0.004, Math.asin(clamp(Math.hypot(x, z), 0, 0.999)) / 1.62), Math.atan2(-x, z), up);
  b.use('#ffffff', wet);
  b.skin(Array.from({ length: 11 }, (_, r) => Array.from({ length: 29 }, (_, s) => dome(r / 10, (s / 28) * Math.PI * 2))), () => '#2f5a2c');
  // Thirteen plates on top, as on every proper turtle, and the gutter between them.
  const slab = (list: readonly Point[], tone: string): void => {
    const [cx, cz] = [0, 1].map((i) => list.reduce((q, p) => q + p[i], 0) / list.length);
    const round = list.flatMap((p, q) => { const n = list[(q + 1) % list.length]; return [p, [(p[0] + n[0]) / 2, (p[1] + n[1]) / 2] as const]; });
    const loop = (k: number, up: number): Vec3[] => [...round, round[0]].map(([x, z]) => over(cx + (x - cx) * k, cz + (z - cz) * k, up));
    b.skin([loop(0, 0.03), loop(0.42, 0.027), loop(0.5, 0.0235), loop(0.86, 0.019), loop(0.97, 0.001)], (r) => [lift(tone, 0.35), lift(tone, 0.3), dim(tone, 0.1), tone, dim(tone, 0.35)][r]);
  };
  const greens = ['#7a9a3a', '#6a8c34', '#86a848'];
  const mid = [0.86, 0.5, 0.16, -0.18, -0.52, -0.86];
  for (let q = 0; q < 5; q++) { const [z0, z1, w] = [mid[q], mid[q + 1], [0.2, 0.27, 0.3, 0.27, 0.2][q]]; slab(([[w * 0.72, z0], [w * 1.12, (z0 + z1) / 2], [w * 0.72, z1], [-w * 0.72, z1], [-w * 1.12, (z0 + z1) / 2], [-w * 0.72, z0]] as Point[]).reverse(), greens[q % 3]); }
  for (const s of [1, -1]) for (let q = 0; q < 4; q++) {
    const [z0, z1] = [0.68 - q * 0.3425, 0.3375 - q * 0.3425];
    const [inner, next] = [[0.225, 0.3], [0.3, 0.335], [0.335, 0.3], [0.3, 0.225]][q];
    const rim = (z: number): number => Math.sqrt(Math.max(0.02, 0.8 - z * z));
    const list: Point[] = [[inner * 0.78, z0], [rim(z0), z0], [rim(z1), z1], [next * 0.78, z1], [(inner + next) * 0.56, (z0 + z1) / 2]].map(([x, z]) => [x * s, z] as const);
    slab(s > 0 ? list.reverse() : list, greens[(q + 1) % 3]);
  }
  // Rim and plastron.
  b.skin([[0.9, -0.04], [1.0, -0.036], [1.1, -0.012], [1.09, 0.012], [0.98, 0.026]].map(([k, y]) => Array.from({ length: 37 }, (_, s): Vec3 => { const a = (s / 36) * Math.PI * 2; const g = k + (k > 1.05 && s % 4 === 0 ? 0.02 : 0); return [Math.sin(a) * 0.3 * g, y, -0.07 + Math.cos(a) * 0.335 * g]; })), (r, s) => (r === 0 ? '#c8a050' : s % 4 === 0 ? '#4a7030' : '#9ab850'));
  b.move(0, -0.025, -0.07, () => lump(b, [0.275, 0.085, 0.31], (v) => (Math.abs(v[0]) < 0.06 || Math.abs(((v[2] * 2.5 + 10) % 1) - 0.5) > 0.4 ? '#c8984a' : '#f2d890'), { rows: 9, around: 22 }));
  // The head: round, bald, and full of confidence.
  limb(b, [[0, 0.02, 0.18], [0, 0.05, 0.27], [0, 0.09, 0.33]], [0.085, 0.075, 0.07], (g, a) => (Math.sin(a) < -0.3 ? pale : mix(dark, skin, g)), { around: 12, n: 6 });
  b.move(0, 0.115, 0.355, () => lump(b, [0.128, 0.122, 0.135], (v) => mix(mix(skin, dark, clamp(-v[2] * 0.5 + v[1] * 0.1, 0, 1)), pale, smoothstep(-0.25, -0.65, v[1])), { rows: 14, around: 22, dent: (v) => 1 + 0.1 * Math.exp(-(((v[1] + 0.32) / 0.3) ** 2)) * Math.max(0, v[2]) }));
  // The band, and its two tails in the wind.
  const band = surface(0.1, (t, a) => { const y = 0.42 - t * 0.55; const r = Math.sqrt(1 - y * y); return [-Math.sin(a) * 0.131 * r, 0.115 + y * 0.125, 0.355 + Math.cos(a) * 0.138 * r]; });
  b.use('#ffffff', still);
  b.skin([[0.02, 0], [0, 0.006], [0.12, 0.013], [0.88, 0.013], [1, 0.006], [0.98, 0]].map(([t, up]) => Array.from({ length: 25 }, (_, s) => band.at(t, (s / 24) * Math.PI * 2, up))), (r) => (r === 2 || r === 3 ? orange : '#e06a10'));
  b.move(0, 0.13, 0.212, () => lump(b, [0.03, 0.028, 0.022], '#e06a10', { rows: 6, around: 10 }));
  for (const s of [1, -1]) limb(b, [[s * 0.008, 0.13, 0.205], [s * 0.05, 0.2, 0.15], [s * 0.05 - 0.02, 0.245, 0.09], [s * 0.1 - 0.03, 0.255 + s * 0.02, 0.03]], [0.012, 0.024, 0.026, 0.018], (g) => mix('#e06a10', '#ffa84a', Math.sin(g * 9) * 0.5 + 0.5), { around: 6, n: 11, flat: 0.22, up: [0.3, 0, 1] });
  pair(b, (s) => {
    seat(b, [0.058, 0.142, 0.462], [0.42, 0.02, 1], [0, 1, 0], () => eye(b, 0.041, { iris: '#6a4a2a', lid: orange, open: s < 0 ? 0.94 : 0.74, mood: 0.22, pupil: 0.44, look: [-0.1, 0.04] }));
    b.use('#ffffff', wet).move(0.014, 0.088, 0.502, () => lump(b, [0.0048, 0.0036, 0.004], '#2f6a3a', { rows: 4, around: 5 }));
    // Paws.
    const paw = (path: readonly Vec3[], r: number, toes: Vec3): void => {
      limb(b, path, [r, r * 0.95, r * 0.82], (g, a) => mix(mix(dark, skin, g), pale, 0.35 * smoothstep(-0.2, -0.9, Math.sin(a))), { around: 10, n: 8 });
      const p = path[path.length - 1];
      for (const q of [-1, 0, 1]) b.move(p[0] + toes[0] * 0.8 - toes[2] * q * 0.8, p[1] + toes[1], p[2] + toes[2] * 0.8 + toes[0] * q * 0.8, () => lump(b, [r * 0.46, r * 0.4, r * 0.46], (v) => mix(skin, pale, clamp(v[2] * 0.4 + v[1] * 0.3, 0, 1)), { rows: 6, around: 9 }));
    };
    if (s < 0) paw([[0.2, -0.01, 0.13], [0.33, 0.03, 0.2], [0.33, 0.11, 0.3]], 0.056, [-0.01, 0.028, 0.03]);
    else paw([[0.2, -0.02, 0.13], [0.33, -0.06, 0.2], [0.37, -0.12, 0.28]], 0.056, [0.02, -0.012, 0.045]);
    paw([[0.18, -0.03, -0.27], [0.28, -0.08, -0.36], [0.3, -0.13, -0.42]], 0.058, [0.03, -0.012, -0.035]);
  });
  limb(b, [[0, -0.02, -0.38], [0, -0.03, -0.45], [0.012, -0.012, -0.5]], [0.034, 0.02, 0.003], (g) => mix(dark, skin, g), { around: 8, n: 6 });
  b.use('#ffffff', still);
  limb(b, [[-0.066, 0.058, 0.456], [-0.02, 0.046, 0.49], [0.03, 0.05, 0.488], [0.08, 0.078, 0.447]], [0.003, 0.0065, 0.0065, 0.003], '#2a4a24', { around: 5, n: 11 });
  // Four cheeses, no pineapple.
  b.move(-0.335, 0.175, 0.335, () => b.turn(0.5, () => b.pitch(0.55, () => b.roll(0.12, () => {
    const slice = (k: number, y: number): Vec3[] => { const p: readonly Point[] = [[-0.075, 0.09], [-0.03, 0.103], [0.03, 0.103], [0.075, 0.09], [0.04, 0.0], [0, -0.11], [-0.04, 0.0]]; return [...p, p[0]].map(([x, z]) => [x * k, y, z * k]); };
    b.use('#ffffff', still);
    b.skin([slice(0, -0.01), slice(1, -0.01), slice(1.02, 0.004), slice(0.98, 0.013), slice(0, 0.015)], (r) => ['#d8903a', '#d8903a', '#f0b054', '#ffd65a', '#ffe07a'][r]);
    limb(b, [[-0.078, 0.008, 0.09], [-0.03, 0.013, 0.106], [0.03, 0.013, 0.106], [0.078, 0.008, 0.09]], [0.017, 0.019, 0.017], (g) => mix('#d8883a', '#f4b860', Math.sin(g * 20) * 0.5 + 0.5), { around: 7, n: 9 });
    for (const [x, z, r] of [[-0.022, 0.055, 0.021], [0.028, 0.03, 0.02], [-0.004, -0.02, 0.017]] as const) b.move(x, 0.016, z, () => b.use('#e2422e', wet).lathe([[r, 0], [r * 0.9, 0.006], [0, 0.0055]], 11));
    b.use('#ffffff', still);
    for (const [x, z] of [[0.035, 0.07], [-0.028, 0.012], [0.008, 0.068]] as const) b.move(x, 0.018, z, () => lump(b, [0.009, 0.004, 0.005], '#4a9a3a', { rows: 4, around: 6 }));
    for (const [x, z, l] of [[0.052, 0.03, 0.05], [0.026, -0.04, 0.07], [-0.046, 0.02, 0.035]] as const) limb(b, [[x * 0.9, 0.01, z], [x * 1.08, -0.01, z], [x * 1.1, -0.012 - l, z]], [0.009, 0.0075, 0.009], '#ffd65a', { around: 6, n: 5 });
  }))));
  // Two sticks and a chain, slung over the shell.
  b.use('#ffffff', wet);
  for (const [p, q] of [[over(-0.62, 0.1, 0.05), over(-0.08, -0.34, 0.055)], [over(0.1, 0.42, 0.055), over(0.55, -0.02, 0.05)]] as const) limb(b, [p, q], [0.017, 0.017], '', { around: 8, bands: ['#f2c14e', '#7a3f26', '#8e4a2c', '#8e4a2c', '#7a3f26', '#f2c14e'], n: 6 });
  through([over(-0.08, -0.34, 0.055), over(0.05, -0.42, 0.036), over(0.2, -0.2, 0.036), over(0.12, 0.1, 0.036), over(0.1, 0.42, 0.055)], 15).forEach((p, q) => { if (q % 14) b.move(...p, () => b.turn(q * 0.8, () => b.roll(q % 2 ? 0.9 : -0.4, () => b.use('#dfe6ee', wet).size(0.6, 1, 1.25, () => ring(b, 0.0105, 0.0035, 6))))); });
  return b.build(0.35);
};
