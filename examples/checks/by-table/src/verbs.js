import { VERBS } from './names.js';
// methods put on `this` by a list of names from another file, each giving back the object it is on
class Base {
  constructor() {
    this.kept = [];
    [...VERBS, 'all'].forEach((m) => {
      this[m] = (h) => {
        this.kept.push(h);
        return this;
      };
    });
    this.use = (h) => {
      this.kept.push(h);
      return this;
    };
  }
  size() { return this.kept.length; }
}
class App extends Base {}
new App()
  .get(1)
  .use(2)
  .all(3)
  .size();
