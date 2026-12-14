// lint_cases.ts — THE ORACLE OF @react's DEPENDENCY RULE, taken from React's own linter: the cases of
// eslint-plugin-react-hooks's exhaustive-deps tests (facebook/react, packages/eslint-plugin-react-hooks/__tests__/
// ESLintRuleExhaustiveDeps-test.js, MIT, Meta), the ones every parser runs and no option changes, each written as
// OUT/src/<case>.jsx, and what the linter says of each in OUT/expected.rofl: lint_case(File) for every case,
// lint_missing(File, Dep) for each dependency it says a hook misses, lint_unstable(File, Name) for each it says makes
// a hook's dependencies change on every render, lint_other(File) where it says another fault first (an unnecessary
// or duplicate dependency, an assignment lost): the linter says a value made anew only of a list with no other fault. The tests call React's hooks by name without
// importing them; each case gets the import of the hooks it calls, as an app has, so that @js resolves them to React.
//
//   node --experimental-strip-types lint_cases.ts TEST_FILE OUT
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [testFile, out] = process.argv.slice(2);
const text = readFileSync(testFile, 'utf8');
const from = text.indexOf('function normalizeIndent');
const to = text.indexOf('\n};\n', text.indexOf('const tests = {')) + 4;
const tests = new Function(`${text.slice(from, to)}; return tests;`)();
const hooks = ['useId', 'useCallback', 'useContext', 'useDebugValue', 'useDeferredValue', 'useEffect', 'useEffectEvent',
  'useImperativeHandle', 'useInsertionEffect', 'useLayoutEffect', 'useMemo', 'useOptimistic', 'useSyncExternalStore',
  'useReducer', 'useRef', 'useState', 'useTransition', 'useActionState'];
const said = (e: unknown) => (typeof e === 'string' ? e : (e as { message: string }).message);
const missing = (c: { errors?: unknown[] }) => (c.errors ?? []).flatMap((e) => {
  const m = /^React Hook [\w.]+ has (?:a )?missing dependenc(?:y|ies): (.*?)\. Either/.exec(said(e));
  return m ? [...m[1].matchAll(/'([^']+)'/g)].map((x) => x[1]) : [];
});
const unstable = (c: { errors?: unknown[] }) => (c.errors ?? []).flatMap((e) => {
  const m = /^The '([^']+)' [\w ]+ (?:makes|could make) the dependencies of/.exec(said(e));
  return m ? [m[1]] : [];
});
mkdirSync(join(out, 'src'), { recursive: true });
const q = (s: string) => JSON.stringify(s);
const rows: string[] = [];
let n = 0;
for (const c of [...tests.valid, ...tests.invalid]) {
  if (c.options || c.settings) continue;
  const code: string = c.code;
  const declared = (h: string) => new RegExp(`(function|const|let|var)\\s+${h}\\b`).test(code);
  const used = hooks.filter((h) => new RegExp(`\\b${h}\\b`).test(code) && !declared(h));
  const head = [used.length ? `import { ${used.join(', ')} } from 'react';` : '',
    /\bReact\./.test(code) && !declared('React') ? `import * as React from 'react';` : ''].filter(Boolean).join('\n');
  const f = `c${String(++n).padStart(3, '0')}.jsx`;
  writeFileSync(join(out, 'src', f), `${head}${head ? '\n' : ''}${code.trim()}\n`);
  const other = (c.errors ?? []).some((e: unknown) => !/missing dependenc|the dependencies of/.test(said(e)));
  rows.push(`lint_case(${q(f)}).`, ...(other ? [`lint_other(${q(f)}).`] : []), ...[...new Set(missing(c))].map((d) => `lint_missing(${q(f)}, ${q(d)}).`),
    ...[...new Set(unstable(c))].map((d) => `lint_unstable(${q(f)}, ${q(d)}).`));
}
writeFileSync(join(out, 'expected.rofl'), `-- expected.rofl — what React's linter says of each case of src/ (eslint-plugin-react-hooks, exhaustive-deps): written by
--   node --experimental-strip-types domains/cs/software/code/react/scanner/lint_cases.ts ESLintRuleExhaustiveDeps-test.js examples/react/deps
-- The cases of src/ are those tests' code (facebook/react, Meta Platforms, Inc., MIT license), with the import added.
edb(lint_case). edb(lint_missing). edb(lint_unstable). edb(lint_other).
${rows.join('\n')}
`);
console.log(`${n} cases`);
