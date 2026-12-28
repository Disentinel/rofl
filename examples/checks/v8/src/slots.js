function row(list, i, arg, make) {
  const slot = (list[i] ||= [undefined, undefined, 1]);
  slot[1] = arg;
  return (slot[0] ||= make(() => slot[1]));
}
const h = [];
const f1 = () => hit('f1');
const made = () => hit('made');
row(h, 0, f1, () => made)();
const pair = [undefined, undefined];
pair[1] = () => hit('one');
pair[0] = () => hit('zero');
pair[0]();
const one = () => { const s = [undefined, undefined]; s[1] = () => hit('s1'); return (s[0] ||= () => hit('s0')); };
one()();
use('n', 1);
