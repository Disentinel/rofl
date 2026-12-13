// a sanitizer in another file: what it returns is a number, whatever it is handed
function toPort(s) {
  const n = parseInt(s, 10);
  return n;
}

module.exports = { toPort };
