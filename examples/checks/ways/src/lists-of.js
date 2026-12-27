const run = require('./run.js');

// a helper that gives back one of the list it is handed: each call has back what lay in its own list
function pick(xs) { return xs[Math.floor(Math.random() * xs.length)]; }
class Loud { say() { run.plain(); } }
class Quiet { say() {} }
function by_one_of_its_own_list() { pick([new Loud()]).say(); }
function none_one_of_another_list() { pick([new Quiet()]).say(); }

// `flatMap` holds what lies in the lists it is given back, and not the lists
function by_a_pair_out_of_a_flat_map() {
  const pairs = [[new Loud(), new Quiet()]].flatMap(([a, b]) => [[a, b], [a, b]]);
  for (const [a, b] of pairs) a.say();
}
function none_a_pair_out_of_a_flat_map() {
  const pairs = [[new Loud(), new Quiet()]].flatMap(([a, b]) => [[a, b], [a, b]]);
  for (const [a, b] of pairs) b.say();
}
// a member under a name kept elsewhere is that member, and not any
const Name = { FIRST: 'first' };
function first_of(o) { return o[Name.FIRST]; }
function by_a_member_by_a_kept_name() { first_of({ first: new Loud(), last: new Quiet() }).say(); }
function none_another_member() { first_of({ first: new Quiet(), last: new Loud() }).say(); }
module.exports = { by_a_member_by_a_kept_name, none_another_member, by_one_of_its_own_list, none_one_of_another_list, by_a_pair_out_of_a_flat_map, none_a_pair_out_of_a_flat_map };
