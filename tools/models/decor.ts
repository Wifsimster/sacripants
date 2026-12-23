import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';
import { WOOD, WOOD_PALE } from './lib/assets/homes.ts';

/** What makes the island look lived in, and the sea look wide. Drawn in metres. */

const still = { vary: 0, snow: 0 } as const;
const FLAGS = ['#e4572e', '#f3c74d', '#3f9fc4', '#fff3dd', '#5fae5a', '#e98ab0'] as const;

/** A string of flags, so many metres long, hung between two lamps. */
const bunting = (long: number): MeshData => {
  const b = new Builder(1001);
  const at = (x: number): Vec3 => [x, -0.4 * (1 - ((x * 2) / long) ** 2), 0];
  b.use('#efe3cc', { ...still, sway: 0.012 }).tube(Array.from({ length: 21 }, (_, k) => at((k / 20 - 0.5) * long)), 0.018, 5);
  const n = Math.round(long * 1.8);
  for (let k = 0; k < n; k++) {
    const x = ((k + 0.5) / n - 0.5) * (long - 0.5);
    const [a, c] = [at(x - 0.19), at(x + 0.19)];
    b.use(FLAGS[k % 6], { snow: 0, vary: 0.03, sway: 0.02 });
    const tip: Vec3 = [x, at(x)[1] - 0.42, 0.03 * (k % 3 - 1)];
    b.face([a, tip, c]).face([c, tip, a], 0.86);
  }
  return b.build(0);
};

/** A spot on the sand: a parasol, two towels, a cooler, and the big radio everyone carried in those years. */
const beachNest = (): MeshData => {
  const b = new Builder(1002);
  b.pitch(0.1, () => {
    b.use('#f4ead6', still).cylinder(0.035, 0.03, 2.5, 8);
    b.move(0, 2.02, 0, () => {
      const n = 12;
      const p = (a: number, r: number, y: number): Vec3 => [Math.sin(a) * r, y, Math.cos(a) * r];
      for (let k = 0; k < n; k++) {
        const [a0, a1] = [(k / n) * Math.PI * 2, ((k + 1) / n) * Math.PI * 2];
        const am = (a0 + a1) / 2;
        const color = k % 2 ? '#fff6e6' : '#e4492f';
        b.use(color, { vary: 0.01, snow: 0.6 });
        const [top, mid0, mid1, low0, low1] = [p(0, 0, 0.62), p(a0, 0.85, 0.42), p(a1, 0.85, 0.42), p(a0, 1.5, 0), p(a1, 1.5, 0)];
        b.face([top, mid0, mid1]).face([mid0, low0, low1, mid1], 0.97);
        b.face([mid1, mid0, top], 0.7).face([mid1, low1, low0, mid0], 0.66);
        b.face([low0, p(am, 1.49, -0.16), low1], 0.92).face([low1, p(am, 1.49, -0.16), low0], 0.66);
      }
      b.use('#f3c74d', still).move(0, 0.66, 0, () => b.ball(0.07));
    });
  });
  const towel = (color: string, stripe: string): void => {
    b.use(color, { vary: 0.01, snow: 0.6 }).box(0.95, 0.035, 1.9, { bevel: 0.012 });
    for (let k = 0; k < 4; k++) b.use(stripe, { vary: 0, snow: 0.6 }).move(0, 0.004, -0.7 + k * 0.46, () => b.box(0.955, 0.036, 0.13, { bevel: 0 }));
    b.use('#fff6e6', still);
    for (const z of [-0.98, 0.98]) for (let k = 0; k < 9; k++) b.move(-0.42 + k * 0.105, 0, z, () => b.box(0.025, 0.02, 0.09, { bevel: 0 }));
  };
  b.move(1.25, 0, 0.35, () => b.turn(0.2, () => towel('#3f9fc4', '#fff6e6')));
  b.move(-1.3, 0, 0.5, () => b.turn(-0.14, () => towel('#f3c74d', '#e4572e')));
  // The radio, its two cones, its cassette and its handle.
  b.move(0.2, 0, 1.15, () => b.turn(0.35, () => {
    b.use('#3b3f4a', still).box(0.78, 0.4, 0.2, { bevel: 0.03 });
    b.use('#cfd6dc', still).move(0, 0.3, 0.01, () => b.box(0.7, 0.07, 0.2, { bevel: 0.01, middle: true }));
    for (const s of [-1, 1]) b.move(s * 0.25, 0.155, 0.1, () => b.pitch(Math.PI / 2, () => {
      b.use('#cfd6dc', still).lathe([[0.115, 0], [0.12, 0.012], [0.1, 0.018]], 16);
      b.use('#1d2028', still).lathe([[0.1, 0.014], [0.045, 0.002], [0, 0.012]], 16);
    }));
    b.use('#e4572e', still).move(0, 0.16, 0.1, () => b.box(0.19, 0.12, 0.02, { bevel: 0.004, middle: true }));
    b.use('#1d2028', still).move(0, 0.16, 0.106, () => b.box(0.12, 0.05, 0.02, { bevel: 0.002, middle: true }));
    for (let k = 0; k < 5; k++) b.use(FLAGS[k], still).move(-0.16 + k * 0.08, 0.41, 0.04, () => b.box(0.05, 0.03, 0.05, { bevel: 0.005, middle: true }));
    b.use('#cfd6dc', still).tube([[-0.34, 0.4, -0.02], [-0.33, 0.54, -0.02], [0.33, 0.54, -0.02], [0.34, 0.4, -0.02]], 0.016, 6);
    b.tube([[0.33, 0.4, -0.06], [0.55, 0.95, -0.12]], 0.008, 5);
  }));
  b.move(-0.35, 0, -0.75, () => b.turn(-0.3, () => {
    b.use('#e4492f', { vary: 0.01, snow: 0.6 }).box(0.62, 0.36, 0.4, { bevel: 0.03 });
    b.use('#fff6e6', { vary: 0, snow: 0.6 }).move(0, 0.36, 0, () => b.box(0.66, 0.1, 0.44, { bevel: 0.03 }));
  }));
  b.use('#fff6e6', still).move(1.5, 0.2, -0.75, () => b.ball(0.2, 0.2, 0.2, { detail: 3, paint: (n) => (n[1] > 0.93 ? 1 : Math.sin(Math.atan2(n[0], n[2]) * 3) > 0 ? 1 : 0.62) }));
  return b.build(0.5);
};

