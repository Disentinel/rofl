// values.ts — what V8 showed at every expression of code nobody marked: the files are rewritten so that each expression
// says its value (`$V$(id, x)`, the text of the program never moved), and the values stand as facts at the nodes the
// model names. `instrument(text)` and `rows(places, log, tree)` are used by v8.ts; values.cjs is `$V$` itself.
import * as fs from 'node:fs';
import ts from 'typescript';

const K = ts.SyntaxKind;
const KINDS: [(n: ts.Node) => boolean, string][] = [
  [ts.isPropertyAccessExpression, 'static_member_expression'], [ts.isElementAccessExpression, 'computed_member_expression'],
  [ts.isCallExpression, 'call_expression'], [ts.isTemplateExpression, 'template_literal'], [ts.isConditionalExpression, 'conditional_expression'],
  [ts.isAwaitExpression, 'await_expression'], [ts.isTypeOfExpression, 'unary_expression'], [ts.isPrefixUnaryExpression, 'unary_expression'],
  [ts.isTaggedTemplateExpression, 'tagged_template_expression'], [(n) => n.kind === K.ThisKeyword, 'this_expression'],
  [ts.isBinaryExpression, 'binary_expression'], [ts.isIdentifier, 'identifier_reference'],
];
const kindOf = (n: ts.Node): string | undefined => {
  if (ts.isBinaryExpression(n)) {
    const o = n.operatorToken.kind;
    if (o === K.CommaToken || (o >= K.FirstAssignment && o <= K.LastAssignment)) return undefined;
    if (o === K.AmpersandAmpersandToken || o === K.BarBarToken || o === K.QuestionQuestionToken) return 'logical_expression';
  }
  if (ts.isPrefixUnaryExpression(n) && (n.operator === K.PlusPlusToken || n.operator === K.MinusMinusToken)) return undefined;
  return KINDS.find(([is]) => is(n))?.[1];
};
const links = (n: ts.Node): n is ts.PropertyAccessExpression => ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n) || ts.isCallExpression(n) || ts.isNonNullExpression(n);
const optional = (n: ts.Node): boolean => { for (let e: any = n; links(e); e = (e as any).expression) if ((e as any).questionDotToken) return true; return false; };

/** An expression whose value is read here: no place written to, no name of a member, no callee with its receiver. */
function read(n: ts.Node): boolean {
  const p = n.parent as any;
  if (ts.isIdentifier(n)) {
    if (!ts.isExpression(n) || (p.name === n && !ts.isShorthandPropertyAssignment(p)) || p.propertyName === n || p.label === n) return false;
    if (ts.isShorthandPropertyAssignment(p) || ts.isExportSpecifier(p) || ts.isExportAssignment(p) || ts.isMetaProperty(p) || ts.isTypeNode(p)) return false;
    if (ts.isTypeOfExpression(p) || n.text === 'eval' || n.text === 'undefined') return false;
    if (ts.isFunctionLike(p) && p.name === n) return false;
  }
  if ((n as any).expression?.kind === K.ImportKeyword || (n as any).expression?.kind === K.SuperKeyword && ts.isCallExpression(n)) return false;
  let out: ts.Node = n;
  while (ts.isParenthesizedExpression(out.parent)) out = out.parent;
  const q = out.parent as any;
  if (links(q) && q.expression === out && (links(n) && (ts.isCallExpression(q) || optional(n)) || ts.isIdentifier(n) && ts.isCallExpression(q) && ['require', 'super'].includes(n.text))) return false;
  for (let c: any = out; links(c.parent) && c.parent.expression === c || ts.isNewExpression(c.parent); c = c.parent) if (ts.isNewExpression(c.parent) && (c.parent as any).expression === c) return false;
  if (ts.isTaggedTemplateExpression(q) && q.tag === out && links(n)) return false;
  if (ts.isDeleteExpression(q) || ts.isPrefixUnaryExpression(q) && q.operator >= K.PlusPlusToken && q.operator <= K.MinusMinusToken || ts.isPostfixUnaryExpression(q)) return false;
  if ((ts.isForInStatement(q) || ts.isForOfStatement(q)) && q.initializer === out) return false;
  if (ts.isHeritageClause(q.parent ?? q) || ts.isDecorator(q)) return false;
  return !target(out);
}
/** On the left of an assignment, a pattern included. */
function target(n: ts.Node): boolean {
  const p = n.parent as any;
  if (ts.isBinaryExpression(p) && p.operatorToken.kind >= K.FirstAssignment && p.operatorToken.kind <= K.LastAssignment && p.left === n) return true;
  if ((ts.isForInStatement(p) || ts.isForOfStatement(p)) && p.initializer === n) return true;
  if (ts.isPropertyAssignment(p) && p.initializer === n || ts.isShorthandPropertyAssignment(p)) return target(p.parent);
  if (ts.isArrayLiteralExpression(p) || ts.isSpreadElement(p) || ts.isSpreadAssignment(p) || ts.isObjectLiteralExpression(p)) return target(p);
  return false;
}

