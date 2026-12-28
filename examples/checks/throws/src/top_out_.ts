// thrown outside any function, and out of the file: whoever loads it gets the error
if (process.argv.length > 9) throw new Error("no such flag");
try { JSON.parse("{"); } catch (e) { throw new Error("rethrown"); }
