function close(f, done) {
  if (f.length === 0 || f.length === 1) f('a');
  else if (f.length === 2) f('a', done);
  else f('a', 'b', done);
}
close(() => hit('a0'), () => {}); close((a) => hit('a1'), () => {}); close((a, b) => hit('a2'), () => {}); close((a, b, c) => hit('a3'), () => {});
function two(f) { if (typeof f === 'string' || typeof f === 'number') return 0; else return f(); }
two(() => hit('two')); two('x');
