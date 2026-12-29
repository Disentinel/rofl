// Whoever imports a function calls it as he likes.
export function out(loud) { if (loud) ran('sometimes'); }
out(false);
function listed(loud) { if (loud) ran('sometimes'); }
listed(false);
export { listed as given };
export const made = (loud) => { if (loud) ran('sometimes'); };
made(false);
export default function whole(loud) { if (loud) ran('sometimes'); }
whole(false);
function own(loud) { if (loud) ran('never'); }
own(false);
function ran(word) { return word; }