/** A clinker boat left upside down to dry, its oars leaning on it. */
const rowboat = (): MeshData => {
  const b = new Builder(1003);
  const [half, wide, high] = [1.75, 0.72, 0.62];
  /** Along the hull `s` from stern to bow, around it `r` from the gunwale to the keel. */
  const at = (s: number, r: number, out: number, side: number): Vec3 => {
    const end = s < 0 ? 1 - 0.42 * s * s : Math.sqrt(Math.max(0, 1 - s ** 2.6));
    const a = r * Math.PI * 0.5;
    return [side * (Math.cos(a) * wide * end + out * Math.cos(a) * 0.8), Math.sin(a) * high * (0.62 + 0.38 * end) + out * Math.sin(a) + 0.03 + 0.1 * Math.max(0, s) ** 3, s * half];
  };
  const [strakes, steps] = [5, 12];
  for (const side of [-1, 1]) {
    for (let r = 0; r < strakes; r++) {
      b.use(['#f3e6cd', '#3f8fc0', '#3f8fc0', '#3f8fc0', '#e4572e'][r], { vary: 0.035 });
      for (let k = 0; k < steps; k++) {
        const [s0, s1] = [-1 + (k / steps) * 2, -1 + ((k + 1) / steps) * 2];
        // Each plank laps over the one below it.
        const quad = [at(s0, r / strakes, 0.035, side), at(s1, r / strakes, 0.035, side), at(s1, (r + 1) / strakes, 0, side), at(s0, (r + 1) / strakes, 0, side)];
        b.face(side > 0 ? quad.reverse() : quad);
        const lip = [at(s0, r / strakes, 0, side), at(s1, r / strakes, 0, side), at(s1, r / strakes, 0.035, side), at(s0, r / strakes, 0.035, side)];
        b.face(side > 0 ? lip.reverse() : lip, 0.7);
      }
    }
  }
  const stern = Array.from({ length: 9 }, (_, k): Vec3 => (k <= 4 ? at(-1, k / 4, 0.01, -1) : at(-1, (8 - k) / 4, 0.01, 1)));
  b.use(WOOD_PALE, { vary: 0.03 }).face([...stern].reverse()).face(stern, 0.7);
  b.use(WOOD, { vary: 0.03 }).tube(Array.from({ length: 11 }, (_, k) => { const v = at(-1 + k * 0.2, 1, 0.03, 1); return [0, v[1], v[2]] as Vec3; }), 0.04, 6);
  for (const s of [-1, 1]) b.move(0, 0, s * 0.16, () => {
    const [low, top]: Vec3[] = [[1.27, 0.04, -0.75], [-0.02, 0.9, 0.75]];
    b.use(WOOD_PALE, { vary: 0.03 }).tube([low, top], 0.028, 6);
    b.use('#e4572e', { vary: 0.02 }).tube([[low[0] + 0.02, low[1], low[2] - 0.02], [low[0] - 0.2, low[1] + 0.12, low[2] + 0.23]], [0.075, 0.05], 5);
  });
  return b.build(0.6);
};

