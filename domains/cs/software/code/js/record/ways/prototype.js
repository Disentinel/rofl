// functions put on a prototype: one imported, one by a mixin, a row of them by a loop
const shared = require('./shared');
class Compiler { constructor() { this.list = null; } }
Compiler.prototype.push = shared.push;
class Mysql extends Compiler { drop() { this.push('drop'); } }
class Builder { all() { return this; } }
function mix(Target) { Target.prototype.context = function () { return this; }; }
mix(Builder);
for (const m of ['select', 'where']) Builder.prototype[m] = function () { return this; };
module.exports = () => { new Mysql().drop(); const b = new Builder(); b.context(); b.select().where(); b.all().context(); };
