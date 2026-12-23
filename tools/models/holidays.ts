import { Builder, mix, type MeshData } from './lib/engine/mesh.ts';
import type { Vec3 } from './lib/engine/math.ts';
import { WOOD, WOOD_PALE } from './lib/assets/homes.ts';

/** A day off: somewhere to sit, something to nibble, and sand to build with. All in metres. */

const still = { vary: 0, snow: 0 } as const;
const TAU = Math.PI * 2;
/** Damp sand holds together, and shows it: a touch darker than the beach. */
const SAND = '#d8b56c';
const SAND_DARK = '#b8924e';

// ------------------------------------------------------------- to sit on

/** A café chair, painted; the seat is 0.42 high and the back is at -z. */
const chair = (): MeshData => {
  const b = new Builder(1101);
  const paint = '#3f8a7a';
  b.use(paint, { vary: 0.02 });
  for (const s of [-1, 1]) {
    b.tube([[s * 0.21, 0, 0.21], [s * 0.19, 0.42, 0.18]], 0.022, 6);
    b.tube([[s * 0.23, 0, -0.25], [s * 0.19, 0.42, -0.18], [s * 0.18, 0.72, -0.24], [s * 0.1, 0.9, -0.27], [0, 0.94, -0.28]], 0.022, 6);
    b.tube([[s * 0.19, 0.2, -0.2], [s * 0.19, 0.2, 0.19]], 0.014, 5);
  }
  for (const s of [-1, 0, 1]) b.tube([[s * 0.09, 0.44, -0.19], [s * 0.08, 0.86, -0.26]], 0.013, 5);
  b.use(WOOD_PALE, { vary: 0.05 });
  for (let k = 0; k < 4; k++) b.move(0, 0.42, -0.155 + k * 0.105, () => b.box(0.44, 0.03, 0.095, { bevel: 0.01 }));
  return b.build(0.4);
};

/** A round table for two, a jug of lemonade and two glasses. */
const cafeTable = (): MeshData => {
  const b = new Builder(1102);
  b.use('#3b4048', { vary: 0.02 }).lathe([[0.27, 0], [0.24, 0.03], [0.05, 0.06], [0.035, 0.12], [0.035, 0.6], [0.1, 0.66]], 14);
  b.use('#fff3dd', { vary: 0.01 }).move(0, 0.66, 0, () => b.lathe([[0.42, 0], [0.45, 0.015], [0.45, 0.035], [0, 0.04]], 22));
  b.use('#e4572e', still).move(0, 0.7, 0, () => b.lathe([[0.3, 0], [0.31, 0.004], [0, 0.006]], 18));
  b.use('#f6d24a', still).move(0.05, 0.705, -0.06, () => {
    b.lathe([[0.07, 0], [0.09, 0.05], [0.085, 0.14], [0.06, 0.2], [0.075, 0.24], [0, 0.2]], 12);
    b.use('#fff3dd', still).tube([[0.08, 0.2, 0], [0.14, 0.17, 0], [0.13, 0.09, 0], [0.09, 0.06, 0]], 0.011, 5);
  });
  for (const [x, z] of [[-0.18, 0.1], [0.2, 0.14]] as const) {
    b.use('#ffe79a', still).move(x, 0.705, z, () => b.lathe([[0.03, 0], [0.042, 0.1], [0, 0.085]], 9));
    b.use('#e4572e', still).tube([[x, 0.71, z], [x + 0.03, 0.88, z + 0.02]], 0.006, 4);
  }
  return b.build(0.4);
};

/** A deck chair: one long sling of striped cloth. One leans back at 0.36 high, feet towards +z. */
const deckchair = (): MeshData => {
  const b = new Builder(1103);
  b.use(WOOD, { vary: 0.04 });
  for (const s of [-1, 1]) {
    b.tube([[s * 0.36, 0.02, 0.62], [s * 0.36, 1.02, -0.62]], 0.026, 6);
    b.tube([[s * 0.32, 0.02, -0.56], [s * 0.32, 0.46, 0.5]], 0.026, 6);
    b.tube([[s * 0.36, 0.55, -0.02], [s * 0.36, 0.56, 0.36]], 0.022, 6);
  }
  b.tube([[-0.36, 1.02, -0.62], [0.36, 1.02, -0.62]], 0.024, 6);
  b.tube([[-0.36, 0.46, 0.5], [0.36, 0.46, 0.5]], 0.024, 6);
  b.tube([[-0.34, 0.04, -0.54], [0.34, 0.04, -0.54]], 0.02, 6);
  const at = (f: number): readonly [number, number] => {
    // The cloth hangs between the two bars, lowest where one sits.
    const z = -0.62 + f * 1.12;
    return [1.02 - 0.56 * f - 0.24 * Math.sin(f * Math.PI) ** 1.3, z];
  };
  const n = 12;
  const stripes = 7;
  for (let j = 0; j < stripes; j++) {
    const [x0, x1] = [-0.31 + (j / stripes) * 0.62, -0.31 + ((j + 1) / stripes) * 0.62];
    for (let k = 0; k < n; k++) {
      const [[y0, z0], [y1, z1]] = [at(k / n), at((k + 1) / n)];
      const f: Vec3[] = [[x0, y0, z0], [x0, y1, z1], [x1, y1, z1], [x1, y0, z0]];
      b.use(j % 2 ? '#fff6e6' : '#ffffff', { vary: 0, snow: 0.6, tint: j % 2 ? 0 : 1 }).face(f, 1);
      b.face([...f].reverse(), 0.72);
    }
  }
  return b.build(0.35);
};

