// each call of a wrapped function hands its own arguments to the one that was wrapped
const slow = (f) => (...args) => f.apply(null, args);
const each = slow((f) => f());
const twice = slow((f) => [f(), f()]);
each(() => 'each');
twice(() => 'twice');
