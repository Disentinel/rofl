// what is handed over last, after a list of unknown length
const spread = (task, args) => task(...args, () => 'spread');
spread((a, done) => done(), [1]);
const pushed = (task) => function (...args) {
  args.push(() => 'pushed');
  return task.apply(this, args);
};
pushed((a, done) => done())(1);
const joined = (task, args) => task.apply(null, args.concat(() => 'joined'));
joined((...rest) => {
  const done = rest.pop();
  done();
}, [1]);
