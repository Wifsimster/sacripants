import { writeFileSync } from 'node:fs';
import { crc32, deflateSync } from 'node:zlib';
import { BEASTS } from './beasts.ts';
import { CASINO, robotFace } from './casino.ts';
import { DECOR } from './decor.ts';
import { EXTRA } from './extra.ts';
import { FISH } from './fish.ts';
import { HOLIDAYS } from './holidays.ts';
import { MODELS } from './lib/assets/index.ts';
import type { MeshData } from './lib/engine/mesh.ts';
import { LOTS } from './lots.ts';
import { SECRETS } from './secrets.ts';

/**
 * Draws the portraits of the interface: `node tools/models/planche.ts`. One sheet for the catches of the notebook, one
 * for what goes in the bag, on the reels and in the casino's window, whose names go to `objets.txt` in the same order.
 * A dozen lines of rasteriser do: no graphics card, the same picture everywhere.
 */

const [W, H, COLS, FINE] = [200, 150, 8, 4] as const;
const PLUM = [0x46, 0x10, 0x4a] as const;
const TINTS = [[1, 1, 1], [0.89, 0.34, 0.18], [0.95, 0.76, 0.61]] as const;

function portrait(m: MeshData, yaw: number, pitch = 0.24): Uint8Array {
  const [w, h] = [W * FINE, H * FINE];
  const [cy, sy, cp, sp] = [Math.cos(yaw), Math.sin(yaw), Math.cos(pitch), Math.sin(pitch)];
  const turn = (x: number, y: number, z: number): readonly [number, number, number] => {
    const [a, c] = [x * cy + z * sy, -x * sy + z * cy];
    return [a, y * cp - c * sp, y * sp + c * cp];
  };
  const n = m.pos.length / 3;
  const at = Array.from({ length: n }, (_, k) => turn(m.pos[k * 3], m.pos[k * 3 + 1], m.pos[k * 3 + 2]));
  const [xs, ys] = [at.map((p) => p[0]), at.map((p) => p[1])];
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const zoom = Math.min((w * 0.88) / (x1 - x0), (h * 0.86) / (y1 - y0));
  const px = at.map((p) => [w / 2 + (p[0] - (x0 + x1) / 2) * zoom, h / 2 - (p[1] - (y0 + y1) / 2) * zoom, p[2]] as const);
  const depth = new Float32Array(w * h).fill(-Infinity);
  const out = new Float32Array(w * h * 4);
  const light = [-0.42, 0.72, 0.55];
  for (let t = 0; t < m.idx.length; t += 3) {
    const [a, b, c] = [m.idx[t], m.idx[t + 1], m.idx[t + 2]];
    const [A, B, C] = [px[a], px[b], px[c]];
    const area = (B[0] - A[0]) * (C[1] - A[1]) - (B[1] - A[1]) * (C[0] - A[0]);
    if (Math.abs(area) < 1e-9) continue;
    for (let y = Math.max(0, Math.floor(Math.min(A[1], B[1], C[1]))); y <= Math.min(h - 1, Math.ceil(Math.max(A[1], B[1], C[1]))); y++) {
      for (let x = Math.max(0, Math.floor(Math.min(A[0], B[0], C[0]))); x <= Math.min(w - 1, Math.ceil(Math.max(A[0], B[0], C[0]))); x++) {
        const u = ((B[0] - x) * (C[1] - y) - (B[1] - y) * (C[0] - x)) / area;
        const v = ((C[0] - x) * (A[1] - y) - (C[1] - y) * (A[0] - x)) / area;
        const s = 1 - u - v;
        if (u < -1e-4 || v < -1e-4 || s < -1e-4) continue;
        const z = A[2] * u + B[2] * v + C[2] * s;
        const k = y * w + x;
        if (z <= depth[k]) continue;
        depth[k] = z;
        const mix = (from: ArrayLike<number>, i: number): number => from[a * 4 + i] * u + from[b * 4 + i] * v + from[c * 4 + i] * s;
        const nrm = turn(mix(m.nrm, 0), mix(m.nrm, 1), mix(m.nrm, 2));
        const long = Math.hypot(...nrm) || 1;
        const side = nrm[2] < 0 ? -1 : 1;
        const facing = (side * (nrm[0] * light[0] + nrm[1] * light[1] + nrm[2] * light[2])) / long;
        // 1: a window, 2 and 3: a lamp, 5: something wet, that shines where it faces the light.
        const kind = Math.round(m.mat[a * 4 + 2] / 51);
        const glow = kind === 1 ? 0.3 : kind === 2 || kind === 3 ? 1 : 0;
        const shine = kind === 5 ? 46 * Math.max(0, facing) ** 14 : 0;
        // Two tones with a soft step, like the game.
        const lit = 0.74 + 0.3 * Math.max(0, Math.min(1, (facing + 0.12) / 0.3)) + 0.12 * Math.max(0, facing - 0.55);
        const open = 0.72 + 0.28 * (mix(m.col, 3) / 255);
        // What takes the colour of its owner is shown in red, and skin as skin.
        const tint = TINTS[Math.min(2, Math.ceil(m.mat[a * 4 + 3] / 128))];
        for (let i = 0; i < 3; i++) out[k * 4 + i] = Math.min(255, mix(m.col, i) * tint[i] * (lit * open * (1 - glow) + 1.06 * glow) + shine);
        out[k * 4 + 3] = 1;
      }
    }
  }
  // A plum line around it all.
  const r = 9;
  const edge = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (!out[(y * w + x) * 4 + 3]) continue;
    if (x && x < w - 1 && y && y < h - 1 && out[(y * w + x - 1) * 4 + 3] && out[(y * w + x + 1) * 4 + 3] && out[((y - 1) * w + x) * 4 + 3] && out[((y + 1) * w + x) * 4 + 3]) continue;
    for (let j = -r; j <= r; j++) for (let i = -r; i <= r; i++) if (i * i + j * j <= r * r && x + i >= 0 && x + i < w && y + j >= 0 && y + j < h) edge[(y + j) * w + x + i] = 1;
  }
  const small = new Uint8Array(W * H * 4);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const sum = [0, 0, 0, 0];
    for (let j = 0; j < FINE; j++) for (let i = 0; i < FINE; i++) {
      const k = (y * FINE + j) * w + x * FINE + i;
      const on = out[k * 4 + 3];
      if (!on && !edge[k]) continue;
      for (let c = 0; c < 3; c++) sum[c] += on ? out[k * 4 + c] : PLUM[c];
      sum[3]++;
    }
    for (let c = 0; c < 3; c++) small[(y * W + x) * 4 + c] = sum[3] ? sum[c] / sum[3] : PLUM[c];
    small[(y * W + x) * 4 + 3] = (sum[3] / (FINE * FINE)) * 255;
  }
  return small;
}

