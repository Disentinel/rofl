const seen = new Map();
globalThis.sink = function (v) {
  const st = new Error().stack.split('\n')[2] || '';
  const m = st.match(/([^/\\(]+\.js):(\d+):\d+/);
  if (!m) return v;
  const k = m[1] + ':' + m[2];
  if (!seen.has(k)) seen.set(k, new Set());
  const t = typeof v;
  seen.get(k).add(t === 'string' ? JSON.stringify(v) : (t === 'number' || t === 'boolean') ? String(v) : '<' + t + '>');
  return v;
};
process.on('exit', () => { const o = {}; for (const [k, s] of seen) o[k] = [...s]; require('fs').writeFileSync(process.env.SEEN, JSON.stringify(o)); });
