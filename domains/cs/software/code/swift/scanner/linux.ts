// linux.ts — A SWIFT FILE AS THE COMPILER SEES IT ON LINUX: each `#if` / `#elseif` / `#else` / `#endif` is decided for
// x86_64 Linux with glibc and the toolchain's own modules, the branches not taken blanked with their directive lines,
// line numbers kept. What a condition names and nobody defines is false, as the compiler has it.
const yes = new Set([
  'os(Linux)', 'arch(x86_64)', '_endian(little)', '_pointerBitWidth(_64)', '_runtime(_Native)', '_runtime(_multithreaded)',
  'canImport(Glibc)', 'canImport(SwiftGlibc)', 'canImport(FoundationEssentials)', 'canImport(FoundationInternationalization)',
  'canImport(Foundation)', 'canImport(_FoundationICU)', 'canImport(_FoundationCShims)', 'canImport(_FoundationCollections)',
  'canImport(Dispatch)', 'canImport(Synchronization)', 'canImport(CoreFoundation)', 'canImport(_CFURLSessionInterface)',
  'canImport(FoundationNetworking)', 'canImport(SwiftShims)',
  'DEPLOYMENT_RUNTIME_SWIFT',
  // the library's options on by default (stdlib/cmake/modules/StdlibOptions.cmake), and Dispatch as Linux's executor
  'SWIFT_ENABLE_REFLECTION', 'SWIFT_STDLIB_HAS_COMMANDLINE', 'SWIFT_STDLIB_HAS_STDIN', 'SWIFT_STDLIB_HAS_ENVIRON',
  'SWIFT_CONCURRENCY_USES_DISPATCH',
]);
const no = new Set(['$Embedded', 'hasFeature(Embedded)']);
const atom = (a: string) => {
  if (a === 'true') return true;
  if (a === 'false' || no.has(a)) return false;
  if (yes.has(a)) return true;
  if (/^(compiler|swift)\(/.test(a)) return true;
  if (/^hasFeature\(|^\$/.test(a)) return true;
  return false;
};
export const decide = (cond: string): boolean => {
  const toks = cond.replace(/\/\/.*$/, '').match(/&&|\|\||!|\(|\)|[$\w]+\s*\([^()]*\)|[$\w]+/g) ?? [];
  let i = 0;
  const or = (): boolean => { let v = and(); while (toks[i] === '||') { i++; const r = and(); v = v || r; } return v; };
  const and = (): boolean => { let v = un(); while (toks[i] === '&&') { i++; const r = un(); v = v && r; } return v; };
  const un = (): boolean => {
    const t = toks[i++];
    if (t === '!') return !un();
    if (t === '(') { const v = or(); i++; return v; }
    return atom((t ?? 'false').replace(/\s+/g, ''));
  };
  return or();
};
export const linux = (text: string): string => {
  const lines = text.split('\n');
  // a frame: whether its outer frame is live, whether a branch of it was taken, whether the current branch is live
  const stack: { outer: boolean; taken: boolean; live: boolean }[] = [];
  const live = () => stack.length === 0 || stack[stack.length - 1].live;
  for (let n = 0; n < lines.length; n++) {
    const m = /^\s*#(if|elseif|else|endif)\b(.*)$/.exec(lines[n]);
    if (m) {
      const [, d, rest] = m;
      if (d === 'if') { const outer = live(); const v = outer && decide(rest); stack.push({ outer, taken: v, live: v }); }
      else if (d === 'elseif') { const f = stack[stack.length - 1]; const v = f.outer && !f.taken && decide(rest); f.live = v; f.taken ||= v; }
      else if (d === 'else') { const f = stack[stack.length - 1]; f.live = f.outer && !f.taken; f.taken = true; }
      else stack.pop();
      lines[n] = '';
    } else if (!live()) lines[n] = '';
  }
  return silgen(lines).join('\n');
};
// `@_silgen_name("swift_get_time") func _getTime(..)` with no body is a function the runtime's C++ defines under that
// name: it is given the body that calls it, so that the call meets what the table says of the name, or stays open
const silgen = (lines: string[]): string[] => {
  for (let n = 0; n < lines.length; n++) {
    const m = /@_silgen_name\("([\w$]+)"\)/.exec(lines[n]);
    if (!m) continue;
    let k = n;
    while (k < lines.length && !/\bfunc\b/.test(k === n ? lines[k].slice(m.index + m[0].length) : lines[k])) k++;
    let depth = 0, open = false, end = -1;
    for (; k < lines.length && end < 0; k++) {
      if (lines[k].includes('{')) break;
      for (const ch of lines[k]) { if (ch === '(') { depth++; open = true; } else if (ch === ')') depth--; }
      if (open && depth === 0) end = k;
    }
    if (end < 0) continue;
    while (end + 1 < lines.length && /^\s*(->|throws|async|where|rethrows)/.test(lines[end + 1])) end++;
    if (end + 1 < lines.length && lines[end + 1].trim().startsWith('{')) continue;
    if (lines[end].includes('{')) continue;
    lines[end] += ` { ${m[1]}() }`;
    n = end;
  }
  return lines;
};
