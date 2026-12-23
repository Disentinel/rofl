import { Inst, Coll, Desc } from './inst';
import { ILog, IStore, IApp, NullLog, FileLog, Store } from './log';
import { App } from './app';
class TestInst extends Inst {
	get(k: any): any { return this.c.get(k); }
	stub(k: any, v: any): any { this.c.set(k, v); return v; }
}
const t = new TestInst(new Coll([ILog, new NullLog()], [IStore, new Desc(Store)]));
t.stub(IApp, t.createInstance(App));
t.get(IApp).start();
