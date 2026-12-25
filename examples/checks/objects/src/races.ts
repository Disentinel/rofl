class Ant { hit() { return 'ant'; } }
class Bee { hit() { return 'bee'; } }
function inTime<T>(p: Promise<T>, ms: number): Promise<T | undefined> {
	return Promise.race([p.finally(() => 0), new Promise<undefined>(done => setTimeout(done, ms))]);
}
async function ant() { return new Ant(); }
async function bee() { return new Bee(); }
export async function ants() { const x: any = await inTime(ant(), 5); x.hit(); }
export async function bees() { const x: any = await inTime(bee(), 5); x.hit(); }
ants(); bees();
const wrapped = (v: any) => Promise.resolve(v);
export async function bee2() { const x: any = await wrapped(new Bee()); x.hit(); }
export async function ant2() { const x: any = await wrapped(new Ant()); x.hit(); }
bee2(); ant2();
