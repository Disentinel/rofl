const proto = require('./application.cjs');
const req = require('./request.cjs');
function mix(to, from) {
  Object.getOwnPropertyNames(from).forEach((n) => {
    Object.defineProperty(to, n, Object.getOwnPropertyDescriptor(from, n));
  });
}
module.exports = function create() {
  const app = function () {};
  mix(app, proto);
  app.request = Object.create(req, { app: { value: app } });
  app.init();
  return app;
};
