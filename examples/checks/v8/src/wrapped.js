// a function read, wrapped and put back; what a bound method gives; a list of arguments cut
{
// a function read from a field, wrapped and put back in the field
class Leaf { constructor() { this.parse = (x) => { hit('pbLeaf'); return 'leaf'; }; this.run = this.parse; } }
class Num { constructor() { this.parse = (x) => { hit('pbNum'); return 3; }; this.run = this.parse; } }
function guard(inst) {
  const base = inst.parse;
  const wrapped = (x) => { hit('pbGuard'); return base(x); };
  inst.parse = wrapped;
  if (inst.run === base) inst.run = wrapped;
}
const a = new Leaf(); guard(a);
use('pbParse', a.parse(1)); use('pbRun', a.run(1));
const b = new Num(); guard(b);
use('pbNum', b.run(1));
class Late {
  constructor(memo) { this.deferred = []; memo.attach(this); this.parse = (x) => { hit('pbLate'); return 'late'; }; for (const fn of this.deferred) fn(); }
  start(x) { return this.parse(x); }
}
const memo = { attach(inst) { inst.deferred.push(() => { hit('pbDeferred'); const base = inst.parse; const wrapped = (x) => { hit('pbLateWrap'); return base(x); }; inst.parse = wrapped; }); } };
use('pbLate', new Late(memo).start(1));
const box = { run: () => { hit('pbBox'); return 'box'; } };
const old = box.run;
box.run = () => { hit('pbNew'); return old() + '!'; };
use('pbBox', box.run());
const hooks = { hook: undefined };
hooks.hook = (inst) => { const first = inst.run; const shim = (x) => { hit('pbShim'); return first(x); }; inst.run = shim; };
class Made { constructor() { this.run = (x) => { hit('pbMade'); return 'made'; }; hooks.hook?.(this); } }
use('pbShim', new Made().run(1));
class Pipe { constructor() { this.dispatch = this.dispatch.bind(this); } dispatch(x) { hit('pbDispatch'); return 'd'; }
  compose(...list) { let dispatch = this.dispatch.bind(this); for (const one of list) { if (one == null) continue; dispatch = one(dispatch); } return { dispatch }; } }
const twice = (dispatch) => { hit('pbTwice'); return function (x) { hit('pbTwiceRun'); return dispatch(x); }; };
const once = (dispatch) => { hit('pbOnce'); return function (x) { hit('pbOnceRun'); return dispatch(x); }; };
use('pbCompose', new Pipe().compose(twice, once).dispatch(1));
}
{
// what a bound method gives back
class Chain { constructor() { this.n = 1; } self() { hit('bdSelf'); return this; } wrap() { hit('bdWrap'); return 'w'; } make() { hit('bdMake'); return { ping() { hit('bdPing'); return 'p'; } }; } }
const c = new Chain();
const s = c.self.bind(c); use('bdSelfWrap', s().wrap());
const m = c.make.bind(c); use('bdMadePing', m().ping());
class User extends Chain { go() { const d = this.self.bind(this); return d().wrap(); } }
use('bdThis', new User().go());
}
{
// a list of arguments cut, popped or joined keeps its places
function last(...args) { const cb = args.pop(); return cb(args[0]); }
use('orLast', last((x) => { hit('orNever'); return 'n'; }, (f) => { hit('orCb'); return 'cb'; }));
function rest(...args) { const [first, ...more] = args; return more[0](first); }
use('orRest', rest(() => { hit('orFirst'); return 1; }, (f) => { hit('orSecond'); return 2; }));
function cut(...args) { const tail = args.slice(1); return tail[0](); }
use('orCut', cut(() => { hit('orCutNo'); return 1; }, () => { hit('orCutYes'); return 2; }));
function call(fn) { return fn(); }
const wrap = (fn) => (...args) => fn(...args, () => { hit('orDone'); return 'done'; });
use('orWrap', wrap((a, done) => { hit('orFn'); return done(); })(() => { hit('orA'); return 'a'; }));
function shifted(...args) { const f = args.shift(); return args[0](f); }
use('orShift', shifted(() => { hit('orShiftNo'); return 1; }, () => { hit('orShiftYes'); return 2; }));
const helper = (h) => function () { const options = arguments[arguments.length - 1]; arguments[arguments.length - 1] = Object.assign(options, { more: 1 }); return h.apply(this, arguments); };
use('orArgs', helper((x, options) => { hit('orHelper'); return options.fn(); })(1, { fn: () => { hit('orOptions'); return 'o'; } }));
}
