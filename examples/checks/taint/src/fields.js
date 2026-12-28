// An input one method puts in a field of the object, and another reads there.
const { exec } = require('child_process');

class Keeper {
  constructor(file, options) {
    this.file = file;
    this.options = { extra: options };
    this.lines = Number(file);
  }
  show() {
    exec('cat ' + this.file);
  }
  command() {
    return 'wc ' + this.file;
  }
  get line() {
    return 'head ' + this.file;
  }
  count() {
    const self = this;
    exec(self.command());
  }
  first() {
    exec(this.line);
  }
  calm() {
    exec('head -' + this.lines);
  }
}

function Old(name) {
  this.names = {};
  this.names.first = name;
}
Old.prototype.run = function () {
  exec('echo ' + this.names.first);
};

class Careful {
  constructor(name) {
    if (!/^\w+$/.test(name)) throw new Error(name);
    this.name = name;
  }
  run() {
    exec('which ' + this.name);
  }
}

function tainted_field_of_a_class() {
  new Keeper(process.env.FILE).show();
}

function tainted_field_of_a_prototype() {
  new Old(process.env.NAME).run();
}

function clean_field_checked_before() {
  new Careful(process.env.NAME).run();
}

module.exports = { tainted_field_of_a_class, tainted_field_of_a_prototype, clean_field_checked_before };
