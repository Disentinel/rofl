import { ILog, IStore } from './log';
export class Svc {
	constructor(private readonly n: number, @ILog private readonly log: any, @IStore store: any) { store.save(); }
	go() { this.log.warn('g'); }
}
