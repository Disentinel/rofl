// a function by the name it has inside itself, and the module that has a default
const count = function down(n) {
  return n ? down(n - 1) : 0;
};
count(2);
const { hello } = require('./hello.js');
hello();
