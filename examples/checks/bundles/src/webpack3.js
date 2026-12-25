module.exports =
(function(modules) {
	var installedModules = {};
	function __webpack_require__(moduleId) {
		if(installedModules[moduleId]) {
			return installedModules[moduleId].exports;
		}
		var module = installedModules[moduleId] = { i: moduleId, l: false, exports: {} };
		modules[moduleId].call(module.exports, module, module.exports, __webpack_require__);
		module.l = true;
		return module.exports;
	}
	__webpack_require__.d = function(exports, name, getter) {
		if(!__webpack_require__.o(exports, name)) {
			Object.defineProperty(exports, name, { configurable: false, enumerable: true, get: getter });
		}
	};
	__webpack_require__.n = function(module) {
		var getter = module && module.__esModule ?
			function getDefault() { return module['default']; } :
			function getModuleExports() { return module; };
		__webpack_require__.d(getter, 'a', getter);
		return getter;
	};
	__webpack_require__.o = function(object, property) { return Object.prototype.hasOwnProperty.call(object, property); };
	return __webpack_require__(__webpack_require__.s = 5);
})([
(function(module, exports) {
module.exports = require("fs");
}),
(function(module, exports, __webpack_require__) {
exports.open = function openDoor() { return __webpack_require__(0).readFileSync("door"); };
}),
(function(module, exports, __webpack_require__) {
exports.open = function openWindow() { return "window"; };
}),
(function(module, exports) {
module.exports = function knock(who) { who(); };
}),
(function(module, __webpack_exports__, __webpack_require__) {
/* harmony export (binding) */ __webpack_require__.d(__webpack_exports__, "a", function() { return bell; });
__webpack_exports__["b"] = lamp;
function bell() {}
function lamp() {}
}),
(function(module, exports, __webpack_require__) {
var door = __webpack_require__(1);
var win = __webpack_require__(2);
var knock = __webpack_require__(3);
var four = __webpack_require__(4);
var fs = __webpack_require__(0);
var fs_default = __webpack_require__.n(fs);
var knock_default = __webpack_require__.n(knock);
door.open();
win.open();
knock(function guest() {});
four.a();
four["b"]();
fs.writeFileSync("x", "y");
fs_default.a.unlinkSync("x");
knock_default.a(function thief() {});
knock_default()(function cat() {});
}),
]);
