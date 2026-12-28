// Whoever imports an object may write a place of it.
export const settings = { on: false };
const named = { on: false }, own = { on: false };
export { named };
function whoeverImports() { if (settings.on) ran('sometimes'); if (named.on) ran('sometimes'); if (own.on) ran('never'); }