/** What the winter storms brought: a bleached trunk, its roots in the air. */
const driftwood = (): MeshData => {
  const b = new Builder(1004);
  b.use('#cbbfae', { vary: 0.04 });
  b.tube([[-1.7, 0.1, 0.1], [-0.8, 0.2, -0.05], [0.2, 0.17, 0.06], [1.2, 0.24, -0.02], [1.6, 0.34, 0]], [0.1, 0.17, 0.2, 0.21, 0.16], 8);
  for (const [y, z, l] of [[0.5, 0.35, 0.3], [0.75, 0, 0.34], [0.42, -0.42, 0.25], [0.1, 0.3, 0.2]] as const) b.tube([[1.45, 0.3, 0], [1.75, 0.3 + y * 0.45, z * 0.6], [1.8 + l, 0.25 + y, z]], [0.12, 0.07, 0.01], 6);
  b.tube([[-0.4, 0.28, 0], [-0.6, 0.62, 0.12], [-0.55, 0.92, 0.3]], [0.07, 0.045, 0.008], 6);
  b.use('#b5a996', { vary: 0.04 }).tube([[-0.9, 0.06, 0.9], [0.1, 0.09, 0.75], [0.7, 0.05, 0.95]], [0.03, 0.055, 0.02], 6);
  return b.build(0.6);
};

/** A hopscotch in chalk, from the earth to the sky. */
const marelle = (): MeshData => {
  const b = new Builder(1005);
  const chalk = (color: string): Builder => b.use(color, { vary: 0.05, snow: 1 });
  const stroke = (x0: number, z0: number, x1: number, z1: number, w = 0.05): void => {
    const [dx, dz] = [x1 - x0, z1 - z0];
    const l = Math.hypot(dx, dz) || 1;
    const [ox, oz] = [(-dz / l) * w * 0.5, (dx / l) * w * 0.5];
    b.face([[x0 + ox, 0.012, z0 + oz], [x1 + ox, 0.012, z1 + oz], [x1 - ox, 0.012, z1 - oz], [x0 - ox, 0.012, z0 - oz]]);
  };
  const frame = (x: number, z: number, w = 0.86): void => {
    const h = 0.43;
    stroke(x - w / 2, z - h, x + w / 2, z - h);
    stroke(x + w / 2, z - h, x + w / 2, z + h);
    stroke(x + w / 2, z + h, x - w / 2, z + h);
    stroke(x - w / 2, z + h, x - w / 2, z - h);
  };
  // Seven strokes are enough to write any figure.
  const SEG = ['', 'bc', 'abged', 'abgcd', 'fgbc', 'afgcd', 'afgedc', 'abc', 'abcdefg'];
  const digit = (n: number, x: number, z: number): void => {
    const [w, h] = [0.13, 0.22];
    const s: Record<string, [number, number, number, number]> = { a: [-w, h, w, h], b: [w, h, w, 0], c: [w, 0, w, -h], d: [-w, -h, w, -h], e: [-w, 0, -w, -h], f: [-w, h, -w, 0], g: [-w, 0, w, 0] };
    for (const c of SEG[n]) stroke(x + s[c][0], z - s[c][1], x + s[c][2], z - s[c][3], 0.055);
  };
  const cells: [number, number][] = [[0, 2.6], [0, 1.74], [0, 0.88], [-0.43, 0.02], [0.43, 0.02], [0, -0.84], [-0.43, -1.7], [0.43, -1.7]];
  cells.forEach(([x, z], k) => {
    chalk(k % 3 === 1 ? '#ffd9e6' : k % 3 === 2 ? '#d8f0ff' : '#fffaf0');
    frame(x, z);
    digit(k + 1, x, z);
  });
  chalk('#fff0b8');
  for (let k = 0; k < 14; k++) {
    const [a, c] = [(k / 14) * Math.PI, ((k + 1) / 14) * Math.PI];
    stroke(Math.cos(a) * 0.86, -2.13 - Math.sin(a) * 0.86, Math.cos(c) * 0.86, -2.13 - Math.sin(c) * 0.86);
  }
  for (let k = 0; k < 8; k++) { const a = (k / 8) * Math.PI * 2; stroke(Math.cos(a) * 0.17, -2.5 + Math.sin(a) * 0.17, Math.cos(a) * 0.32, -2.5 + Math.sin(a) * 0.32, 0.04); }
  b.use('#8f8779', { vary: 0.1 }).move(0.2, 0, 1.6, () => b.box(0.12, 0.035, 0.1, { bevel: 0.012 }));
  return b.build(0);
};

