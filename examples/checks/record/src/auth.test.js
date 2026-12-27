// its tests, recorded too: they put functions on what somebody else hands them
exports.dress = (req) => {
  req.logIn = function (user) { this.user = user; };
  req.flash = (text) => { req.said = text; };
};
exports.silent = () => { console.log = (text) => text; };
