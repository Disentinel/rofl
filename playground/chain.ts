// chain.ts — a value's path above its proof. The engine's `why` writes every premise of every step; a value answer
// (`side_effect_value(Site, F, V)`, `may_be_lit(E, V)`) is read as the few steps its value took. The step a value
// took is the premise that carries the same value, its last argument: one of the value layer (may_be_*, the relations of
// what a file offers, `HOP`) first, else any premise relating something to it (a fact of one argument is about its value, not a
// step of it). The engine's text is read as it is, so both engines give one chain.
// `folded` is the proof with the premises proved by finite failure counted, one line per step, instead of written.
import type { Node } from './host.ts';

type Fact = { key: string; kids: string[] };

/** The facts of a `why` text, each with the facts it rests on, as the engine first wrote them out. */
function factsOf(raw: string): { top: string; facts: Map<string, Fact> } {
  const facts = new Map<string, Fact>(), stack: { ind: number; key: string }[] = [];
  let top = '';
  for (const l of raw.split('\n')) {
    const ind = l.search(/\S/), s = l.trim();
    while (stack.length && stack[stack.length - 1].ind >= ind) stack.pop();
    const m = /^(\w+(?:\[\w+\])?\(.*\))(?:  <= r[0-9a-f]+(?:_v\d+)?(?: @tick \d+)?| \[(axiom|above|past tick)\])$/.exec(s);
    if (!m) { stack.push({ ind, key: '' }); continue; }
    const key = m[1];
    if (!top) top = key;
    const up = stack[stack.length - 1];
    if (up?.key) facts.get(up.key)!.kids.push(key);
    if (!facts.has(key)) facts.set(key, { key, kids: [] });
    stack.push({ ind, key: m[2] === 'above' ? '' : key });
  }
  return { top, facts };
}

const relOf = (k: string) => k.slice(0, k.indexOf('(')).replace(/^nb__/, '').replace(/\[\w+\]$/, '');
const argsOf = (k: string): string[] => k.slice(k.indexOf('(') + 1, -1).match(/"(?:[^"\\]|\\.)*"|[^,]+/g) ?? [];
const HOP = /^(handed_out|open_obj|inst_put|wsum_in|wsum|wthis|wk_in|wkp|wkey|wk|wconst|wruns|class_writes|proto_lookup|mwrite|proto_method|ran_out|made_out|out_inst|ancestor|gen_ret|gen_rlit|export_type|export_lit|whole_export|module_value|contract_pkg|cb_call|cb_arg|cb_fn|called_fn|handed_lit|handed_short|global_open|global_key|mod_open|mod_key|mkey|store_pkey_obj|param_deref|keach|fn_ret_lib|fn_ret|svc_hit|param_sink_at)$/;
// a parameter's input from a call: what the callers hand it, said once at the parameter
const INPUT = /^input_(lit|node)$/;
// where the walk brought its answer; its proof goes from the value back to the place that asked
const WALKED = /^(lit_at|node_at|value_of)$/;
const VALUE = (rel: string) => WALKED.test(rel) || rel.startsWith('may_be') || INPUT.test(rel) || HOP.test(rel);
const NODE = /^n[0-9a-f]{8,16}_[0-9a-z]+$/;
const unq = (s: string) => s.startsWith('"') ? JSON.parse(s) as string : s;

