// Le logo : chaque lettre a sa pose. Dessine dans `where` un SVG de 2400 × 900, fond transparent.
const POSES = [
  // lettre, rotation, montée, taille
  ['S', -9, 0, 1.22], ['a', 5, 14, 1], ['c', -5, -8, 1], ['r', 6, 10, 1], ['i', -3, -12, 1.04], ['p', 5, 8, 1],
  ['a', -6, -6, 1], ['n', 4, 12, 1], ['t', -5, -10, 1.04], ['s', 8, 6, 1.02], ['!', 11, -18, 1.3],
];

async function logo(where) {
  await document.fonts.load('400px Lilita');
  const NS = 'http://www.w3.org/2000/svg';
  const el = (n, a = {}, up) => { const e = document.createElementNS(NS, n); for (const [k, v] of Object.entries(a)) e.setAttribute(k, v); up?.append(e); return e; };
  const svg = el('svg', { viewBox: '0 0 2400 900', width: '100%', height: '100%' }, where);
  svg.innerHTML = `<defs>
    <linearGradient id="or" x1="0" y1="0" x2="0" y2="1"><stop offset="0.12" stop-color="#fff27a"/><stop offset="0.5" stop-color="#ffc22e"/><stop offset="0.92" stop-color="#ff7d1c"/></linearGradient>
    <linearGradient id="rouge" x1="0" y1="0" x2="0" y2="1"><stop offset="0.1" stop-color="#ff8a6b"/><stop offset="0.5" stop-color="#f2413f"/><stop offset="0.95" stop-color="#c4173f"/></linearGradient>
    <linearGradient id="halo" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fffbe0"/><stop offset="1" stop-color="#ffd24a"/></linearGradient>
  </defs>`;
  const SIZE = 418, BASE = 575, TIGHT = -4;
  const pen = document.createElement('canvas').getContext('2d');
  const wide = POSES.map(([c, , , s]) => { pen.font = `${SIZE * s}px Lilita`; return pen.measureText(c).width + TIGHT; });
  wide[9] += 34;
  const total = wide.reduce((a, b) => a + b, 0);
  let x = (2400 - total) / 2;
  const set = POSES.map(([c, turn, lift, s], k) => {
    const mid = x + wide[k] / 2;
    x += wide[k];
    // Le mot s'arque légèrement.
    const u = (mid - 1200) / 1200;
    const y = BASE + u * u * 74 + lift;
    return { c, s, mid, y, turn: turn * 0.8 + u * 6, k };
  });
  const letter = (up, g, extra) => {
    const t = el('text', { x: 0, y: 0, 'text-anchor': 'middle', 'font-family': 'Lilita', 'font-size': SIZE * g.s, transform: `translate(${g.mid} ${g.y}) rotate(${g.turn})`, 'stroke-linejoin': 'round', ...extra }, up);
    t.textContent = g.c;
    return t;
  };
  // Un point de la lettre, dans le repère du dessin.
  const spot = (g, dx, dy) => { const a = g.turn * Math.PI / 180; return [g.mid + dx * Math.cos(a) - dy * Math.sin(a), g.y + dx * Math.sin(a) + dy * Math.cos(a)]; };
  const PLUM = '#43154f', DEEP = '#2a0b36', CREAM = '#fff8e2';

  const S = set[0], I = set[4], END = set[9];
  const horn = (side) => {
    const [hx, hy] = spot(S, side * 62, -372);
    return { d: `M${-34} 26 C ${-44} -30 ${side * 10 - 26} -84 ${side * 46} -118 C ${side * 40} -66 ${side * 4 + 44} -30 36 24 Z`, t: `translate(${hx} ${hy}) rotate(${S.turn + side * 12})` };
  };
  const horns = [horn(-1), horn(1)];
  const [tx, ty] = spot(END, 20, -8);
  const tail = `M${tx - 10} ${ty} C ${tx - 60} ${ty + 130} ${tx - 420} ${ty + 150} ${tx - 640} ${ty + 96} S ${tx - 1010} ${ty + 40} ${tx - 1110} ${ty + 120}`;
  const tip = [tx - 1110, ty + 120];
  const point = `M-10 -2 L 44 -66 C 30 -30 34 4 62 44 C 20 30 -16 34 -62 62 C -40 24 -44 -8 -72 -40 C -44 -30 -26 -22 -10 -2 Z`;
  const [ox, oy] = spot(I, 9, -378);

  const shapes = (up, stroke, width, dy = 0) => {
    const g = el('g', { transform: `translate(0 ${dy})`, stroke, 'stroke-width': width, fill: stroke, 'stroke-linejoin': 'round', 'stroke-linecap': 'round' }, up);
    el('path', { d: tail, fill: 'none', 'stroke-width': width + 26 }, g);
    el('path', { d: point, transform: `translate(${tip}) rotate(-52)` }, g);
    for (const h of horns) el('path', { d: h.d, transform: h.t }, g);
    el('ellipse', { cx: ox, cy: oy, rx: 82, ry: 25, transform: `rotate(-13 ${ox} ${oy})`, fill: 'none', 'stroke-width': width + 20 }, g);
    for (const q of set) letter(g, q, {});
  };
  for (let d = 34; d > 0; d -= 3) shapes(svg, DEEP, 54, d);
  shapes(svg, PLUM, 54);
  const cream = el('g', {}, svg);
  for (const q of set) letter(cream, q, { stroke: CREAM, 'stroke-width': 22, fill: CREAM });
  el('path', { d: tail, fill: 'none', stroke: '#e8303f', 'stroke-width': 26, 'stroke-linecap': 'round' }, svg);
  el('path', { d: tail, fill: 'none', stroke: '#ff8a6b', 'stroke-width': 7, 'stroke-linecap': 'round', transform: 'translate(0 -6)' }, svg);
  el('path', { d: point, transform: `translate(${tip}) rotate(-52)`, fill: 'url(#rouge)' }, svg);
  for (const h of horns) el('path', { d: h.d, transform: h.t, fill: 'url(#rouge)' }, svg);
  el('ellipse', { cx: ox, cy: oy, rx: 82, ry: 25, transform: `rotate(-13 ${ox} ${oy})`, fill: 'none', stroke: 'url(#halo)', 'stroke-width': 19 }, svg);
  for (const q of set) letter(svg, q, { fill: q.c === '!' ? 'url(#rouge)' : 'url(#or)' });
  // Le reflet : le haut des lettres, découpé par une vague.
  const defs = svg.querySelector('defs');
  for (const q of set) letter(el('clipPath', { id: `c${q.k}` }, defs), q, {});
  for (const q of set) {
    const g = el('g', { 'clip-path': `url(#c${q.k})` }, svg);
    const top = q.y - 250 * q.s, w = 190;
    el('path', { d: `M${q.mid - w} ${top - 240} H${q.mid + w} V${top + 62} C ${q.mid + 60} ${top + 20} ${q.mid - 60} ${top + 112} ${q.mid - w} ${top + 62} Z`, fill: '#fff', opacity: 0.27 }, g);
  }
}
