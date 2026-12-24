// Scenes of an explainer: a quiet dark stage, thin lines, small hexagons. What flows is threads of light, what piles up is dots.
// A page loads this file, says `scene(from, to, draw)` for each scene and ends with `start()`; film.cjs films it.
// The stage is 1920 x 1080. `on(i, d)` runs 0 -> 1 from `d` seconds after the voice starts line `i`.
const CYAN = '#00e5ff', PINK = '#ff3d7f', GREEN = '#5dffae', VIOLET = '#9d7bff';     // looked at now, wrong, right, the second of two
const INK = '#f1f5f9', SOFT = '#c3ccd6', MUTE = '#8b949d', DIM = '#39424c', BG = '#050608';
const S3 = Math.sqrt(3), TAU = Math.PI * 2;

const make = (w, h) => Object.assign(document.createElement('canvas'), { width: w, height: h });
const stage = document.body.appendChild(make(1920, 1080)), g = stage.getContext('2d');
const light = make(480, 270), L = light.getContext('2d');      // what shines, at quarter size: blurred and added once a frame
const halo = make(480, 270), H = halo.getContext('2d');
const ground = make(1920, 1080);

const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
const ease = (x) => { x = clamp(x); return x * x * (3 - 2 * x); };
const soft = (x) => 1 - (1 - clamp(x)) ** 3;
const mix = (a, b, p) => a + (b - a) * p;
const between = (a, b, p) => [mix(a[0], b[0], p), mix(a[1], b[1], p)];
function dice(seed) { return () => (seed = seed * 16807 % 2147483647) / 2147483647; }

let T = 0, Q = [0], END = 1, alpha = 1;
const at = (i, d = 0) => (i < Q.length ? Q[i] : END) + d;
const on = (i, d = 0, len = .7) => ease((T - at(i, d)) / len);
const off = (i, d = 0, len = .5) => 1 - on(i, d, len);

function fade(a, draw) {
  const was = alpha; alpha *= clamp(a);
  if (alpha > .004) draw();
  alpha = was;
}
// one shape, painted sharp on the stage and, times `glow`, into the light
function paint(glow, draw, a = 1) {
  if (alpha * a < .004) return;
  g.globalAlpha = clamp(alpha * a); draw(g);
  if (glow > .01) { L.globalAlpha = clamp(alpha * a * glow); draw(L); }
}

const MONO = '"JetBrains Mono"';
function text(s, x, y, size = 28, { c = INK, w = 400, font = 'Inter', a = 'left', tight = 0, glow = 0 } = {}) {
  let wide = 0;
  g.font = `${w} ${size}px ${font}`; g.letterSpacing = `${tight}px`; wide = g.measureText(s).width;
  paint(glow, (k) => { k.font = g.font; k.letterSpacing = `${tight}px`; k.textAlign = a; k.textBaseline = 'alphabetic'; k.fillStyle = c; k.fillText(s, x, y); });
  return wide;
}
const name = (s, x, y, o = {}) => text(s, x, y, o.size || 26, { font: MONO, c: SOFT, ...o });    // a name from code
const note = (s, x, y, o = {}) => text(s, x, y, 28, { c: MUTE, ...o });                          // a small word beside
const title = (s) => text(s, 120, 134, 46, { w: 500, tight: -1 });
const big = (s, x, y, o = {}) => text(String(s), x, y, o.size || 250, { w: 200, tight: -(o.size || 250) * .05, ...o });
// "часть слов *горит*": the starred words take the colour
function rich(s, x, y, size = 32, o = {}) {
  s.split('*').forEach((part, i) => { if (part) x += text(part, x, y, size, i % 2 ? { ...o, c: o.hot || CYAN } : { c: SOFT, ...o }); });
}
const number = (n, digits = 0) => n.toLocaleString('ru-RU', { useGrouping: 'min2', minimumFractionDigits: digits, maximumFractionDigits: digits });
// a remark with a lit dot before it
function remark(s, x, y, c = PINK, p = 1) {
  fade(p, () => { paint(1, (k) => { k.fillStyle = c; k.beginPath(); k.arc(x + 7, y - 10, 7, 0, TAU); k.fill(); }); text(s, x + 32, y, 28, { c: SOFT }); });
}

