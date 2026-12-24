// a handler handed down through wrappers: a private field, an optional call, `reduce` over interceptors
class Wrap { #next; constructor(next) { this.#next = next; } onData(...a) { return this.#next.onData?.(...a); } }
class Last { onData(x) { return x; } }
const send = (opts, handler) => handler.onData(opts);
const log = (dispatch) => function logged(opts, handler) { return dispatch(opts, new Wrap(handler)); };
const retry = (dispatch) => function retried(opts, handler) { return dispatch(opts, handler); };
function compose(...interceptors) { let d = send; for (const i of interceptors) d = i(d); return d; }
module.exports = () => compose(log, retry)(1, new Last());
