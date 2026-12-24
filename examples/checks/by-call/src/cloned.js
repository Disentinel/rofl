// what a package's `clone` gives back is of the kind that very call was handed
import { clone } from '@hapi/hoek';
class Base { kind() { return this.told(); } again() { const next = clone(this); next.flag = () => 'flag'; return next; } }
class Text extends Base { told() { return 'text'; } }
const text = new Text().again();
text.told();
text.flag();
text.kind();
const table = clone({ row: { cell: () => 'cell' } });
table.row.cell();
