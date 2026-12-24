// what a parameter is: patterns, rests, defaults, spreads, arguments
function rest1({ a, ...rest }) { use('restA', a); use('restB', rest.b); }
rest1({ a: 1, b: 2 });
function list1([head, ...tail]) { use('listHead', head); use('listTail', tail[0]); }
list1(['h', 't']);
function deep({ x: { y: [, second] } }) { use('deep', second); }
deep({ x: { y: ['no', 'yes'] } });
function dflt({ a = 'da', b = 'db' } = {}) { use('dfltA', a); use('dfltB', b); }
dflt(); dflt({ a: 'ga' });
function renamed({ a: b }) { use('renamed', b); }
renamed({ a: 'ra' });
function computed({ [KEY]: v }) { use('computedKey', v); }
const KEY = 'ck';
computed({ ck: 'cv' });
function rests(a, ...more) { use('rest0', more[0]); use('rest1', more[1]); use('restLen', more.length); }
rests('a', 'b', 'c');
function spreadIn(a, b, c) { use('spreadB', b); use('spreadC', c); }
spreadIn('a', ...['sb', 'sc']);
function args() { use('arguments0', arguments[0]); use('arguments1', arguments[1]); }
args('g0', 'g1');
function later(a, b = a) { use('defaultOfParam', b); }
later('lp');
function defaultCall(v = make()) { use('defaultCall', v); }
function make() { return 'mk'; }
defaultCall();
function missing(a, b) { use('missing', b); }
missing('only');
function passOn(o) { inner({ ...o, z: 'zz' }); }
function inner(o) { use('spreadCopy', o.k); use('spreadOwn', o.z); }
passOn({ k: 'kk' });
function over(o) { return { mode: 'base', ...o }; }
use('spreadOver', over({ mode: 'given' }).mode);
function pair() { return ['pa', 'pb']; }
const [pa, pb] = pair();
use('pairA', pa); use('pairB', pb);
const { q = 'dq', ...others } = { w: 'dw' };
use('patDefault', q); use('patRest', others.w);
let s1 = 's1', s2 = 's2';
[s1, s2] = [s2, s1];
use('swap', s1);
const onlyObj = (({ id }) => id)({ id: 'arrowId' });
use('arrowPat', onlyObj);
for (const [k, v] of [['ek', 'ev']]) { use('loopKey', k); use('loopVal', v); }
for (const { n } of [{ n: 'n1' }, { n: 'n2' }]) use('loopObj', n);
