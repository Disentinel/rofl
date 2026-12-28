// checks in functions of their own: one says yes, one says it is bad, one throws, one gives back what is left
function isName(s) {
  if (typeof s !== 'string') return false;
  return /^[a-z]+$/.test(s);
}

function isBad(s) {
  if (!/^[a-z]+$/.test(s)) {
    return true;
  }
}

function mustBeName(s) {
  if (!/^[a-z]+$/.test(s)) {
    throw new TypeError('no name: ' + s);
  }
}

function safeName(s) {
  if (!isName(s)) return null;
  return s;
}

module.exports = { isName, isBad, mustBeName, safeName };
