import type { Vec3 } from './lib/engine/math.ts';
import { Builder, type MeshData } from './lib/engine/mesh.ts';

/**
 * The eight racers. They share their floor, the place of their wheels and of their driver, so that they all drive alike; everything
 * else is their own. In metres, looking to +z. `crates/client/src/wheels.rs` knows where the wheels go and where the fire comes out.
 */

const still = { vary: 0, snow: 0 } as const;
const RUBBER = '#37323a';
const STEEL = '#cfd6dc';
const IRON = '#5a6470';
const DARK = '#2e2a33';
const CREAM = '#fff1d6';
const RED = '#e2412e';
const YELLOW = '#ffcf4a';
const GOLD = '#f2b632';

const TAU = Math.PI * 2;
/** Front and back: where the wheels turn, and how big they are. */
const FRONT = { z: 0.62, r: 0.19, w: 0.17 };
const BACK = { z: -0.58, r: 0.235, w: 0.24 };

// ------------------------------------------------------------ what they are all made of

/** A rounded rectangle across the machine: `h` up and down, `w` to each side. Counted so that rows going forward face outwards. */
const slice = (z: number, y: number, w: number, h: number, soft = 3, n = 24): Vec3[] =>
  Array.from({ length: n + 1 }, (_, k): Vec3 => {
    const [s, c] = [Math.sin((k / n) * TAU), Math.cos((k / n) * TAU)];
    const r = (Math.abs(s) ** soft + Math.abs(c) ** soft) ** (-1 / soft);
    return [c * r * w, y + s * r * h, z];
  });
/** [z, middle, half width, half height], from the back to the front. */
type Row = readonly [number, number, number, number];
/** `color` by row and by height on the slice, from -1 to 1. */
type Coat = string | ((row: number, up: number) => string);
const hull = (b: Builder, rows: readonly Row[], color: Coat, soft = 3, n = 24): void => {
  b.skin(rows.map(([z, y, w, h]) => slice(z, y, w, h, soft, n)), (r, k) => (typeof color === 'string' ? color : color(r, Math.sin((k / n) * TAU))));
};
/** Rings around a body, with crisp edges: every row that starts a new colour is doubled. */
const banded = (b: Builder, rows: readonly (readonly [...Row, string])[], soft = 2, n = 24): void => {
  for (let k = 1; k < rows.length; k++) {
    const [a, c] = [rows[k - 1], rows[k]];
    // One row further on each side lends its curve to the light.
    const mid = [0, 0.5, 1].map((f): Row => [0, 1, 2, 3].map((i) => (a[i] as number) + ((c[i] as number) - (a[i] as number)) * f) as unknown as Row);
    hull(b, mid, a[4], soft, n);
  }
};
const both = (draw: (s: 1 | -1) => void): void => { draw(1); draw(-1); };
/** A tooth, a claw, a spike: from its foot, along `dir`. */
const spike = (b: Builder, at: Vec3, dir: Vec3, length: number, r: number, sides = 6): void => {
  const l = Math.hypot(...dir);
  const tip: Vec3 = [at[0] + (dir[0] / l) * length, at[1] + (dir[1] / l) * length, at[2] + (dir[2] / l) * length];
  b.tube([at, [at[0] + (tip[0] - at[0]) * 0.5, at[1] + (tip[1] - at[1]) * 0.5, at[2] + (tip[2] - at[2]) * 0.5], tip], [r, r * 0.6, 0.002], sides);
};
/** An outline in the plane of the machine's length (z, y), as thick as `w`, thinner towards its edge. */
const fin = (b: Builder, outline: ReadonlyArray<readonly [number, number]>, w: number): void => {
  b.turn(-Math.PI / 2, () => b.slab(outline.map(([z, y]) => [z, y] as const), w));
};
/** The floor, the rails, the axles. */
const chassis = (b: Builder, metal = STEEL, floor = '#4a4652'): void => {
  b.use(floor, still).move(0, 0.1, -0.02, () => b.box(0.66, 0.05, 1.5, { bevel: 0.015 }));
  b.use(metal, still);
  both((s) => {
    b.tube([[s * 0.2, 0.15, 0.94], [s * 0.36, 0.13, 0.5], [s * 0.36, 0.13, -0.5], [s * 0.3, 0.16, -0.86]], 0.026, 7);
    b.tube([[s * 0.14, 0.2, FRONT.z], [s * 0.42, 0.2, FRONT.z]], 0.022, 6);
    b.tube([[s * 0.14, 0.24, BACK.z], [s * 0.42, 0.24, BACK.z]], 0.028, 6);
  });
};
const bumpers = (b: Builder, metal = STEEL, front = true, back = true): void => {
  b.use(metal, still);
  if (front) b.tube([[-0.34, 0.2, 0.86], [-0.3, 0.2, 1.0], [-0.14, 0.2, 1.07], [0.14, 0.2, 1.07], [0.3, 0.2, 1.0], [0.34, 0.2, 0.86]], 0.032, 8);
  if (back) b.tube([[-0.44, 0.25, -0.86], [-0.36, 0.25, -0.97], [0.36, 0.25, -0.97], [0.44, 0.25, -0.86]], 0.03, 8);
};
/** A shell, padded. */
const seat = (b: Builder, shell: string, pad: string, piping?: string): void => {
  hull(b.use(shell, still), [[-0.445, 0.5, 0.01, 0.01], [-0.44, 0.5, 0.2, 0.3], [-0.39, 0.5, 0.24, 0.33], [-0.34, 0.48, 0.23, 0.31]], shell, 4);
  hull(b.use(pad, still), [[-0.345, 0.49, 0.2, 0.27], [-0.31, 0.48, 0.17, 0.235], [-0.3, 0.48, 0.001, 0.001]], pad, 4);
  if (piping) b.use(piping, still).tube(slice(-0.342, 0.485, 0.218, 0.292, 4), 0.014, 6);
  b.use(shell, still).move(0, 0.15, -0.14, () => b.box(0.46, 0.1, 0.5, { bevel: 0.03 }));
  b.use(pad, still).move(0, 0.23, -0.13, () => b.box(0.38, 0.05, 0.42, { bevel: 0.022 }));
};
/** Closes the hood where the legs go in. */
const cockpit = (b: Builder, [z, y, w, h]: Row, soft = 3, n = 24): void => { b.use(DARK, still).face(slice(z + 0.004, y, w * 1.005, h * 1.005, soft, n).slice(0, -1).reverse()); };
/** A pipe that flares, and the soot at its end. Its last two points give its direction. */
const pipe = (b: Builder, path: readonly Vec3[], r: number, color: string, flare = 1.6): void => {
  const n = path.length;
  b.use(color, still).tube(path, path.map((_, k) => r * (k === n - 1 ? flare : 1 + (k / n) * 0.25)), 12);
  const [p, q] = [path[n - 2], path[n - 1]];
  const d: Vec3 = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
  const l = Math.hypot(...d);
  const [yaw, up] = [Math.atan2(d[0], d[2]), Math.asin(d[1] / l)];
  // The lip, then the dark inside.
  b.move(q[0], q[1], q[2], () => b.turn(yaw, () => b.pitch(Math.PI / 2 - up, () => {
    b.use(color, still).lathe([[r * flare * 0.98, -0.02], [r * flare * 1.12, -0.012], [r * flare * 1.12, 0.012], [r * flare * 0.8, 0.012]], 14, { smooth: true });
    b.use('#1d1a22', still).cylinder(r * flare * 0.84, r * flare * 0.84, 0.006, 14);
  })));
};
const lamp = (b: Builder, at: Vec3, r: number, color = '#fff3c0', deep = 0.5): void => { b.use(color, { ...still, glow: 3 }).move(at[0], at[1], at[2], () => b.ball(r, r, r * deep, { detail: 2 })); };
const tails = (b: Builder, x: number, y: number, z: number): void => both((s) => { b.use('#ff4a3a', { ...still, glow: 3 }).move(s * x, y, z, () => b.ball(0.045, 0.034, 0.022, { detail: 2 })); });
/** A whip, and its flag. */
const whip = (b: Builder, color: string): void => {
  b.use(CREAM, still).tube([[0.4, 0.3, -0.8], [0.41, 0.85, -0.9], [0.42, 1.45, -1.0]], [0.009, 0.007, 0.005], 5);
  b.use(color, { ...still, sway: 0.05 });
  const [p, q, r]: [Vec3, Vec3, Vec3] = [[0.42, 1.45, -1.0], [0.417, 1.25, -0.965], [0.42, 1.33, -1.26]];
  b.face([p, q, r]).face([r, q, p], 0.88);
};
/** The boxes on each side, between the wheels. */
const pods = (b: Builder, color: Coat, more?: (s: 1 | -1) => void): void => both((s) => b.move(s * 0.43, 0, 0, () => {
  b.use('#ffffff', still);
  hull(b, [[-0.36, 0.24, 0.01, 0.01], [-0.35, 0.24, 0.1, 0.09], [-0.2, 0.25, 0.125, 0.13], [0.14, 0.25, 0.125, 0.13], [0.27, 0.24, 0.1, 0.095], [0.3, 0.24, 0.02, 0.02]], color);
  more?.(s);
}));

// ------------------------------------------------------------ 0. the classic