function hexagon(k, x, y, r) {
  k.beginPath();
  for (let i = 0; i < 6; i++) { const a = TAU / 6 * i - Math.PI / 2; k.lineTo(x + r * Math.cos(a), y + r * Math.sin(a)); }
  k.closePath();
}
// a node of a graph: a small hexagon; `hot` 0..1 fills and lights it, `says` is its name, `side` where the name stands
function node(x, y, { r = 16, c = CYAN, hot = 0, p = 1, says = '', side = 'up', sub = '', wave = false } = {}) {
  fade(p, () => {
    const R = r * mix(.4, 1, p);
    paint(0, (k) => { hexagon(k, x, y, R + 5); k.fillStyle = BG; k.fill(); });
    if (hot > .01) paint(1, (k) => { hexagon(k, x, y, R); k.fillStyle = c; k.fill(); }, hot);
    paint(hot * .7, (k) => { hexagon(k, x, y, R); k.strokeStyle = hot > .08 ? c : MUTE; k.lineWidth = 1.8; k.stroke(); });
    if (wave && hot > .05 && hot < .99) paint(.4, (k) => { hexagon(k, x, y, R + 2 + (1 - hot) * 60); k.strokeStyle = c; k.lineWidth = 1.2; k.stroke(); }, hot * .5);
    if (!says) return;
    const [dx, dy, a] = { up: [0, -r - 18, 'center'], down: [0, r + 40, 'center'], left: [-r - 20, 9, 'right'], right: [r + 20, 9, 'left'] }[side];
    fade(mix(.72, 1, hot), () => name(says, x + dx, y + dy, { a, c: hot > .5 ? INK : SOFT }));
    if (sub) note(sub, x + dx, y + dy + (side === 'up' ? -34 : 34), { a, size: 24 });
  });
}

// ways: a function of 0..1 giving a point
const straight = (a, b) => (p) => between(a, b, p);
const bend = (a, b, k = .5) => { const m = mix(a[0], b[0], k); return (p) => { const u = 1 - p; return [u ** 3 * a[0] + 3 * u * u * p * m + 3 * u * p * p * m + p ** 3 * b[0], u ** 3 * a[1] + 3 * u * u * p * a[1] + 3 * u * p * p * b[1] + p ** 3 * b[1]]; }; };
const round = (x, y, r, from = -Math.PI / 3) => (p) => [x + r * Math.cos(from + p * TAU), y + r * Math.sin(from + p * TAU)];
function trace(k, way, a, b, n = 48) { k.beginPath(); for (let i = 0; i <= n; i++) k.lineTo(...way(mix(a, b, i / n))); }

// a thin line along a way, drawn up to share `p`
function line(way, p = 1, { c = '#ffffff', a = .26, l = 1.5, glow = 0, dash = 0 } = {}) {
  if (p > 0) paint(glow, (k) => { k.setLineDash(dash ? [dash, dash] : []); k.lineDashOffset = -T * 20; trace(k, way, 0, clamp(p)); k.strokeStyle = c; k.lineWidth = l; k.stroke(); k.setLineDash([]); }, a);
}
// a spark with a tail; `p` past 1 goes round again, which suits a closed way
function spark(way, p, { c = CYAN, tail = .2, l = 3, closed = false } = {}) {
  if (p <= 0 || (!closed && p >= 1 + tail)) return;
  const from = closed ? Math.max(0, p - tail) : clamp(p - tail), to = closed ? p : clamp(p), n = 24;
  for (let i = 0; i < n; i++) paint(.9, (k) => { trace(k, way, mix(from, to, i / n), mix(from, to, (i + 1.15) / n), 3); k.strokeStyle = c; k.lineWidth = l; k.stroke(); }, ((i + 1) / n) ** 1.8);
  if (closed || p < 1) paint(1, (k) => { k.fillStyle = '#eaffff'; k.beginPath(); k.arc(...way(to), l + 1.5, 0, TAU); k.fill(); });
}

