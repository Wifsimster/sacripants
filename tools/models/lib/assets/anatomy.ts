import { clamp, cross, dot, lerp, smoothstep, sub, unit, type Affine, type Vec3 } from '../engine/math.ts';
import { mix, type Builder, type MeshData } from '../engine/mesh.ts';

/**
 * What living things are made of: a trunk drawn from its outline, scales laid on it, fins held by their rays, eyes
 * that look somewhere, lips, limbs. Everything is painted point by point, so that a back melts into a belly.
 */

export const still = { vary: 0, snow: 0 } as const;
export const matte = { vary: 0.02, snow: 0 } as const;
/** Wet, or polished: the light runs along it. */
export const wet = { vary: 0, snow: 0, glow: 5 } as const;
export const INK = '#231726';
/** Shadows lean towards plum, lights towards cream: nothing here is ever grey. */
export const dim = (c: string, f: number): string => mix(c, '#3a1540', f);
export const lift = (c: string, f: number): string => mix(c, '#fffbe8', f);

export type Point = readonly [number, number];
/** A colour for each place of a surface. */
export type Paint = (t: number, a: number) => string;

/** Draws twice, the second time in a mirror. */
export const pair = (b: Builder, draw: (s: 1 | -1) => void): void => {
  draw(1);
  b.size(-1, 1, 1, () => draw(-1));
};

// ------------------------------------------------------------- lines

/** A smooth line through a table whose first column always grows (or always shrinks). It never goes past its points. */
export function curve(table: ReadonlyArray<readonly number[]>): (x: number) => number[] {
  const rows = table[0][0] <= table[table.length - 1][0] ? table : [...table].reverse();
  const n = rows.length;
  const width = rows[0].length - 1;
  const slope = Array.from({ length: n }, (_, k) =>
    Array.from({ length: width }, (_, c) => {
      const step = (j: number): number => (rows[j + 1][c + 1] - rows[j][c + 1]) / (rows[j + 1][0] - rows[j][0] || 1);
      if (k === 0) return step(0);
      if (k === n - 1) return step(n - 2);
      const [l, r] = [step(k - 1), step(k)];
      return l * r <= 0 ? 0 : (2 * l * r) / (l + r);
    }),
  );
  return (x) => {
    let k = 0;
    while (k < n - 2 && x > rows[k + 1][0]) k++;
    const h = rows[k + 1][0] - rows[k][0] || 1;
    const f = clamp((x - rows[k][0]) / h, 0, 1);
    const [g, i] = [f * f * (3 - 2 * f), f * (1 - f) * h];
    return Array.from({ length: width }, (_, c) => lerp(rows[k][c + 1], rows[k + 1][c + 1], g) + i * ((1 - f) * slope[k][c] - f * slope[k + 1][c]));
  };
}

/** `n` points evenly spread along a smooth line through these. */
export function through(points: readonly Vec3[], n: number): Vec3[] {
  const fine: Vec3[] = [];
  const last = points.length - 1;
  for (let k = 0; k < last; k++) {
    const [p, q, r, s] = [points[Math.max(0, k - 1)], points[k], points[k + 1], points[Math.min(last, k + 2)]];
    for (let j = 0; j < 12; j++) {
      const f = j / 12;
      fine.push([0, 1, 2].map((i) => 0.5 * (2 * q[i] + (r[i] - p[i]) * f + (2 * p[i] - 5 * q[i] + 4 * r[i] - s[i]) * f * f + (3 * q[i] - p[i] - 3 * r[i] + s[i]) * f ** 3)) as unknown as Vec3);
    }
  }
  fine.push(points[last]);
  const run = [0];
  for (let k = 1; k < fine.length; k++) run.push(run[k - 1] + Math.hypot(...sub(fine[k], fine[k - 1])));
  let k = 0;
  return Array.from({ length: n }, (_, j) => {
    const want = (j / (n - 1)) * run[run.length - 1];
    while (k < fine.length - 2 && run[k + 1] < want) k++;
    const f = (want - run[k]) / (run[k + 1] - run[k] || 1);
    return [0, 1, 2].map((i) => lerp(fine[k][i], fine[k + 1][i], clamp(f, 0, 1))) as unknown as Vec3;
  });
}
export const spread = (points: readonly Point[], n: number): Point[] => through(points.map((p): Vec3 => [p[0], p[1], 0]), n).map((p) => [p[0], p[1]] as const);

/** Whatever is drawn stands at `p`, its x axis along `x`, its y axis as close to `up` as can be. */
export function seat(b: Builder, p: Vec3, x: Vec3, up: Vec3, draw: () => void): void {
  const i = unit(x);
  const k = unit(cross(i, up));
  const j = cross(k, i);
  b.within([i[0], j[0], k[0], p[0], i[1], j[1], k[1], p[1], i[2], j[2], k[2], p[2]] as Affine, draw);
}

// ------------------------------------------------------------- trunk

export interface Outline {
  /** From the nose to the root of the tail: where along z, how high the back, how low the belly, how wide on each side. */
  line: ReadonlyArray<readonly [z: number, top: number, bottom: number, wide: number]>;
  /** The share of the length it takes the nose to round itself; 0 leaves it open. */
  snub?: number;
  /** 2 is an oval; more is boxier, less is keeled. */
  square?: number;
  /** Bumps and hollows. */
  relief?: (t: number, a: number) => number;
}
/** Anything that can be drawn upon: `t` runs along it for a length of `long`, `a` across. */
export interface Surface {
  long: number;
  at(t: number, a: number, lift?: number): Vec3;
  out(t: number, a: number): Vec3;
}
export function surface(long: number, bare: (t: number, a: number) => Vec3): Surface {
  const out = (t: number, a: number): Vec3 => unit(cross(sub(bare(t, a + 0.01), bare(t, a - 0.01)), sub(bare(t + 0.01, a), bare(t - 0.01, a))));
  return { long, out, at: (t, a, up = 0) => { const [p, n] = [bare(t, a), out(t, a)]; return [p[0] + n[0] * up, p[1] + n[1] * up, p[2] + n[2] * up]; } };
}
/** A body lying along z. `t` goes from the nose (0) to the tail (1), `a` turns from the back (0) to the belly (π) by the +x side. */
export interface Trunk extends Surface {
  snub: number;
  /** The `t` of a height along z. */
  t(z: number): number;
  z(t: number): number;
  /** Back, belly, half width there. */
  size(t: number): readonly [number, number, number];
  /** Where a line leaving from inside comes out: the point and which way it faces. */
  probe(from: Vec3, dir: Vec3): { p: Vec3; n: Vec3; t: number; a: number };
}