/** Tubes, a nose like a boiled sweet, and an engine too big for it. */
const classic = (): MeshData => {
  const b = new Builder(1601);
  chassis(b);
  bumpers(b);
  hull(b.use(RED, still), [[0.26, 0.38, 0.3, 0.17], [0.34, 0.37, 0.31, 0.19], [0.56, 0.32, 0.27, 0.18], [0.78, 0.27, 0.22, 0.14], [0.94, 0.23, 0.16, 0.095], [1.02, 0.215, 0.09, 0.05], [1.04, 0.21, 0.01, 0.006]], RED);
  cockpit(b, [0.26, 0.38, 0.3, 0.17]);
  // Two stripes down its middle, and the number everyone fights over.
  const top = [[0.34, 0.563], [0.56, 0.503], [0.78, 0.413], [0.94, 0.328]] as const;
  b.use(CREAM, still);
  for (let k = 1; k < top.length; k++) {
    const [[z0, y0], [z1, y1]] = [top[k - 1], top[k]];
    for (const [l, r] of [[-0.09, -0.02], [0.02, 0.09]]) {
      const [f0, f1] = [1 - (k - 1) * 0.12, 1 - k * 0.12];
      b.face([[l * f0, y0 + 0.004, z0], [l * f1, y1 + 0.004, z1], [r * f1, y1 + 0.004, z1], [r * f0, y0 + 0.004, z0]]);
    }
  }
  b.move(0, 0.487, 0.6, () => b.pitch(0.36, () => {
    b.use(CREAM, still).cylinder(0.125, 0.12, 0.016, 26);
    // A one, with its foot.
    b.use(DARK, still).move(0, 0.016, 0, () => { b.box(0.034, 0.006, 0.15, { bevel: 0 }); b.move(0, 0, 0.068, () => b.box(0.086, 0.006, 0.024, { bevel: 0 })); b.move(-0.024, 0, -0.052, () => b.turn(0.7, () => b.box(0.05, 0.006, 0.024, { bevel: 0 }))); });
  }));
  // Lamps on stalks, like a frog.
  both((s) => {
    b.use(STEEL, still).tube([[s * 0.2, 0.36, 0.72], [s * 0.27, 0.43, 0.72]], 0.02, 6);
    b.move(s * 0.27, 0.45, 0.68, () => b.ball(0.088, 0.088, 0.105, { detail: 2 }));
    lamp(b, [s * 0.27, 0.45, 0.75], 0.075);
  });
  pods(b, RED, (s) => {
    b.use(CREAM, still).move(s * 0.121, 0.25, -0.04, () => b.box(0.012, 0.06, 0.4, { bevel: 0.004, middle: true }));
    b.use(RUBBER, still).move(0, 0.36, 0.13, () => b.box(0.14, 0.05, 0.1, { bevel: 0.015 }));
  });
  seat(b, RUBBER, '#c9583a', CREAM);
  // The engine: a block, its fins, four trumpets that swallow the air, four pipes that spit it back.
  b.use(IRON, still).move(0, 0.18, -0.66, () => b.box(0.42, 0.24, 0.32, { bevel: 0.03 }));
  b.use(STEEL, still);
  for (let k = 0; k < 4; k++) b.move(0, 0.43 + k * 0.04, -0.66, () => b.box(0.36 - k * 0.02, 0.024, 0.28, { bevel: 0.006 }));
  both((s) => {
    b.use(RED, still).move(s * 0.1, 0.58, -0.66, () => b.box(0.13, 0.07, 0.26, { bevel: 0.02 }));
    for (const z of [-0.72, -0.6]) b.use(YELLOW, still).move(s * 0.1, 0.65, z, () => b.lathe([[0.03, 0], [0.028, 0.05], [0.055, 0.1], [0.045, 0.1], [0.02, 0.04]], 12));
    pipe(b, [[s * 0.2, 0.36, -0.62], [s * 0.3, 0.38, -0.74], [s * 0.3, 0.45, -0.92], [s * 0.3, 0.54, -1.08]], 0.042, STEEL, 1.75);
    pipe(b, [[s * 0.12, 0.34, -0.74], [s * 0.15, 0.35, -0.86], [s * 0.15, 0.4, -0.98], [s * 0.15, 0.48, -1.1]], 0.036, STEEL, 1.6);
  });
  tails(b, 0.36, 0.29, -0.985);
  whip(b, RED);
  return b.build(0.25);
};

// ------------------------------------------------------------ 1. the toadstool

const RIND = '#e8433a';
const FLESH = '#f8ecd2';
/** Warts, scattered on a dome `rx` by `ry` by `rz`. */
const warts = (b: Builder, rx: number, ry: number, rz: number, at: ReadonlyArray<readonly [number, number, number]>): void => {
  for (const [a, up, r] of at) b.use('#fffaf0', still).move(rx * Math.cos(up) * Math.sin(a), ry * Math.sin(up), rz * Math.cos(up) * Math.cos(a), () => b.ball(r, r * 0.62, r, { detail: 2 }));
};
const small = (b: Builder, at: Vec3, k: number, color: string, lean = 0): void => {
  b.move(at[0], at[1], at[2], () => b.roll(lean, () => b.size(k, k, k, () => {
    b.use(FLESH, still).lathe([[0.032, 0], [0.024, 0.05], [0.028, 0.1]], 9);
    b.use(color, still).lathe([[0.02, 0.085], [0.075, 0.08], [0.08, 0.1], [0.06, 0.14], [0.03, 0.16], [0, 0.166]], 14);
  })));
};
const toadstool = (): MeshData => {
  const b = new Builder(1602);
  const bark = '#8a5a38';
  chassis(b, bark, '#5e4a38');
  // The foot of the mushroom is the nose; its skirt runs around it.
  hull(b.use(FLESH, still), [[0.26, 0.34, 0.3, 0.17], [0.5, 0.31, 0.3, 0.17], [0.76, 0.27, 0.26, 0.145], [0.93, 0.24, 0.18, 0.1], [1.0, 0.23, 0.08, 0.05], [1.02, 0.23, 0.01, 0.01]], FLESH, 2.4);
  cockpit(b, [0.26, 0.34, 0.3, 0.17], 2.4);
  both((s) => lamp(b, [s * 0.13, 0.28, 0.93], 0.062));
  // Moss for a bumper.
  b.use('#6fae4a', still).tube([[-0.32, 0.17, 0.84], [-0.26, 0.16, 0.98], [0, 0.155, 1.06], [0.26, 0.16, 0.98], [0.32, 0.17, 0.84]], [0.05, 0.062, 0.068, 0.062, 0.05], 9);
  // The cap, its gills, its warts.
  b.move(0, 0.415, 0.64, () => b.pitch(0.2, () => b.size(1, 1, 0.8, () => {
    b.use('#ecd3a4', still).lathe([[0.16, -0.06], [0.44, -0.005]], 30);
    for (let k = 0; k < 30; k++) b.turn((k / 30) * TAU, () => b.use('#d9b981', still).face([[0.004, -0.055, 0.2], [0.004, -0.012, 0.43], [-0.004, -0.012, 0.43], [-0.004, -0.055, 0.2]]));
    b.use(RIND, still).lathe([[0.43, -0.01], [0.462, 0.012], [0.46, 0.05], [0.42, 0.115], [0.34, 0.175], [0.23, 0.22], [0.11, 0.243], [0, 0.25]], 34);
    warts(b, 0.44, 0.245, 0.44, [[0, 0.62, 0.075], [1.0, 0.34, 0.06], [-1.0, 0.36, 0.064], [2.1, 0.5, 0.055], [-2.1, 0.46, 0.05], [0.42, 0.22, 0.04], [-0.5, 0.2, 0.036], [1.6, 0.16, 0.04], [-1.6, 0.18, 0.045], [2.9, 0.25, 0.045], [0.2, 1.25, 0.05]]);
  })));
  // Mossy flanks, where a family has settled.
  pods(b, (_, up) => (up > 0.1 ? '#7cbc52' : '#5b9440'), (s) => {
    small(b, [s * 0.03, 0.35, -0.12], 1.15, RIND, -s * 0.12);
    small(b, [s * 0.06, 0.33, 0.04], 0.85, '#f2a03a', -s * 0.3);
    small(b, [s * 0.01, 0.355, 0.14], 0.65, RIND, s * 0.1);
  });
  seat(b, bark, '#f3dcae', '#6fae4a');
  // A log for an engine: rings at both ends, and two chanterelles for exhausts.
  b.move(0, 0.4, -0.68, () => b.roll(Math.PI / 2, () => {
    b.use(bark, still).lathe([[0.185, -0.3], [0.2, -0.2], [0.19, 0], [0.2, 0.2], [0.185, 0.3]], 18);
    both((s) => { b.use('#e6c08c', still).move(0, s * 0.3, 0, () => b.cylinder(0.183, 0.183, 0.006 * s, 18)); for (const r of [0.13, 0.08, 0.035]) b.use('#c79a62', still).move(0, s * 0.305, 0, () => b.lathe([[r, 0], [r + 0.012, 0.004 * s], [r + 0.024, 0]], 16)); });
  }));
  b.use('#7cbc52', still).move(0.05, 0.57, -0.66, () => b.ball(0.2, 0.05, 0.13, { detail: 2, rough: 0.12 }));
  both((s) => {
    const path: Vec3[] = [[s * 0.2, 0.42, -0.74], [s * 0.26, 0.44, -0.86], [s * 0.28, 0.5, -0.98], [s * 0.29, 0.58, -1.1]];
    b.use(FLESH, still).tube(path, [0.055, 0.05, 0.052, 0.06], 12);
    b.move(path[3][0], path[3][1], path[3][2], () => b.pitch(-0.98, () => {
      // A trumpet that opens to the sky.
      b.use('#f2a03a', still).lathe([[0.055, -0.05], [0.075, 0.0], [0.125, 0.045], [0.13, 0.055], [0.12, 0.06], [0.05, 0.02], [0, 0.012]], 20);
      b.use('#7a4420', still).move(0, 0.022, 0, () => b.cylinder(0.05, 0.05, 0.004, 14));
    }));
  });
  // Another cap for a wing: the one everybody sees from behind.
  b.use(FLESH, still).tube([[0, 0.55, -0.72], [0.01, 0.7, -0.8], [0, 0.86, -0.86]], [0.075, 0.055, 0.065], 12);
  b.move(0, 0.83, -0.87, () => b.pitch(-0.12, () => b.size(1, 1, 0.6, () => {
    b.use('#ecd3a4', still).lathe([[0.06, 0.04], [0.43, 0.0]], 28);
    b.use(RIND, still).lathe([[0.42, -0.005], [0.45, 0.02], [0.44, 0.06], [0.36, 0.13], [0.22, 0.18], [0.1, 0.2], [0, 0.205]], 30);
    warts(b, 0.43, 0.2, 0.43, [[Math.PI, 0.42, 0.08], [Math.PI - 0.85, 0.3, 0.062], [Math.PI + 0.85, 0.32, 0.058], [1.35, 0.3, 0.05], [-1.35, 0.34, 0.055], [0.2, 0.5, 0.06], [Math.PI + 0.3, 1.0, 0.05]]);
  })));
  tails(b, 0.3, 0.27, -0.88);
  return b.build(0.35);
};

