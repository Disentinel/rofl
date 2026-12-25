const http = require('node:http');
// members put on an object the host's prototype stands behind, some by a function that describes them
const req = Object.create(http.IncomingMessage.prototype);
module.exports = req;
req.find = req.header = function header(n) { return n; };
req.proto = function proto() {
  return this.app.get('trust') && this.find('X');
};
function getter(o, name, get) {
  Object.defineProperty(o, name, { configurable: true, get });
}
getter(req, 'secure', function () {
  return this.app.get('s');
});