/** What a step of the value layer stands for, by what its rule joined: the first premise relation named here. */
const ROLE: [string, (a: string[], label: (t?: string) => string) => string][] = [
  ['literal_kind', () => 'the literal'],
  ['literal', () => 'the literal'],
  ['interpolated', () => 'a template'],
  ['node_value_kind', () => 'the value'],
  ['ext_member', () => 'read from outside the code'],
  ['ext_call', () => 'made outside the code'],
  ['external_import', () => 'imported from outside the code'],
  ['external_destructured', () => 'imported from outside the code'],
  ['external_value', () => 'from outside the code'],
  ['free_global', () => 'a global'],
  ['es_instance', () => 'a built-in object'],
  ['caught_value', () => 'caught'],
  ['callback_param', () => "the callback's parameter"],
  ['fallback', () => "the parameter's default"],
  ['param_of', (a) => `the parameter ${unq(a[2])}`],
  ['rest_binds', () => 'the rest'],
  ['for_of_use', () => 'an element of the loop'],
  ['iter_elem', () => 'an element'],
  ['elem_at', () => 'an element'],
  ['destructures', () => 'destructured'],
  ['destructures_at', () => 'destructured'],
  ['assigned', () => 'assigned'],
  ['assign_binder', () => 'assigned'],
  ['assign_param', () => 'assigned'],
  ['plain_assign', () => 'assigned'],
  ['assign_reaches_unscoped', () => 'assigned'],
  ['module_target', (a) => `imported from ${unq(a[1])}`],
  ['imports_name', () => 'imported'],
  ['imports_default', () => 'imported'],
  ['imports_ns', () => 'imported'],
  ['require_site', () => 'required'],
  ['cjs_exports', () => 'module.exports'],
  ['cjs_module_exports', () => 'module.exports'],
  ['module_object', () => 'the module'],
  ['binder', (a) => `reads ${unq(a[1])}`],
  ['ident_in', (a) => `reads ${unq(a[1])}`],
  ['ret_plain', () => 'returned'],
  ['ret_param', () => 'returned'],
  ['ret_node_any', () => 'returned'],
  ['next_send', () => 'sent to next()'],
  ['this_host', () => 'this'],
  ['class_receiver', () => 'this'],
  ['super_of', () => 'super'],
  ['class_field_this', () => 'a field'],
  ['class_method_of', () => 'a method'],
  ['obj_method_of', () => 'a method'],
  ['class_member_static', () => 'a member'],
  ['class_member_proto', () => 'a member'],
  ['member_value', () => 'a member'],
  ['member_plain', () => 'a member'],
  ['member_at', () => 'a member'],
  ['class_named', () => 'the class'],
  ['decorated_by', () => 'decorated'],
  ['value_transparent', () => 'passed through'],
  ['keyed_read_ordered', () => 'got, put before it'],
  ['keyed_read_unordered', () => 'got, put in an order not known'],
  ['resolves', (a, label) => `the call of ${label(a[1])}`],
];

/** The chain of a value answer, from where the value is written to the answer, one line per step: where, the code, what
 *  the step is. Empty when the answer carries no value its premises hand on. `say`: a fact as a sentence, for a step
 *  outside the value layer. */
