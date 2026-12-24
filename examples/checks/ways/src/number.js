const run = require('./run.js');

// a number stands where the model looks for a text: a key, and a word met letter by letter
const table = { 1: run.plain, Two: run.plain };
function by_a_key_in_small_letters(name) {
  for (const k of ['Two', 1]) if (String(k).toLowerCase() === 'Two'.toLowerCase()) table[k]();
}
function none_sends_a_number_key() {
  console.log({ 1: { two: 3 } });
}
module.exports = { by_a_key_in_small_letters, none_sends_a_number_key };
