export class URI { with(c: string): URI { return new Uri(); } text(): string { return 'URI'; } }
export class Uri extends URI { override text(): string { return 'Uri'; } }
export class Range { constructor(readonly a: number) { } text(): string { return '' + this.a; } }
export class Key { evaluate(): boolean { return true; } }
export class Not { evaluate(): boolean { return false; } }
export type Expr = (
	Key | Not
);
export type Rows = Range[];
export type Dict<V> = Record<string, V>;
export interface Index<V> { [k: string]: V; }
export interface Event<T> { (listener: (e: T) => unknown): void; }
export type Visitor = (k: Key) => boolean;
export interface ITextModel { close(): void; readonly size: number; }
export interface IRegistry { as<T>(id: string): T; readonly onRange: Event<Range>; }
export interface IStore { add<T>(x: T): T; walk(v: Visitor): void; }
export class Model implements ITextModel { size = 1; close(): void { } }
export const Registry: IRegistry = undefined!;
export abstract class Sync {
	protected readonly own: URI = new URI();
	constructor(protected readonly resource: URI) { }
	get range(): Range { return new Range(1); }
}
export function sumBy<T>(xs: readonly T[], fn: (x: T) => number): number { return xs.length; }
export function close<T extends ITextModel>(x: T): T { x.close(); return x; }
export interface IFolder { path(): string; }
export interface IWatched extends IFolder { watch(): void; }
export interface IHeld<T> extends IFolder { get(): T; }
export class Disk implements IWatched { path(): string { return 'disk'; } watch(): void { } }
export class Cache implements IHeld<Key> { path(): string { return 'cache'; } get(): Key { return new Key(); } }
