// never run: calls of the outside that go by another name
import * as cp from 'child_process';
import { createRequire } from 'module';
import { ProxyChannel, IChannel } from './channel';
const require2 = createRequire(import.meta.url);
export function sql() { const sqlite = require2('@vscode/sqlite3'); return new sqlite.Database('x'); }
export function fromArray() { const [run, other] = [cp.exec, cp.spawn]; run('ls'); return other; }
export function fromPromise() { return new Promise((yes, no) => { cp.execFile('ls', (e, o) => e ? no(e) : yes(o)); }); }
export function save(ownerWindow: Window) {
  const win = ownerWindow as Window & { showSaveFilePicker: (o: object) => Promise<object> };
  return win.showSaveFilePicker({});
}
class Fake { showSaveFilePicker(o: object) { return o; } }
export function known() { const w = new Fake() as unknown as Window; return w.showSaveFilePicker({}); }
interface IMain { closeAll(n: number): Promise<void>; }
export class Host {
  private readonly main: IMain;
  constructor(ch: IChannel) { this.main = ProxyChannel.toService<IMain>(ch); }
  stop() { return this.main.closeAll(1); }
}
export function opens(w: Window) { return [w.open('/'), window.open('/')]; }