// ------------------------------------------------------------ 2. the little dragon

const SCALE = '#25a894';
const BELLY = '#ffdba1';
const CREST = '#ff8636';
const dragon = (): MeshData => {
  const b = new Builder(1603);
  const skin = (_: number, up: number): string => (up < -0.55 ? BELLY : up > 0.6 ? '#2fbca4' : SCALE);
  chassis(b, '#1c7f72', '#3d4a58');
  // The head is the hood: a brow, a dip, a snout.
  hull(b.use(SCALE, still), [[0.26, 0.39, 0.3, 0.17], [0.4, 0.4, 0.33, 0.2], [0.55, 0.385, 0.325, 0.205], [0.68, 0.33, 0.27, 0.165], [0.8, 0.3, 0.245, 0.14], [0.94, 0.3, 0.24, 0.135], [1.04, 0.29, 0.18, 0.1], [1.09, 0.28, 0.08, 0.05], [1.1, 0.28, 0.01, 0.01]], skin, 2.3, 28);
  cockpit(b, [0.26, 0.39, 0.3, 0.17], 2.3, 28);
  both((s) => {
    // Nostrils that smoke, one tooth that sticks out, eyes under heavy lids.
    b.use(SCALE, still).move(s * 0.1, 0.415, 1.0, () => b.ball(0.06, 0.045, 0.06, { detail: 2 }));
    b.use('#134d47', still).move(s * 0.105, 0.43, 1.045, () => b.ball(0.026, 0.022, 0.022, { detail: 1 }));
    b.use('#fffaf0', still); spike(b, [s * 0.17, 0.24, 1.0], [s * 0.1, 1, 0.25], 0.085, 0.028);
    b.use(SCALE, still).move(s * 0.185, 0.545, 0.6, () => b.ball(0.115, 0.115, 0.125, { detail: 3 }));
    lamp(b, [s * 0.195, 0.55, 0.665], 0.086, '#fff0a0', 0.85);
    b.use(DARK, still).move(s * 0.2, 0.55, 0.738, () => b.ball(0.02, 0.056, 0.012, { detail: 2 }));
    b.use('#1c8c7b', still).move(s * 0.19, 0.578, 0.635, () => b.roll(-s * 0.3, () => b.ball(0.108, 0.06, 0.108, { detail: 2 })));
    b.use('#fff1d6', still).tube([[s * 0.24, 0.6, 0.5], [s * 0.32, 0.7, 0.45], [s * 0.37, 0.8, 0.47], [s * 0.38, 0.87, 0.53]], [0.05, 0.04, 0.026, 0.004], 9);
    for (const [y, r] of [[0.64, 0.05], [0.71, 0.042]]) b.use('#e3c79a', still).tube([[s * (0.24 + (y - 0.6) * 0.75), y - 0.006, 0.478], [s * (0.24 + (y - 0.6) * 0.75) + s * 0.006, y + 0.006, 0.474]], r, 9);
    // Ears like little fans.
    b.use(CREST, { ...still, sway: 0.015 });
    const ear: Vec3[] = [[s * 0.3, 0.42, 0.46], [s * 0.47, 0.54, 0.34], [s * 0.45, 0.42, 0.33], [s * 0.42, 0.33, 0.36]];
    b.face(ear).face([...ear].reverse(), 0.88);
  });
  b.use(CREST, still);
  for (const [z, y, h] of [[0.72, 0.485, 0.07], [0.58, 0.575, 0.1], [0.42, 0.59, 0.12]]) fin(b, [[-z - 0.05, y], [-z + 0.06, y - 0.01], [-z + 0.075, y + h]].map(([a, c]) => [-a, c] as const).reverse(), 0.035);
  // Folded wings on the flanks.
  pods(b, skin, (s) => {
    b.use('#1c8c7b', still).tube([[s * 0.07, 0.3, 0.24], [s * 0.15, 0.5, 0.1], [s * 0.17, 0.56, -0.02]], [0.034, 0.028, 0.022], 7);
    const wrist: Vec3 = [s * 0.17, 0.56, -0.02];
    const ribs: Vec3[] = [[s * 0.1, 0.26, 0.2], [s * 0.135, 0.22, 0.0], [s * 0.15, 0.27, -0.18], [s * 0.18, 0.42, -0.36]];
    for (let k = 1; k < ribs.length; k++) {
      const hem: Vec3 = [(ribs[k - 1][0] + ribs[k][0]) / 2, (ribs[k - 1][1] + ribs[k][1]) / 2 + 0.06, (ribs[k - 1][2] + ribs[k][2]) / 2];
      const web: Vec3[] = [wrist, ribs[k - 1], hem, ribs[k]];
      b.use(k % 2 ? CREST : '#ff9b52', still).face(web).face([...web].reverse(), 0.9);
      b.use('#1c8c7b', still).tube([wrist, ribs[k]], [0.017, 0.007], 5);
    }
    b.use('#fff1d6', still); spike(b, wrist, [s * 0.3, 1, 0.4], 0.075, 0.018);
  });
  seat(b, '#1c8c7b', BELLY, CREST);
  // Haunches, then the tail: it climbs behind the driver and ends in an arrow.
  both((s) => { b.use(SCALE, still).move(s * 0.29, 0.36, -0.6, () => b.ball(0.125, 0.19, 0.24, { detail: 3 })); });
  const spine: Vec3[] = [[0, 0.38, -0.5], [0, 0.4, -0.7], [0, 0.44, -0.88], [0, 0.56, -1.04], [0, 0.74, -1.12], [0, 0.92, -1.08], [0, 1.03, -0.98]];
  b.use(SCALE, still).tube(spine, [0.25, 0.24, 0.185, 0.135, 0.1, 0.07, 0.045], 16);
  // Plates under it, the side one sees when chasing it.
  for (const [y, z, a, w] of [[0.215, -0.86, 0.35, 0.15], [0.29, -0.985, 0.72, 0.135], [0.41, -1.085, 1.0, 0.115], [0.55, -1.16, 1.25, 0.095], [0.69, -1.2, 1.5, 0.078], [0.82, -1.185, 1.8, 0.062], [0.93, -1.14, 2.05, 0.047]]) b.use(BELLY, still).move(0, y, z, () => b.pitch(a, () => b.ball(w, 0.03, 0.078, { detail: 2 })));
  b.use(CREST, still);
  for (const [y, z, a, h] of [[0.63, -0.72, 0.2, 0.13], [0.66, -0.86, 0.45, 0.12], [0.76, -0.97, 0.9, 0.1], [0.88, -0.99, 1.3, 0.085]]) b.move(0, y - 0.03, z, () => b.pitch(-a + 0.3, () => fin(b, [[0.06, 0], [-0.055, 0], [-0.05, h]], 0.03)));
  b.move(0, 1.03, -0.98, () => b.pitch(-0.5, () => b.slab([[-0.035, 0], [0.035, 0], [0.15, 0.07], [0.0, 0.24], [-0.15, 0.07]], 0.045)));
  both((s) => pipe(b, [[s * 0.24, 0.3, -0.74], [s * 0.28, 0.33, -0.88], [s * 0.28, 0.4, -0.98], [s * 0.29, 0.48, -1.07]], 0.04, '#d8a84a', 1.7));
  tails(b, 0.17, 0.3, -1.0);
  return b.build(0.3);
};

// ------------------------------------------------------------ 3. the hornet