/** A small red bicycle with a crate in front, a blanket in the crate, and room for a friend who wants to phone home. */
const bicycle = (): MeshData => {
  const b = new Builder(1006);
  const wheel = (z: number): void => void b.move(0, 0.33, z, () => {
    const loop = (r: number): Vec3[] => Array.from({ length: 21 }, (_, k): Vec3 => [0, Math.sin((k / 20) * Math.PI * 2) * r, Math.cos((k / 20) * Math.PI * 2) * r]);
    b.use('#2c2a30', still).tube(loop(0.3), 0.034, 6);
    b.use('#cfd6dc', still).tube(loop(0.262), 0.012, 5);
    for (let k = 0; k < 9; k++) { const a = (k / 9) * Math.PI * 2; b.tube([[0, 0, 0], [0, Math.sin(a) * 0.26, Math.cos(a) * 0.26]], 0.005, 3); }
    b.roll(Math.PI / 2, () => b.move(0, -0.05, 0, () => b.cylinder(0.035, 0.035, 0.1, 8)));
  });
  b.roll(-0.13, () => {
    wheel(-0.52);
    wheel(0.52);
    b.use('#d8382c', still);
    for (const [p, q] of [[[0, 0.33, -0.52], [0, 0.32, -0.08]], [[0, 0.32, -0.08], [0, 0.74, -0.24]], [[0, 0.33, -0.52], [0, 0.66, -0.22]], [[0, 0.68, -0.22], [0, 0.74, 0.36]], [[0, 0.32, -0.08], [0, 0.62, 0.38]]] as [Vec3, Vec3][]) b.tube([p, q], 0.026, 7);
    b.tube([[0, 0.33, 0.52], [0, 0.6, 0.4], [0, 0.88, 0.32]], 0.026, 7);
    b.use('#2c2a30', still).move(0, 0.8, -0.27, () => b.ball(0.075, 0.045, 0.14, { detail: 2 }));
    b.use('#cfd6dc', still).tube([[-0.26, 1.02, 0.22], [-0.2, 1.04, 0.3], [0, 0.9, 0.33], [0.2, 1.04, 0.3], [0.26, 1.02, 0.22]], 0.018, 6);
    b.use('#f3c74d', still);
    for (const s of [-1, 1]) b.tube([[s * 0.2, 1.035, 0.29], [s * 0.28, 1.01, 0.19]], 0.026, 7);
    b.use('#cfd6dc', still).tube([[0.02, 0.32, -0.08], [0.1, 0.2, -0.02]], 0.014, 5).tube([[-0.02, 0.32, -0.08], [-0.1, 0.44, -0.14]], 0.014, 5);
    b.use('#2c2a30', still);
    for (const [s, y, z] of [[1, 0.2, -0.02], [-1, 0.44, -0.14]] as const) b.move(s * 0.14, y, z, () => b.box(0.1, 0.02, 0.07, { bevel: 0.005, middle: true }));
    b.move(0, 0.9, 0.58, () => {
      for (const s of [-1, 1]) {
        b.use(WOOD_PALE, { vary: 0.06, snow: 0.5 });
        for (let k = 0; k < 3; k++) {
          b.move(s * 0.17, k * 0.085, 0, () => b.box(0.018, 0.07, 0.32, { bevel: 0.004 }));
          b.move(0, k * 0.085, s * 0.15, () => b.box(0.34, 0.07, 0.018, { bevel: 0.004 }));
        }
      }
      b.use(WOOD_PALE, still).box(0.34, 0.02, 0.3, { bevel: 0 });
      b.use('#fff6ea', { vary: 0, snow: 0.5 }).move(0, 0.24, 0, () => b.ball(0.15, 0.13, 0.13, { detail: 3, carved: true, shape: (n) => 1 + Math.sin(Math.atan2(n[0], n[2]) * 7) * 0.04 }));
    });
  });
  b.use('#cfd6dc', still).tube([[0.02, 0.3, -0.1], [0.24, 0, -0.16]], 0.013, 5);
  return b.build(0.2);
};

