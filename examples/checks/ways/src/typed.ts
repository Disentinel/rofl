// what is declared a string may still be an object with methods of its own
import { plain } from './run';
const with_method = (s: string): string => Object.assign(s, { start() { plain(); } });
class Kept { constructor(public path: string) { } go() { (this.path as any).start(); } }
const open_it = (path: string) => { (path as any).start(); };
function by_string_with_method() { open_it(with_method('a')); }
function by_string_in_a_field() { new Kept(with_method('b')).go(); }
