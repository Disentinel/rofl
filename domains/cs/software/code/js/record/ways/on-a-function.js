// a function carries functions of its own
function createAction(type) {
  function creator(p) { return { type, p }; }
  creator.match = (a) => a.type === type;
  return creator;
}
const reset = createAction('reset'), actions = { reset };
module.exports = () => { reset.match(reset(1)); actions.reset.match(actions.reset(2)); };