const THREADS = (() => { const r = dice(77); return Array.from({ length: 90 }, () => ({ u: r(), v: r() - .5, w: r() - .5, late: r(), speed: .25 + r() * .4, phase: r() })); })();
// threads of light from a point to a place: `to` a point, or a function of 0..1, 0..1 over the area they end in
function threads(from, to, p, { n = 40, c1 = CYAN, c2 = CYAN, a = .3, wide = 26, k: kink = .5, sparks = true } = {}) {
  if (p <= 0) return;
  for (const s of THREADS.slice(0, n)) {
    const q = soft((p * 1.6 - s.late * .6)); if (q <= 0) continue;
    const end = typeof to === 'function' ? to(s.u, s.v + .5) : [to[0], to[1] + s.v * 6], sway = 7 * Math.sin(T * .7 + s.phase * TAU);
    const base = bend(from, end, kink), way = (t) => { const [x, y] = base(t), b = Math.sin(Math.PI * t); return [x, y + b * (s.w * wide * 2 + sway)]; };
    paint(.8, (k) => {
      const G = k.createLinearGradient(from[0], from[1], end[0], end[1]);
      G.addColorStop(0, c1); G.addColorStop(.5, c2); G.addColorStop(1, typeof to === 'function' ? c2 + '00' : c2);
      trace(k, way, 0, q, 26); k.strokeStyle = G; k.lineWidth = 1.1; k.stroke();
    }, a);
    if (sparks && q > .95) { const t = (T * s.speed + s.phase) % 1; paint(1, (k) => { k.fillStyle = '#e8fbff'; k.beginPath(); k.arc(...way(t), 1.9, 0, TAU); k.fill(); }, .9 * Math.sin(Math.PI * t)); }
  }
}
// a ring woven of a few threads, slowly turning
function woven(x, y, r, p, { n = 14, c = CYAN, a = .2 } = {}) {
  if (p <= 0) return;
  paint(.7, (k) => {
    const G = k.createConicGradient(-1.2 + T * .12, x, y); [c, c + '77', c + '33', c + '77', c].forEach((s, i) => G.addColorStop(i / 4, s)); k.strokeStyle = G; k.lineWidth = 1.1;
    for (const [i, s] of THREADS.slice(0, n).entries()) {
      k.beginPath();
      for (let t = 0; t <= TAU * p + .01; t += .035) { const R = r + s.v * 16 + (2 + s.u * 7) * Math.sin(t * (2 + i % 3) + s.phase * TAU + T * s.w * .9), b = t - Math.PI / 3; k.lineTo(x + R * Math.cos(b), y + R * Math.sin(b)); }
      k.stroke();
    }
  }, a);
}

const drift = (x, y) => .5 + .5 * Math.sin(x * .0152 - T * 1.1 + 2.1 * Math.sin(y * .021 + T * .45) + .7 * Math.sin((x + 1.25 * y) * .0096 - T * .3));
// a field of dots filling from the left up to share `p`: what piles up. `step` is the pitch, `wave` lets it breathe
function dots(x, y, w, h, p, { c = PINK, step = 13, wave = true, ghost = .13 } = {}) {
  const cols = Math.floor(w / step), rows = Math.floor(h / (step * .866)), on = new Map();
  for (let r = 0; r < rows; r++) for (let q = 0; q < cols; q++) {
    const wait = q / cols * .62 + Math.abs(r / rows - .5) * .3 + ((q * 37 + r * 91) % 17) / 17 * .1, v = ease((p * 1.13 - wait) / .12), s = wave ? .55 + .45 * drift(q * step * 1.25, r * step * 1.7) : 1;
    const X = x + q * step + (r % 2) * step / 2, Y = y + r * step * .866, a = Math.round(mix(ghost, .35 + .6 * s, v) * 12) / 12, key = (v > .02) + ' ' + a;
    (on.get(key) || on.set(key, []).get(key)).push([X, Y, mix(1.2, step * (.115 + .185 * s), v)]);
  }
  for (const [key, list] of on) { const [lit, a] = key.split(' '); paint(lit === 'true' ? .6 * a : 0, (k) => { k.fillStyle = lit === 'true' ? c : '#9fb3c4'; k.beginPath(); for (const [X, Y, r] of list) { k.moveTo(X + r, Y); k.arc(X, Y, r, 0, TAU); } k.fill(); }, +a); }
}
// a share as a thin row of dots
const bar = (x, y, w, p, c = CYAN) => dots(x, y, w, 46, p, { c, step: 13, wave: c !== MUTE, ghost: .1 });