// -------------------------------------------------------- to nibble

interface Cap {
  x: number;
  z: number;
  /** Height of the stem, then width of the cap. */
  h: number;
  r: number;
  lean: number;
}
const CLUMP: readonly Cap[] = [{ x: 0, z: 0, h: 0.26, r: 0.17, lean: 0.08 }, { x: 0.2, z: 0.1, h: 0.17, r: 0.115, lean: -0.16 }, { x: -0.15, z: 0.14, h: 0.12, r: 0.085, lean: 0.2 }];
const clump = (seed: number, one: (b: Builder, c: Cap) => void): MeshData => {
  const b = new Builder(seed);
  for (const c of CLUMP) b.move(c.x, -0.02, c.z, () => b.roll(c.lean, () => one(b, c)));
  return b.build(0.35);
};
const stem = (b: Builder, h: number, r: number, color: string): void => {
  b.use(color, { vary: 0.03, snow: 0 }).lathe([[r * 1.35, 0], [r, h * 0.3], [r * 0.85, h], [0, h]], 9);
};
/** Red with white spots: everybody has seen one, in one game or another. */
const amanita = (): MeshData => clump(1110, (b, { h, r }) => {
  stem(b, h, r * 0.27, '#fff6e6');
  b.use('#fff6e6', still).move(0, h * 0.62, 0, () => b.lathe([[r * 0.42, 0], [r * 0.25, 0.03]], 10));
  b.use('#de3427', { vary: 0.02, snow: 0.4 }).move(0, h - 0.01, 0, () => b.lathe([[r * 0.3, 0], [r, 0.02], [r * 0.93, r * 0.36], [r * 0.6, r * 0.66], [0, r * 0.78]], 16));
  b.use('#fffaf0', still);
  for (const [a, d] of [[0.3, 0.55], [1.7, 0.7], [2.9, 0.5], [4.2, 0.72], [5.3, 0.6], [0, 0.05]] as const) {
    const y = h + r * (0.79 - 0.42 * d ** 2.2);
    b.move(Math.sin(a) * d * r, y - 0.014, Math.cos(a) * d * r, () => b.ball(r * 0.15, r * 0.08, r * 0.15, { detail: 1 }));
  }
});
/** Blue and round as marbles: small enough to be somebody's house. */
const bluet = (): MeshData => clump(1111, (b, { h, r }) => {
  stem(b, h, r * 0.24, '#eaf4ff');
  b.use('#3f8fe0', { vary: 0.04, snow: 0.4 }).move(0, h - 0.02, 0, () => b.lathe([[r * 0.25, 0], [r * 0.72, 0.01], [r * 0.8, r * 0.42], [r * 0.58, r * 0.86], [0, r * 1.05]], 14));
  b.use('#bfe0ff', { ...still, glow: 5 }).move(-r * 0.26, h + r * 0.66, r * 0.4, () => b.ball(r * 0.14, r * 0.12, r * 0.1, { detail: 1 }));
});
/** A golden trumpet, light as anything. */
const chanterelle = (): MeshData => clump(1112, (b, { h, r }) => {
  const c = '#f5b62e';
  b.use(c, { vary: 0.03, snow: 0.3 }).lathe([[r * 0.3, 0], [r * 0.24, h * 0.4], [r * 0.5, h * 0.85], [r * 1.08, h * 1.16], [r * 1.02, h * 1.24], [r * 0.6, h * 1.06], [0, h * 0.86]], 13, { rough: 0.05 });
  b.use(mix(c, '#b8741c', 0.45), still);
  for (let k = 0; k < 9; k++) {
    const a = (k / 9) * TAU;
    const p = (s: number, y: number): Vec3 => [Math.sin(a) * s, y, Math.cos(a) * s];
    b.tube([p(r * 0.27, h * 0.36), p(r * 0.53, h * 0.84), p(r * 0.98, h * 1.12)], 0.006, 4);
  }
});
/** Purple, with rings that seem to turn when nobody looks. */
const swirl = (): MeshData => clump(1113, (b, { h, r }) => {
  stem(b, h, r * 0.25, '#d9c8ee');
  b.move(0, h - 0.01, 0, () => {
    const cone = (r0: number, y0: number, r1: number, y1: number, color: string): void => { b.use(color, { vary: 0, snow: 0.3, glow: 5 }).lathe([[r0, y0], [r1, y1]], 16); };
    b.use('#5a2f86', still).lathe([[r * 0.2, 0], [r, 0]], 16);
    const steps = 6;
    for (let k = 0; k < steps; k++) cone(r * (1 - k / steps), r * 1.25 * (k / steps), r * (1 - (k + 1) / steps), r * 1.25 * ((k + 1) / steps), k % 2 ? '#c99af0' : '#8a4fc0');
  });
});
/** A good fat cep, the kind one tells nobody about. */
const cep = (): MeshData => clump(1114, (b, { h, r }) => {
  b.use('#f0dfbd', { vary: 0.03, snow: 0 }).lathe([[r * 0.5, 0], [r * 0.62, h * 0.3], [r * 0.42, h * 0.9], [0, h]], 11);
  b.use('#efe3a8', still).move(0, h - 0.02, 0, () => b.lathe([[0, 0], [r * 0.95, 0.012]], 14));
  b.use('#8a5530', { vary: 0.04, snow: 0.4 }).move(0, h - 0.012, 0, () => b.lathe([[r * 0.95, 0], [r * 1.08, r * 0.16], [r * 0.9, r * 0.5], [r * 0.5, r * 0.74], [0, r * 0.8]], 16));
});

