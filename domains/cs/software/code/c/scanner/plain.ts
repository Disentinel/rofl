// plain.ts — C SAID PLAINLY for a grammar that runs no preprocessor, every line where it was: a function-like macro is a
// function that calls what its text calls and names the standard streams its text names; attributes and qualifiers go;
// of a conditional the part Linux builds (the first, or the `#else` of a part only another system builds).
const notCall = /^(if|while|for|switch|return|sizeof|do|defined|__typeof__|typeof|_Alignof|__attribute__|__asm__|asm|_Generic|alignof|static_assert)$/;
// C, said plainly, every line where it was
export const plainC = (t: string) => t
  .replace(/^[ \t]*#[ \t]*define[ \t]+(\w+)(\(([^)]*)\))?((?:[^\n]*\\\r?\n)*[^\n]*)/gm, (_, name: string, _p, params: string | undefined, body: string) => {
    const nl = '\n'.repeat(body.split('\n').length - 1);
    if (params === undefined) return nl;
    const calls = [...new Set([...body.matchAll(/\b([A-Za-z_]\w*)\s*\(/g)].map(m => m[1]))].filter(c => !notCall.test(c));
    const names = [...new Set([...body.matchAll(/\b(stdout|stderr|stdin|STD(?:OUT|ERR|IN)_FILENO)\b/g)].map(m => m[1]))];
    return `static void ${name}(void) { ${[...calls.map(c => `${c}();`), ...names.map(n => `${n};`)].join(' ')} }` + nl;
  })
  .replace(/\b(_GL_ATTRIBUTE_\w+|ATTRIBUTE_\w+|_GL_ARG_NONNULL|_GL_INLINE|_GL_EXTERN_INLINE|NODISCARD|MAYBE_UNUSED|DEPRECATED|_Noreturn|__attribute__)\s*(\((?:[^()]|\([^()]*\))*\))?/g, '')
  .replace(/\b(__restrict|restrict|__inline__|__inline|_GL_UNUSED|UNUSED|INLINE|SHELL_VAR_ARGS)\b/g, '')
  ;
// a part only another system builds (`#if defined (O_XATTR)`, `#ifdef _WIN32`): its lines blank, its `#else` kept;
// of any other conditional the first part is kept, except one only a build option the sources never define switches on,
// where `unset` (a library's scan) says so
const notLinux = /^(__cplusplus|O_XATTR|_WIN32|__WIN32__|WIN32|__CYGWIN__|__MSDOS__|__DJGPP__|__EMX__|__OS2__|_AIX|__hpux|__sun|__APPLE__|__NetBSD__|__OpenBSD__|__FreeBSD__|__QNX__|__minix|__ANDROID__|MSDOS|VMS|__VMS)$/;
export const linuxOnly = (t: string, unset: (name: string) => boolean = () => false, set: (name: string) => boolean = () => false) => {
  const out: string[] = [];
  const stack: { off: boolean; mine: boolean }[] = [];
  const off = () => stack.some(s => s.off);
  for (const l of t.split('\n')) {
    const m = /^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b(.*)$/.exec(l);
    if (m) {
      const [, d, rest] = m;
      if (d === 'if' || d === 'ifdef' || d === 'ifndef') {
        const names = [...rest.matchAll(/[A-Za-z_]\w*/g)].map(x => x[0]).filter(x => x !== 'defined');
        // `A && B` is off where one of its terms, said as it is, is off
        const term = (s: string) => /^\s*(?:defined\s*\(?\s*)?(\w+)\s*\)?\s*$/.exec(s)?.[1];
        const offTerm = (x?: string) => x !== undefined && x !== '0' && (notLinux.test(x) || unset(x)) || x === '0';
        const mine = d === 'ifndef' ? names.length === 1 && set(names[0]) : (/^\s*0\s*(\/[*/].*)?$/.test(rest) ||
          names.length > 0 && !/[!&]/.test(rest) && names.every(x => notLinux.test(x) || unset(x)) ||
          !/\|\|/.test(rest) && /&&/.test(rest) && rest.replace(/\/[*/].*$/, '').split('&&').some(s => offTerm(term(s))));
        stack.push({ off: mine, mine });
        out.push('');
        continue;
      }
      const top = stack[stack.length - 1];
      if (top) {
        // of a part another system builds, the `#else`; of any other, the first part alone, so that the grammar reads
        // one consistent text (a branch of an initializer or a signature twice is no C)
        if (d === 'else' || d === 'elif') top.off = !top.mine;
        if (d === 'elif' && top.mine) top.mine = false;
        if (d === 'endif') stack.pop();
        out.push('');
        continue;
      }
    }
    out.push(off() ? '' : l);
  }
  return out.join('\n');
};
