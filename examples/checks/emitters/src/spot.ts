// `(async () => { .. })()` is run where it is written, and `start` of a stream while the stream is made: who hands them a function has it run
async function write_open(out: () => Promise<void>) { (async () => { await out(); })(); }
export function weather_net() { return write_open(async () => { await fetch('/weather'); }); }
export function shown_stdout() { return write_open(async () => { console.log('shown'); }); }
export function quiet_none() { return write_open(async () => {}); }
// written and not run here
function later_none(out: () => void) { return () => { out(); }; }
export function kept_none() { return later_none(() => { fetch('/kept'); }); }
export function stream_net() { return new ReadableStream({ async start() { await fetch('/first'); } }); }
export function asked_none() { return new ReadableStream({ cancel() { fetch('/gone'); } }); }