export function trunk(o: Outline): Trunk {
  const [z0, z1] = [o.line[0][0], o.line[o.line.length - 1][0]];
  const long = z0 - z1;
  const table = curve(o.line);
  const snub = o.snub ?? 0.12;
  const power = 2 / (o.square ?? 2);
  const z = (t: number): number => z0 - t * long;
  const size = (t: number): readonly [number, number, number] => {
    const [top, bottom, wide] = table(z(t));
    const k = snub && t < snub ? Math.sqrt(Math.max(0, 1 - (1 - t / snub) ** 2)) : 1;
    const mid = (top + bottom) / 2;
    return [mid + (top - mid) * k, mid + (bottom - mid) * k, wide * k];
  };
  const bare = (t: number, a: number): Vec3 => {
    const [top, bottom, wide] = size(t);
    const [s, c] = [Math.sin(a), Math.cos(a)];
    return [wide * Math.sign(s) * Math.abs(s) ** power, (top + bottom) / 2 + ((top - bottom) / 2) * Math.sign(c) * Math.abs(c) ** power, z(t)];
  };
  const out = (t: number, a: number): Vec3 => {
    const u = clamp(t, 0.004, 0.996);
    const [p, q] = [bare(u - 0.004, a), bare(u + 0.004, a)];
    const [r, s] = [bare(u, a - 0.02), bare(u, a + 0.02)];
    return unit(cross(sub(s, r), sub(q, p)));
  };
  const at = (t: number, a: number, up = 0): Vec3 => {
    const p = bare(t, a);
    const h = up + (o.relief ? o.relief(t, a) : 0);
    if (!h) return p;
    const n = out(t, a);
    return [p[0] + n[0] * h, p[1] + n[1] * h, p[2] + n[2] * h];
  };
  const place = (p: Vec3): { t: number; a: number; far: number } => {
    const t = (z0 - p[2]) / long;
    if (t < 0 || t > 1) return { t: clamp(t, 0, 1), a: 0, far: 2 };
    const [top, bottom, wide] = size(t);
    const [x, y] = [p[0] / (wide || 1e-6), (p[1] - (top + bottom) / 2) / ((top - bottom) / 2 || 1e-6)];
    return { t, a: Math.atan2(Math.sign(x) * Math.abs(x) ** (1 / power), Math.sign(y) * Math.abs(y) ** (1 / power)), far: Math.abs(x) ** (2 / power) + Math.abs(y) ** (2 / power) };
  };
  return {
    long, snub, at, out, z, size,
    t: (v) => (z0 - v) / long,
    probe(from, dir) {
      const d = unit(dir);
      let [near, far] = [0, long];
      for (let k = 0; k < 26; k++) {
        const m = (near + far) / 2;
        if (place([from[0] + d[0] * m, from[1] + d[1] * m, from[2] + d[2] * m]).far < 1) near = m;
        else far = m;
      }
      const p: Vec3 = [from[0] + d[0] * near, from[1] + d[1] * near, from[2] + d[2] * near];
      const { t, a } = place(p);
      return { p, n: out(t, a), t, a };
    },
  };
}

/** A body that winds along a path, from the head to the tail: `t` runs along it, `a` turns around it from the top, as on a trunk. `skin` wraps it. */
export function worm(path: readonly Vec3[], radii: readonly number[], o: { flat?: number } = {}): Surface & { skin(b: Builder, paint: Paint, rows: number, around: number): void } {
  const n = 80;
  const line = through(path, n + 1);
  const wide = curve(radii.map((r, k) => [k / (radii.length - 1), r]));
  let long = 0;
  for (let k = 1; k <= n; k++) long += Math.hypot(...sub(line[k], line[k - 1]));
  const frames = line.map((p, k) => {
    const dir = unit(sub(line[Math.min(n, k + 1)], line[Math.max(0, k - 1)]));
    const side = unit(cross(dir, [0, 1, 0]));
    return { p, side, high: cross(side, dir) };
  });
  const bare = (t: number, a: number): Vec3 => {
    const u = clamp(t, 0, 1) * n;
    const k = Math.min(n - 1, Math.floor(u));
    const [f, g, q, r] = [frames[k], frames[k + 1], u - k, wide(clamp(t, 0, 1))[0]];
    const [c, d] = [Math.sin(a) * r * (o.flat ?? 1), Math.cos(a) * r];
    return [0, 1, 2].map((i) => lerp(f.p[i] + f.side[i] * c + f.high[i] * d, g.p[i] + g.side[i] * c + g.high[i] * d, q)) as unknown as Vec3;
  };
  const out = (t: number, a: number): Vec3 => { const u = clamp(t, 0.006, 0.994); return unit(cross(sub(bare(u, a + 0.02), bare(u, a - 0.02)), sub(bare(u + 0.006, a), bare(u - 0.006, a)))); };
  return {
    long, out,
    at: (t, a, up = 0) => { const p = bare(t, a); if (!up) return p; const m = out(t, a); return [p[0] + m[0] * up, p[1] + m[1] * up, p[2] + m[2] * up]; },
    skin: (b, paint, rows, around) => {
      const ring = (r: number): Vec3[] => Array.from({ length: around + 1 }, (_, s) => bare(r / rows, (s / around) * Math.PI * 2));
      const shut = (k: number): Vec3[] => Array.from({ length: around + 1 }, () => line[k]);
      b.skin([shut(0), ...Array.from({ length: rows + 1 }, (_, r) => ring(r)), shut(n)], (r, s) => paint(clamp((r - 1) / rows, 0, 1), (s / around) * Math.PI * 2));
    },
  };
}

