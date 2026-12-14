// CommonJS: what module.exports hands out is an entry too, and so are the methods of the class it is
class Parser {
  escapes_method(text) { return JSON.parse(text); }
  caught_method(text) { try { return JSON.parse(text); } catch (e) { return null; } }
}
module.exports = Parser;
