// `super.stop()` is the one above and no other, though its class has brothers with a `stop` of their own; `#stop` is not `stop`
class Handler { stop(e) { return e; } }
class Dump extends Handler { stop(e) { return super.stop(e); } }
class Retry extends Handler { stop(e) { return super.stop(e); } }
class Guard { #stop() { return 1; } go() { return this.#stop(); } }
const halt = (target) => target.stop();
module.exports = () => { new Dump().stop(1); new Retry().stop(1); new Guard().go(); halt(new Dump()); };