/** Dark on the back, light on the belly, with an uneven seam between them. `high` and `low` say where, from 1 to -1. */
export const coat = (back: string, side: string, belly: string, high = 0.42, low = -0.35, soft = 0.24): Paint => (t, a) => {
  const v = Math.cos(a) + 0.03 * Math.sin(t * 27) + 0.02 * Math.sin(t * 49 + 1);
  const flank = mix(side, back, smoothstep(high - soft, high + soft, v));
  return mix(flank, belly, smoothstep(low + soft, low - soft, v));
};

/** The skin of a trunk. Colours change sharply at each of the `cuts`; `slant` pushes the rows along, and the pattern with them. */
export function cover(b: Builder, k: Trunk, paint: Paint, o: { rows?: number; around?: number; cuts?: readonly number[]; slant?: (t: number, a: number) => number; open?: boolean } = {}): void {
  const { rows = 18, around = 22, cuts = [], slant, open = false } = o;
  // A round nose needs its rows close together.
  const nose = k.snub ? Array.from({ length: 6 }, (_, s) => k.snub * (1 - Math.cos((s / 6) * (Math.PI / 2)))) : [];
  const rest = Array.from({ length: rows + 1 }, (_, s) => k.snub + (s / rows) * (1 - k.snub)).filter((t) => cuts.every((c) => Math.abs(c - t) > 0.4 / rows));
  const marks: Array<readonly [number, number]> = [...nose, ...rest].map((t) => [t, t] as const);
  for (const c of cuts) marks.push([c, c - 1e-4], [c, c + 1e-4]);
  marks.sort((p, q) => p[0] - q[0] || p[1] - q[1]);
  const angle = (s: number): number => (s / around) * Math.PI * 2;
  const line = marks.map(([t]) => Array.from({ length: around + 1 }, (_, s) => k.at(clamp(t + (slant ? slant(t, angle(s)) : 0), 0, 1), angle(s))));
  const shut = (t: number): Vec3[] => { const [top, bottom] = k.size(t); return Array.from({ length: around + 1 }, () => [0, (top + bottom) / 2, k.z(t)]); };
  // The root of the tail is closed by a flat lid, the nose too when it was left square.
  const all = [...(open ? [] : [shut(0)]), ...line, shut(1)];
  const tone = [...(open ? [] : [0]), ...marks.map((m) => m[1]), 1];
  b.skin(all, (r, s) => paint(tone[r], angle(s)));
}
/** Goes back inside from an open nose, into the dark. */
export function gullet(b: Builder, k: Trunk, depth: number, lip: string, dark: string, around = 24): void {
  const [top, bottom, wide] = k.size(0);
  const mid = (top + bottom) / 2;
  const rows = ([[1, 0], [0.82, 0.12], [0.74, 0.5], [0.5, 1], [0, 1.05]] as const).map(([r, d]) => Array.from({ length: around + 1 }, (_, s): Vec3 => { const a = (s / around) * Math.PI * 2; return [Math.sin(a) * wide * r, mid + Math.cos(a) * ((top - bottom) / 2) * r, k.z(0) - depth * d]; }));
  b.skin([...rows].reverse(), (r) => (r > 3 ? lip : mix(dark, lip, r === 3 ? 0.35 : 0)));
}

/** Rows of scales, each one lying over the next, lighter at its edge. `rim` is how much they stand out. */
export function scales(b: Builder, k: Surface, paint: Paint, o: { from: number; to: number; size: number; high?: number; low?: number; lift?: number; rim?: number; wide?: number; /** Pointed instead of round. */ sharp?: boolean }): void {
  const { from, to, size, high = 0.22, low = 2.1, lift: up = size * 0.1, rim = 0.16, wide = 1, sharp = false } = o;
  const rows = Math.max(2, Math.round(((to - from) * k.long) / (size * 0.66)));
  for (let r = 0; r < rows; r++) {
    const t = from + ((r + 0.5) / rows) * (to - from);
    // How far apart two angles are, there.
    const reach = (a: number): number => Math.hypot(...sub(k.at(t, a + 0.02), k.at(t, a - 0.02))) / 0.04;
    for (const s of [1, -1]) {
      for (let a = high + (r % 2 ? 0 : (size * wide * 0.47) / reach(high)); a < low; a += (size * wide * 0.94) / reach(a)) {
        const w = (size * wide * 0.53) / reach(a);
        const l = size / k.long;
        const spot = (u: number, v: number, h: number): Vec3 => k.at(clamp(t + u * l, 0, 1), s * a + v * w, h);
        const base = paint(t, a);
        b.skin(
          sharp
            ? [[spot(-0.42, -0.7, 0), spot(-0.5, 0, up * 0.2), spot(-0.42, 0.7, 0)], [spot(0.1, -1, up * 0.68), spot(0.7, 0, up), spot(0.1, 1, up * 0.42)]]
            : [[spot(-0.42, -0.7, 0), spot(-0.5, -0.2, up * 0.2), spot(-0.5, 0.2, up * 0.2), spot(-0.42, 0.7, 0)], [spot(0.16, -1, up * 0.68), spot(0.56, -0.42, up), spot(0.56, 0.42, up), spot(0.16, 1, up * 0.42)]],
          (q, v) => (q === 0 ? dim(base, rim * 1.15) : lift(base, v === 0 || v === (sharp ? 2 : 3) ? rim * 0.35 : rim)),
        );
      }
    }
  }
}

