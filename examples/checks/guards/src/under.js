// What an effect hangs on: js-guards-check.rofl says of each function here what `effect_under` owes it.
const fs = require('fs');
const env = { slim: readFlag(), list: [] };
function readFlag() { return globalThis.slim; }

// always
function prints(x) { console.log(x); }
function printsBelow(x) { prints(x); }
function printsBothWays(x) { if (x) prints(x); prints('end'); }
function printsInTry(x) { try { prints(x); } catch { } }
function printsAtLast(x) { try { x(); } finally { prints('end'); } }
function printsOnce() { do { prints(1); } while (env.slim); }
function printsMade() { return new Promise((ok) => { prints(1); ok(); }); }
class Keeps { constructor() { this.at = Date.now(); } }
function makes() { return new Keeps(); }

// a test of what it keeps or finds out
function printsIfSlim() { if (env.slim) prints('slim'); }
function printsEach() { for (const x of env.list) prints(x); }
function printsEvery() { env.list.forEach((x) => prints(x)); }
function printsAfter() { if (!env.slim) return; prints('slim'); }
function printsWhile() { while (env.slim) { if (env.list.length) break; } env.slim && prints(1); }
function printsSlimBelow(x) { printsIfSlim(); }

// a test of what it was handed
function printsIf(x) { if (x) prints(x); }
function printsUnless(x) { if (!x.loud) return null; prints(x); }
function printsOption({ watch }) { watch && prints('watch'); }
function printsCase(x) { switch (x.kind) { case 'a': prints(x); } }
function printsOver(xs) { xs.forEach((x) => prints(x)); }
function printsIfBelow() { printsIf(env.slim); }
function printsDeep(x) { if (env.slim) printsIf(x); }
function printsDefault(how = prints) { how('end'); }

// a failure
function printsFailed(x) { try { x(); } catch (e) { prints(e); } }
function printsFailedBelow() { printsFailed(() => 1); }
function printsFailedIf(x) { try { x(); } catch (e) { if (x.loud) prints(e); } }
async function printsRejected(p) { await p.catch((e) => prints(e)); }
function writesAndPrints(x) { try { fs.writeFileSync('a', x); } catch (e) { prints(e); } }
// a default, in the method of an heir the class above runs
class Way { run(x) { this.go(x); } go() { } }
class Loud extends Way { go(x, how = prints) { how(x); } }
class Still extends Way { go() { return 1; } }
function goesQuietly() { new Loud().go(1, readFlag); }
function goesLoud() { new Loud().run(1); }
// two ways, the surer one told
function printsFailedOrSlim(x) { if (env.slim) prints(1); printsFailed(x); }

module.exports.under = [printsBelow, printsBothWays, printsInTry, printsAtLast, printsOnce, printsMade, makes, printsEach, printsEvery, printsAfter, printsWhile,
  printsSlimBelow, printsUnless, printsOption, printsCase, printsOver, printsIfBelow, printsDeep, printsDefault, printsFailedBelow, printsFailedIf, printsRejected,
  writesAndPrints, printsFailedOrSlim, goesQuietly, goesLoud, Still];
