// what is declared a string, a number or an enum is asked for no object
import { Tool } from './run';
enum Side { Left, Right }
class Place { constructor(public path: string, public side: Side) { } }
const read = (path: string) => { (path as any).go(); };
const name_of = (x: any): string => x;
function by_value() { const t: any = new Tool(); t.go(); }
function none_param() { const t: any = new Tool(); read(t); }
function none_field() { const t: any = new Tool(); (new Place(t, Side.Left).path as any).go(); }
function none_enum() { const t: any = new Tool(); (new Place('a', t).side as any).go(); }
function none_result() { const t: any = new Tool(); (name_of(t) as any).go(); }