/** A line drawn on a trunk, a little raised, thinner at both ends. `path` lists `t` and `a`. */
export function ribbon(b: Builder, k: Surface, path: readonly Point[], width: number, color: string | Paint, o: { lift?: number; n?: number; taper?: boolean; edge?: string } = {}): void {
  const { lift: up = 0.003, n = 14, taper = true, edge } = o;
  const tone = typeof color === 'string' ? () => color : color;
  const line = spread(path, n);
  const mid = line.map(([t, a]) => k.at(t, a));
  b.skin(
    line.map(([t, a], j) => {
      const nrm = k.out(t, a);
      const dir = unit(sub(mid[Math.min(n - 1, j + 1)], mid[Math.max(0, j - 1)]));
      const side = unit(cross(dir, nrm));
      const f = j / (n - 1);
      const w = (width / 2) * (taper ? Math.sqrt(clamp(Math.min(f, 1 - f) * 5, 0.02, 1)) : 1);
      const p = mid[j];
      return [-1, 0, 1].map((s): Vec3 => { const h = s ? up * 0.25 : up; return [p[0] + side[0] * w * s + nrm[0] * h, p[1] + side[1] * w * s + nrm[1] * h, p[2] + side[2] * w * s + nrm[2] * h]; });
    }),
    (j, s) => (s === 1 || !edge ? tone(line[j][0], line[j][1]) : edge),
  );
}
/** A patch painted on a trunk, `rt` long and `ra` high, with an uneven edge. */
export function blot(b: Builder, k: Surface, t: number, a: number, rt: number, ra: number, color: string, o: { n?: number; wobble?: number; rings?: number; lift?: number; edge?: string; lean?: number } = {}): void {
  const { n = 10, wobble = 0.14, rings = Math.max(rt, ra) > 0.035 ? 2 : 1, lift: up = 0.0022, edge = color, lean = 0 } = o;
  const reach = Math.max(0.01, Math.hypot(...sub(k.at(t, a + 0.02), k.at(t, a - 0.02))) / 0.04);
  const jag = Array.from({ length: n }, () => 1 + (b.random() - 0.5) * 2 * wobble);
  b.skin(
    Array.from({ length: rings + 1 }, (_, r) =>
      Array.from({ length: n + 1 }, (_, s) => {
        const f = (s / n) * Math.PI * 2;
        const q = (r / rings) * jag[s % n];
        const [u, v] = [Math.cos(f) * rt * q, Math.sin(f) * ra * q];
        const [x, y] = [u * Math.cos(lean) - v * Math.sin(lean), u * Math.sin(lean) + v * Math.cos(lean)];
        return k.at(clamp(t + x / k.long, 0.002, 0.998), a + y / reach, up * (r === rings ? 0.5 : 1));
      }),
    ),
    (r) => (r === rings ? edge : color),
  );
}
/** A belt around a trunk: a scarf, a rope, a headband. `tilt` leans its top backwards. */
export function belt(b: Builder, k: Surface, t: number, width: number, high: number, color: string | Paint, o: { around?: number; tilt?: number; round?: boolean; from?: number; to?: number; /** A stripe in the middle, and the share of the width it takes. */ stripe?: readonly [string, number] } = {}): void {
  const { around = 22, tilt = 0, round = false, from = 0, to = Math.PI * 2, stripe } = o;
  const tone = typeof color === 'string' ? () => color : color;
  const line: readonly Point[] = round ? [[-0.5, 0], [-0.42, 0.62], [0, 1], [0.42, 0.62], [0.5, 0]] : stripe ? [[-0.5, -0.1], [-0.5, 0.9], [-stripe[1] / 2, 1], [-stripe[1] / 2, 1], [stripe[1] / 2, 1], [stripe[1] / 2, 1], [0.5, 0.9], [0.5, -0.1]] : [[-0.5, -0.1], [-0.5, 0.9], [-0.36, 1], [0.36, 1], [0.5, 0.9], [0.5, -0.1]];
  const angle = (s: number): number => from + (s / around) * (to - from);
  b.skin(line.map(([u, h]) => Array.from({ length: around + 1 }, (_, s) => k.at(clamp(t + (u * width) / k.long + tilt * Math.cos(angle(s)), 0, 1), angle(s), h * high))), (r, s) => (stripe && (r === 3 || r === 4) ? stripe[0] : tone(line[r][0] + 0.5, angle(s))));
}
/** A plate that follows a trunk between two `t` and two `a`: armour, a collar, a label. `back` paints its inner side, for those one can look behind. */
export function plate(b: Builder, k: Surface, [t0, t1]: Point, [a0, a1]: Point, high: number, color: string | Paint, o: { n?: number; around?: number; back?: string; rim?: string } = {}): void {
  const { n = 4, around = 10, back, rim } = o;
  const tone = typeof color === 'string' ? () => color : color;
  const along = [t0, ...Array.from({ length: n + 1 }, (_, r) => lerp(t0, t1, r / n)), t1];
  const across = [a0, ...Array.from({ length: around + 1 }, (_, s) => lerp(a0, a1, s / around)), a1];
  const edge = (r: number, s: number): boolean => r === 0 || s === 0 || r === n + 2 || s === around + 2;
  const line = (h: number): Vec3[][] => along.map((t, r) => across.map((a, s) => k.at(t, a, edge(r, s) ? (back ? high - 0.004 : -0.002) : h)));
  b.skin(line(high), (r, s) => (rim && (r < 2 || s < 2 || r > n || s > around) ? rim : tone(along[r], across[s])));
  if (back) b.skin(line(high - 0.008).reverse(), () => back);
}
/** A ring standing across the x axis: a rim of glasses, a porthole, a handle. */
export const ring = (b: Builder, r: number, thick: number, around = 18): void => {
  b.roll(-Math.PI / 2, () => b.lathe([[r - thick, 0], [r - thick * 0.3, -thick], [r + thick * 0.7, -thick * 0.7], [r + thick, 0], [r + thick * 0.3, thick], [r - thick * 0.7, thick * 0.7], [r - thick, 0]], around));
};
/** A thorn, a wart, an icicle: a small cone standing on a trunk, leaning towards the tail by `lean`. */
export function thorn(b: Builder, k: Surface, t: number, a: number, r: number, h: number, color: string, o: { sides?: number; lean?: number; tip?: string } = {}): void {
  const { sides = 5, lean = 0, tip = lift(color, 0.5) } = o;
  const [p, n] = [k.at(t, a, -r * 0.3), k.out(t, a)];
  seat(b, p, n, [0, 0, -1], () => b.skin([1, 0].map((q) => Array.from({ length: sides + 1 }, (_, s): Vec3 => { const f = (s / sides) * Math.PI * 2; return [q ? 0 : h, Math.cos(f) * r * q + (q ? 0 : lean * h), Math.sin(f) * r * q]; })), (q) => (q ? tip : color)));
}
/** The cover of the gills: a raised crescent and the shadow behind it, on both sides. */
export function gills(b: Builder, k: Surface, t: number, skin: Paint, o: { from?: number; to?: number; bulge?: number; n?: number; gap?: number; wide?: number } = {}): void {
  const { from = 0.62, to = 2.35, bulge = 0.05, n = 1, gap = 0.03, wide = 0.013 } = o;
  for (const s of [1, -1]) for (let q = 0; q < n; q++) {
    const at = (f: number, d: number): Point => [t + d + q * gap + bulge * Math.sin(f * Math.PI), s * lerp(from, to, f) ];
    const row = [0, 0.25, 0.5, 0.75, 1];
    ribbon(b, k, row.map((f) => at(f, 0.007)), wide * 1.1, (u, a) => dim(skin(u, a), 0.5), { lift: 0.0045, n: 11 });
    ribbon(b, k, row.map((f) => at(f, -wide * 0.55)), wide * 1.5, (u, a) => lift(skin(u, a), 0.16), { lift: 0.0075, n: 11 });
  }
}

