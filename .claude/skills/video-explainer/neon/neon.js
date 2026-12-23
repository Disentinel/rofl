// Scenes of an explainer in the look of grafema.dev: near-black ground, a faint grid, neon light, hexagons.
// A page loads this file, says `scene(from, to, draw)` for each scene and ends with `start()`; film.cjs films it.
// The stage is 1280 x 720 units. `on(i, d)` runs 0 -> 1 from `d` seconds after the voice starts line `i`.
// Colours by meaning: CYAN what we look at now, TEAL structure, PINK what is wrong, GREEN what is right, VIOLET the other one.
const CYAN = '#00e5ff', TEAL = '#14b8a6', MINT = '#2ee7c5', PINK = '#ff2a6d', GREEN = '#5dffae', VIOLET = '#b14eff', AMBER = '#ffb03d';
const INK = '#e6f0fa', SOFT = '#a8bccc', MUTE = '#7d93a8', DIM = '#1f2a36', BG = '#02050a', PANEL = '#07101a';
const S3 = Math.sqrt(3), TAU = Math.PI * 2;

const make = (w, h) => Object.assign(document.createElement('canvas'), { width: w, height: h });
const screen = document.body.appendChild(make(1920, 1080)), g = screen.getContext('2d');
const light = make(480, 270), L = light.getContext('2d');      // what shines, at quarter size: blurred and added once a frame
const halo = make(480, 270), H = halo.getContext('2d');
const ground = make(1920, 1080);

const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
const ease = (x) => { x = clamp(x); return x * x * (3 - 2 * x); };
const mix = (a, b, p) => a + (b - a) * p;

let T = 0, Q = [0], END = 1, alpha = 1;
const at = (i, d = 0) => (i < Q.length ? Q[i] : END) + d;
const on = (i, d = 0, len = .6) => ease((T - at(i, d)) / len);
const off = (i, d = 0, len = .4) => 1 - on(i, d, len);
const pulse = (hz = 1, phase = 0) => .5 + .5 * Math.sin(TAU * (T * hz + phase));

function fade(a, draw) {
  const was = alpha; alpha *= clamp(a);
  if (alpha > .004) draw();
  alpha = was;
}
// one shape, painted sharp on the screen and, times `glow`, into the light
function paint(glow, draw, a = 1) {
  g.globalAlpha = alpha * a; draw(g);
  if (glow) { L.globalAlpha = clamp(alpha * a * glow); draw(L); }
}

const FONT = { head: '"Exo 2", Inter', text: 'Inter', mono: '"JetBrains Mono"' };
function text(s, x, y, size = 22, { c = INK, w = 500, font = 'text', a = 'left', glow = 0, space = 0 } = {}) {
  paint(glow, (k) => {
    k.font = `${w} ${size}px ${FONT[font]}`; k.letterSpacing = `${space}px`;
    k.fillStyle = c; k.textAlign = a; k.textBaseline = 'middle'; k.fillText(s, x, y);
  });
  return g.measureText(s).width;
}
// "Что заденет *правка*?": the starred words shine
function rich(s, x, y, size, o = {}) {
  s.split('*').forEach((part, i) => { if (part) x += text(part, x, y, size, i % 2 ? { ...o, c: o.hot || CYAN, glow: .6 } : o); });
  return x;
}
const title = (kicker, s, o = {}) => {
  paint(.5, (k) => { k.fillStyle = MINT; k.fillRect(70, 57, 28, 1.6); });
  text(kicker.toUpperCase(), 110, 58, 14, { c: MINT, font: 'mono', space: 3 });
  rich(s, 70, 104, 44, { font: 'head', w: 600, ...o });
};
const label = (s, x, y, o = {}) => text(s.toUpperCase(), x, y, 14, { c: MUTE, font: 'mono', space: 2, ...o });

