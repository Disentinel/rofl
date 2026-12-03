// A kind of a notebook's own that the page has no picture for and that is drawn like no shipped kind: each mark a card, the facts about it in
// it. A page draws the kind itself by registering a picture of that name (pictures.ts `register`, workbench/embed.ts `mount(el, t, { pictures })`).
import { owned } from '../../notebook/draw-own.ts';
import { esc, tagsOf, type Picture } from './picture.ts';

export const pictures: Picture[] = [{
  kind: 'own',
  mount(el, v) {
    const cards = owned(v).map((m) => `<div class="own-card ${esc(tagsOf(v, m.id).join(' '))}" data-mark="${esc(m.id)}"><b>${esc(m.label)}</b>${m.facts.map((f) => `<div class="mute">${esc(f)}</div>`).join('')}</div>`);
    el.innerHTML = `<div class="own-cards" style="display:flex;flex-wrap:wrap;gap:8px;padding:10px">${cards.join('') || `<div class="mute">nothing of the kind ${esc(v.own ?? '')} to draw</div>`}</div>`;
    for (const c of el.querySelectorAll<HTMLElement>('.own-card')) c.style.cssText = 'border:1px solid var(--rofl-mark-edge, var(--p-line));background:var(--rofl-mark-face, var(--p-panel));border-radius:6px;padding:6px 10px;cursor:pointer;font-size:13px';
  },
}];