const WORD = /("[^"]*"|'[^']*'|\/\/.*|\b(?:const|let|function|return|if|else|for|of|in|new|fn|pub|impl|struct|await|async|def|class|import|from|not)\b)/;
// code, no frame; `hot` is the row that is lit; returns the y of each row's middle
function code(rows, x, y, { size = 30, hot = -1, c = CYAN, step = size * 1.75 } = {}) {
  return rows.map((row, i) => {
    const Y = y + i * step; let X = x;
    if (i === hot) paint(1, (k) => { k.fillStyle = c; k.fillRect(x - 26, Y - size * .95, 3, size * 1.25); });
    fade(hot < 0 || i === hot ? 1 : .5, () => row.split(WORD).forEach((s, j) => { if (s) X += text(s, X, Y, size, { font: MONO, c: j % 2 ? (/^["']/.test(s) ? '#ffc46b' : /^\/\//.test(s) ? MUTE : VIOLET) : INK }); }));
    return Y - size * .33;
  });
}
function mark(x, y, good = true, p = 1) {
  const c = good ? GREEN : PINK;
  fade(p, () => paint(.9, (k) => {
    k.strokeStyle = c; k.lineWidth = 3; k.lineCap = 'round'; k.beginPath();
    if (good) { k.moveTo(x - 11, y); k.lineTo(x - 3, y + 9); k.lineTo(x + 12, y - 9); } else { k.moveTo(x - 9, y - 9); k.lineTo(x + 9, y + 9); k.moveTo(x + 9, y - 9); k.lineTo(x - 9, y + 9); }
    k.stroke(); k.lineCap = 'butt';
  }));
}

const SCENES = [];
// a scene lives from line `from` until line `to` starts (left out: to the end)
const scene = (from, to, draw) => SCENES.push({ from, to, draw });

function layGround() {
  const k = ground.getContext('2d'), sky = k.createRadialGradient(800, 560, 0, 800, 560, 1050);
  sky.addColorStop(0, '#0e1319'); sky.addColorStop(1, BG); k.fillStyle = sky; k.fillRect(0, 0, 1920, 1080);
}
function frame(t) {
  T = t; alpha = 1;
  g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1; g.drawImage(ground, 0, 0);
  L.setTransform(1, 0, 0, 1, 0, 0); L.clearRect(0, 0, 480, 270); L.setTransform(.25, 0, 0, .25, 0, 0);
  for (const { from, to, draw } of SCENES) {
    const a = from ? at(from, -.3) : 0, z = to === undefined ? END : at(to, -.3);
    if (t >= a && t < z) fade(Math.min((t - a) / .5, (z - t) / .4), draw);
  }
  H.clearRect(0, 0, 480, 270);
  for (const [r, a] of [[4, 1], [12, .7]]) { H.filter = `blur(${r}px)`; H.globalAlpha = a; H.drawImage(light, 0, 0); }
  H.filter = 'none'; g.globalAlpha = .9; g.globalCompositeOperation = 'lighter'; g.drawImage(halo, 0, 0, 1920, 1080);
  g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1;
}
// film.cjs says the lines' seconds and the length, then steps `frame`; opened by hand, the page plays itself
async function start(lines = [0], end = 20) {
  await Promise.all(['200 20px Inter', '400 20px Inter', '500 20px Inter', `400 20px ${MONO}`].map((f) => document.fonts.load(f)));
  layGround(); Q = lines; END = end;
  if (window.FILMED) return;
  const from = performance.now(), play = () => { frame(((performance.now() - from) / 1000) % END); requestAnimationFrame(play); };
  play();
}