// --------------------------------------------------------- to build

/** One bucketful, turned out upside down, with its little battlements. */
const tower = (b: Builder, x: number, z: number, r: number, h: number, teeth = 6): void => {
  b.move(x, 0, z, () => {
    b.use(SAND, { vary: 0.03, snow: 0 }).lathe([[r * 1.2, 0], [r * 0.98, h * 0.9], [r * 1.1, h * 0.92], [r * 1.08, h], [0, h]], 12, { rough: 0.012 });
    for (let k = 0; k < teeth; k++) {
      const a = ((k + 0.5) / teeth) * TAU;
      b.move(Math.sin(a) * r * 0.86, h - 0.004, Math.cos(a) * r * 0.86, () => b.turn(a, () => b.box(r * 0.46, r * 0.36, r * 0.3, { bevel: 0.008 })));
    }
  });
};
const flag = (b: Builder, x: number, y: number, z: number, h = 0.26): void => {
  b.use(WOOD_PALE, still).tube([[x, y - 0.05, z], [x, y + h, z]], 0.007, 5);
  // No sway: whatever sways is thinned out next to the camera, and a castle is always built at one's feet.
  b.use('#ffffff', { ...still, tint: 1 });
  const f: Vec3[] = [[x, y + h, z], [x, y + h - 0.13, z], [x + 0.19, y + h - 0.065, z]];
  b.face(f, 1).face([...f].reverse(), 0.82);
};
/** From a heap to a stronghold: five times the same castle, a little further on. Its heap goes deep, for sloping beaches. */
const castle = (stage: number): MeshData => {
  const b = new Builder(1120);
  b.use(SAND, { vary: 0.03, snow: 0 }).lathe([[0.7 + 0.02 * stage, -0.42], [0.62 + 0.02 * stage, -0.03], [0.55, 0.035], [0.42, 0.07], [0, 0.085]], 20, { rough: 0.03 });
  const q = 0.29;
  b.move(0, 0.06, 0, () => {
    if (stage === 1) {
      tower(b, 0.02, 0, 0.125, 0.27);
      // The next one is still in the bucket.
      b.use('#4f86c6', still).move(0.4, 0, 0.2, () => b.roll(1.2, () => b.lathe([[0.07, 0], [0.1, 0.17], [0.085, 0.17], [0, 0.03]], 12)));
      return;
    }
    const corners = [[q, q], [-q, q], [-q, -q], [q, -q]] as const;
    corners.slice(0, stage === 2 ? 3 : 4).forEach(([x, z], k) => tower(b, x, z, 0.11, 0.27 + (k % 2) * 0.05));
    if (stage >= 3) {
      corners.forEach(([x, z], k) => {
        const [u, w] = corners[(k + 1) % 4];
        const [mx, mz, turn] = [(x + u) / 2, (z + w) / 2, Math.atan2(x - u, z - w)];
        b.use(SAND, { vary: 0.03, snow: 0 }).move(mx, 0, mz, () => b.turn(turn, () => {
          b.box(0.09, 0.17, q * 2 - 0.12, { bevel: 0.012 });
          for (const s of [-0.12, 0, 0.12]) b.move(0, 0.165, s, () => b.box(0.085, 0.045, 0.06, { bevel: 0.008 }));
        }));
      });
    }
    if (stage >= 4) {
      tower(b, 0, -0.03, 0.16, 0.5, 8);
      tower(b, 0, -0.03, 0.09, 0.72, 5);
      // A gate, and the drawbridge: an ice-lolly stick.
      b.use(SAND_DARK, still).move(0, 0.06, q + 0.047, () => b.lathe([[0.062, 0]], 3)).move(0, 0, q + 0.046, () => b.box(0.11, 0.1, 0.012, { bevel: 0 }));
      b.use(WOOD_PALE, { vary: 0.03 }).move(0, 0.004, q + 0.19, () => b.pitch(0.12, () => b.box(0.1, 0.014, 0.28, { bevel: 0.005 })));
      b.use(SAND_DARK, still);
      for (const [a, y] of [[0.5, 0.3], [-0.6, 0.36], [2.4, 0.33], [0, 0.6]] as const) b.move(Math.sin(a) * (y > 0.5 ? 0.09 : 0.155), y, -0.03 + Math.cos(a) * (y > 0.5 ? 0.09 : 0.155), () => b.turn(a, () => b.box(0.035, 0.06, 0.012, { bevel: 0 })));
    }
    if (stage >= 5) {
      flag(b, 0, 0.74, -0.03, 0.3);
      for (const [x, z, y] of [[q, q, 0.28], [-q, -q, 0.28]] as const) flag(b, x, y, z, 0.2);
      // Shells for windows, and pebbles all around.
      const shells = ['#ffd9cf', '#fff3dd', '#f3a9a0'];
      for (let k = 0; k < 16; k++) {
        const a = (k / 16) * TAU + 0.1;
        if (Math.abs(Math.sin(a)) < 0.25 && Math.cos(a) > 0) continue;
        b.use(shells[k % 3], still).move(Math.sin(a) * 0.53, -0.01, Math.cos(a) * 0.53, () => b.turn(a, () => b.pitch(-0.7, () => b.ball(0.045, 0.02, 0.05, { detail: 1 }))));
      }
      for (const s of [-1, 1]) b.use('#e98ab0', still).move(s * 0.13, 0.14, q + 0.05, () => b.ball(0.026, 0.026, 0.012, { detail: 1 }));
    }
  });
  return b.build(0.45);
};