const HONEY = '#ffc421';
const hornet = (): MeshData => {
  const b = new Builder(1604);
  chassis(b, '#3a3540', '#3a3540');
  // A head that means it.
  banded(b.use(HONEY, still), [[0.26, 0.38, 0.29, 0.17, DARK], [0.36, 0.39, 0.32, 0.195, HONEY], [0.5, 0.39, 0.335, 0.205, HONEY], [0.6, 0.38, 0.33, 0.2, HONEY], [0.72, 0.355, 0.31, 0.185, HONEY], [0.84, 0.315, 0.265, 0.155, HONEY], [0.93, 0.285, 0.19, 0.11, DARK], [0.985, 0.27, 0.09, 0.055, DARK], [1.0, 0.265, 0.01, 0.01, DARK]], 2.4, 28);
  cockpit(b, [0.26, 0.38, 0.29, 0.17], 2.4, 28);
  both((s) => {
    // Eyes that see everything, in small pieces.
    b.move(s * 0.245, 0.43, 0.7, () => b.turn(s * 0.5, () => b.roll(-s * 0.25, () => { b.use('#4a2c52', still).ball(0.09, 0.145, 0.135, { detail: 2, flat: true }); })));
    b.use('#fff3c0', { ...still, glow: 3 }).move(s * 0.265, 0.47, 0.82, () => b.ball(0.034, 0.05, 0.024, { detail: 2 }));
    b.use(DARK, still).tube([[s * 0.09, 0.51, 0.78], [s * 0.13, 0.65, 0.88], [s * 0.2, 0.71, 1.0], [s * 0.27, 0.7, 1.1]], [0.018, 0.015, 0.013, 0.014], 7);
    b.use(HONEY, { ...still }).move(s * 0.275, 0.7, 1.11, () => b.ball(0.036, 0.036, 0.036, { detail: 2 }));
    // Jaws.
    b.use('#ff8a2e', still).tube([[s * 0.1, 0.24, 0.95], [s * 0.13, 0.21, 1.05], [s * 0.08, 0.2, 1.12], [s * 0.02, 0.2, 1.13]], [0.034, 0.03, 0.022, 0.005], 8);
  });
  // A frown, painted.
  b.use(DARK, still);
  both((s) => { const f: Vec3[] = [[s * 0.05, 0.497, 0.8], [s * 0.2, 0.535, 0.735], [s * 0.2, 0.55, 0.7], [s * 0.04, 0.53, 0.745]]; b.face(s > 0 ? f : [...f].reverse()); });
  both((s) => b.move(s * 0.43, 0, 0, () => banded(b, [[-0.36, 0.24, 0.02, 0.02, DARK], [-0.34, 0.24, 0.1, 0.09, HONEY], [-0.2, 0.25, 0.122, 0.128, DARK], [-0.08, 0.25, 0.128, 0.133, HONEY], [0.06, 0.25, 0.128, 0.133, DARK], [0.17, 0.25, 0.118, 0.122, HONEY], [0.28, 0.24, 0.07, 0.07, DARK], [0.31, 0.24, 0.01, 0.01, DARK]], 2.6, 20)));
  // Six legs tucked under it: they serve as steps.
  both((s) => { for (const z of [-0.24, -0.02, 0.2]) b.use(DARK, still).tube([[s * 0.5, 0.2, z], [s * 0.62, 0.24, z + 0.02], [s * 0.66, 0.11, z + 0.05], [s * 0.7, 0.09, z + 0.09]], [0.02, 0.017, 0.013, 0.008], 6); });
  seat(b, DARK, HONEY, '#ff8a2e');
  // The collar of fur, the waist, and the end everyone keeps away from.
  for (let k = 0; k < 13; k++) { const a = -0.35 + (k / 12) * (Math.PI + 0.7); b.use(k % 2 ? '#ffd860' : HONEY, still).move(Math.cos(a) * 0.23, 0.44 + Math.sin(a) * 0.24, -0.5 - (k % 3) * 0.02, () => b.ball(0.085, 0.085, 0.09, { detail: 1, rough: 0.1 })); }
  b.use(DARK, still).move(0, 0.42, -0.55, () => b.ball(0.2, 0.22, 0.12, { detail: 2 }));
  b.move(0, 0.46, -0.6, () => b.pitch(0.2, () => banded(b, [
    [-0.72, 0.0, 0.06, 0.06, DARK], [-0.66, 0.0, 0.125, 0.125, DARK], [-0.58, 0.0, 0.18, 0.18, HONEY], [-0.48, 0.0, 0.23, 0.225, DARK], [-0.4, 0.0, 0.255, 0.25, HONEY], [-0.29, 0.0, 0.272, 0.262, DARK], [-0.2, 0.0, 0.262, 0.252, HONEY], [-0.09, 0.0, 0.215, 0.205, DARK], [0.0, 0.0, 0.11, 0.11, DARK],
  ], 2, 28)));
  pipe(b, [[0, 0.59, -1.2], [0, 0.605, -1.28], [0, 0.625, -1.38]], 0.062, STEEL, 1.35);
  // Wings: two on each side, veined like leaded glass.
  both((s) => {
    for (const [len, up, back, wide] of [[0.82, 0.5, 0.42, 0.2], [0.56, 0.28, 0.5, 0.15]] as const) {
      const root: Vec3 = [s * 0.12, 0.66 - (0.5 - up) * 0.2, -0.52];
      const at = (t: number, w: number): Vec3 => [root[0] + s * len * t * 0.86, root[1] + up * t + w * 0.55, root[2] - back * t - w * 0.72 - t * t * 0.08];
      const n = 7;
      const edge = (k: number): number => wide * Math.sin(Math.min(1, (k / n) * 0.92 + 0.08) * Math.PI) ** 0.7 * (0.55 + 0.45 * (k / n));
      for (let k = 1; k <= n; k++) {
        const [a, c] = [(k - 1) / n, k / n];
        const web: Vec3[] = [at(a, edge(k - 1) * 0.45), at(a, -edge(k - 1)), at(c, -edge(k)), at(c, edge(k) * 0.45)];
        b.use(k % 2 ? '#e4f6ff' : '#cfeaf8', { ...still, sway: 0.004 * k, glow: 5 }).face(web, 1).face([...web].reverse(), 0.97);
        b.use('#5d5468', { ...still, sway: 0.004 * k }).tube([at(c, edge(k) * 0.45), at(c, -edge(k))], 0.0055, 4);
      }
      b.use(DARK, { ...still, sway: 0.012 }).tube(Array.from({ length: n + 1 }, (_, k) => at(k / n, edge(k) * 0.45)), [0.02, 0.018, 0.016, 0.014, 0.012, 0.01, 0.008, 0.006], 6);
      b.tube(Array.from({ length: n + 1 }, (_, k) => at(k / n, -edge(k))), 0.006, 4);
    }
  });
  tails(b, 0.24, 0.3, -0.86);
  return b.build(0.25);
};

// ------------------------------------------------------------ 4. the bathtub

