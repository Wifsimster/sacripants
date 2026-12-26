import { writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { BEASTS, joints } from './beasts.ts';
import { BEYOND, BEYOND_BODIES } from './beyond.ts';
import { BODIES, CASINO } from './casino.ts';
import { EXTRA } from './extra.ts';
import { DECOR } from './decor.ts';
import { FISH } from './fish.ts';
import { HOLIDAYS } from './holidays.ts';
import { KARTS, paddockBody } from './karts.ts';
import { LIFTS, mastBody, stationBody } from './lifts.ts';
import { PORT, PORT_BODIES } from './port.ts';
import { RACERS } from './racers.ts';
import { REQUIN } from './requin.ts';
import { LOTS } from './lots.ts';
import { RING, roomBody } from './ring.ts';
import { SECRETS } from './secrets.ts';
import { WHEELS } from './wheels.ts';
import { MODELS } from './lib/assets/index.ts';
import { stallBody } from './lib/assets/stall.ts';
import { sketch, type MeshData } from './lib/engine/mesh.ts';

/**
 * Bakes every model into one file the game embeds: `node tools/models/export.ts`.
 * Each model comes twice: as it is, and lighter for a distant view (`name~`), which is also what one bumps into. A
 * few come with a plain body for that (`name^`), because even the sketch would be too much.
 */

const parts: Buffer[] = [];
const put = (name: string, m: MeshData): void => {
  const count = m.pos.length / 3;
  const head = Buffer.alloc(1 + Buffer.byteLength(name) + 8);
  head.writeUInt8(Buffer.byteLength(name), 0);
  head.write(name, 1);
  head.writeUInt32LE(count, head.length - 8);
  head.writeUInt32LE(m.idx.length, head.length - 4);
  parts.push(head);
  for (const a of [m.pos, m.nrm, m.col, m.mat, m.idx]) parts.push(Buffer.from(a.buffer, a.byteOffset, a.byteLength));
};

// Too small to ever be seen from afar in detail, or only ever seen near.
const SKIP = /^(far|scaffold|materials|trade|eye|pupil|brow|cheeks|mouth|face:|redNose|flutter|pennant|disc|orb|block|basin|ringPool|ringLight|ringJaw|ringSurge|ringDent|frost|dot$|secretRoom|irisBlade|cave|sign\d|soot|glove|starBall|tracks|posters|snowball|energy|fish:|bobber|iceHole|shroom|sunglasses|rod|bunting|cat:|marelle|sailboat|skullIsle|volcano|archIsle|skyIsle|bike|kart|gantry(Red|Green)|turboPad|lift(Cabin|Wheel|Rope)|chip|reel|lever|chaussette|farceur|fauxAileron|bouee:feu|bouee:battant|rush|white|clock|pendulum|keeper|flap[A-Z]|nightcap|spoon|bone|(dawn|moon)Mark|amarres|(sheep|chicken|goose|duck|cow|gull|rabbit)\d?[:~])/;
let models = 0;
for (const [name, make] of [...Object.entries(MODELS), ...Object.entries(EXTRA), ...Object.entries(SECRETS), ...Object.entries(RING), ...Object.entries(FISH), ...Object.entries(DECOR), ...Object.entries(HOLIDAYS), ...Object.entries(WHEELS), ...Object.entries(LIFTS), ...Object.entries(KARTS), ...Object.entries(RACERS), ...Object.entries(CASINO), ...Object.entries(LOTS), ...Object.entries(REQUIN), ...Object.entries(BEYOND), ...Object.entries(PORT), ...Object.entries(BEASTS)]) {
  if (/^(farHome|scaffold|materials)/.test(name)) continue;
  put(name, make());
  models++;
  if (SKIP.test(name)) continue;
  put(`${name}~`, sketch(make));
}
for (const k of [0, 1, 2]) put(`stall${k}^`, stallBody());
put('liftStation^', stationBody());
put('liftMast^', mastBody());
put('paddock^', paddockBody());
for (const [name, make] of Object.entries({ ...BODIES, ...BEYOND_BODIES, ...PORT_BODIES, secretRoom: roomBody })) put(`${name}^`, make());
const raw = Buffer.concat(parts);
const packed = deflateSync(raw, { level: 9 });
const out = new URL('../../crates/world/assets/models.bin', import.meta.url);
writeFileSync(out, Buffer.concat([Buffer.from('SACR'), Buffer.from(new Uint32Array([raw.length]).buffer), packed]));
writeFileSync(new URL('../../crates/client/src/beasts/joints.txt', import.meta.url), joints());
console.log(`${models} modèles, ${(raw.length / 1e6).toFixed(1)} Mo bruts, ${(packed.length / 1e6).toFixed(1)} Mo compressés`);
