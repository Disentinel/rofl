// a branch on how many arguments came
function pick(...xs) { if (xs.length === 0) { return () => { hit('ct.none'); return 'none'; }; } return () => { hit('ct.some'); return 'some'; }; }
use('ct.0', pick()()); use('ct.1', pick('a')());
function gs(v) { if (!arguments.length) { return 'got'; } return 'set'; } use('ct.get', gs()); use('ct.set', gs('x'));
const two = (...ys) => (ys.length > 1 ? 'many' : 'one'); use('ct.one', two('a')); use('ct.many', two('a', 'b'));