const ENAMEL = '#fbfdff';
const PALE = '#7fcbe4';
const COPPER = '#d07c42';
/** A loop seen from above, longer than wide; the back rises like a slipper. */
const loop = (y: number, w: number, l: number, rise = 0, n = 36): Vec3[] => Array.from({ length: n + 1 }, (_, k): Vec3 => {
  const t = (k / n) * TAU;
  const [s, c] = [Math.sin(t), Math.cos(t)];
  const r = (Math.abs(s) ** 2.4 + Math.abs(c) ** 2.4) ** (-1 / 2.4);
  return [s * r * w, y + rise * Math.max(0, -c * r - 0.1) ** 2, 0.12 + c * r * l];
});
const duck = (b: Builder): void => {
  b.use('#ffd42e', still).move(0, 0.07, 0, () => b.ball(0.1, 0.078, 0.12, { detail: 3, shape: (v) => 1 + 0.18 * Math.max(0, -v[2]) * Math.max(0, v[1]) }));
  b.move(0, 0.175, 0.045, () => b.ball(0.07, 0.068, 0.068, { detail: 3 }));
  b.use('#ff8a2e', still).move(0, 0.162, 0.115, () => b.ball(0.036, 0.014, 0.034, { detail: 2 }));
  both((s) => { b.use(DARK, still).move(s * 0.036, 0.195, 0.1, () => b.ball(0.012, 0.015, 0.008, { detail: 1 })); b.use('#ffc61c', still).move(s * 0.088, 0.085, -0.015, () => b.roll(-s * 0.25, () => b.ball(0.022, 0.042, 0.072, { detail: 2 }))); });
};
const bathtub = (): MeshData => {
  const b = new Builder(1605);
  chassis(b, GOLD);
  const rows: readonly (readonly [number, number, number, number])[] = [
    [0.13, 0.2, 0.46, 0], [0.17, 0.3, 0.57, 0], [0.28, 0.355, 0.645, 0.03], [0.42, 0.385, 0.69, 0.12], [0.52, 0.4, 0.71, 0.2], [0.52, 0.4, 0.71, 0.2],
    [0.53, 0.43, 0.74, 0.21], [0.555, 0.444, 0.755, 0.215], [0.58, 0.432, 0.742, 0.21], [0.585, 0.4, 0.708, 0.205], [0.56, 0.375, 0.68, 0.2], [0.4, 0.33, 0.62, 0.1], [0.24, 0.27, 0.54, 0], [0.19, 0.05, 0.1, 0],
  ];
  b.use('#ffffff', still).skin(rows.map(([y, w, l, rise]) => loop(y, w, l, rise)), (r) => (r < 5 ? PALE : ENAMEL));
  // Gilded garlands on its sides, and lion's paws that hold the axles.
  both((s) => {
    b.use(GOLD, still);
    b.tube(Array.from({ length: 17 }, (_, k): Vec3 => { const t = 0.62 + (k / 16) * 1.68; const l = loop(0.36 + Math.sin((k / 16) * Math.PI * 4) * 0.028, 0.386, 0.68, 0.08, 200)[Math.round((t / TAU) * 200)]; return [s * (l[0] + 0.006), l[1], l[2]]; }), 0.012, 6);
    for (const z of [FRONT.z - 0.14, BACK.z + 0.14]) { b.tube([[s * 0.28, 0.26, z], [s * 0.38, 0.22, z], [s * 0.39, 0.12, z], [s * 0.42, 0.075, z]], [0.05, 0.045, 0.03, 0.04], 9); b.move(s * 0.43, 0.075, z, () => b.ball(0.055, 0.038, 0.06, { detail: 2 })); }
  });
  // Taps at the far end: hot, cold, and a spout.
  b.use(GOLD, still).tube([[-0.17, 0.62, 0.84], [0.17, 0.62, 0.84]], 0.024, 8);
  b.tube([[0, 0.5, 0.87], [0, 0.7, 0.86], [0, 0.78, 0.8], [0, 0.77, 0.7], [0, 0.71, 0.66]], [0.032, 0.03, 0.028, 0.027, 0.032], 10);
  both((s) => b.move(s * 0.17, 0.62, 0.84, () => {
    b.use(GOLD, still).cylinder(0.03, 0.024, 0.075, 10);
    b.move(0, 0.085, 0, () => { for (const a of [0, Math.PI / 2]) b.turn(a + 0.4, () => { b.tube([[-0.062, 0, 0], [0.062, 0, 0]], 0.012, 6); both((q) => b.move(q * 0.064, 0, 0, () => b.ball(0.019, 0.019, 0.019, { detail: 1 }))); }); b.use(s > 0 ? '#e2412e' : '#3f8fe0', still).ball(0.024, 0.018, 0.024, { detail: 2 }); });
  }));
  // A soap dish for a front bumper, and the captain on it.
  bumpers(b, GOLD, true, true);
  b.use(ENAMEL, still).move(0, 0.19, 0.95, () => b.box(0.34, 0.035, 0.22, { bevel: 0.012 }));
  b.move(0, 0.225, 0.965, () => duck(b));
  both((s) => { b.use(GOLD, still).move(s * 0.27, 0.32, 0.88, () => b.pitch(Math.PI / 2, () => b.lathe([[0.03, -0.07], [0.075, 0.0], [0.08, 0.02], [0.065, 0.02]], 16))); lamp(b, [s * 0.27, 0.32, 0.895], 0.064); });
  // Foam over the edge.
  for (let k = 0; k < 30; k++) {
    const t = (k / 30) * TAU + b.random() * 0.12;
    const [s, c] = [Math.sin(t), Math.cos(t)];
    if (c < -0.35 || (Math.abs(s) > 0.75 && c < 0.25)) continue;
    const r = 0.034 + b.random() * 0.045;
    b.use(k % 4 ? '#ffffff' : '#e6f5ff', still).move(s * (0.4 + b.random() * 0.05), 0.585 + b.random() * 0.03 - (k % 5 === 0 ? 0.08 : 0), 0.12 + c * (0.71 + b.random() * 0.05), () => b.ball(r, r * 0.92, r, { detail: 2 }));
  }
  // The heater: copper, riveted, with a dial that is always in the red.
  b.move(0, 0.42, -0.8, () => b.roll(Math.PI / 2, () => {
    b.use(COPPER, still).lathe([[0, -0.33], [0.09, -0.32], [0.155, -0.28], [0.17, -0.22], [0.17, 0.22], [0.155, 0.28], [0.09, 0.32], [0, 0.33]], 22);
    for (const y of [-0.2, 0, 0.2]) b.use(GOLD, still).lathe([[0.17, y - 0.022], [0.182, y - 0.016], [0.182, y + 0.016], [0.17, y + 0.022]], 22);
  }));
  b.use(ENAMEL, still).move(0, 0.47, -0.955, () => b.pitch(-Math.PI / 2 + 0.25, () => { b.cylinder(0.068, 0.068, 0.02, 20); b.use('#e2412e', still).move(0.022, 0.022, 0.006, () => b.turn(0.8, () => b.box(0.012, 0.004, 0.056, { bevel: 0 }))); b.use(GOLD, still).lathe([[0.066, 0.0], [0.08, 0.008], [0.08, 0.022], [0.066, 0.026]], 20); }));
  both((s) => pipe(b, [[s * 0.22, 0.32, -0.8], [s * 0.27, 0.3, -0.92], [s * 0.28, 0.38, -1.0], [s * 0.28, 0.5, -1.07]], 0.042, GOLD, 1.75));
  // The shower: it follows the driver everywhere.
  b.use(GOLD, still).tube([[-0.27, 0.45, -0.74], [-0.29, 1.0, -0.76], [-0.27, 1.5, -0.74], [-0.2, 1.64, -0.62], [-0.08, 1.68, -0.44], [0, 1.65, -0.32]], [0.024, 0.02, 0.018, 0.018, 0.018, 0.022], 9);
  b.move(0, 1.62, -0.3, () => b.pitch(0.25, () => { b.use(GOLD, still).lathe([[0.135, -0.03], [0.14, -0.012], [0.1, 0.02], [0.03, 0.045], [0, 0.05]], 20); b.use(IRON, still).move(0, -0.032, 0, () => b.lathe([[0, 0], [0.132, 0]].reverse() as [number, number][], 20)); }));
  for (const [x, y, z] of [[0.03, 1.53, -0.27], [-0.05, 1.5, -0.33], [0.06, 1.47, -0.34], [-0.01, 1.44, -0.27]]) b.use('#8fdcff', { ...still, sway: 0.03 }).move(x, y, z, () => b.ball(0.012, 0.024, 0.012, { detail: 1 }));
  // The plug, on its chain, dragging behind.
  b.use(STEEL, { ...still, sway: 0.03 });
  for (let k = 0; k < 9; k++) b.move(0.1 + k * 0.004, 0.42 - k * 0.032, -0.98 - k * 0.012, () => b.ball(0.013, 0.013, 0.013, { detail: 1 }));
  b.use(RUBBER, { ...still, sway: 0.04 }).move(0.137, 0.09, -1.09, () => b.pitch(0.4, () => b.cylinder(0.038, 0.05, 0.035, 12)));
  tails(b, 0.36, 0.27, -0.985);
  return b.build(0.3);
};

// ------------------------------------------------------------ 5. the shark

