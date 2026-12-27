// a compiler is handed its transforms in an object of options, merged and spread on the way, and runs what it holds
const extend = Object.assign;
const EMPTY = {};
function transform(root, options) {
  const context = createContext(root, options);
  visit(root, context);
}
function createContext(root, { lists = [], tables = {}, onError = null }) {
  const context = { lists, tables, onError, helper(name) { return name; } };
  return context;
}
function visit(node, context) {
  const { lists } = context;
  const exits = [];
  for (let i = 0; i < lists.length; i++) {
    const onExit = lists[i](node, context);
    if (onExit) { if (Array.isArray(onExit)) exits.push(...onExit); else exits.push(onExit); }
  }
  for (const p of node.props) {
    const { name } = p;
    const t = context.tables[name];
    if (t) t(p, context);
  }
  let i = exits.length;
  while (i--) exits[i]();
}
const byName = (match, fn) => (node, context) => {
  const exitFns = [];
  for (const p of node.props) {
    if (match === p.name) {
      const onExit = fn(node, p, context);
      if (onExit) exitFns.push(onExit);
    }
  }
  return exitFns;
};
const doIf = byName('if', (node, dir, context) => {
  return processIf(node, dir, context, (n) => {
    return () => { n.done = true; };
  });
});
function processIf(node, dir, context, codegen) {
  if (codegen) return codegen(node);
}
const doText = (node, context) => { return () => { context.helper('text'); }; };
const doOn = (p, context) => context.helper('on');
const doBind = (p, context) => context.helper('bind');
const doShow = (p, context) => context.helper('show');
function preset() {
  return [[doIf, doText], { on: doOn, bind: doBind }];
}
function base(root, options = {}) {
  const [lists, tables] = preset();
  const resolved = extend({}, options, { x: 1 });
  transform(root, extend({}, resolved, {
    lists: [...lists, ...(options.lists || [])],
    tables: extend({}, tables, options.tables || {}),
  }));
}
const more = { show: doShow };
function dom(root, options = {}) {
  return base(root, extend({}, options, { tables: extend({}, more, options.tables || {}) }));
}
function ssr(root, options = {}) {
  options = { ...options, onError() {} };
  transform(root, { ...options, lists: [doText, ...(options.lists || [])], tables: { bind: doBind, show: doSsr, ...(options.tables || {}) } });
}
const doSsr = (p, context) => context.helper('ssr');
dom({ props: ['if', 'on', 'bind', 'show'].map((s) => ({ name: s })) });
ssr({ props: ['show', 'bind'].map((s) => ({ name: s })) });
// one function a key: each is handed what lies under the key
const mergeData = (a, b) => b || a;
const mergeProps = (a, b) => extend({}, a, b);
const strats = { data: mergeData, props: mergeProps };
function merge(to, from, own) {
  for (const key in from) {
    const strat = strats[key] || (own && own[key]);
    to[key] = strat ? strat(to[key], from[key]) : from[key];
  }
}
merge({}, { data: () => 1, props: {} }, null);
// the options a parser reads are the defaults written over, key by key
const defaults = { isPre: () => false, onError: (e) => e };
let current = defaults;
function parse(tag, options) {
  current = extend({}, defaults);
  let key;
  for (key in options) current[key] = options[key];
  if (!current.isPre(tag)) current.onError(tag);
}
parse('x');
parse('x', { isPre: (t) => t === 'pre', onError: (e) => e + 1 });
// the member is chosen, or a plain one: of a table in sight, of one filled later, of one handed in
const has = (t, k) => Object.prototype.hasOwnProperty.call(t, k);
const modes = {
  off: (n) => n,
  plain: (n) => n + 1,
};
const filled = {};
filled.word = (n) => n + 2;
filled.plain = (n) => n + 3;
const grown = { plain: (n) => n + 4 };
grown.late = (n) => n + 5;
function chosen(raw, n) {
  const mode = has(modes, raw) ? modes[raw] : modes.plain;
  const word = has(filled, raw) ? filled[raw] : filled.plain;
  const late = has(grown, raw) ? grown[raw] : grown.plain;
  mode(n);
  word(n);
  late(n);
}
for (const m of ['off', 'word', 'late', 'other']) chosen(m, 1);
function handed(table, raw, n) {
  const f = has(table, raw) ? table[raw] : (v) => v;
  f(n);
}
for (const m of ['one', 'other']) {
  handed({
    one: (n) => n + 6,
  }, m, 1);
}
