// one throw stays in the file, the other leaves it
try { throw new Error("stays"); } catch { }
throw new Error("leaves");