const outline = (points) => (k) => { k.beginPath(); points.forEach(([x, y], i) => i ? k.lineTo(x, y) : k.moveTo(x, y)); k.closePath(); };
const corners = (x, y, r) => [0, 1, 2, 3, 4, 5].map((i) => { const a = Math.PI / 3 * i - Math.PI / 2; return [x + r * Math.cos(a), y + r * Math.sin(a)]; });

// a hexagon, point up; `fill` 0..1 is how much of its colour it holds, `grow` 0..1 brings it in
function hex(x, y, r, { c = CYAN, fill = .1, l = 1.8, glow = .5, grow = 1, s = '', size = r * .42, sc = INK, font = 'mono', sub = '' } = {}) {
  if (grow <= 0) return;
  fade(grow, () => {
    const R = r * mix(.7, 1, grow), path = outline(corners(x, y, R));
    paint(0, (k) => { path(k); k.fillStyle = PANEL; k.fill(); });
    paint(glow * fill, (k) => { path(k); k.fillStyle = c; k.fill(); }, fill);
    paint(glow, (k) => { path(k); k.strokeStyle = c; k.lineWidth = l; k.stroke(); });
    if (s) text(s, x, y - (sub ? size * .42 : 0), size, { c: sc, a: 'center', font, w: 600 });
    if (sub) text(sub, x, y + size * .72, Math.max(13, size * .42), { c: SOFT, a: 'center' });
  });
}
// the cell (q, r) of a honeycomb whose hexagons have radius R and stand `gap` apart
const cell = (x0, y0, R, q, r, gap = 1.08) => [x0 + R * gap * S3 * (q + r / 2), y0 + R * gap * 1.5 * r];
const steps = (q, r) => (Math.abs(q) + Math.abs(r) + Math.abs(q + r)) / 2;
// the cells within n steps of the middle one, nearest first: 1, 7, 19, 37 ...
const comb = (n) => {
  const cells = [];
  for (let q = -n; q <= n; q++) for (let r = -n; r <= n; r++) if (steps(q, r) <= n) cells.push([q, r]);
  return cells.sort((a, b) => steps(...a) - steps(...b) || Math.atan2(a[1], a[0]) - Math.atan2(b[1], b[0]));
};

// a wire along `points`, drawn up to share `p`; `run` sends sparks along it, `head` puts an arrow at its end
function wire(points, p = 1, { c = CYAN, l = 2, glow = .8, head = true, run = 0, dash = 0, a = 1 } = {}) {
  if (p <= 0) return;
  const parts = points.slice(1).map((b, i) => Math.hypot(b[0] - points[i][0], b[1] - points[i][1]));
  const whole = parts.reduce((x, y) => x + y, 0);
  const place = (d) => {
    let i = 0; while (i < parts.length - 1 && d > parts[i]) d -= parts[i++];
    const [x1, y1] = points[i], [x2, y2] = points[i + 1], f = parts[i] ? d / parts[i] : 0;
    return [mix(x1, x2, f), mix(y1, y2, f), Math.atan2(y2 - y1, x2 - x1), i];
  };
  const [x, y, turn, last] = place(whole * clamp(p)), back = head ? 9 : 0;
  fade(a, () => {
    paint(glow, (k) => {
      k.strokeStyle = c; k.lineWidth = l; k.lineJoin = 'round'; k.setLineDash(dash ? [dash, dash * .7] : []); k.lineDashOffset = -T * 22;
      k.beginPath(); points.slice(0, last + 1).forEach(([px, py], i) => i ? k.lineTo(px, py) : k.moveTo(px, py));
      k.lineTo(x - back * Math.cos(turn), y - back * Math.sin(turn)); k.stroke(); k.setLineDash([]);
      if (!head) return;
      k.fillStyle = c; k.beginPath(); k.moveTo(x, y);
      for (const s of [-.45, .45]) k.lineTo(x - 13 * Math.cos(turn + s), y - 13 * Math.sin(turn + s));
      k.fill();
    });
    if (run && p >= 1) for (let i = 0; i < run; i++) {
      const [sx, sy] = place(whole * ((T * .45 + i / run) % 1));
      paint(1, (k) => { outline(corners(sx, sy, 4.5))(k); k.fillStyle = '#eaffff'; k.fill(); });
    }
  });
}
// from a to b the way a honeycomb runs: level, then at sixty degrees, then level
const route = ([x1, y1], [x2, y2], bend = .5) => {
  const slant = Math.min(Math.abs(y2 - y1) / S3, Math.abs(x2 - x1)) * Math.sign(x2 - x1), x = x1 + (x2 - x1 - slant) * bend;
  return [[x1, y1], [x, y1], [x + slant, y2], [x2, y2]];
};