// -------------------------------------------------------------- fins

export interface Web {
  color: string;
  /** Its rays, and the band along its edge. */
  ray?: string;
  edge?: string;
  /** Colour next to the body, melting into the rest. */
  root?: string;
  thick?: number;
  /** How far the skin draws back between two rays, and how wide the edge is, as shares of a ray. */
  notch?: number;
  rim?: number;
  /** Sideways ripple of the edge. */
  wave?: number;
  /** Rays bend that far backwards, or whichever way this points. */
  bow?: Vec3;
}
/** A fin: rays from `roots` to `tips`, and a skin between them, thick at the root and thin at the edge. */
export function web(b: Builder, roots: readonly Vec3[], tips: readonly Vec3[], o: Web): void {
  const { color, ray = dim(color, 0.24), edge = lift(color, 0.32), root = dim(color, 0.12), thick = 0.016, notch = 0.05, rim = 0.12, wave = 0, bow = [0, 0, 0] } = o;
  const n = roots.length;
  // Across: a ray, then two points of skin, then the next ray.
  const across = Array.from({ length: (n - 1) * 3 + 1 }, (_, c) => (c % 3 === 0 ? c / 3 : Math.floor(c / 3) + (c % 3 === 1 ? 0.3 : 0.7)));
  const mid = (list: readonly Vec3[], u: number): Vec3 => { const k = Math.min(n - 2, Math.floor(u)); return [0, 1, 2].map((i) => lerp(list[k][i], list[k + 1][i], u - k)) as unknown as Vec3; };
  const down = [0, ...(wave || bow.some((v) => v) ? [0.4] : []), 1 - rim - 0.004, 1 - rim, 1];
  const faces = across.map((u) => {
    const [p, q] = [Math.max(0, u - 0.5), Math.min(n - 1, u + 0.5)];
    const chord = sub(mid(tips, q), mid(tips, p));
    const foot = sub(mid(roots, q), mid(roots, p));
    return unit(cross([chord[0] + foot[0], chord[1] + foot[1], chord[2] + foot[2]], sub(mid(tips, u), mid(roots, u))));
  });
  const rows = down.map((v) => {
    const side = (s: number, c: number): Vec3 => {
      const u = across[c];
      const bone = c % 3 === 0;
      const v2 = v * (bone ? 1 : 1 - notch);
      const [p, q, f] = [mid(roots, u), mid(tips, u), faces[c]];
      const h = s * (v === 1 ? 0 : (thick / 2) * (1 - v * 0.8) * (bone ? 1 : 0.42)) + wave * Math.sin((u / (n - 1)) * 7 + 0.6) * v * v;
      return [0, 1, 2].map((i) => lerp(p[i], q[i], v2) + bow[i] * 4 * v2 * (1 - v2) + f[i] * h) as unknown as Vec3;
    };
    const front = across.map((_, c) => side(1, c));
    const behind = across.map((_, c) => side(-1, c)).reverse();
    return [...front, ...behind, front[0]];
  });
  const wide = across.length;
  // Closed at the root as well: it is not always buried.
  const foot = across.map((u) => mid(roots, u));
  rows.unshift([...foot, ...[...foot].reverse(), foot[0]]);
  b.skin(rows, (q, k) => {
    const v = q ? down[q - 1] : 0;
    if (v >= 1 - rim) return edge;
    const c = k < wide ? k : k === wide * 2 ? 0 : wide * 2 - 1 - k;
    return mix(c % 3 === 0 ? ray : color, root, v === 0 ? 1 : v === 0.4 ? 0.35 : 0);
  });
}
/** A fin in the plane of the body. Points are given as z and y; `x` sets it aside. */
export const fin = (b: Builder, from: readonly Point[], to: readonly Point[], n: number, o: Web, x = 0): void =>
  web(b, spread(from, n).map(([z, y]): Vec3 => [x, y, z]), spread(to, n).map(([z, y]): Vec3 => [x, y, z]), o);

export interface Arm {
  /** Half the length of its root, then its tips from the leading edge to the trailing one: how far out, how far ahead. */
  root: number;
  to: readonly Point[];
  n?: number;
  /** Folded back against the body, hanging down, turned around its own length. */
  sweep?: number;
  droop?: number;
  twist?: number;
}
/** Two fins, one on each side, at the place `t`, `a` of a trunk. */
export function arms(b: Builder, k: Trunk, t: number, a: number, arm: Arm, o: Web, each?: (s: 1 | -1) => Partial<Arm>): void {
  pair(b, (s) => {
    const own = { ...arm, ...each?.(s) };
    const n = own.n ?? 6;
    const out = k.out(t, a);
    seat(b, k.at(t, a, -0.006), out, [0, 1, 0], () =>
      b.turn(own.sweep ?? 1, () => b.roll(-(own.droop ?? 0.2), () => b.pitch(own.twist ?? -1.2, () =>
        web(b, spread([[0, own.root], [0, -own.root]], n).map(([x, z]): Vec3 => [x, 0, z]), spread(own.to, n).map(([x, z]): Vec3 => [x, 0, z]), o)))));
  });
}

// -------------------------------------------------------------- eyes

