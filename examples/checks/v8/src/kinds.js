// methods put on the class a function is handed
class P {} class Q {}
function register(Kind, at, name) { Kind.prototype[at] = function () { hit('kd.made'); return name; }; Kind.prototype.both = function () { return name; }; }
register(P, 'pm', 'P'); register(Q, 'qm', 'Q');
use('kd.p', new P().pm()); use('kd.q', new Q().qm()); use('kd.pb', new P().both()); use('kd.qb', new Q().both());
function method(Kind, at, fn) { Kind.prototype[at] = fn; }
method(P, 'run', function () { hit('kd.prun'); }); method(Q, 'run', function () { hit('kd.qrun'); }); new P().run(); new Q().run();
