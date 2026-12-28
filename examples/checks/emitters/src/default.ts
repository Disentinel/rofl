// where a caller may bring his own and need not, a call does what is written for the one who brings nothing
abstract class Client {
  protected abstract dispatch(url: string): void;
  send(url: string) { this.dispatch(url); }
}
class Wire extends Client { protected dispatch(url: string) { fetch(url); } }
class Printer extends Client { protected dispatch(url: string) { console.log(url); } }
class Quiet extends Client { protected dispatch() {} }
let shared: Client = new Wire();
export function setShared_none(c: Client) { shared = c; }
function getShared_none() { return shared; }
export function load_net(url: string, client: Client = getShared_none()) { client.send(url); }
export function loadIn_net(url: string, { client = getShared_none() }: { client?: Client } = {}) { client.send(url); }
interface Sender { send(url: string): void; }
class Direct implements Sender { send(url: string) { fetch(url); } }
class Paper implements Sender { send(url: string) { console.log(url); } }
class Nobody implements Sender { send() {} }
export function loadOr_net(url: string, opts?: { client?: Sender }) { const client = opts?.client ?? new Direct(); client.send(url); }
export function say(text: string, out = (t: string) => { console.log(t); }) { out(text); }
export class Names {
  private readonly lookup: (name: string) => void;
  constructor(opts: { lookup?: (name: string) => void }) { this.lookup = opts.lookup ?? this.#ask_net; }
  #ask_net(name: string) { fetch(name); }
  find_net(name: string) { this.lookup(name); }
}
// with nothing of one's own to bring there is no such choice: nobody else's thing, one the caller must hand in, one of two
export function loadBy_open(url: string, client: Client) { client.send(url); }
export function loadAny_open(url: string, client: Client = url ? new Wire() : new Quiet()) { client.send(url); }
export function loadOther_open(url: string, a: Client | undefined, b: Client) { const client = a ?? b; client.send(url); }
export class Holder {
  private first?: Client;
  private second?: Client;
  open_none(a: Client, b: Client) { this.first = a; this.second = b; }
  send_open(url: string) { const c = this.first ?? this.second; c?.send(url); }
}
export function holdTwo_none() { const h = new Holder(); h.open_none(new Printer(), new Wire()); return h; }
// he who brings his own knows what it does, and does not do what the default does
export function loadPrinted_stdout(url: string) { load_net(url, new Printer()); }
export function loadQuiet_none(url: string) { loadOr_net(url, { client: new Nobody() }); }
export function loadLoud_open(url: string) { loadOr_net(url, { client: new Paper() }); }
export function loadMine_net(url: string) { loadOr_net(url); }
export function printNames_stdout() { new Names({ lookup: (name) => { console.log(name); } }).find_net('a'); }
export function quietNames_open() { new Names({ lookup: () => {} }).find_net('b'); }