export interface Place { file: string; at: number; kind: string; deep: number; line: number; col: number }

export function instrument(text: string, file: string, places: Place[]): string {
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, /\.[mc]?ts$/.test(file) ? ts.ScriptKind.TS : ts.ScriptKind.JSX);
  if ((sf as any).parseDiagnostics.length) return text;
  const put: { p: number; t: string; o: number; i: number }[] = [];
  const deep = (n: ts.Node, s: number, k: string): number => {
    let d = 0;
    ts.forEachChild(n, (c) => { if (c.getStart(sf) === s) d = Math.max(d, deep(c, s, k)); });
    return d + (kindOf(n) === k ? 1 : 0);
  };
  const visit = (n: ts.Node): void => {
    if (ts.isTypeNode(n) && !ts.isExpressionWithTypeArguments(n) || ts.isImportDeclaration(n) || ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n)) return;
    const k = kindOf(n);
    if (k && read(n)) {
      const s = n.getStart(sf), { line, character } = sf.getLineAndCharacterOfPosition(s);
      const i = places.push({ file, at: s, kind: k, deep: deep(n, s, k), line: line + 1, col: character + 1 }) - 1;
      put.push({ p: s, t: `$V$(${i},`, o: 1, i: put.length });
      ts.forEachChild(n, visit);
      put.push({ p: n.end, t: ')', o: 0, i: put.length });
    } else ts.forEachChild(n, visit);
  };
  visit(sf);
  put.sort((a, b) => a.p - b.p || a.o - b.o || a.i - b.i);
  let out = '', last = 0;
  for (const e of put) { out += text.slice(last, e.p) + e.t; last = e.p; }
  out += text.slice(last);
  const bad = (ts.createSourceFile(file, out, ts.ScriptTarget.Latest, false, /\.[mc]?ts$/.test(file) ? ts.ScriptKind.TS : ts.ScriptKind.JSX) as any).parseDiagnostics;
  if (bad.length) throw new Error(`${file}: ${ts.flattenDiagnosticMessageText(bad[0].messageText, ' ')} at ${out.slice(Math.max(0, bad[0].start - 60), bad[0].start + 30)}`);
  return out;
}

/** The node of the model's tree at each place: of its kind, the `deep`-th that starts there, counted from within. */
export function nodes(places: Place[], tree: string): (string | undefined)[] {
  const kind = new Map<string, string>(), file = new Map<string, string>(), start = new Map<string, number>(), kids = new Map<string, string[]>();
  for (const l of tree.split('\n')) {
    let m;
    if ((m = /^node\[ast_oxc\]\((\S+), (\w+), "(.*)"\)\.$/.exec(l))) { kind.set(m[1], m[2]); file.set(m[1], m[3]); }
    else if ((m = /^start\[ast_oxc\]\((\S+), (\d+)\)\.$/.exec(l))) start.set(m[1], +m[2]);
    else if ((m = /^child\[ast_oxc\]\((\S+), \w+, \d+, (\S+)\)\.$/.exec(l))) kids.set(m[1], [...(kids.get(m[1]) ?? []), m[2]]);
  }
  const same = (k: string) => (k === 'private_field_expression' ? 'static_member_expression' : k);
  const deep = (n: string, k: string): number => Math.max(0, ...(kids.get(n) ?? []).filter((c) => start.get(c) === start.get(n)).map((c) => deep(c, k))) + (same(kind.get(n)!) === k ? 1 : 0);
  const at = new Map<string, string>();
  for (const [n, k] of kind) if (KINDS.some(([, x]) => x === same(k)) || k === 'logical_expression') at.set(`${file.get(n)} ${start.get(n)} ${same(k)} ${deep(n, same(k))}`, n);
  return places.map((p) => at.get(`${p.file} ${p.at} ${p.kind} ${p.deep}`));
}