function png(w: number, h: number, rgba: Uint8Array): Buffer {
  const chunk = (name: string, data: Buffer): Buffer => {
    const body = Buffer.concat([Buffer.from(name), data]);
    const [len, crc] = [Buffer.alloc(4), Buffer.alloc(4)];
    len.writeUInt32BE(data.length);
    crc.writeUInt32BE(crc32(body));
    return Buffer.concat([len, body, crc]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 6, 0, 0, 0], 8);
  const rows = Buffer.concat(Array.from({ length: h }, (_, y) => Buffer.concat([Buffer.from([0]), rgba.subarray(y * w * 4, (y + 1) * w * 4)])));
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', head), chunk('IDAT', deflateSync(rows, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

type Make = () => MeshData;

/** Draws them all, eight to a row. */
function table(file: string, all: readonly (readonly [string, Make])[], turn: (name: string) => readonly [number, number?]): void {
  const rows = Math.ceil(all.length / COLS);
  const sheet = new Uint8Array(COLS * W * rows * H * 4);
  all.forEach(([name, make], k) => {
    const one = portrait(make(), ...turn(name));
    for (let y = 0; y < H; y++) sheet.set(one.subarray(y * W * 4, (y + 1) * W * 4), ((Math.floor(k / COLS) * H + y) * COLS * W + (k % COLS) * W) * 4);
  });
  writeFileSync(process.argv[2] ? `${process.argv[2]}/${file}` : new URL(`../../crates/client/assets/ui/${file}`, import.meta.url), png(COLS * W, rows * H, sheet));
  console.log(`${file} : ${all.length} portraits, ${COLS} × ${rows}`);
}

// What has a face to show turns it to us; the rest swims by.
const FRONT = /crabe|globe|poulpe|baudroie|ancien|contrebandier|manchot|grenouille|tortue|cartouche|cassette|canard|piece|raie/;
const catches = [...Object.entries(FISH).filter(([name]) => name.startsWith('fish:')), ['oldBoot', EXTRA.oldBoot] as const];
table('poissons.png', catches, (name) => [FRONT.test(name) ? 0.55 : 1.18]);

/** Several pieces in one, each at its place. */
function joined(parts: readonly (readonly [Make, number, number, number])[]): MeshData {
  const all = parts.map(([make, x, y, z]) => ({ m: make(), at: [x, y, z] }));
  const flat = (pick: (m: MeshData, at: number[], from: number) => ArrayLike<number>): number[] => {
    let from = 0;
    return all.flatMap(({ m, at }) => { const out = Array.from(pick(m, at, from)); from += m.pos.length / 3; return out; });
  };
  return {
    pos: Float32Array.from(flat((m, at) => Array.from(m.pos, (v, k) => v + at[k % 3]))),
    nrm: Int8Array.from(flat((m) => m.nrm)),
    col: Uint8Array.from(flat((m) => m.col)),
    mat: Uint8Array.from(flat((m) => m.mat)),
    idx: Uint32Array.from(flat((m, _, from) => Array.from(m.idx, (v) => v + from))),
  };
}

const EVERY: Record<string, Make> = { ...MODELS, ...EXTRA, ...SECRETS, ...DECOR, ...HOLIDAYS, ...CASINO, ...LOTS, ...BEASTS };
// Standing straight, with the joints of `lib/assets/people.ts`, and the cape hung as in `sway.rs`.
const outfit = (k: number): Make => () => {
  const pair = (name: string, x: number, y: number): [Make, number, number, number][] => [[LOTS[`${name}${k}`], x, y, 0], [LOTS[`${name}${k}`], -x, y, 0]];
  const cape: [Make, number, number, number][] = k === 7 ? [[EXTRA.cape7, 0, 0.25, 0], [EXTRA['cape7:mid'], 0, 0.36, -0.1648], [EXTRA['cape7:low'], 0, 0.23, -0.2043]] : [];
  return joined([[LOTS[`torso${k}`], 0, 0.25, 0], ...pair('thigh', 0.07, 0.25), ...pair('shin', 0.07, 0.15), ...pair('foot', 0.07, 0.05), ...pair('arm', 0.13, 0.45), ...pair('forearm', 0.13, 0.37), ...cape]);
};
const things: [string, Make][] = [
  ...['pie', 'tomato', 'apple', 'carrot', 'fish', 'oldBoot', 'bucket', 'underpants', 'topHat', 'kepi', 'cowbell', 'horn', 'rocket', 'shovel', 'chicken0', 'worm',
    'popper', 'mooBox', 'umbrella', 'flute', 'teddy', 'discoBall', 'wand', 'bigButton', 'sheep', 'rubik', 'tape'].map((name): [string, Make] => [name, EVERY[name]]),
  ['chest', () => joined([[EXTRA.chestBase, 0, 0, 0], [EXTRA.chestLid, 0, 0.62, -0.4]])],
  ['robotFace', robotFace],
  ...Object.entries(LOTS).filter(([name]) => name.startsWith('hat:')),
  ...[3, 4, 5, 6, 7, 8].map((k): [string, Make] => [`tenue${k}`, outfit(k)]),
];
const SIDE = new Set(['worm', 'fish', 'oldBoot', 'chicken0', 'sheep']);
table('objets.png', things, (name) => (name === 'hat:halo' ? [0.5, 0.6] : [SIDE.has(name) ? 1 : name.startsWith('tenue') ? 0.3 : 0.5]));
if (!process.argv[2]) writeFileSync(new URL('../../crates/client/src/objets.txt', import.meta.url), `${things.map(([name]) => name).join('\n')}\n`);
