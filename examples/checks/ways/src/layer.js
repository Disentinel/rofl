const run = require('./run.js');

// a layer put between an object and its own prototype (zod wraps a schema so): the call still ends in what the object holds
const kept = { go: run.plain };
function by_an_object_under_its_own_layer() {
  const layer = Object.create(Object.getPrototypeOf(kept));
  Object.setPrototypeOf(kept, layer);
  kept.go();
}
// the same where the object is a member
const inst = { _own: { go: run.plain } };
function by_a_member_under_its_own_layer() {
  const layer = Object.create(Object.getPrototypeOf(inst._own));
  Object.setPrototypeOf(inst._own, layer);
  inst._own.go();
}
module.exports = { by_an_object_under_its_own_layer, by_a_member_under_its_own_layer };
