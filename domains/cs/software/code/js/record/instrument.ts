// instrument.ts DIR SITES GLOB... — rewrites in place the files of DIR a GLOB names (`!GLOB` takes out) so that a run of them says which
// function each call entered, which `try` took each `throw`, and through which functions the outside was reached
// (runtime.cjs). Text is only inserted, never a line, so a stack trace, an error message and TypeScript all stand.
// SITES gets a line per id: kind, file, offset, the offset of the name called, line, and how
// many calls its callee is (`f(a)(b)`).
import * as fs from 'node:fs';
import * as path from 'node:path';
import ts from 'typescript';

const [dir, sites, ...globs] = process.argv.slice(2);
const K = ts.SyntaxKind;
const said: string[] = [];
const id = (...r: (string | number)[]) => said.push(r.join('\t')) - 1;

export function instrument(text: string, rel: string): string {
  const kind = /\.tsx$/.test(rel) ? ts.ScriptKind.TSX : /\.[mc]?ts$/.test(rel) ? ts.ScriptKind.TS : ts.ScriptKind.JSX;
  const sf = ts.createSourceFile(rel, text, ts.ScriptTarget.Latest, true, kind);
  const first: [number, string][] = [], open: [number, string][] = [], close: [number, string][] = [];
  const line = (p: number) => sf.getLineAndCharacterOfPosition(p).line + 1;
  const wrap = (n: ts.Node, a: string, kids: () => void, b: string) => { open.push([n.getStart(sf), a]); kids(); close.push([n.end, b]); };
  const kids = (n: ts.Node) => ts.forEachChild(n, visit);
  /** After the directives of a body: `'use strict'` stays first. */
  const top = (ss: ts.NodeArray<ts.Statement>, start: number) => {
    let p = start;
    for (const s of ss) { if (!(ts.isExpressionStatement(s) && ts.isStringLiteral(s.expression))) break; p = s.end; }
    return p;
  };
  const strict = (b: ts.Node) => ts.isBlock(b) && top(b.statements, -1) >= 0;
  const optional = (n: ts.Node): boolean => {
    for (let e: any = n; e; e = e.expression) {
      if (e.questionDotToken) return true;
      if (!(ts.isPropertyAccessExpression(e) || ts.isElementAccessExpression(e) || ts.isCallExpression(e) || ts.isNonNullExpression(e))) return false;
    }
    return false;
  };
  const inChain = (n: ts.Node) => {
    const p: any = n.parent;
    return p && (ts.isPropertyAccessExpression(p) || ts.isElementAccessExpression(p) || ts.isCallExpression(p) || ts.isNonNullExpression(p)) && p.expression === n && optional(n);
  };

  /** `f(a)(b)`: both calls start at one place and call one name; the outer is 1 deep. */
  const depth = (n: ts.CallExpression | ts.NewExpression): number => (ts.isCallExpression(n.expression) ? depth(n.expression) + 1 : 0);

  function call(n: ts.CallExpression | ts.NewExpression) {
    const c = n.expression;
    const skip = c.kind === K.ImportKeyword || (ts.isIdentifier(c) && (c.text === 'require' || c.text === 'eval'));
    if (skip) return kids(n);
    const name = ts.isPropertyAccessExpression(c) ? c.name : ts.isElementAccessExpression(c) ? c.argumentExpression : c;
    const i = id(ts.isNewExpression(n) ? 'new' : 'call', rel, n.getStart(sf), name.getStart(sf), line(name.getStart(sf)), depth(n));
    const arg = `...$R$.c(${i},${frame})`;
    const body = () => {
      kids(n);
      const a = n.arguments;
      if (!a) close.push([n.end, `(${arg})`]);
      else close.push([n.end - 1, a.length && !a.hasTrailingComma ? `,${arg}` : arg]);
    };
    if (c.kind === K.SuperKeyword || inChain(n)) body();
    else wrap(n, '$R$.r(', body, `,${frame})`);
  }

  /** Where a function starts without `export default`, and without a comment after it (`export /*@__NO_SIDE_EFFECTS__*\/ function`). */
  const bare = (n: ts.FunctionLikeDeclaration) => {
    const m = (n as any).modifiers as ts.ModifierLike[] | undefined, a = m?.find((x) => x.kind === K.AsyncKeyword);
    return a ? a.getStart(sf) : m?.length ? (ts as any).skipTrivia(text, m[m.length - 1].end) : n.getStart(sf);
  };
  let frame = '$f';
  function fn(n: ts.FunctionLikeDeclaration) {
    const b = n.body!;
    const own = ts.isMethodDeclaration(n) || ts.isConstructorDeclaration(n) || ts.isAccessor(n);
    // oxc starts the function of a method at its type parameters or its parenthesis
    const paren = own ? text.indexOf('(', Math.max((n as any).name?.end ?? n.getStart(sf), n.getStart(sf))) : bare(n);
    const at = own && n.typeParameters?.length ? text.lastIndexOf('<', n.typeParameters.pos) : paren;
    const what = ts.isAccessor(n) ? 'accessor' : (n as any).asteriskToken ? 'generator' : ts.isConstructorDeclaration(n) ? 'constructor' : 'function';
    const i = id(what, rel, at, n.getStart(sf), line(n.getStart(sf)));
    const gen = !!(n as any).asteriskToken, ps = n.parameters;
    const slot = gen && !strict(b) && !ps.some((p) => p.dotDotDotToken);
    const derived = ts.isConstructorDeclaration(n) && !!(n.parent as ts.ClassLikeDeclaration).heritageClauses?.some((h) => h.token === K.ExtendsKeyword);
    // a field's value is moved by tsc into the constructor, where it must still see the frame around the class
    const outer = frame, mine = ts.isConstructorDeclaration(n) ? `$f${i}` : '$f';
    const enter = `const ${mine}=$R$.${gen ? 'b' : 'e'}(${i}${gen ? (slot ? ',$p' : ',null') : ''});`;
    if (n.name && ts.isComputedPropertyName(n.name)) visit(n.name);
    ps.forEach(visit);
    // `get({ _: instance }, key)`: the pattern may run a getter, so the function is entered at the first name it reads
    const pat = ps.map((p) => p.name).find((x): x is ts.ObjectBindingPattern => ts.isObjectBindingPattern(x) && !!x.elements.length && !x.elements[0].dotDotDotToken);
    if (pat) {
      const { propertyName: k, name } = pat.elements[0], early = `$R$.h(${i},`;
      if (!k) open.push([name.getStart(sf), `[${early}${JSON.stringify((name as ts.Identifier).text)})]:`]);
      else if (ts.isComputedPropertyName(k)) wrap(k.expression, early, () => {}, ')');
      else wrap(k, `[${early}${ts.isIdentifier(k) ? '"' : ''}`, () => {}, `${ts.isIdentifier(k) ? '"' : ''})]`);
    }
    if (slot) { const e = ps.length ? ps[ps.length - 1].end : -1; close.push([ps.length ? (ps.hasTrailingComma ? ps.end : e) : ps.pos, `${ps.length && !ps.hasTrailingComma ? ',' : ''}$p=$R$.g(${i})`]); }
    frame = mine;
    if (ts.isBlock(b)) {
      // in TypeScript what a compiler puts after `super(..)` (a field, a parameter property) wants it at the root of the body
      const above = derived && kind !== ts.ScriptKind.JSX ? b.statements.find((s) => ts.isExpressionStatement(s) && ts.isCallExpression(s.expression) && s.expression.expression.kind === K.SuperKeyword) : undefined;
      first.push([top(b.statements, b.getStart(sf) + 1), above ? `;${enter}` : `;${enter}try{`]);
      b.statements.forEach(visit);
      if (above) close.push([above.end, ';try{']);
      close.push([b.end - 1, `}finally{$R$.x(${frame})}`]);
    } else wrap(b, `{${enter}try{return (`, () => visit(b), ')}finally{$R$.x($f)}}');
    frame = outer;
  }

  const inParams = (n: ts.Node): boolean => {
    for (let p: ts.Node = n; p; p = p.parent) { if (ts.isParameter(p)) return true; if (!ts.isBindingElement(p) && !ts.isObjectBindingPattern(p) && !ts.isArrayBindingPattern(p)) return false; }
    return false;
  };
  function visit(n: ts.Node): void {
    if (ts.isTypeNode(n) && !ts.isExpressionWithTypeArguments(n)) return;
    if (ts.isDecorator(n) || ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n) || ts.isEnumDeclaration(n) || ts.isImportDeclaration(n)) return;
    if ((n as any).modifiers?.some((m: ts.Node) => m.kind === K.DeclareKeyword)) return;
    if (ts.isFunctionLike(n)) { if ((n as any).body) fn(n as ts.FunctionLikeDeclaration); return; }
    if (ts.isCallExpression(n) || ts.isNewExpression(n)) return call(n);
    if (ts.isAwaitExpression(n)) return wrap(n, `$R$.u(${frame},`, () => { wrap(n.expression, `$R$.w(${frame},`, () => visit(n.expression), ')'); }, ')');
    if (ts.isYieldExpression(n)) return wrap(n, `$R$.y(${frame},`, () => { if (n.expression) wrap(n.expression, `$R$.w(${frame},`, () => visit(n.expression!), ')'); }, ')');
    // `for await` waits with no `await` written: `w` stands in the iterator, `u` at each turn and after the last
    if (ts.isForOfStatement(n) && n.awaitModifier) {
      const s = n.statement, whole = !ts.isLabeledStatement(n.parent) && !ts.isIfStatement(n.parent) && !ts.isIterationStatement(n.parent, false);
      visit(n.initializer);
      wrap(n.expression, `$R$.a(${frame},`, () => visit(n.expression), ')');
      if (ts.isBlock(s)) { open.push([s.getStart(sf) + 1, `$R$.u(${frame});`]); visit(s); } else wrap(s, `{$R$.u(${frame});`, () => visit(s), '}');
      if (whole) close.push([n.end, `;$R$.u(${frame});`]);
      return;
    }
    if (ts.isThrowStatement(n)) return wrap(n.expression, `$R$.t(${id('throw', rel, n.getStart(sf), 0, line(n.getStart(sf)))},`, () => visit(n.expression), ')');
    if (ts.isTryStatement(n) && n.catchClause) {
      const c = n.catchClause, v = c.variableDeclaration, i = id('try', rel, n.getStart(sf), c.getStart(sf), line(n.getStart(sf)));
      const plain = v && ts.isIdentifier(v.name);
      visit(n.tryBlock);
      if (!v) open.push([c.getStart(sf) + 'catch'.length, '($e)']);
      if (!v || plain) open.push([c.block.getStart(sf) + 1, `$R$.k(${i},${plain ? v!.name.getText(sf) : '$e'},${frame});`]);
      visit(c.block);
      if (n.finallyBlock) visit(n.finallyBlock);
      return;
    }
    // a default value runs between the call and the body it enters
    if ((ts.isParameter(n) || ts.isBindingElement(n)) && n.initializer && inParams(n)) {
      if (ts.isObjectBindingPattern(n.name) || ts.isArrayBindingPattern(n.name)) visit(n.name);
      return wrap(n.initializer, '$R$.q($R$.p(),', () => visit(n.initializer!), ')');
    }
    kids(n);
  }
  sf.statements.forEach(visit);
  const head = top(sf.statements, ts.getShebang(text)?.length ?? 0);
  open.unshift([head, `${head && text[head - 1] !== '\n' && !/^#!/.test(text) ? ';' : ''}${/^#!/.test(text) ? '\n' : ''}var $f=$R$.m(globalThis);`]);
  // at one place what closes goes before what opens; of two that close the inner one is said first
  const all = [...first.map(([p, t], i) => ({ p, t, o: -1, i })), ...close.map(([p, t], i) => ({ p, t, o: 0, i })), ...open.map(([p, t], i) => ({ p, t, o: 1, i }))].sort((a, b) => a.p - b.p || a.o - b.o || a.i - b.i);
  let out = '', last = 0;
  for (const e of all) { out += text.slice(last, e.p) + e.t; last = e.p; }
  return out + text.slice(last);
}

const not = new Set(globs.filter((g) => g[0] === '!').flatMap((g) => fs.globSync(g.slice(1), { cwd: dir })));
const files = [...new Set(globs.filter((g) => g[0] !== '!').flatMap((g) => fs.globSync(g, { cwd: dir })))].filter((f) => !not.has(f) && !/\.d\.[mc]?ts$/.test(f) && !/(^|\/)node_modules\//.test(f)).sort();
let bad = 0;
for (const f of files) {
  const p = path.join(dir, f), t = fs.readFileSync(p, 'utf8'), n = said.length;
  try {
    const o = instrument(t, f), e = (ts.createSourceFile(f, o, ts.ScriptTarget.Latest, false) as any).parseDiagnostics;
    if (e.length) throw new Error(`${ts.flattenDiagnosticMessageText(e[0].messageText, ' ')} at ${JSON.stringify(o.slice(Math.max(0, e[0].start - 60), e[0].start + 40))}`);
    fs.writeFileSync(p, o);
  } catch (e) { bad++; said.length = n; console.error(`${f}: left as it is, ${(e as Error).message}`); }
}
fs.writeFileSync(sites, said.join('\n') + '\n');
console.error(`${files.length} files, ${said.length} places, ${bad} left as they are`);