// a panel with two cut corners, lit brackets and a `// caption`
function panel(x, y, w, h, { c = TEAL, cap = '', cut = 16, fill = .92, hot = 0 } = {}) {
  const path = outline([[x, y], [x + w - cut, y], [x + w, y + cut], [x + w, y + h], [x + cut, y + h], [x, y + h - cut]]);
  paint(0, (k) => { path(k); k.fillStyle = PANEL; k.fill(); }, fill);
  paint(0, (k) => { path(k); k.strokeStyle = c; k.lineWidth = 1.3; k.stroke(); }, mix(.5, 1, hot));
  paint(.7, (k) => { k.fillStyle = c; k.fillRect(x, y - 1, Math.min(w * .4, 150), 2.2); k.fillRect(x + w - 34, y + h - 1, 34, 2.2); });
  if (cap) { label('// ' + cap, x + 18, y + 23, { c: MINT }); paint(0, (k) => { k.fillStyle = DIM; k.fillRect(x, y + 43, w, 1); }); }
}
const WORD = /("[^"]*"|'[^']*'|\/\/.*|\b(?:const|let|function|return|if|else|for|of|in|new|fn|pub|impl|struct|await|async|def|class|import|from)\b)/;
// code in a panel; `hot` is the row that is lit
function code(rows, x, y, w, { cap = '', size = 20, hot = -1, c = CYAN } = {}) {
  const top = cap ? 58 : 18, step = size * 1.7, h = top + rows.length * step + 12;
  panel(x, y, w, h, { cap });
  rows.forEach((row, i) => {
    const cy = y + top + step * (i + .5);
    if (i === hot) paint(.35, (k) => { k.fillStyle = c; k.fillRect(x + 2, cy - step / 2, w - 4, step); }, .13), paint(.9, (k) => { k.fillStyle = c; k.fillRect(x, cy - step / 2, 3, step); });
    let cx = x + 22;
    row.split(WORD).forEach((s, j) => { if (s) cx += text(s, cx, cy, size, { font: 'mono', c: j % 2 ? (/^["']/.test(s) ? AMBER : /^\/\//.test(s) ? MUTE : '#c792ff') : INK }); });
  });
  return h;
}
function bar(x, y, w, h, c = CYAN, glow = .5) {
  if (w > 1) paint(glow, (k) => { outline([[x, y], [x + w - Math.min(9, w), y], [x + w, y + Math.min(9, w)], [x + w, y + h], [x, y + h]])(k); k.fillStyle = c; k.fill(); });
}
function mark(x, y, good = true, p = 1) {
  const c = good ? GREEN : PINK;
  hex(x, y, 19, { c, fill: .16, grow: p });
  fade(p, () => paint(1, (k) => {
    k.strokeStyle = c; k.lineWidth = 3; k.beginPath();
    for (const [i, [dx, dy]] of (good ? [[-7, 0], [-2, 6], [8, -6]] : [[-6, -6], [6, 6], [6, -6], [-6, 6]]).entries()) i && (good || i % 2) ? k.lineTo(x + dx, y + dy) : k.moveTo(x + dx, y + dy);
    k.stroke();
  }));
}
const number = (n, digits = 0) => n.toLocaleString('ru-RU', { useGrouping: 'min2', minimumFractionDigits: digits, maximumFractionDigits: digits });

const SCENES = [];
// a scene lives from line `from` until line `to` starts (left out: to the end)
const scene = (from, to, draw) => SCENES.push({ from, to, draw });

function layGround() {
  const k = ground.getContext('2d');
  k.scale(1.5, 1.5); k.fillStyle = BG; k.fillRect(0, 0, 1280, 720);
  const sky = k.createRadialGradient(700, 300, 60, 640, 360, 780);
  sky.addColorStop(0, '#0a1c2e'); sky.addColorStop(.55, '#050c16'); sky.addColorStop(1, BG);
  k.fillStyle = sky; k.fillRect(0, 0, 1280, 720);
  k.strokeStyle = 'rgba(20,184,166,.11)'; k.lineWidth = 1;
  for (let r = -1; r < 13; r++) for (let q = -8; q < 16; q++) { outline(corners(...cell(0, 0, 40, q, r, 1), 40))(k); k.stroke(); }
}
// between two scenes a wave of cells runs over the stage
function sweep(p) {
  if (p <= 0 || p >= 1) return;
  for (let r = -1; r < 13; r++) for (let q = -7; q < 19; q++) {
    const [x, y] = cell(0, 0, 40, q, r, 1), near = 1 - Math.abs((x + y * .5) / 1640 - mix(-.2, 1.2, p)) / .16;
    if (near > 0) hex(x, y, 39, { c: (q * 7 + r * 13) % 5 ? CYAN : TEAL, fill: near * .16, glow: .5, l: 1.2, grow: near });
  }
}
function frame(t) {
  T = t; alpha = 1;
  g.setTransform(1, 0, 0, 1, 0, 0); g.globalAlpha = 1; g.globalCompositeOperation = 'source-over'; g.drawImage(ground, 0, 0);
  L.setTransform(1, 0, 0, 1, 0, 0); L.clearRect(0, 0, 480, 270);
  g.setTransform(1.5, 0, 0, 1.5, 0, 0); L.setTransform(.375, 0, 0, .375, 0, 0);
  for (const { from, to, draw } of SCENES) {
    const a = at(from, -.25), z = to === undefined ? Infinity : at(to, -.25);
    if (t >= a && t < z) fade(Math.min(from ? (t - a) / .35 : 1, (z - t) / .3), draw);
    if (from) sweep((t - a + .5) / 1.1);
  }
  g.setTransform(1, 0, 0, 1, 0, 0); g.globalAlpha = .95; g.globalCompositeOperation = 'lighter';
  H.clearRect(0, 0, 480, 270); H.filter = 'blur(3.5px)'; H.drawImage(light, 0, 0); g.drawImage(halo, 0, 0, 1920, 1080);
  g.globalCompositeOperation = 'source-over'; g.globalAlpha = 1;
  g.fillStyle = DIM; g.fillRect(0, 1076, 1920, 4); g.fillStyle = CYAN; g.fillRect(0, 1076, 1920 * clamp(t / END), 4);
}
// film.cjs says the lines' seconds and the length, then steps `frame`; opened by hand, the page plays itself
async function start(lines = [0], end = 20) {
  await Promise.all([['Exo 2', new URL('exo2.ttf', NEON).href]].map(async ([name, url]) => {
    try { document.fonts.add(await new FontFace(name, `url(${url})`, { weight: '100 900' }).load()); } catch { console.log(`no font ${name} at ${url}`); }
  }));
  await Promise.all(['600 20px "Exo 2"', '500 20px Inter', '500 20px "JetBrains Mono"', '600 20px "JetBrains Mono"'].map((f) => document.fonts.load(f)));
  layGround(); Q = lines; END = end;
  if (window.FILMED) return;
  const from = performance.now(), play = () => { frame(((performance.now() - from) / 1000) % END); requestAnimationFrame(play); };
  play();
}
const NEON = document.currentScript.src;
