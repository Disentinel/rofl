// A script: what stands at its top is every script's, and shared-too.js writes there.
const SETTINGS = { on: false }, OWN = { on: false };
var QUIET = false, OWN_TOO = false;
const another = () => { if (SETTINGS.on) ran('sometimes'); if (QUIET) ran('sometimes'); if (OWN.on) ran('never'); if (OWN_TOO) ran('never'); };