const SEA = '#4b80ad';
const PEARL = '#f1f6f8';
const shark = (): MeshData => {
  const b = new Builder(1606);
  const skin = (_: number, up: number): string => (up < -0.3 ? PEARL : up > 0.55 ? '#3f709b' : SEA);
  chassis(b, '#3b5f80', '#33414f');
  // A snout that leads the way, and a jaw that hangs open.
  hull(b.use(SEA, still), [[0.26, 0.39, 0.3, 0.17], [0.45, 0.405, 0.335, 0.185], [0.65, 0.41, 0.32, 0.165], [0.82, 0.405, 0.265, 0.13], [0.97, 0.4, 0.18, 0.09], [1.09, 0.4, 0.09, 0.05], [1.14, 0.4, 0.01, 0.01]], skin, 2.2, 28);
  cockpit(b, [0.26, 0.39, 0.3, 0.17], 2.2, 28);
  hull(b.use('#a72b40', still), [[0.4, 0.25, 0.27, 0.05], [0.7, 0.25, 0.26, 0.06], [0.88, 0.25, 0.18, 0.05], [0.95, 0.25, 0.02, 0.01]], '#a72b40', 2.4);
  b.use('#ff8a95', still).move(0, 0.215, 0.78, () => b.ball(0.1, 0.03, 0.14, { detail: 2 }));
  hull(b.use(PEARL, still), [[0.3, 0.17, 0.28, 0.05], [0.6, 0.16, 0.285, 0.055], [0.8, 0.155, 0.235, 0.05], [0.94, 0.155, 0.14, 0.04], [1.0, 0.155, 0.01, 0.01]], (_, up) => (up > 0.4 ? '#a72b40' : PEARL), 2.6);
  // Two rows of teeth. He counts on them.
  const jaw = (t: number, grow: number): readonly [number, number] => [Math.sin(t) * 0.27 * grow, 0.55 + Math.cos(t) * 0.38 * grow];
  b.use('#ffffff', still);
  for (let k = -6; k <= 6; k++) {
    const t = k * 0.225;
    const [x, z] = jaw(t, 1.0);
    spike(b, [x, 0.315 + Math.abs(k) * 0.001, z], [x * 0.1, -1, 0.05], 0.075 - Math.abs(k) * 0.0022, 0.03, 4);
    if (k < 6) { const [u, w] = jaw(t + 0.112, 0.97); spike(b, [u, 0.19, w], [u * 0.1, 1, 0.05], 0.056, 0.024, 4); }
  }
  both((s) => {
    // Small eyes, close to each other, that never blink.
    b.use(PEARL, still).move(s * 0.245, 0.475, 0.7, () => b.turn(s * 0.75, () => b.ball(0.066, 0.066, 0.04, { detail: 2 })));
    b.use(DARK, still).move(s * 0.27, 0.473, 0.735, () => b.turn(s * 0.75, () => b.ball(0.034, 0.042, 0.02, { detail: 2 })));
    b.use('#ffffff', { ...still, glow: 3 }).move(s * 0.268, 0.492, 0.755, () => b.ball(0.012, 0.012, 0.01, { detail: 1 }));
    b.use('#2f5a80', still).move(s * 0.24, 0.523, 0.7, () => b.turn(s * 0.75, () => b.roll(-s * 0.38, () => b.box(0.165, 0.034, 0.06, { bevel: 0.014, middle: true }))));
    lamp(b, [s * 0.09, 0.45, 0.965], 0.036);
    // Gills, and the fins that steer.
    b.use(SEA, still);
    const out: Vec3[] = [[s * 0.54, 0.27, 0.16], [s * 0.74, 0.14, -0.04], [s * 0.78, 0.115, -0.2], [s * 0.7, 0.16, -0.16], [s * 0.55, 0.25, -0.14]];
    const low = out.map(([x, y, z]): Vec3 => [x - s * 0.01, y - 0.03, z]);
    b.face(s > 0 ? out : [...out].reverse()); b.use(PEARL, still).face(s > 0 ? [...low].reverse() : low);
    b.use(SEA, still);
    for (let k = 0; k < 5; k++) { const j = (k + 1) % 5; const q: Vec3[] = [out[k], low[k], low[j], out[j]]; b.face(s > 0 ? q : [...q].reverse()); }
  });
  pods(b, skin, (s) => { for (const z of [0.0, 0.08, 0.16]) b.use('#28445f', still).move(s * 0.116, 0.275, z, () => b.pitch(0.25, () => b.box(0.022, 0.13, 0.02, { bevel: 0.004, middle: true }))); });
  seat(b, '#2f5a80', '#ff8a5c', PEARL);
  // The back, the fin that empties beaches, and a tail that stands across the wind.
  hull(b.use(SEA, still), [[-1.06, 0.42, 0.05, 0.05], [-0.95, 0.41, 0.125, 0.115], [-0.78, 0.39, 0.22, 0.19], [-0.6, 0.39, 0.29, 0.24], [-0.46, 0.4, 0.27, 0.25], [-0.44, 0.4, 0.02, 0.02]], skin, 2.2, 28);
  const sail = (y: number): Vec3[] => {
    const t = (y - 0.55) / 0.68;
    const [lead, trail] = [-0.47 - 0.33 * t - 0.24 * t ** 3, -0.9 - 0.14 * t * t + 0.1 * Math.sin(t * Math.PI)];
    const [mid, half, w] = [(lead + trail) / 2, Math.max(0.0005, (lead - trail) / 2), 0.05 * (1.001 - t)];
    return Array.from({ length: 13 }, (_, k): Vec3 => { const a = (k / 12) * TAU; return [Math.sin(a) * w, y, mid + Math.cos(a) * half]; });
  };
  b.use(SEA, still).skin([0.55, 0.68, 0.82, 0.96, 1.08, 1.17, 1.215, 1.23].map(sail), (r) => (r > 3 ? '#3f709b' : SEA));
  b.use('#2f5a80', still).tube([[0, 0.42, -0.98], [0, 0.5, -1.08], [0, 0.62, -1.14]], [0.08, 0.05, 0.04], 9);
  b.move(0, 0.62, -1.14, () => b.pitch(-0.15, () => {
    // A crescent, strip by strip.
    both((s) => {
      const strip = [[[0, -0.09], [0, 0.05]], [[0.13, -0.05], [0.09, 0.07]], [[0.27, 0.05], [0.21, 0.13]], [[0.36, 0.16], [0.31, 0.2]], [[0.43, 0.3], [0.42, 0.29]]] as const;
      for (let k = 1; k < strip.length; k++) {
        const [[a, d], [e, c]] = [strip[k - 1], strip[k]];
        const q = [a, e, c, d].map(([x, y]): Vec3 => [x * s, y, 0]);
        for (const z of [0.022, -0.022]) { const f = q.map(([x, y]): Vec3 => [x, y, z * (1 - k * 0.15)]); b.use(z > 0 ? SEA : '#4377a3', still).face((s > 0) === (z > 0) ? f : [...f].reverse()); }
        for (const [u, v] of [[a, e], [c, d]]) { const f: Vec3[] = [[u[0] * s, u[1], -0.02], [v[0] * s, v[1], -0.02], [v[0] * s, v[1], 0.02], [u[0] * s, u[1], 0.02]]; b.face(s > 0 ? f : [...f].reverse()).face(s > 0 ? [...f].reverse() : f); }
      }
    });
  }));
  // Pipes like torpedoes. The scar has a story, he never tells it.
  both((s) => pipe(b, [[s * 0.25, 0.28, -0.66], [s * 0.29, 0.3, -0.82], [s * 0.29, 0.38, -0.97], [s * 0.29, 0.47, -1.08]], 0.046, STEEL, 1.6));
  b.use(PEARL, still).tube([[0.12, 0.605, 0.5], [0.18, 0.585, 0.58], [0.21, 0.55, 0.64]], 0.007, 4);
  for (const [x, z] of [[0.135, 0.545], [0.18, 0.61]]) b.tube([[x, 0.605, z], [x + 0.045, 0.575, z - 0.035]], 0.006, 4);
  tails(b, 0.14, 0.29, -0.95);
  return b.build(0.3);
};

// ------------------------------------------------------------ 6. the pumpkin

const PEEL = '#f28a22';
const VINE = '#4f8a35';
const VELVET = '#7b3fa3';
const EMBER = '#ffd23c';
/** Ribs, deeper near the stem; the groove is in shadow. `back`: where it is sliced to let the legs in. */
const rib = (v: Vec3, n: number): number => Math.abs(Math.cos((Math.atan2(v[0], v[2]) * n) / 2)) ** 0.55;
const gourd = (b: Builder, rx: number, ry: number, rz: number, n: number, back = 2): void => {
  const shape = (v: Vec3): number => Math.min((0.9 + 0.1 * rib(v, n)) * (1 - 0.2 * Math.max(0, Math.abs(v[1]) - 0.8)), v[2] < 0 ? back / -v[2] : 9);
  b.use(PEEL, still).ball(rx, ry, rz, { detail: 4, carved: true, shape, paint: (v) => (v[2] < -back * 1.06 ? 0.16 : 0.76 + 0.24 * rib(v, n)) });
};
/** A cut in the peel, with the candle behind: points on the face, pushed out onto it. */
const cut = (b: Builder, rx: number, ry: number, rz: number, pts: ReadonlyArray<readonly [number, number]>, s: 1 | -1): void => {
  const put = (grow: number, lift: number): Vec3[] => {
    const [mx, my] = [pts.reduce((a, p) => a + p[0], 0) / pts.length, pts.reduce((a, p) => a + p[1], 0) / pts.length];
    const f = pts.map(([x, y]): Vec3 => { const [u, v] = [mx + (x - mx) * grow, my + (y - my) * grow]; return [u, v, s * (rz * 0.985 * Math.sqrt(Math.max(0, 1 - (u / rx) ** 2 - (v / ry) ** 2)) + lift)]; });
    return s > 0 ? f : [...f].reverse();
  };
  b.use('#8a4310', still).face(put(1.2, 0.02));
  b.use(EMBER, { ...still, glow: 2 }).face(put(1, 0.026));
};
const curl = (b: Builder, at: Vec3, s: number, r: number, turns: number, color: string, thick = 0.012, flat = false): void => {
  b.use(color, still).tube(Array.from({ length: Math.round(turns * 14) + 1 }, (_, k): Vec3 => { const a = (k / 14) * TAU; const q = r * (1 - k / (turns * 14 + 4)); return flat ? [at[0], at[1] + Math.sin(a) * q, at[2] + s * (Math.cos(a) * q - r)] : [at[0] + s * (r - Math.cos(a) * q), at[1] + Math.sin(a) * q, at[2] + k * 0.0016]; }), thick, 6);
};
const pumpkin = (): MeshData => {
  const b = new Builder(1607);
  chassis(b, GOLD, '#4b3a5c');
  // The small one leads, and grins at what comes.
  b.move(0, 0.365, 0.62, () => {
    gourd(b, 0.36, 0.265, 0.4, 10, 0.72);
    both((s) => cut(b, 0.36, 0.265, 0.4, [[s * 0.06, 0.03], [s * 0.19, 0.03], [s * 0.14, 0.13]].sort((p, q) => p[0] - q[0]).sort((p, q) => p[1] - q[1]) as [number, number][], 1));
    cut(b, 0.36, 0.265, 0.4, [[-0.03, -0.025], [0.03, -0.025], [0, 0.025]], 1);
    const grin: (readonly [number, number])[][] = [[[-0.2, -0.045], [-0.13, -0.1], [-0.085, -0.075]], [[-0.13, -0.1], [-0.05, -0.135], [-0.045, -0.085], [-0.085, -0.075]], [[-0.05, -0.135], [0.05, -0.135], [0.045, -0.085], [-0.045, -0.085]], [[0.05, -0.135], [0.13, -0.1], [0.085, -0.075], [0.045, -0.085]], [[0.13, -0.1], [0.2, -0.045], [0.085, -0.075]]];
    for (const g of grin) { const f = g.map(([x, y]): Vec3 => [x, y, 0.402 * Math.sqrt(1 - (x / 0.36) ** 2 - (y / 0.265) ** 2) + 0.014]); b.use(EMBER, { ...still, glow: 2 }).face(f); }
    b.use(VINE, still).tube([[0, 0.23, 0], [0.01, 0.31, -0.01], [0.05, 0.37, 0.02], [0.09, 0.385, 0.05]], [0.06, 0.036, 0.03, 0.036], 8);
  });
  bumpers(b, GOLD);
  both((s) => {
    // Scrolls of gold along the sides, and a carriage lantern at each corner.
    b.use(GOLD, still).tube([[s * 0.38, 0.15, 0.34], [s * 0.52, 0.17, 0.26], [s * 0.55, 0.2, 0.0], [s * 0.53, 0.3, -0.24], [s * 0.42, 0.46, -0.36]], [0.024, 0.028, 0.03, 0.028, 0.02], 8);
    curl(b, [s * 0.55, 0.3, 0.2], -1, 0.075, 1.6, GOLD, 0.016, true);
    curl(b, [s * 0.55, 0.29, -0.06], 1, 0.06, 1.5, GOLD, 0.014, true);
    b.use(VELVET, still).move(s * 0.43, 0.13, -0.02, () => b.box(0.18, 0.045, 0.5, { bevel: 0.016 }));
    b.use(GOLD, still).tube([[s * 0.28, 0.42, 0.42], [s * 0.4, 0.5, 0.42], [s * 0.42, 0.6, 0.42]], 0.015, 6);
    b.move(s * 0.42, 0.6, 0.42, () => { b.use(GOLD, still).cylinder(0.045, 0.055, 0.02, 8); b.use('#fff0a8', { ...still, glow: 3 }).move(0, 0.02, 0, () => b.cylinder(0.038, 0.046, 0.085, 6)); b.use(GOLD, still).move(0, 0.105, 0, () => b.lathe([[0.062, 0], [0.045, 0.03], [0.012, 0.055], [0, 0.075]], 8)); });
  });
  seat(b, GOLD, VELVET, '#fff1d6');
  for (const [x, y] of [[-0.09, 0.56], [0.09, 0.56], [0, 0.48], [-0.09, 0.4], [0.09, 0.4]]) b.use(GOLD, still).move(x, y, -0.297, () => b.ball(0.014, 0.014, 0.008, { detail: 1 }));
  // The big one pushes, and grins at what it leaves behind.
  b.move(0, 0.55, -0.78, () => {
    gourd(b, 0.42, 0.335, 0.34, 12);
    both((s) => cut(b, 0.42, 0.335, 0.34, (s > 0 ? [[0.07, 0.04], [0.23, 0.02], [0.17, 0.15]] : [[-0.23, 0.02], [-0.07, 0.04], [-0.17, 0.15]]) as [number, number][], -1));
    const row = 7;
    // A mouth with teeth left in it.
    for (let k = 0; k < row; k++) {
      const at = (f: number, up: number): Vec3 => { const x = (f - 0.5) * 0.54; const y = -0.09 - 0.09 * (1 - (2 * f - 1) ** 2) + up * (0.075 - 0.05 * Math.abs(2 * f - 1)); return [x, y, -(0.336 * Math.sqrt(Math.max(0, 1 - (x / 0.42) ** 2 - (y / 0.335) ** 2)) + 0.016)]; };
      const [l, r] = [k / row, (k + 1) / row];
      const bite = k % 2 ? 0.45 : 1;
      b.use(EMBER, { ...still, glow: 2 }).face([at(r, 0), at(l, 0), at(l, bite), at(r, bite)]);
    }
    b.use(VINE, still).tube([[0, 0.29, 0], [-0.01, 0.38, -0.02], [-0.06, 0.45, 0.01], [-0.12, 0.47, 0.03]], [0.075, 0.045, 0.036, 0.044], 8);
    curl(b, [0.05, 0.36, -0.04], 1, 0.06, 2, VINE, 0.01);
    // Leaves as wide as hands.
    for (const [x, z, a, k] of [[0.13, -0.05, 2.2, 1], [-0.16, 0.05, -1.2, 0.85], [0.06, 0.14, 0.6, 0.8]]) b.move(x, 0.34, z, () => b.turn(a, () => b.pitch(0.5, () => b.size(k, k, k, () => { const f: Vec3[] = [[0, 0, 0], [0.09, 0.02, 0.03], [0.07, 0.01, 0.1], [0.1, 0, 0.15], [0.03, -0.01, 0.17], [0, -0.03, 0.24], [-0.03, -0.01, 0.17], [-0.1, 0, 0.15], [-0.07, 0.01, 0.1], [-0.09, 0.02, 0.03]]; b.use('#66a544', { ...still, sway: 0.015 }).face([...f]).face([...f].reverse(), 0.85); }))));
  });
  // Its roots breathe fire.
  both((s) => { pipe(b, [[s * 0.24, 0.24, -0.74], [s * 0.33, 0.2, -0.86], [s * 0.34, 0.28, -0.98], [s * 0.33, 0.4, -1.07]], 0.042, '#6a4a2c', 1.6); b.use(VINE, still).tube([[s * 0.3, 0.2, -0.82], [s * 0.38, 0.25, -0.86], [s * 0.36, 0.3, -0.94], [s * 0.29, 0.29, -0.96], [s * 0.3, 0.35, -1.0]], 0.013, 6); });
  tails(b, 0.36, 0.27, -0.985);
  return b.build(0.3);
};