/** Worn on the nose; the origin is the neck, as for the rest of the face. */
const sunglasses = (): MeshData => {
  const b = new Builder(1130);
  b.use('#22222c', { ...still, glow: 5 });
  for (const s of [-1, 1]) {
    b.move(s * 0.066, 0.212, 0.226, () => b.turn(s * 0.22, () => b.ball(0.06, 0.047, 0.016, { detail: 2, shape: (n) => (n[1] > 0.45 ? 0.45 / n[1] + 0.12 : 1) })));
    b.tube([[s * 0.12, 0.225, 0.212], [s * 0.212, 0.222, 0.13], [s * 0.226, 0.215, -0.01]], 0.0085, 5);
  }
  b.tube([[-0.02, 0.226, 0.236], [0, 0.231, 0.24], [0.02, 0.226, 0.236]], 0.0085, 5);
  b.use('#8fd3ff', { ...still, glow: 5 });
  for (const s of [-1, 1]) b.move(s * 0.066 - 0.02, 0.224, 0.243, () => b.roll(0.5, () => b.box(0.012, 0.03, 0.002, { bevel: 0, middle: true })));
  return b.build(0);
};

/** An earthworm, for the hook. */
const worm = (): MeshData => {
  const b = new Builder(1140);
  b.use('#e58f86', { vary: 0.03 }).tube([[-0.09, 0.02, 0.01], [-0.045, 0.045, -0.02], [0, 0.02, 0.02], [0.045, 0.045, 0], [0.09, 0.025, 0.02]], 0.014, 7);
  b.use('#c96a66', still).tube([[-0.02, 0.031, 0.002], [0.012, 0.026, 0.016]], 0.0165, 7);
  return b.build(0.3);
};

export const HOLIDAYS: Record<string, () => MeshData> = {
  chair, cafeTable, deckchair, sunglasses, worm,
  shroom0: amanita, shroom1: bluet, shroom2: chanterelle, shroom3: swirl, shroom4: cep,
  ...Object.fromEntries([1, 2, 3, 4, 5].map((n) => [`castle${n}`, () => castle(n)])),
};