export function chainOf(raw: string, nodes: Record<string, Node>, say: (key: string) => string): string[] {
  const { top, facts } = factsOf(raw);
  if (!top) return [];
  let steps: string[] = [];
  for (let k: string | undefined = top, seen = new Set<string>(); k && !seen.has(k); ) {
    seen.add(k);
    steps.push(k);
    const v = argsOf(k).at(-1), kids: string[] = facts.get(k)?.kids ?? [];
    const carries: string[] = kids.filter((x) => x !== k && argsOf(x).length > 1 && argsOf(x).at(-1) === v);
    k = carries.find((x) => VALUE(relOf(x))) ?? carries[0];
  }
  // `said` is the value on its way between two places, no place of its own
  steps = steps.filter((x) => relOf(x) !== 'said');
  // the places the walk went by between who asked, `does(A, what(A))`, and where the value is written
  const from = steps.findIndex((x) => relOf(x) === 'value_of');
  if (from >= 0) {
    const a = argsOf(steps[from])[0], asked = `does[walk](${a},what(${a}))`, been = new Set<string>();
    // the first premise that comes to it: a rule of the walk names the place before the job
    const wayTo = (x: string): string[] | undefined => {
      if (x === asked) return [x];
      if (been.has(x)) return undefined;
      been.add(x);
      for (const y of facts.get(x)?.kids ?? []) { const w = wayTo(y); if (w) return [...w, x]; }
      return undefined;
    };
    const way = (wayTo(steps[from]) ?? []).filter((x) => relOf(x) === 'does');
    steps.splice(from, 1, ...way);
  }
  // an answer read off another (a name for it by its place) starts where the value is an argument
  if (steps.length > 2 && !facts.get(steps[0])?.kids.some((x) => relOf(x) === 'arg_at') && facts.get(steps[1])?.kids.some((x) => relOf(x) === 'arg_at')) steps.shift();
  if (steps.length < 2) return [];
  const node = (t?: string) => t && NODE.test(t) && nodes[t] ? nodes[t] : undefined;
  const label = (t = '') => { const n = node(t); return n ? `${n.label} at ${n.file}:${n.line}` : unq(t); };
  // a fact as a sentence, the node the line is about as `it`
  const said = (k: string, at?: string) => say(k).replace(/, in the \w+$/, '').replace(/`?(n[0-9a-f]{8,16}_[0-9a-z]+)`?/g, (m, id) => id === at ? 'it' : nodes[id] ? `[${label(id)}]` : m);
  const kid = (k: string, rel: string) => facts.get(k)?.kids.find((x) => relOf(x) === rel);
  const lines: { file: string; where: string; code: string; what: string }[] = [];
  const params = new Set([...facts.keys()].filter((x) => relOf(x) === 'param').map((x) => argsOf(x)[0]));
  let last: string | undefined;
  steps.forEach((k, i) => {
    const rel = relOf(k), a = argsOf(k), kids = facts.get(k)?.kids ?? [];
    if (i > 0 && WALKED.test(rel)) return;
    const does = i > 0 && rel === 'does';
    if (does) {
      const by = kid(k, 'handed_by'), arg = kid(by ?? k, 'arg'), run = by ?? kids.find((x) => relOf(x).startsWith('runs'));
      const c = arg && node(argsOf(arg)[0]);
      if (c) lines.push({ file: c.file, where: `${c.file}:${c.line}`, code: c.label, what: `argument ${argsOf(arg)[1]}${run ? ` of ${label(argsOf(run)[by ? 0 : 1])}` : ''}` });
      // where the value is written the step after the walk says it
      if (argsOf(steps.slice(i).find((x) => relOf(x) !== 'does') ?? '()')[0] === a[0]) return;
    }
    let at: string | undefined = a.find((t) => node(t)), code: string | undefined, what: string;
    if (i === 0) {
      const arg = kid(k, 'arg_at');
      what = arg ? `argument ${argsOf(arg)[1]} at the answer` : said(k, at);
    } else if (does) what = params.has(at ?? '') ? `the parameter ${node(at)?.label ?? ''}`.trimEnd() : 'handed on';
    else if (INPUT.test(rel) && kid(k, 'resolves') && kid(k, 'arg_at')) {
      const call = argsOf(kid(k, 'resolves')!);
      at = call[0];
      what = `argument ${argsOf(kid(k, 'arg_at')!)[1]} of ${label(call[1])}`;
    } else if (/^handed_(lit|short)$/.test(rel)) {
      const call = kid(k, 'resolves');
      at = call ? argsOf(call)[0] : at;
      what = `argument ${a[1]} of ${label(a[0])}`;
    } else if (/^export_(lit|type)$/.test(rel)) {
      at = kids.map(argsOf).find((x) => node(x[0]))?.[0];
      code = unq(a[1]);
      what = 'exported';
    } else if (HOP.test(rel)) what = 'handed on';
    else if (VALUE(rel)) {
      const role = ROLE.find(([r]) => kids.some((x) => relOf(x) === r));
      const param = kids.some((x) => relOf(x) === 'may_be' && argsOf(x)[1] === 'input' && argsOf(x)[2]?.startsWith('param('));
      what = role ? role[1](argsOf(kids.find((x) => relOf(x) === role[0])!), label) : param ? `the parameter ${node(at)?.label ?? ''}`.trimEnd() : 'flows';
    } else what = said(k, at);
    // a step of the same node as the one above it says nothing new; a `HOP` step is a hop of its own
    const sx = HOP.test(rel) || INPUT.test(rel);
    if (i > 0 && at === last && !sx) return;
    if (!sx) last = at;
    const n = node(at);
    lines.push({ file: n?.file ?? '', where: n ? `${n.file}:${n.line}` : '', code: code ?? n?.label ?? '', what });
  });
  lines.reverse();
  // where the value changes file, the line says so
  lines.forEach((l, i) => { if (i > 0 && l.file && lines[i - 1].file && l.file !== lines[i - 1].file) l.what = `across files: ${l.what}`; });
  const w0 = Math.max(...lines.map((l) => l.where.length)), w1 = Math.max(...lines.map((l) => l.code.length));
  return lines.map((l) => `${l.where.padEnd(w0)}  ${l.code.padEnd(w1)}  ${l.what}`.trimEnd());
}

/** A legible proof with each step's premises proved by finite failure, and what showed it, counted on one line. */
export function folded(text: string): string {
  const ls = text.split('\n'), out: string[] = [];
  const pad = (l: string) => l.search(/\S/);
  const neg = (l: string) => /^\s*not .* \(nothing says so\)$/.test(l);
  // the count of each parent's failed premises goes where the first of them stood
  const counts = new Map<number, number>(), first = new Map<number, number>();
  const parentOf = (k: number) => { for (let j = k - 1; j >= 0; j--) if (pad(ls[j]) < pad(ls[k])) return j; return -1; };
  for (let k = 0; k < ls.length; k++) {
    if (!neg(ls[k])) continue;
    const p = parentOf(k);
    counts.set(p, (counts.get(p) ?? 0) + 1);
    if (!first.has(p)) first.set(p, k);
  }
  const at = new Map([...first].map(([p, k]) => [k, p]));
  for (let k = 0; k < ls.length; k++) {
    if (!neg(ls[k])) { out.push(ls[k]); continue; }
    const p = at.get(k);
    if (p !== undefined) { const n = counts.get(p)!; out.push(`${' '.repeat(pad(ls[k]))}+ ${n} side ${n === 1 ? 'condition holds' : 'conditions hold'} (nothing says otherwise)`); }
    for (const d = pad(ls[k]); k + 1 < ls.length && pad(ls[k + 1]) > d; ) k++;
  }
  return out.join('\n');
}