// ------------------------------------------------------------ 7. the rocket

const HULLWHITE = '#fdf3e0';
const FLAME = '#ff5636';
const NIGHT = '#2f6fc4';
const rocket = (): MeshData => {
  const b = new Builder(1608);
  chassis(b);
  // The nose: seen in every comic about the year 2000.
  banded(b.use(HULLWHITE, still), [[0.26, 0.385, 0.3, 0.185, NIGHT], [0.33, 0.385, 0.31, 0.195, HULLWHITE], [0.46, 0.38, 0.31, 0.2, HULLWHITE], [0.58, 0.37, 0.29, 0.195, NIGHT], [0.64, 0.365, 0.275, 0.188, FLAME], [0.76, 0.35, 0.235, 0.165, FLAME], [0.88, 0.335, 0.18, 0.132, FLAME], [0.99, 0.325, 0.115, 0.09, FLAME], [1.07, 0.32, 0.055, 0.047, FLAME], [1.1, 0.32, 0.02, 0.02, FLAME]], 2.1, 28);
  cockpit(b, [0.26, 0.385, 0.3, 0.185], 2.1, 28);
  b.use(STEEL, still).tube([[0, 0.32, 1.08], [0, 0.32, 1.24]], [0.016, 0.006], 7);
  b.use(YELLOW, { ...still, glow: 3 }).move(0, 0.32, 1.25, () => b.ball(0.022, 0.022, 0.022, { detail: 2 }));
  both((s) => {
    // Portholes. Somebody small is looking out of one.
    b.move(s * 0.302, 0.41, 0.46, () => b.turn((s * Math.PI) / 2, () => b.pitch(-0.12, () => { b.use(STEEL, still).pitch(Math.PI / 2, () => b.lathe([[0.066, -0.01], [0.086, 0.004], [0.086, 0.016], [0.066, 0.022]], 18)); b.use('#a8e4ff', { ...still, glow: 2 }).move(0, 0, 0.004, () => b.ball(0.068, 0.068, 0.018, { detail: 2 })); })));
    lamp(b, [s * 0.155, 0.36, 0.895], 0.05);
    // Boosters on the flanks, for the straight.
    b.move(s * 0.455, 0.265, 0, () => {
      banded(b, [[-0.33, 0, 0.085, 0.085, STEEL], [-0.27, 0, 0.1, 0.1, HULLWHITE], [-0.05, 0, 0.108, 0.108, HULLWHITE], [0.12, 0, 0.104, 0.104, FLAME], [0.21, 0, 0.082, 0.082, FLAME], [0.28, 0, 0.048, 0.048, FLAME], [0.32, 0, 0.008, 0.008, FLAME]], 2, 18);
      b.pitch(-Math.PI / 2, () => { b.use(IRON, still).move(0, 0.32, 0, () => b.lathe([[0.05, 0], [0.078, 0.05], [0.066, 0.05], [0.0, 0.01]], 14)); });
      b.use(NIGHT, still).move(s * 0.106, 0, -0.1, () => b.box(0.012, 0.05, 0.2, { bevel: 0.004, middle: true }));
    });
  });
  // Rivets along the seams.
  for (let k = 0; k < 9; k++) { const a = 0.35 + (k / 8) * (Math.PI - 0.7); b.use(STEEL, still).move(Math.cos(a) * 0.306, 0.383 + Math.sin(a) * 0.199, 0.42, () => b.ball(0.01, 0.01, 0.01, { detail: 1 })); }
  seat(b, STEEL, NIGHT, FLAME);
  // The tank, and the nozzle: the part to stay away from.
  b.move(0, 0.47, 0, () => banded(b, [[-1.02, 0, 0.15, 0.15, STEEL], [-0.95, 0, 0.2, 0.2, STEEL], [-0.9, 0, 0.225, 0.225, HULLWHITE], [-0.76, 0, 0.268, 0.268, HULLWHITE], [-0.62, 0, 0.285, 0.285, FLAME], [-0.55, 0, 0.287, 0.287, HULLWHITE], [-0.47, 0, 0.27, 0.27, HULLWHITE], [-0.45, 0, 0.2, 0.2, STEEL]], 2, 28));
  // Two rows of squares around it, as on the only rocket that ever had any.
  for (let k = 0; k < 16; k++) for (const j of [0, 1]) if ((k + j) % 2) {
    const p = (a: number, z: number, r: number): Vec3 => [Math.cos(a) * r, 0.47 + Math.sin(a) * r, z];
    const [a0, a1] = [(k / 16) * TAU, ((k + 1) / 16) * TAU];
    const [z0, z1] = [-0.88 + j * 0.065, -0.815 + j * 0.065];
    const r = (z: number): number => 0.231 + ((z + 0.9) / 0.14) * 0.043 + 0.003;
    b.use(FLAME, still).face([p(a0, z1, r(z1)), p(a0, z0, r(z0)), p(a1, z0, r(z0)), p(a1, z1, r(z1))].reverse()).face([p(a0, z1, r(z1)), p(a0, z0, r(z0)), p(a1, z0, r(z0)), p(a1, z1, r(z1))]);
  }
  b.move(0, 0.47, -1.0, () => b.pitch(-Math.PI / 2, () => {
    b.use(IRON, still).lathe([[0.1, -0.04], [0.105, 0.02], [0.13, 0.06], [0.185, 0.17], [0.198, 0.178], [0.185, 0.186], [0.16, 0.17], [0.1, 0.07], [0, 0.06]], 24);
    for (const [r, y] of [[0.128, 0.05], [0.16, 0.115]]) b.use(STEEL, still).lathe([[r, y - 0.012], [r + 0.016, y - 0.004], [r + 0.02, y + 0.008], [r + 0.012, y + 0.018]], 24);
    b.use('#ffb03a', { ...still, glow: 2 }).move(0, 0.072, 0, () => b.cylinder(0.092, 0.092, 0.004, 18));
    b.use('#fff3c0', { ...still, glow: 2 }).move(0, 0.078, 0, () => b.cylinder(0.05, 0.05, 0.004, 14));
  }));
  // Three fins, or it would spin.
  for (const a of [0, 2.05, -2.05]) b.move(0, 0.47, 0, () => b.roll(a, () => {
    b.use(FLAME, still); fin(b, [[-0.58, 0.26], [-0.72, 0.46], [-1.0, 0.62], [-1.12, 0.6], [-1.02, 0.42], [-0.96, 0.18]].reverse() as [number, number][], 0.045);
    b.use(HULLWHITE, still).move(0, 0.61, -1.06, () => b.ball(0.036, 0.036, 0.09, { detail: 2 }));
  }));
  tails(b, 0.3, 0.27, -0.88);
  return b.build(0.25);
};

