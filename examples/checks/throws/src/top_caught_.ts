// thrown outside any function, and each caught by a try of the file: the file stands where a function's name would
try { throw new Error("plain"); } catch { }
if (process.argv.length > 9) {
  try { try { throw new Error("no handler here"); } finally { console.log("on the way"); } } catch { }
}
for (const n of [1, 2]) {
  try { if (n > 1) throw new Error("in a loop"); } catch { }
}
try { await Promise.reject(new Error("refused")); } catch { }
Promise.reject(new Error("handled")).catch(() => 0);
try { await new Promise((_, reject) => reject(new Error("settled"))); } catch { }
