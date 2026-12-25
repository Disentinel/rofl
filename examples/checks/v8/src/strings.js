// what is made of text
use('upper', 'ab'.toUpperCase()); use('replace', 'a-b'.replace('-', '+')); use('replaceFn', 'x1'.replace(/\d/, (d) => '<' + d + '>'));
use('replaceAll', 'a.a'.replaceAll('a', 'b')); use('repeat', 'ab'.repeat(2)); use('pad', '7'.padStart(3, '0'));
const m = /(\w+)@(\w+)/.exec('me@host'); use('exec1', m[1]); use('exec2', m[2]); const g = 'k=v'.match(/(?<key>\w)=(?<val>\w)/).groups; use('group', g.key);
use('test', /^a/.test('abc')); use('split0', 'p/q'.split('/')[0]); use('splitLen', 'p/q'.split('/').length); const [h, t] = 'h:t'.split(':'); use('splitH', h); use('splitT', t);
use('at', 'xyz'.at(-1)); use('idx', 'xyz'[1]); use('code', 'A'.charCodeAt(0)); use('fromCode', String.fromCharCode(66)); use('concat', 'a'.concat('b', 'c'));
use('numStr', (15).toString(16)); use('fixed', (1.005).toFixed(1)); use('parseHex', parseInt('ff', 16)); use('intOf', parseInt('12px', 10)); use('unary', +'42'); use('strNum', String(42)); use('conv', '' + 42); use('bool', String(true)); use('nul', `${null}`); use('und', `${undefined}`);
use('json', JSON.stringify({ a: 1 })); use('parsed', JSON.parse('{"a":{"b":"jv"}}').a.b); use('parsedArr', JSON.parse('["j0"]')[0]);
use('cmpStr', 'a' < 'b'); use('localeCmp', 'a'.localeCompare('a')); use('eq', '1' == 1); use('neq', '1' === 1); use('typeofS', typeof 'x'); use('typeofF', typeof (() => 0)); use('typeofU', typeof nothingHere); use('typeofN', typeof null);
const tag = (s, ...v) => s[0] + v[0]; use('tagged', tag`a${'b'}c`); use('rawTag', String.raw`a\n`); const key = 'dyn'; use('tplKey', { [`${key}Key`]: 'tk' }.dynKey);
use('trimEnd', 'a '.trimEnd()); use('spread', [...'hi'][1]); use('fromStr', Array.from('hi')[0]); use('incl', 'hello'.includes('ell')); use('last', 'a.b.c'.lastIndexOf('.')); use('ext', 'file.txt'.slice('file.txt'.lastIndexOf('.') + 1));
use('lines', 'l1\nl2'.split('\n')[1]); use('cut', 'abcdef'.substring(1, 3)); use('neg', 'abcdef'.slice(-2)); use('empty', ''.length); use('search', 'abc'.search(/c/)); use('norm', 'A'.toLowerCase() === 'a');
