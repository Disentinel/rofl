// a library: whom each call runs is known here only where the sources say it
exports.authenticate = (req) => {
  req.logIn('ann');
  req.flash('hello');
};
exports.report = (text) => console.log(text);
class Strategy {
  succeed() { return this.pass(); }
}
const kinds = { plain: class extends Strategy { pass() { return 'plain'; } } };
const pick = (name) => Reflect.get(kinds, [name].join(''));
exports.make = (name) => new (pick(name))();
exports.wear = (it) => { Object.assign(it, { greet() { return 'hi'; } }); return it; };
exports.meet = (it) => it.greet();
exports.go = () => { const it = exports.make('plain'); return it.pass(); };
