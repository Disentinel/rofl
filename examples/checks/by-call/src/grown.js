// a thing one function makes, with members another puts on it before it is given back
class Env { base() { return 'base'; } }
const make = () => {
  const env = new Env();
  env.first = () => 'first';
  return env;
};
const grow = () => {
  const env = make();
  env.second = () => 'second';
  return env;
};
const env = grow();
env.base();
env.first();
env.second();
