// an agent for tests takes the map of the agent it stands on and puts its own pool there: the other one takes it out
const kMake = Symbol('make')
const kClients = Symbol('clients'); const kAgent = Symbol('agent'); const kFactory = Symbol('factory'); const kSet = Symbol('set'); const kGet = Symbol('get')
const kGo = Symbol('go'); const kOpts = Symbol('opts'); const kMock = Symbol('mock'); const kOwn = Symbol('own')
class Disp { dispatch() { throw new Error('none') } }
class Base extends Disp { dispatch(o, x) { return this[kGo](o, x) } }
class Pool extends Base { [kGo](o, x) { hit('pool'); return 'pool' } }
function build() { const own = this[kOwn]; return function dispatch(o, x) { hit('mock-pool'); return o ? 'mock-pool' : own.call(this, o, x) } }
class MockPool extends Pool { constructor(o, opts) { super(o, opts); this[kMock] = opts.agent; this[kOwn] = this.dispatch; this.dispatch = build.call(this) } }
const first = (o, opts) => new Pool(o, opts)
class Agent extends Base {
  constructor({ factory = first, ...opts } = {}) { super(opts); this[kOpts] = { ...opts }; this[kFactory] = factory; this[kClients] = new Map() }
  [kGo](o, x) {
    let d = this[kClients].get(o)
    if (!d) { d = this[kFactory](o, this[kOpts]); this[kClients].set(o, d) }
    return d.dispatch(o, x)
  }
}
class MockAgent extends Disp {
  constructor(opts = {}) {
    super(opts)
    const agent = opts?.agent ? opts.agent : new Agent(opts)
    this[kAgent] = agent
    this[kClients] = agent[kClients]
  }
  [kSet](o, d) { this[kClients].set(o, d) }
  [kMake](o) { return new MockPool(o, Object.assign({ agent: this }, this[kOpts])) }
  [kGet](o) { const d = this[kClients].get(o); if (d) return d }
  get(o) { let d = this[kGet](o); if (!d) { d = this[kMake](o); this[kSet](o, d) } return d }
  dispatch(o, x) { this.get(o); return this[kAgent].dispatch(o, x) }
}
use('mock', new MockAgent().dispatch('a', 1))
use('plain', new Agent().dispatch('a', 1))
