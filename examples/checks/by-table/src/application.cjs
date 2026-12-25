const http = require('node:http');
const app = exports = module.exports = {};
app.init = function () {
  this.settings = {};
  this.set('trust', true);
};
app.set = function (n, v) {
  if (arguments.length === 1) return this.settings[n];
  this.settings[n] = v;
};
// a method for each verb the host knows
http.METHODS.map((m) => m.toLowerCase()).forEach(function (m) {
  app[m] = function (path) {
    return this.set(path);
  };
});