// ------------------------------------------------------------ what turns

/** What the hands hold: always the same ring, dressed differently. */
const steer = (seed: number, ring: string, spokes: string, hub: string, more?: (b: Builder) => void) => (): MeshData => {
  const b = new Builder(seed);
  const around = (r: number, n = 20): Vec3[] => Array.from({ length: n + 2 }, (_, k): Vec3 => [Math.sin((k / n) * TAU) * r, Math.cos((k / n) * TAU) * r, 0]);
  b.use(ring, still).tube(around(0.145), 0.021, 8);
  b.use(spokes, still);
  for (const a of [0, 2.1, 4.2]) b.tube([[0, 0, 0.01], [Math.sin(a) * 0.14, -Math.cos(a) * 0.14, 0]], 0.012, 5);
  b.use(hub, still).ball(0.038, 0.038, 0.026, { detail: 2 });
  b.use(IRON, still).tube([[0, 0, 0.02], [0, -0.04, 0.3]], 0.018, 6);
  more?.(b);
  return b.build(0);
};
type Hub = (b: Builder, r: number, w: number, side: 1 | -1) => void;
interface Wheel { tyre?: string; wall?: string; rim: string; hub: Hub; open?: boolean }
/** A fat wheel, lying across x. */
const wheel = (seed: number, end: { r: number; w: number }, { tyre = RUBBER, wall, rim, hub, open }: Wheel) => (): MeshData => {
  const b = new Builder(seed);
  const { r, w } = end;
  b.roll(Math.PI / 2, () => {
    b.use(tyre, still).lathe([[r * 0.62, -w / 2], [r * 0.86, -w * 0.52], [r * 0.97, -w * 0.4], [r, -w * 0.25], [r, w * 0.25], [r * 0.97, w * 0.4], [r * 0.86, w * 0.52], [r * 0.62, w / 2]], 24, { smooth: true });
    both((s) => { if (wall) b.use(wall, still).move(0, s * (w * 0.51), 0, () => b.lathe(s > 0 ? [[r * 0.8, -0.004], [r * 0.78, 0.008], [r * 0.64, 0.008]] : [[r * 0.64, -0.008], [r * 0.78, -0.008], [r * 0.8, 0.004]], 24)); });
    if (open) b.use(rim, still).lathe([[r * 0.54, w * 0.42], [r * 0.54, -w * 0.42], [r * 0.64, -w * 0.5], [r * 0.64, w * 0.5], [r * 0.54, w * 0.42]], 24, { smooth: false });
    else b.use(rim, still).lathe([[0, -w * 0.3], [r * 0.3, -w * 0.32], [r * 0.56, -w * 0.4], [r * 0.64, -w * 0.5], [r * 0.64, w * 0.5], [r * 0.56, w * 0.4], [r * 0.3, w * 0.32], [0, w * 0.3]], 22);
  });
  both((s) => b.move(s * w * 0.3, 0, 0, () => b.turn((s * Math.PI) / 2, () => hub(b, r, w, s))));
  // Something has to show that it turns.
  for (let k = 0; k < 16; k++) b.pitch((k / 16) * TAU, () => { b.use('#4c4652', still); both((s) => b.move(s * w * 0.2, r - 0.003, 0, () => b.turn(s * 0.5, () => b.box(w * 0.34, 0.012, 0.022, { bevel: 0 })))); });
  return b.build(0);
};
/** `n` things around the hub, each drawn pointing up from the axle, facing out. */
const petals = (b: Builder, n: number, draw: () => void): void => { for (let k = 0; k < n; k++) b.roll((k / n) * TAU, draw); };
const knob = (b: Builder, r: number, color: string, deep = 0.5): void => { b.use(color, still).ball(r, r, r * deep, { detail: 2 }); };

const WHEELS: readonly Wheel[] = [
  { wall: CREAM, rim: STEEL, hub: (b, r) => { petals(b, 5, () => b.use(IRON, still).move(0, r * 0.4, 0.012, () => b.ball(r * 0.08, r * 0.08, 0.014, { detail: 1 }))); b.use(YELLOW, still).move(0, 0, 0.004, () => b.ball(r * 0.22, r * 0.22, 0.04, { detail: 2 })); } },
  { wall: '#fffaf0', rim: FLESH, hub: (b, r) => { b.move(0, 0, -0.01, () => { knob(b, r * 0.5, RIND, 0.42); petals(b, 5, () => b.use('#fffaf0', still).move(0, r * 0.3, r * 0.16, () => b.ball(r * 0.085, r * 0.085, 0.012, { detail: 1 }))); b.use('#fffaf0', still).move(0, 0, r * 0.2, () => b.ball(r * 0.12, r * 0.12, 0.014, { detail: 1 })); }); } },
  { wall: CREST, rim: '#1c8c7b', hub: (b, r) => { petals(b, 5, () => { b.use('#fff1d6', still); spike(b, [0, r * 0.16, 0.012], [0, 1, 0.12], r * 0.42, r * 0.11, 6); }); knob(b, r * 0.24, CREST, 0.6); } },
  { wall: HONEY, rim: DARK, hub: (b, r) => { petals(b, 6, () => b.use(HONEY, still).move(0, r * 0.36, 0.006, () => b.pitch(Math.PI / 2, () => b.cylinder(r * 0.135, r * 0.12, 0.02, 6)))); b.use(HONEY, still).pitch(Math.PI / 2, () => b.cylinder(r * 0.15, r * 0.13, 0.034, 6)); } },
  { wall: '#ffffff', rim: ENAMEL, hub: (b, r) => { petals(b, 4, () => { b.use(GOLD, still).tube([[0, 0, 0.022], [0, r * 0.44, 0.022]], [r * 0.09, r * 0.07], 7); b.move(0, r * 0.46, 0.022, () => b.ball(r * 0.11, r * 0.11, r * 0.11, { detail: 1 })); }); b.move(0, 0, 0.022, () => knob(b, r * 0.18, PALE, 0.7)); } },
  { wall: PEARL, rim: '#2f5a80', hub: (b, r) => { petals(b, 9, () => { b.use('#ffffff', still); spike(b, [0, r * 0.55, 0.014], [0, -1, 0.1], r * 0.26, r * 0.1, 4); }); knob(b, r * 0.2, '#ff8a5c', 0.6); } },
  { wall: '#e9d7b0', rim: GOLD, open: true, hub: (b, r, w) => { petals(b, 8, () => { b.use(GOLD, still).tube([[0, r * 0.1, -w * 0.02], [0, r * 0.34, -w * 0.02], [0, r * 0.6, -w * 0.02]], [r * 0.055, r * 0.085, r * 0.05], 7); }); b.pitch(Math.PI / 2, () => b.use(VELVET, still).lathe([[r * 0.22, -w * 0.3], [r * 0.24, 0], [r * 0.16, 0.026], [0, 0.034]], 14)); } },
  { wall: FLAME, rim: HULLWHITE, hub: (b, r) => { petals(b, 5, () => { b.use(NIGHT, still).face([[-r * 0.13, r * 0.18, 0.022], [r * 0.13, r * 0.18, 0.022], [0, r * 0.54, 0.03]]); }); b.move(0, 0, 0.006, () => knob(b, r * 0.2, STEEL, 0.8)); } },
];
const BODIES = [classic, toadstool, dragon, hornet, bathtub, shark, pumpkin, rocket] as const;
const STEERS = [
  steer(1620, RUBBER, STEEL, YELLOW),
  steer(1621, '#8a5a38', FLESH, RIND, (b) => warts(b, 0.034, 0.034, 0.02, [[0, 0, 0.01], [0.9, 0.5, 0.008], [-0.9, 0.4, 0.008]])),
  steer(1622, '#1c8c7b', '#fff1d6', CREST),
  steer(1623, DARK, HONEY, '#ff8a2e'),
  steer(1624, GOLD, GOLD, ENAMEL, (b) => { for (let k = 0; k < 6; k++) { const a = (k / 6) * TAU + 0.5; b.use(GOLD, still).move(Math.sin(a) * 0.165, Math.cos(a) * 0.165, 0, () => b.ball(0.022, 0.022, 0.022, { detail: 1 })); } }),
  steer(1625, '#2f5a80', PEARL, '#ff8a5c'),
  steer(1626, VINE, GOLD, PEEL),
  steer(1627, STEEL, NIGHT, FLAME),
];

export const RACERS: Record<string, () => MeshData> = Object.fromEntries(BODIES.flatMap((body, k) => [
  [`kart${k}`, body],
  [`kart${k}Steer`, STEERS[k]],
  [`kart${k}Front`, wheel(1630 + k, FRONT, WHEELS[k])],
  [`kart${k}Back`, wheel(1640 + k, BACK, WHEELS[k])],
]));
