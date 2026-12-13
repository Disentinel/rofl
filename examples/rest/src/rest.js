const fs = require('fs');
function save(...args) { fs.writeFileSync(args[0], args[1]); }
save("one.json", "1");
save("two.json", "2");
function first(...xs) { return xs[0]; }
const picked = first("a.json", "b.json");
fs.writeFileSync(picked, "x");
function each(...fns) { fns[0](); }
each(() => fs.unlinkSync("gone.json"));
