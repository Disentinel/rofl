// chromium.ts — THE ORACLE OF @html, said by a browser: each page of DIR is opened in Chromium (Playwright) over a local
// server, and what each element made the browser do is written as facts, before the model is asked.
//
//   node --experimental-strip-types chromium.ts DIR > expected.rofl
//
// Every URL a fixture names is /r/<id>/..., <id> the element's id, so a request says which element made it; a script
// served from there says it ran (run_script), and a request that loads a document, the page's or a frame's, navigates.
// A page is
//   load   opened: what its elements fetch as it loads (and a frame or the page navigated)
//   view   then scrolled to its end: what waited until it was seen (loading=lazy)
//   user   each element with an id clicked, in a page of its own opened anew: what the click made happen
// expect(El, E, When): the element El ("page.html#id") made E (net_request, navigate, run_script) when; quiet(El): an element
// with an id that made nothing happen at all.
import { createServer } from 'node:http';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const dir = process.argv[2];
const types: Record<string, string> = { css: 'text/css', js: 'text/javascript', png: 'image/png', html: 'text/html', webm: 'video/webm', ogg: 'audio/ogg', xml: 'application/xml', txt: 'text/plain' };
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=', 'base64');
const server = createServer((req, res) => {
  const path = (req.url ?? '/').split('?')[0];
  const ext = path.split('.').pop() ?? '';
  if (path.startsWith('/r/')) {
    res.writeHead(200, { 'content-type': types[ext] ?? 'text/plain' });
    const id = path.split('/')[2];
    res.end(ext === 'png' ? png : ext === 'html' ? '<p>a page</p>' : ext === 'js' ? `console.log('ran:${id}')` : '');
    return;
  }
  try {
    const body = readFileSync(join(dir, path));
    res.writeHead(200, { 'content-type': 'text/html' });
    res.end(body);
  } catch {
    res.writeHead(404);
    res.end();
  }
});
await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${(server.address() as { port: number }).port}`;
const browser = await chromium.launch();
const seen = new Set<string>();
const facts: string[] = [];
const say = (page: string, id: string, e: string, when: string) => {
  const f = `expect("${page}#${id}", ${e}, ${when}).`;
  seen.add(`${page}#${id}`);
  if (!facts.includes(f)) facts.push(f);
};
const settle = (p: any) => p.waitForLoadState('networkidle').catch(() => {}).then(() => p.waitForTimeout(300));

function watch(p: any, page: string, when: () => string) {
  p.on('request', (r: any) => {
    const m = new URL(r.url()).pathname.match(/^\/r\/([^/]+)\//);
    if (!m) return;
    say(page, m[1], r.isNavigationRequest() ? 'navigate' : 'net_request', when());
  });
  p.on('download', (d: any) => {
    const m = new URL(d.url()).pathname.match(/^\/r\/([^/]+)\//);
    if (m) say(page, m[1], 'net_request', when());
  });
  p.on('console', (msg: any) => {
    const m = msg.text().match(/^ran:(.+)$/);
    if (m) say(page, m[1], 'run_script', when());
  });
}

const pages = readdirSync(dir).filter((f) => f.endsWith('.html')).sort();
for (const page of pages) {
  const p = await browser.newPage({ viewport: { width: 800, height: 600 } });
  let when = 'load';
  watch(p, page, () => when);
  await p.goto(`${base}/${page}`);
  await settle(p);
  when = 'view';
  await p.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  await settle(p);
  const ids: string[] = await p.evaluate(() => [...document.querySelectorAll('[id]')].map((e) => e.id));
  await p.close();
  for (const id of ids) {
    const q = await browser.newPage({ viewport: { width: 800, height: 600 }, acceptDownloads: true });
    await q.goto(`${base}/${page}`, { waitUntil: 'load' });
    watch(q, page, () => 'user');
    const shown = await q.evaluate((i: string) => {
      const e = document.getElementById(i)!;
      const r = e.getBoundingClientRect();
      return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== 'hidden';
    }, id);
    if (shown) {
      await q.click(`#${id}`, { timeout: 2000, force: true }).catch(() => {});
      await q.waitForTimeout(400);
    }
    await q.close();
  }
  for (const id of ids) if (!seen.has(`${page}#${id}`)) facts.push(`quiet("${page}#${id}").`);
}
await browser.close();
server.close();
// a click that only repeats what the element did as it loaded or came into view (a lazy image the click scrolls to)
const before = (f: string) => ['load', 'view'].some((w) => facts.includes(f.replace(', user).', `, ${w}).`)));
console.log(facts.filter((f) => !(f.endsWith(', user).') && before(f))).sort().join('\n'));
