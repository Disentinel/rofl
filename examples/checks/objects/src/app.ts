import { IInst } from './inst';
import { Svc } from './impl';
export class App {
	constructor(@IInst private readonly inst: any) {}
	start() { this.inst.createInstance(Svc, 1).go(); }
}
