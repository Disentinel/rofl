// An instance that makes another of its class hands its constructor what nobody sees here.
function ran(word) { return word; }
class Again { constructor(loud) { if (loud) ran('sometimes'); } twin(x) { return new this.constructor(x); } }
exports.first = new Again(false);