const barrow = (): MeshData => {
  const b = new Builder(1007);
  b.move(0, 0.34, 0, () => {
    b.use('#4f8f6a', { vary: 0.02 }).box(0.62, 0.05, 0.86, { bevel: 0.01 });
    for (const s of [-1, 1]) b.move(s * 0.33, 0.02, 0, () => b.roll(-s * 0.28, () => b.box(0.04, 0.3, 0.92, { bevel: 0.01 })));
    b.move(0, 0.02, 0.45, () => b.pitch(0.42, () => b.box(0.68, 0.32, 0.04, { bevel: 0.01 })));
    b.move(0, 0.02, -0.44, () => b.pitch(-0.16, () => b.box(0.66, 0.24, 0.04, { bevel: 0.01 })));
  });
  for (const s of [-1, 1]) {
    b.use(WOOD, { vary: 0.04 }).tube([[s * 0.16, 0.24, 0.78], [s * 0.24, 0.34, 0.2], [s * 0.3, 0.44, -0.5], [s * 0.31, 0.5, -1.02]], 0.03, 6);
    b.tube([[s * 0.27, 0.36, -0.3], [s * 0.29, 0, -0.36]], 0.028, 6);
  }
  b.move(0, 0.22, 0.8, () => b.roll(Math.PI / 2, () => b.move(0, -0.05, 0, () => { b.use('#2c2a30', still).cylinder(0.22, 0.22, 0.1, 16); b.use('#f3c74d', still).move(0, -0.005, 0, () => b.cylinder(0.12, 0.12, 0.11, 12)); })));
  for (const [x, z, r, c] of [[-0.12, -0.12, 0.2, '#ee8a2c'], [0.16, 0.14, 0.18, '#f29b38'], [-0.1, 0.24, 0.15, '#e5782a']] as const) {
    b.use(c, { vary: 0.03 }).move(x, 0.5, z, () => b.ball(r, r * 0.8, r, { detail: 3, carved: true, shape: (n) => 1 - 0.09 * (1 - Math.abs(Math.sin(Math.atan2(n[0], n[2]) * 4))) }));
    b.use('#5a7a3a', still).tube([[x, 0.5 + r * 0.72, z], [x + 0.03, 0.5 + r * 1.08, z]], [0.022, 0.014], 5);
  }
  return b.build(0.6);
};

/** Half a barrel, full to the brim with flowers. */
const planter = (): MeshData => {
  const b = new Builder(1008);
  b.use(WOOD, { vary: 0.05 }).lathe([[0.34, 0], [0.44, 0.22], [0.46, 0.44], [0.41, 0.44], [0.4, 0.38], [0, 0.38]], 16);
  for (const [y, r] of [[0.09, 0.39], [0.33, 0.462]] as const) b.use('#6a6f76', still).move(0, y, 0, () => b.lathe([[r, -0.028], [r + 0.012, -0.02], [r + 0.012, 0.02], [r, 0.028]], 16));
  for (let k = 0; k < 24; k++) {
    const a = k * 2.4;
    const r = 0.4 * Math.sqrt((k + 0.5) / 24);
    const h = 0.58 + (0.4 - r) * 0.55 + ((k * 7) % 5) * 0.025;
    const [x, z] = [Math.sin(a) * r, Math.cos(a) * r];
    b.use(k % 2 ? '#5ea043' : '#73b54c', { vary: 0.08, sway: 0.03 }).move(x * 0.95, h - 0.14, z * 0.95, () => b.ball(0.12, 0.1, 0.12, { detail: 1 }));
    if (k % 4 === 3) continue;
    b.use(['#e4572e', '#fff3dd', '#e98ab0', '#f3c74d'][k % 4 === 0 ? (k / 4) % 4 | 0 : k % 3], { vary: 0.05, sway: 0.04 });
    b.move(x * 1.15, h, z * 1.15, () => b.pitch(z * 1.2, () => b.roll(-x * 1.2, () => {
      for (let q = 0; q < 5; q++) b.turn((q / 5) * Math.PI * 2, () => b.move(0, 0, 0.055, () => b.ball(0.038, 0.016, 0.048)));
      b.use('#f3b43c', { vary: 0, sway: 0.04 }).move(0, 0.014, 0, () => b.ball(0.026, 0.02, 0.026));
    })));
  }
  return b.build(0.5);
};

