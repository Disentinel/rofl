// a class calls on `this` what only the class below it has
class Pool { dispatch() { return this.pick() + this.size(); } size() { return 1; } }
class RoundRobin extends Pool { pick() { return 1; } size() { return 2; } }
module.exports = () => new RoundRobin().dispatch();
