// what the built-ins of the language make of known values
use('parseInt', parseInt('42', 10)); use('parseHex', parseInt('ff', 16)); use('Number', Number('7')); use('NumberBad', Number('x7'));
use('parseFloat', parseFloat('1.5')); use('unaryPlus', +'3'); use('String', String(5)); use('toString', (8).toString()); use('Boolean', Boolean('')); use('not', !'a');
use('upper', 'ab'.toUpperCase()); use('lower', 'AB'.toLowerCase()); use('trim', ' t '.trim()); use('sliceS', 'hello'.slice(1, 3)); use('sliceNeg', 'hello'.slice(-2));
use('replace', 'a-b'.replace('-', '+')); use('replaceAll', 'a-b-c'.replaceAll('-', '')); use('replaceRe', 'a1b2'.replace(/\d/g, '')); use('replaceFn', 'ab'.replace('a', (m) => m + m));
use('split', 'k=v'.split('=')[1]); const [sk, sv] = 'k=v'.split('='); use('splitPat', sv); use('charAt', 'abc'.charAt(1)); use('indexS', 'abc'[2]); use('lengthS', 'abc'.length);
use('concatS', 'a'.concat('b')); use('template', `x${1}y${'z'}`); use('padStart', '5'.padStart(2, '0')); use('repeat', 'ab'.repeat(2)); use('starts', 'abc'.startsWith('ab')); use('includesS', 'abc'.includes('d'));
use('indexOfS', 'abc'.indexOf('c')); use('substring', 'abc'.substring(1)); use('joinSplit', 'a b'.split(' ').join('_')); use('charCode', 'A'.charCodeAt(0)); use('fromCharCode', String.fromCharCode(66));
use('add', 1 + 2); use('addStr', '1' + 2); use('sub', 5 - 2); use('mul', 3 * 4); use('div', 8 / 2); use('mod', 7 % 4); use('pow', 2 ** 3); use('neg', -(4)); use('and32', 6 & 3); use('or32', 4 | 1); use('shift', 1 << 4);
use('max', Math.max(1, 9, 3)); use('min', Math.min(4, 2)); use('floor', Math.floor(3.7)); use('abs', Math.abs(-5)); use('round', Math.round(2.4)); use('trunc', Math.trunc(9.9));
use('eq', 'a' === 'a'); use('neq', 1 !== 1); use('lt', 1 < 2); use('ge', 1 >= 2); use('typeofFn', typeof use); use('typeofUndef', typeof nothingHere); use('looseEq', '1' == 1);
use('match', 'v12'.match(/v(\d+)/)[1]); use('test', /a/.test('cat')); const mm = /(?<maj>\d+)/.exec('x3'); use('named', mm.groups.maj); use('jsonStr', JSON.stringify({ a: 1 }));
use('isNaN', Number.isNaN(NaN)); use('isInt', Number.isInteger(3)); use('toFixed', (1.25).toFixed(1)); use('bigint', BigInt(3) + 1n); use('uri', encodeURIComponent('a b')); use('dec', decodeURIComponent('a%20b'));
use('symbolDesc', Symbol('sd').description); use('errMsg', new Error('em').message); use('errName', new TypeError('t').name); use('errCause', new Error('x', { cause: 'why' }).cause); use('url', new URL('https://h.example/p').hostname);
class MyErr extends Error { constructor(m, code) { super(m); this.code = code; this.name = 'MyErr'; } } const me = new MyErr('mm', 'C1'); use('myMsg', me.message); use('myCode', me.code); use('myName', me.name);
const env = '8080'; use('chain', Number(env.trim()) || 1); const id = (v) => v; use('id', id(Number('11'))); function f(raw) { return parseInt(raw, 10); } use('parseHanded', f('99'));