/** A checked cloth, a basket, and what is left of lunch. */
const picnic = (): MeshData => {
  const b = new Builder(1009);
  for (let j = 0; j < 8; j++) for (let k = 0; k < 8; k++) {
    const tone = ((j % 2) + (k % 2)) as 0 | 1 | 2;
    b.use(['#fff6ea', '#ee8573', '#d8382c'][tone], { vary: 0.01, snow: 1 }).move(-0.98 + j * 0.28, 0.02 + 0.012 * Math.sin(j * 1.7 + k), -0.98 + k * 0.28, () => b.box(0.282, 0.03, 0.282, { bevel: 0 }));
  }
  b.move(-0.5, 0.05, -0.45, () => b.turn(0.5, () => {
    b.use('#b98a4e', { vary: 0.03 });
    b.lathe([[0.2, 0], [0.27, 0.06], [0.3, 0.26], [0.27, 0.26], [0.24, 0.1], [0, 0.08]], 14, { rough: 0.015 });
    for (const y of [0.08, 0.17, 0.25]) b.use('#8e6433', { vary: 0.03 }).move(0, y, 0, () => b.lathe([[0.285, -0.014], [0.312, 0], [0.285, 0.014]], 14));
    b.tube(Array.from({ length: 9 }, (_, k): Vec3 => { const a = (k / 8) * Math.PI; return [Math.cos(a) * 0.28, 0.24 + Math.sin(a) * 0.3, 0]; }), 0.022, 6);
    b.use('#dba052', { vary: 0.03 }).tube([[-0.06, 0.16, 0.02], [0.16, 0.44, 0.08], [0.2, 0.52, 0.1]], [0.05, 0.055, 0.02], 7);
    b.use('#5a8f3a', still).move(-0.08, 0.2, -0.08, () => b.roll(0.2, () => b.lathe([[0, 0], [0.05, 0], [0.05, 0.2], [0.018, 0.27], [0.018, 0.34], [0, 0.34]], 9)));
  }));
  b.use('#fff8ee', still).move(0.35, 0.05, 0.2, () => b.lathe([[0.1, 0], [0.19, 0.025], [0.17, 0.02], [0, 0.012]], 16));
  b.use('#f4c04a', { vary: 0.02, snow: 0 }).move(0.33, 0.07, 0.2, () => b.turn(0.6, () => b.slab([[-0.1, 0], [0.12, 0], [-0.1, 0.09]], 0.1)));
  b.use('#d8382c', still).move(0.62, 0.11, -0.3, () => b.ball(0.065, 0.06, 0.065, { detail: 2 }));
  b.use('#d8382c', still).move(0.5, 0.11, -0.42, () => b.ball(0.06, 0.055, 0.06, { detail: 2 }));
  return b.build(0.4);
};

/** A small yacht that crosses the horizon. Its bow looks along +z. */
const sailboat = (): MeshData => {
  const b = new Builder(1010);
  b.use('#fff6ea', still).ball(1.25, 1.1, 3.6, { detail: 3, shape: (n) => (n[1] > 0.25 ? 0.25 / Math.max(0.25, n[1]) + 0.001 : 1), paint: (n) => (n[1] < -0.35 ? 0.55 : 1) });
  b.use(WOOD_PALE, { vary: 0.03 }).move(0, 0.3, -0.2, () => b.size(1, 1, 3, () => b.cylinder(1.06, 1.06, 0.06, 18)));
  b.use('#3f86b0', still).move(0, 0.34, -0.9, () => b.box(1.1, 0.5, 1.6, { bevel: 0.1, taper: 0.85 }));
  b.use(WOOD, still).move(0, 0.3, 0.6, () => b.cylinder(0.08, 0.05, 7.4, 7));
  b.tube([[0, 1.2, 0.6], [0.5, 1.3, -2.9]], 0.05, 6);
  const sail = (corners: Vec3[], color: string): void => void b.use(color, { vary: 0.01, snow: 0, sway: 0.008 }).face(corners).face([...corners].reverse(), 0.85);
  sail([[0.05, 1.4, 0.45], [0.5, 1.45, -2.85], [0.36, 3.2, -2.0], [0.04, 3.2, 0.5]], '#e4492f');
  sail([[0.04, 3.2, 0.5], [0.36, 3.2, -2.0], [0.2, 5.0, -1.05], [0.03, 5.0, 0.52]], '#fff6ea');
  sail([[0.03, 5.0, 0.52], [0.2, 5.0, -1.05], [0, 7.5, 0.55]], '#e4492f');
  sail([[0, 0.75, 3.5], [0.3, 1.2, 0.85], [0, 6.6, 0.68]], '#fff6ea');
  b.use('#f3c74d', still).face([[0, 7.9, 0.6], [0, 7.6, 0.6], [0.1, 7.75, -0.1]]).face([[0.1, 7.75, -0.1], [0, 7.6, 0.6], [0, 7.9, 0.6]]);
  return b.build(0);
};