export interface Gaze {
  iris?: string;
  white?: string;
  /** Radius of the pupil and of the iris, as angles. */
  pupil?: number;
  size?: number;
  /** Eyelid: its colour, how open it is (0 shut, 1 wide), and how it slants: angry above 0, worried below. */
  lid?: string;
  open?: number;
  mood?: number;
  /** The lower lid climbs that far, from 0 to 1. */
  under?: number;
  /** Where it looks: ahead, then up. */
  look?: Point;
  /** How deep it is, compared with its radius. */
  flat?: number;
  /** A vertical slit instead of a disc. */
  slit?: number;
  /** That many eyelashes, at the back of the lid. */
  lash?: number;
  /** Colour of the back of the ball, for an eye that sticks out. */
  back?: string;
}
/** One eye of radius `r` looking towards +x, ahead being +z. */
export function eye(b: Builder, r: number, o: Gaze = {}): void {
  const { iris = '#6b3f22', white = '#ffffff', pupil = 0.4, size = 0.78, lid, open = 0.8, mood = 0, under = 0, look = [0.25, 0.02], flat = 0.82, slit = 1, lash = 0, back } = o;
  const around = 14;
  const pole = unit([1, look[1], look[0]]);
  const right = unit(cross([0, 1, 0], pole));
  const top = cross(pole, right);
  const place = (th: number, f: number, k = 1): Vec3 => {
    const [c, x, y] = [Math.cos(th), Math.sin(th) * Math.cos(f), Math.sin(th) * Math.sin(f)];
    return [0, 1, 2].map((i) => (pole[i] * c + right[i] * x + top[i] * y) * r * k * (i ? 1 : flat)) as unknown as Vec3;
  };
  const spin = (s: number): number => (-s / around) * Math.PI * 2;
  const rows = [0, pupil, pupil + 0.03, size * 0.84, size, size + 0.03, 1.25, 1.75, ...(back ? [1.8, 2.3, 2.8, 3.14] : [])];
  const dark = mix(iris, INK, 0.62);
  b.use(white, still).skin(
    rows.map((th, q) => Array.from({ length: around + 1 }, (_, s) => { const f = spin(s); return place(q === 1 || q === 2 ? th * (slit === 1 ? 1 : 1 / Math.hypot(Math.cos(f) / slit, Math.sin(f))) : th, f); })),
    (q, s) => {
      const low = 0.5 - 0.5 * Math.sin(spin(s));
      if (q < 2) return INK;
      if (q < 4) return mix(mix(iris, INK, 0.18), lift(iris, 0.42), low);
      if (q === 4) return dark;
      return back && q > 7 ? back : q === 7 ? dim(white, 0.12) : white;
    },
  );
  // Two sparks: a large one above, a small one below.
  const spark = (th: number, f: number, k: number): void => {
    const c = place(th, f, 1.012);
    const u = unit(c);
    const v = unit(cross([0, 1, 0], u));
    const w = cross(u, v);
    const ring = (q: number): Vec3[] => Array.from({ length: 10 }, (_, s) => { const g = (-s / 9) * Math.PI * 2; return [0, 1, 2].map((i) => c[i] + (v[i] * Math.cos(g) + w[i] * Math.sin(g)) * r * k * q) as unknown as Vec3; });
    b.skin([ring(0), ring(1)], () => '#ffffff');
  };
  spark(pupil * 1.05, 0.75, 0.17);
  spark(pupil * 0.95, 3.9, 0.075);
  if (!lid) return;
  const cap = (cut: number, tilt: number, sense: 1 | -1, k: number): void => {
    b.pitch(tilt, () => b.size(1, sense, 1, () => {
      const line: ReadonlyArray<readonly [number, number]> = [[0, k], [cut * 0.35, k], [cut * 0.7, k], [cut * 0.94, k], [cut, k * 1.015], [cut, 0.97]];
      b.use(lid, still).skin(
        line.map(([th, q]) => Array.from({ length: 13 }, (_, s): Vec3 => { const f = (s / 12) * Math.PI * 2; return [Math.sin(th) * Math.sin(f) * r * q * (flat + 0.03), Math.cos(th) * r * q, Math.sin(th) * Math.cos(f) * r * q]; })).reverse(),
        (q) => (q === 0 ? dim(lid, 0.55) : q === 1 ? dim(lid, 0.3) : q === 2 ? lift(lid, 0.1) : lid),
      );
    }));
  };
  const cut = lerp(1.95, 0.72, open);
  cap(cut, mood, 1, 1.09);
  if (lash) b.pitch(mood, () => {
    for (let q = 0; q < lash; q++) {
      const g = Math.PI * (0.56 + 0.13 * q);
      const from: Vec3 = [Math.sin(cut) * Math.sin(g) * flat * r * 1.06, Math.cos(cut) * r * 1.06, Math.sin(cut) * Math.cos(g) * r * 1.06];
      const way = unit([from[0], from[1] * 0.4 + r * 0.45, from[2] * 1.2]);
      limb(b, [from, [from[0] + way[0] * r * 0.3, from[1] + way[1] * r * 0.24, from[2] + way[2] * r * 0.3], [from[0] + way[0] * r * 0.55, from[1] + way[1] * r * 0.66, from[2] + way[2] * r * 0.55]], [r * 0.085, r * 0.06, r * 0.008], INK, { around: 4, n: 3 });
    }
  });
  if (under > 0) cap(lerp(0.6, 1.5, under), mood * 0.3, -1, 1.075);
}
/** Two eyes on a trunk. `turn` brings them forward, `sink` buries them. */
export function eyes(b: Builder, k: Trunk, t: number, a: number, r: number, o: Gaze = {}, more: { sink?: number; turn?: number; each?: (s: 1 | -1) => Partial<Gaze> & { r?: number } } = {}): void {
  pair(b, (s) => {
    const own = more.each?.(s);
    const n = k.out(t, a);
    const f = more.turn ?? 0.25;
    seat(b, k.at(t, a, -r * (more.sink ?? 0.35)), [n[0], n[1] * 0.55, n[2] * 0.5 + f], [0, 1, 0], () => eye(b, own?.r ?? r, { ...o, ...own }));
  });
}

// ------------------------------------------------------------- limbs

