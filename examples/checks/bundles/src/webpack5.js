(() => {
	var __webpack_modules__ = ({
"./src/cat.js": ((module) => {
module.exports = class Cat { speak() { return "meow"; } };
}),
"./src/dog.js": ((module) => {
module.exports = class Dog { speak() { return "woof"; } };
}),
17: ((__unused_webpack_module, __webpack_exports__, __webpack_require__) => {
"use strict";
__webpack_require__.d(__webpack_exports__, { feed: () => (feedAll), "default": () => wash });
function feedAll(pet) { pet.speak(); }
function wash() {}
}),
	});
	var __webpack_module_cache__ = {};
	function __webpack_require__(moduleId) {
		var cachedModule = __webpack_module_cache__[moduleId];
		if (cachedModule !== undefined) { return cachedModule.exports; }
		var module = __webpack_module_cache__[moduleId] = { exports: {} };
		__webpack_modules__[moduleId](module, module.exports, __webpack_require__);
		return module.exports;
	}
	__webpack_require__.d = (exports, definition) => {
		for(var key in definition) {
			Object.defineProperty(exports, key, { enumerable: true, get: definition[key] });
		}
	};
	var Cat = __webpack_require__("./src/cat.js");
	var Dog = __webpack_require__("./src/dog.js");
	var care = __webpack_require__(17);
	new Cat().speak();
	new Dog().speak();
	(0, care.feed)(new Dog());
	(0, care["default"])();
})();
