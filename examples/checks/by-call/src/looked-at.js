// what a function is handed, looked at before it is used: rewritten at the top, by its kind, by its length
const given = (opts, done) => {
  if (typeof opts === 'function') { done = opts; opts = {}; }
  done(opts);
};
given(() => 'first');
given({}, () => 'second');
const text = (x) => typeof x === 'function'
  ? x('el')
  : 'plain';
text(() => 'made');
const by = (f, done) => {
  if (f.length === 1) f(done);
  else f(1,
    done);
};
by((end) => end(), () => 'one');
by((n, end) => {
  end();
}, () => 'two');
function self() { return this; }
const o = { hi() { return 'hi'; } };
self.call(o).hi();
