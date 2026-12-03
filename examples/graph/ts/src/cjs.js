const { aid } = require("./lib/util");
const Maker = require("./lib/maker");
module.exports = function plain() {
  aid();
  Buffer.from("x");
  return new Maker().build();
};