/** A branch of flesh: tentacle, arm, barbel, horn. Smooth along its path, round at both ends. */
export function limb(b: Builder, path: readonly Vec3[], radii: readonly number[], paint: string | ((f: number, a: number) => string), o: { around?: number; n?: number; flat?: number; up?: Vec3; swell?: (f: number, a: number) => number; /** Rings of colour, sharp, instead of `paint`. */ bands?: readonly string[] } = {}): void {
  const { around = 8, flat = 1, up = [0, 1, 0.01], swell, bands } = o;
  const each = bands ? Math.max(1, Math.round((o.n ?? path.length * 3) / bands.length)) : 0;
  const n = bands ? bands.length * each + 1 : (o.n ?? Math.max(5, path.length * 3));
  const line = through(path, n);
  const wide = curve(radii.map((r, k) => [k / (radii.length - 1), r]));
  const tone = typeof paint === 'string' ? () => paint : paint;
  let side: Vec3 = [1, 0, 0];
  const rings = line.map((p, k) => {
    const dir = unit(sub(line[Math.min(n - 1, k + 1)], line[Math.max(0, k - 1)]));
    if (k === 0) side = unit(cross(Math.abs(dot(up, dir)) > 0.97 ? [1, 0, 0] : up, dir));
    const lean = dot(side, dir);
    side = unit([side[0] - dir[0] * lean, side[1] - dir[1] * lean, side[2] - dir[2] * lean]);
    const high = cross(dir, side);
    const f = k / (n - 1);
    return Array.from({ length: around + 1 }, (_, s): Vec3 => {
      const a = (s / around) * Math.PI * 2;
      const r = wide(f)[0] * (swell ? 1 + swell(f, a) : 1);
      return [0, 1, 2].map((i) => p[i] + (side[i] * Math.cos(a) + high[i] * Math.sin(a) * flat) * r) as unknown as Vec3;
    });
  });
  const tip = (p: Vec3, q: Vec3, r: number): Vec3[] => { const d = unit(sub(p, q)); return Array.from({ length: around + 1 }, () => [p[0] + d[0] * r * 0.6, p[1] + d[1] * r * 0.6, p[2] + d[2] * r * 0.6]); };
  const [head, foot] = [tip(line[0], line[1], radii[0]), tip(line[n - 1], line[n - 2], radii[radii.length - 1])];
  if (bands) {
    const twice = rings.flatMap((r, k) => (k > 0 && k < n - 1 && k % each === 0 ? [[r, k / each - 1], [r, k / each]] : [[r, Math.min(bands.length - 1, Math.floor(k / each))]]) as Array<[Vec3[], number]>);
    b.skin([head, ...twice.map((r) => r[0]), foot], (r) => bands[r === 0 ? 0 : r > twice.length ? bands.length - 1 : twice[r - 1][1]]);
    return;
  }
  b.skin([head, ...rings, foot], (r, s) => tone(clamp((r - 1) / (n - 1), 0, 1), (s / around) * Math.PI * 2));
}
/** A ball with bumps, painted at will: `v` is the direction from its middle. Its true relief is lit. */
export function lump(b: Builder, r: readonly [number, number, number], paint: string | ((v: Vec3) => string), o: { rows?: number; around?: number; dent?: (v: Vec3) => number } = {}): void {
  const { rows = 9, around = 14, dent } = o;
  const ways = Array.from({ length: rows + 1 }, (_, q) => Array.from({ length: around + 1 }, (_, s): Vec3 => { const [e, a] = [Math.PI * (1 - q / rows), (s / around) * Math.PI * 2]; return [Math.sin(e) * Math.sin(a), Math.cos(e), Math.sin(e) * Math.cos(a)]; }));
  b.skin(
    ways.map((row) => row.map((v): Vec3 => { const k = dent ? dent(v) : 1; return [v[0] * r[0] * k, v[1] * r[1] * k, v[2] * r[2] * k]; })),
    (q, s) => (typeof paint === 'string' ? paint : paint(ways[q][s])),
  );
}
/** Teeth along a line drawn on a trunk, pointing across it, whichever way is closest to `to`. */
export function grin(b: Builder, k: Surface, path: readonly Point[], n: number, size: number, to: Vec3, o: { color?: string; lift?: number; jut?: number } = {}): void {
  const { color = '#fffaf0', lift: up = 0.004, jut = 0.35 } = o;
  const line = spread(path, n + 1);
  for (let j = 0; j < n; j++) {
    const [p, q] = [line[j], line[j + 1]];
    const m: Point = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
    const [u, v, nrm] = [k.at(...p, up), k.at(...q, up), k.out(...m)];
    const along = unit(sub(v, u));
    const down = cross(along, nrm);
    const c = k.at(...m, up);
    const h = size * (1 - 0.35 * Math.abs((j + 0.5) / n - 0.5) * 2) * (dot(down, to) > 0 ? 1 : -1);
    const tip = [0, 1, 2].map((i) => c[i] + down[i] * h + nrm[i] * size * jut) as unknown as Vec3;
    const mid = [0, 1, 2].map((i) => c[i] + nrm[i] * size * (jut + 0.25)) as unknown as Vec3;
    const [e, f] = [0.08, 0.92].map((w) => [0, 1, 2].map((i) => lerp(u[i], v[i], w)) as unknown as Vec3);
    b.use(color, still);
    for (const tri of [[e, mid, tip], [mid, f, tip]]) b.face(dot(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])), nrm) > 0 ? tri : [...tri].reverse());
  }
}
/** A tooth, a claw, a thorn: a small bent cone. */
export const fang = (b: Builder, at: Vec3, to: Vec3, r: number, color = '#fff8e6', bend: Vec3 = [0, 0, 0], around = 5): void =>
  limb(b, [at, [(at[0] + to[0]) / 2 + bend[0], (at[1] + to[1]) / 2 + bend[1], (at[2] + to[2]) / 2 + bend[2]], to], [r, r * 0.72, r * 0.06], (f) => mix(dim(color, 0.14), color, Math.min(1, f * 2)), { around, n: around < 5 ? 3 : 4 });

