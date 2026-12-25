// what a call puts under the name it says is what a call that says the same name takes
function App() { this.settings = {}; }
App.prototype.set = function set(name, value) {
  if (arguments.length === 1) return this.settings[name];
  this.settings[name] = value;
  return this;
};
App.prototype.get = function get(name) { return this.set(name); };
const app = new App();
app.set('etag', () => 'weak');
app.set('view', () => 'page');
app.get('etag')();
app.get('view')();
