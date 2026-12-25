class Oak { hit() { return 'oak'; } }
class Yew { hit() { return 'yew'; } }
const left: any = { size: 1 }, right: any = { size: 2 };
function fill(box: any, what: any) { if (box !== undefined && box !== 'none') { box.item = what; } }
function use(box: any) { if (box !== undefined && box !== 'none') {
	box.item.hit(); } }
fill(left.box, new Oak());
use(right.box);
const real: any = { item: new Yew() }; use(real);
