#!/usr/bin/env node
// Films a page of neon.js, its scenes laid out by the voice's lines.
//   film.cjs PAGE.html LINES.txt OUT.mp4         the whole video, without sound
//   film.cjs PAGE.html LINES.txt OUT.jpg 3,12.5  those seconds as stills, on one sheet
const { chromium } = require('playwright'), { execFileSync } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');
const [page, linesFile, out, stills] = process.argv.slice(2), FPS = 25, TAIL = 2.5;
if (!out) { console.error('film.cjs PAGE.html LINES.txt OUT.mp4 | OUT.jpg SECONDS,...'); process.exit(2); }
const lines = fs.readFileSync(linesFile, 'utf8').split('\n').filter((l) => l.trim() && !l.startsWith('#')).map((l) => parseFloat(l));
const last = lines.at(-1), end = +process.env.END || last + Math.max(TAIL, 7);

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'film-'));
  const times = stills ? stills.split(',').map(Number) : Array.from({ length: Math.ceil(end * FPS) }, (_, i) => i / FPS);
  const name = (i) => path.join(dir, String(i).padStart(6, '0') + '.jpg');
  const hands = stills ? 1 : Math.max(1, Math.min(4, os.cpus().length - 1));
  await Promise.all(Array.from({ length: hands }, async (_, h) => {
    const browser = await chromium.launch(), p = await browser.newPage();   // a browser each: one draws on one core
    p.on('pageerror', (e) => { console.error(String(e)); process.exit(1); });
    p.on('console', (m) => console.error(m.text()));
    await p.addInitScript(() => { window.FILMED = true; });
    await p.goto('file://' + path.resolve(page));
    await p.evaluate(([q, e]) => start(q, e), [lines, end]);
    for (let i = h; i < times.length; i += hands) {
      const url = await p.evaluate((t) => { frame(t); return screen.toDataURL('image/jpeg', .94); }, times[i]);
      fs.writeFileSync(name(i), Buffer.from(url.slice(23), 'base64'));
    }
    await browser.close();
  }));
  if (stills) execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', path.join(dir, '%06d.jpg'), '-vf', `scale=960:-1,tile=2x${Math.ceil(times.length / 2)}:padding=6`, '-frames:v', '1', '-q:v', '3', out]);
  else execFileSync('ffmpeg', ['-v', 'error', '-y', '-framerate', String(FPS), '-i', path.join(dir, '%06d.jpg'), '-c:v', 'libx264', '-preset', 'fast', '-crf', '18', '-x264-params', 'aq-mode=3', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', out]);
  fs.rmSync(dir, { recursive: true });
  console.log(`${out}: ${stills ? times.length + ' stills' : end + ' s'}`);
})();