// ------------------------------------------------------ what lies on the horizon

const ROCK = '#8c8a92';
const GREEN = '#5b9a50';
/** Bushy woods, seen from very far. */
const woods = (b: Builder, spots: readonly (readonly [number, number, number, number])[]): void => {
  spots.forEach(([x, y, z, r], k) => b.use(k % 3 ? GREEN : '#74b050', { vary: 0.08 }).move(x, y, z, () => b.ball(r, r * 0.75, r, { detail: 2, rough: 0.07 })));
};

/** An island nobody comes back from without a treasure: from here, it grins. */
const skullIsle = (): MeshData => {
  const b = new Builder(1021);
  b.use(ROCK, { vary: 0.02 }).ball(62, 9, 44, { detail: 3, rough: 0.05, under: 0.7 });
  b.use('#f1ead9', { vary: 0.02 }).move(0, 26, 0, () => b.ball(27, 25, 26, {
    detail: 4,
    carved: true,
    rough: 0.02,
    shape: (n) => {
      const pit = (x: number, y: number, r: number, deep: number): number => {
        const d = Math.hypot(n[0] - x, (n[1] - y) * 1.1);
        return n[2] > 0 ? deep * Math.max(0, 1 - (d / r) ** 3) : 0;
      };
      return 1 - pit(-0.36, 0.08, 0.27, 0.3) - pit(0.36, 0.08, 0.27, 0.3) - pit(0, -0.27, 0.13, 0.16) - (n[1] < -0.4 ? 0.12 : 0);
    },
    paint: (n) => (n[2] > 0 && (Math.hypot(n[0] - 0.36, n[1] - 0.08) < 0.23 || Math.hypot(n[0] + 0.36, n[1] - 0.08) < 0.23 || Math.hypot(n[0], n[1] + 0.27) < 0.1) ? 0.34 : n[1] > 0.6 ? 1.06 : 1),
  }));
  b.use('#140f1a', still);
  for (const s of [-1, 1]) b.move(s * 9.8, 27.5, 18.5, () => b.roll(s * 0.25, () => b.ball(6.6, 7.4, 4.6, { detail: 3 })));
  b.move(0, 18.6, 22.5, () => b.ball(2.8, 3.8, 3, { detail: 2 }));
  for (let k = 0; k < 6; k++) b.use('#fbf5e6', { vary: 0.04 }).move(-11.5 + k * 4.6, 3, 23 - Math.abs(k - 2.5) * 1.6, () => b.box(3.9, 8, 5, { bevel: 0.8 }));
  woods(b, [[-6, 50, -4, 9], [6, 51, -2, 8], [0, 52, 4, 6], [-34, 9, 6, 10], [-44, 7, -4, 9], [36, 8, 4, 11], [47, 6, -6, 8], [-30, 9, 20, 6], [31, 8, 20, 7]]);
  return b.build(0);
};
/** A mountain that smokes and glows after dark. */
const volcano = (): MeshData => {
  const b = new Builder(1022);
  b.use('#6d6670', { vary: 0.02 }).lathe([[70, -6], [58, 2], [40, 16], [24, 38], [14, 60], [11, 66], [8.5, 65], [7, 58], [0, 57]], 22, { rough: 0.06 });
  b.use('#ff7a2c', { ...still, glow: 3 }).move(0, 59, 0, () => b.lathe([[8, 0], [0, 1.4]], 14));
  for (const [a, l] of [[0.3, 1], [2.2, 0.75], [4.4, 0.9]] as const) b.turn(a, () => b.tube([[0, 65.6, 9.5], [0, 58, 15.4], [1.5, 47, 20.5], [0.5, 47 - 14 * l, 20.5 + 8 * l]], [1.6, 1.4, 1.2, 0.4], 6));
  woods(b, Array.from({ length: 16 }, (_, k) => { const a = k * 2.4; return [Math.sin(a) * (50 + (k % 3) * 6), 5 + (k % 3), Math.cos(a) * (50 + (k % 3) * 6), 7 + (k % 4)] as const; }));
  return b.build(0);
};
/** Needles of stone and a great arch between two of them. */
const archIsle = (): MeshData => {
  const b = new Builder(1023);
  b.use('#a59c96', { vary: 0.03 });
  b.lathe([[16, -5], [13, 8], [11.5, 24], [9, 38], [6, 44], [0, 46]], 13, { rough: 0.1 });
  b.move(38, 0, 3, () => b.lathe([[14, -5], [11, 9], [9.5, 24], [7, 34], [0, 38]], 12, { rough: 0.1 }));
  b.move(-34, 0, 9, () => b.lathe([[10, -5], [7, 10], [4.5, 24], [2, 32], [0, 33]], 10, { rough: 0.12 }));
  b.tube([[4, 30, 0], [13, 36, 1], [24, 36, 2], [35, 28, 3]], [8, 5.5, 5, 7.5], 9);
  woods(b, [[-2, 45, 0, 8], [4, 43, 5, 6], [37, 37, 3, 8], [43, 34, 0, 5], [18, 41, 1, 6], [-34, 32, 9, 4]]);
  return b.build(0);
};
/** Up there, above the clouds: an old garden that forgot to fall. */
const skyIsle = (): MeshData => {
  const b = new Builder(1024);
  b.use('#9a8f86', { vary: 0.03 }).ball(30, 26, 27, { detail: 4, carved: true, rough: 0.03, shape: (n) => (n[1] > 0 ? 0.98 : 1 + 0.16 * Math.sin(n[0] * 9 + 1) * Math.sin(n[2] * 8) * -n[1]) * (n[1] > 0.12 ? 0.12 / n[1] + (1 - 0.12 / n[1]) * 0.12 : 1), paint: (n) => (n[1] < -0.55 ? 0.78 : 1) });
  b.use('#7cba55', { vary: 0.02 }).move(0, 3.2, 0, () => b.lathe([[29.5, -1.2], [30.2, 0.4], [27, 1.8], [0, 3.4]], 24, { rough: 0.02 }));
  // Three rings of wall, one above the other.
  for (const [r, y, h] of [[21, 4.6, 7], [14.5, 9, 7], [8.5, 14, 7]] as const) {
    b.use('#efe3cc', { vary: 0.02 }).move(0, y, 0, () => b.lathe([[r, 0], [r - 0.5, h], [r - 1.6, h], [r - 1.6, h - 1.4], [0, h - 1.4]], 22));
    const n = Math.round(r * 0.9);
    for (let k = 0; k < n; k++) {
      const a = (k / n) * Math.PI * 2;
      b.use('#8a8f9c', still).move(Math.sin(a) * (r - 0.18), y + h * 0.42, Math.cos(a) * (r - 0.18), () => b.turn(a, () => b.box(1.5, 3.4, 0.6, { bevel: 0.4, middle: true })));
      if (k % 2) b.use('#efe3cc', { vary: 0.03 }).move(Math.sin(a) * (r - 1), y + h, Math.cos(a) * (r - 1), () => b.turn(a, () => b.box(1.6, 1.5, 1, { bevel: 0.1 })));
    }
  }
  // The tree has grown through everything, and its roots hang below.
  b.use(WOOD, { vary: 0.03 }).tube([[0, 12, 0], [0.6, 24, 0], [0, 34, 0.6]], [4.4, 3, 2.2], 9);
  woods(b, [[0, 44, 0, 15], [-12, 38, 3, 10], [12, 39, -2, 11], [3, 37, 11, 9], [-4, 38, -11, 9], [6, 52, 2, 9], [-8, 49, -2, 8], [-20, 9, 12, 4], [22, 8, 8, 5], [16, 9, 17, 4]]);
  for (let k = 0; k < 9; k++) {
    const a = k * 2.4;
    const r = 6 + (k % 4) * 4;
    b.use(WOOD, { vary: 0.05 }).tube([[Math.sin(a) * r, -16 + r * 0.3, Math.cos(a) * r], [Math.sin(a) * r * 1.1, -24 + r * 0.2, Math.cos(a) * r], [Math.sin(a + 0.3) * r * 0.9, -34 - (k % 3) * 4, Math.cos(a + 0.3) * r]], [1.1, 0.8, 0.1], 5);
  }
  // Water still falls from its spring, and never reaches the sea.
  b.use('#d8f4ff', { ...still }).move(20, 3.4, 20, () => b.turn(0.785, () => { b.box(4.4, 0.5, 5, { bevel: 0.2, middle: true }); b.move(0, -11, 2.6, () => b.box(3.6, 22, 0.7, { bevel: 0.3, middle: true, taper: 1.3 })); }));
  return b.build(0);
};

export const DECOR: Record<string, () => MeshData> = { bunting: () => bunting(10), buntingLong: () => bunting(15), beachNest, rowboat, driftwood, marelle, bicycle, barrow, planter, picnic, sailboat, skullIsle, volcano, archIsle, skyIsle };
