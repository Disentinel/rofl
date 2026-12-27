// a global put at three places, as tests put their own `fetch`: read bare, read of the object, kept to be put back
const bare = () => answer('a');
const there = () => globalThis.answer('b');
const both = () => { bare(); there(); };
globalThis.answer = () => 'one';
const kept = globalThis.answer;
both();
globalThis.answer = () => 'two';
both();
globalThis.answer = kept;
both();
