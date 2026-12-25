// an object made from another: the methods of the one find on `this` what was written on the other
const base = {
  hello() { return this.say(); },
  say() { return this.words(); },
};
const make = () => Object.create(base);
const made = make();
made.words = () => 'hi';
made.hello();
const other = { greet() { return this.words(); } };
const later = { words: () => 'later' };
Object.setPrototypeOf(later, other);
later.greet();
