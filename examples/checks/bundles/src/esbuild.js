var __getOwnPropNames = Object.getOwnPropertyNames;
var __commonJS = (cb, mod) => function __require() {
  return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
};
var require_door = __commonJS({
  "src/door.js"(exports, module) {
    exports.open = function openDoor2() {};
  }
});
var require_win = __commonJS({
  "src/win.js"(exports, module) {
    module.exports = { open: function openWindow2() {} };
  }
});
var small = (t, e) => () => { try { return e || t((e = { exports: {} }).exports, e), e.exports } catch (r) { throw e = 0, r } };
var ra = small((e) => { e.open = function openA() {}; });
var rb = small((e, m) => { m.exports.open = function openB() { ra().open(); }; });
var door = require_door();
door.open();
require_win().open();
ra().open();
rb().open();