export interface Lips {
  /** Height of the mouth, how far it turns around the head on each side, how much its corners rise. */
  y: number;
  wide: number;
  smile?: number;
  /** Where the mouth is hinged: the farther back, the flatter it lies. */
  from: number;
  r: number;
  color: string;
  under?: string;
  /** A closed line only, without lips. */
  thin?: boolean;
  lean?: number;
}
/** Two lips around a head, and the line between them. */
export function lips(b: Builder, k: Trunk, o: Lips): void {
  const { y, wide, smile = 0, from, r, color, under = color, thin = false, lean = 0 } = o;
  const line = (up: number, out: number): Vec3[] =>
    Array.from({ length: 11 }, (_, j) => {
      const s = (j / 10) * 2 - 1;
      const { p, n } = k.probe([0, y + smile * s * s + up * (1 - s ** 4), from], [Math.sin(s * wide), lean * s, Math.cos(s * wide)]);
      return [p[0] + n[0] * out, p[1] + n[1] * out, p[2] + n[2] * out];
    });
  const taper = (big: number): number[] => Array.from({ length: 9 }, (_, j) => big * (0.4 + 0.6 * Math.sqrt(1 - ((j / 8) * 2 - 1) ** 2)));
  b.use(INK, still);
  limb(b, line(0, thin ? r * 0.1 : 0), taper(thin ? r : r * 0.55), '#4a1a2e', { around: 4, n: 11 });
  if (thin) return;
  b.use(color, wet);
  limb(b, line(r * 0.85, r * 0.12), taper(r), (f, a) => mix(color, lift(color, 0.3), clamp(Math.sin(a), 0, 1)), { around: 6, n: 12 });
  limb(b, line(-r * 0.85, r * 0.05), taper(r * 0.95), (f, a) => mix(under, lift(under, 0.3), clamp(Math.sin(a), 0, 1)), { around: 6, n: 12 });
}

// ----------------------------------------------------------- lettering

/** Each sign on a box one high and 0.6 wide, stroke by stroke. */
const SIGNS: Record<string, ReadonlyArray<readonly Point[]>> = {
  '0': [[[0.3, 1], [0.05, 0.75], [0.05, 0.25], [0.3, 0], [0.55, 0.25], [0.55, 0.75], [0.3, 1]]],
  '1': [[[0.1, 0.72], [0.34, 1], [0.34, 0]]],
  '2': [[[0.06, 0.76], [0.26, 1], [0.5, 0.88], [0.5, 0.62], [0.05, 0], [0.58, 0.02]]],
  '3': [[[0.06, 0.92], [0.36, 1], [0.54, 0.78], [0.26, 0.54], [0.55, 0.3], [0.36, 0], [0.04, 0.08]]],
  '4': [[[0.42, 0], [0.42, 1], [0.03, 0.32], [0.58, 0.32]]],
  '5': [[[0.54, 1], [0.12, 1], [0.08, 0.56], [0.4, 0.6], [0.55, 0.32], [0.36, 0], [0.04, 0.08]]],
  '6': [[[0.5, 0.96], [0.14, 0.62], [0.05, 0.26], [0.3, 0], [0.55, 0.24], [0.36, 0.5], [0.08, 0.34]]],
  '7': [[[0.04, 1], [0.56, 1], [0.24, 0]]],
  '8': [[[0.3, 0.54], [0.08, 0.76], [0.3, 1], [0.52, 0.76], [0.3, 0.54], [0.05, 0.26], [0.3, 0], [0.55, 0.26], [0.3, 0.54]]],
  '9': [[[0.52, 0.64], [0.24, 0.48], [0.06, 0.74], [0.3, 1], [0.54, 0.78], [0.42, 0]]],
  A: [[[0.02, 0], [0.3, 1], [0.58, 0]], [[0.14, 0.36], [0.46, 0.36]]],
  M: [[[0.03, 0], [0.08, 1], [0.3, 0.42], [0.52, 1], [0.57, 0]]],
  R: [[[0.07, 0], [0.07, 1], [0.44, 0.96], [0.5, 0.68], [0.09, 0.5], [0.56, 0]]],
  S: [[[0.54, 0.86], [0.3, 1], [0.08, 0.78], [0.52, 0.3], [0.3, 0], [0.05, 0.14]]],
  // The currency of the island: a button.
  o: [[[0.3, 0.78], [0.06, 0.6], [0.06, 0.28], [0.3, 0.1], [0.54, 0.28], [0.54, 0.6], [0.3, 0.78]], [[0.2, 0.44], [0.28, 0.44]], [[0.36, 0.44], [0.44, 0.44]]],
};
/** Writes on the plane facing +z, centred, `h` high: chalk, ink, a felt pen. `more` adds signs to those above. */
export function write(b: Builder, text: string, h: number, thick: number, color: string, more: typeof SIGNS = {}): void {
  const wide = (c: string): number => (c === ' ' ? 0.35 : 0.8);
  const total = [...text].reduce((s, c) => s + wide(c), 0) - 0.2;
  let x = (-total / 2) * h;
  b.use(color, still);
  for (const c of text) {
    for (const path of SIGNS[c] ?? more[c] ?? []) for (let k = 1; k < path.length; k++) {
      const [p, q] = [path[k - 1], path[k]].map(([u, v]) => [x + u * h, (v - 0.5) * h] as const);
      const l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1;
      const [ux, uy] = [((q[0] - p[0]) / l) * thick * 0.5, ((q[1] - p[1]) / l) * thick * 0.5];
      b.face([[p[0] - ux + uy, p[1] - uy - ux, 0], [q[0] + ux + uy, q[1] + uy - ux, 0], [q[0] + ux - uy, q[1] + uy + ux, 0], [p[0] - ux - uy, p[1] - uy + ux, 0]]);
    }
    x += wide(c) * h;
  }
}

/** Swings the back half of a model aside, as a swimming fish does. */
export function curl(m: MeshData, much: number, from = 0.08): MeshData {
  for (let k = 0; k < m.pos.length / 3; k++) {
    const d = from - m.pos[k * 3 + 2];
    if (d <= 0) continue;
    m.pos[k * 3] += much * d * d;
    // The surface turns with the slope of the bend.
    const [nx, ny, nz] = unit([m.nrm[k * 4], m.nrm[k * 4 + 1], m.nrm[k * 4 + 2] + 2 * much * d * m.nrm[k * 4]]);
    m.nrm.set([Math.round(nx * 127), Math.round(ny * 127), Math.round(nz * 127)], k * 4);
  }
  return m;
}
