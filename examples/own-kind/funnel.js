// The funnel: a picture kind ROFL does not ship, brought by this page. It gets the view `draw funnel` collected: the facts of the
// relations funnel.rofl.md names (stage, stage_order), each stage a mark with its label and tags, and the colour of each tag.
const SVG = 'http://www.w3.org/2000/svg';

export const funnel = {
  kind: 'funnel',
  mount(el, view, hooks, detail) {
    const arg = (rel, id) => view.facts.find((f) => f.rel === rel && f.args[0] === id)?.args[1];
    const stages = Object.keys(view.marks).map((id) => ({ id, n: Number(arg('stage', id)), i: Number(arg('stage_order', id)) }))
      .filter((s) => Number.isFinite(s.n)).sort((a, b) => a.i - b.i);
    const top = Math.max(...stages.map((s) => s.n), 1), W = 560, H = 54, gap = 6;
    const svg = document.createElementNS(SVG, 'svg');
    svg.setAttribute('viewBox', `0 0 ${W} ${stages.length * (H + gap)}`);
    svg.style.cssText = 'width:100%;max-width:640px;display:block;margin:12px auto;font-family:var(--p-mono)';
    stages.forEach((s, k) => {
      const m = view.marks[s.id], next = stages[k + 1]?.n ?? s.n * 0.8;
      const w1 = (W - 160) * s.n / top, w2 = (W - 160) * next / top, x = (W - 160) / 2, y = k * (H + gap);
      const colour = m.tags.map((t) => view.colours?.[t]).find(Boolean);
      const g = document.createElementNS(SVG, 'g');
      g.dataset.mark = s.id;
      g.style.cursor = 'pointer';
      g.innerHTML = `<path d="M${x - w1 / 2} ${y} L${x + w1 / 2} ${y} L${x + w2 / 2} ${y + H} L${x - w2 / 2} ${y + H} Z" fill="${colour ?? 'var(--p-accent)'}" fill-opacity="${colour ? 0.85 : 0.25}" stroke="var(--p-line)"/>`
        + `<text x="${W - 150}" y="${y + H / 2 - 4}" style="stroke:none;fill:var(--p-fg);font:600 15px var(--p-mono)">${m.label}</text>`
        + `<text x="${W - 150}" y="${y + H / 2 + 14}" style="stroke:none;fill:var(--p-mute);font:13px var(--p-mono)">${s.n.toLocaleString()}${k ? ` · ${Math.round(100 * s.n / stages[k - 1].n)}%` : ''}</text>`;
      svg.append(g);
    });
    el.append(svg);
  },
};
