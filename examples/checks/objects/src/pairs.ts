class Uri { constructor(readonly path: string) { } key() { return this.path; } }
class Entry<T> { constructor(readonly uri: Uri, readonly value: T) { } }
class ByUri<T> {
	private readonly map = new Map<string, Entry<T>>();
	set(uri: Uri, value: T): this { this.map.set(uri.key(), new Entry(uri, value)); return this; }
	*entries(): any { for (const entry of this.map.values()) { yield [entry.uri, entry.value]; } }
	*[Symbol.iterator](): any { for (const [, entry] of this.map) { yield [entry.uri, entry.value]; } }
}
class Cat { hit() { return 'cat'; } }
class Dog { hit() { return 'dog'; } }
class Cow { hit() { return 'cow'; } }
const cats = new ByUri<Cat>(); cats.set(new Uri('a'), new Cat());
const dogs = new ByUri<Dog>(); dogs.set(new Uri('b'), new Dog());
const cows = new ByUri<Cow>(); cows.set(new Uri('c'), new Cow());
for (const [k, v] of cats) { k.key(); v.hit(); }
for (const [, v] of dogs.entries()) { v.hit(); }
function each(m: ByUri<Dog>) { for (const [k, v] of m) { v.hit(); } }
each(dogs);
const [first] = cows; first[1].hit();
const list = [...cats]; list[0][1].hit();
