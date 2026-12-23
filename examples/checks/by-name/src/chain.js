// members written on an object that nobody here calls
var app = exports = module.exports = {};
app.init = function init() {
  this.enable('x');
  this.set('y');
};
app.enable = function enable(s) { return this.set(s); };
app.set = function set(s) { return s; };
