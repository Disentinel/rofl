// values.cjs — `$V$(id, x)` is x, and is remembered: at most FEW values of a place, a place with more says nothing more.
const fs = require('node:fs'), path = require('node:path');
const FEW = 8, seen = [], many = new Set();
const spelt = (v) => {
  switch (typeof v) {
    case 'function': return 'fn';
    case 'object': return v === null ? 'null' : v instanceof Promise ? 'promise' : 'object';
    case 'string': return v.length <= 80 && /^[\t\n\x20-\x7e]*$/.test(v) ? JSON.stringify(v) : 'long';
    case 'number': return Number.isNaN(v) ? 'nan' : !Number.isFinite(v) ? (v > 0 ? 'infinity' : 'neg_infinity') : Number.isInteger(v) ? (Math.abs(v) < 2 ** 53 ? String(v === 0 ? 0 : v) : 'long') : `float("${v}")`;
    case 'symbol': return 'symbol';
    case 'bigint': return `bigint("${v}")`;
    default: return String(v);
  }
};
const say = (i, v) => {
  const s = seen[i] ??= new Set();
  if (s.size < FEW) s.add(spelt(v)); else if (!s.has(spelt(v))) many.add(i);
  return v;
};
Object.defineProperty(globalThis, '$V$', { value: say, writable: false, enumerable: false });
process.on('exit', () => {
  let out = '';
  seen.forEach((s, i) => { for (const v of s) if (v !== 'long') out += `${i}\t${v}\n`; if (many.has(i) || s.has('long')) out += `${i}\t*\n`; });
  if (out) fs.writeFileSync(path.join(process.env.ROFL_RECORD, `${process.pid}-${require('node:worker_threads').threadId}`), out);
});
