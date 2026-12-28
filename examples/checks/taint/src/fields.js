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

// what a handed function gives is for the one who handed it, not for all who call the same code
class Cell {
  constructor(get) {
    this.get = get;
  }
  read() {
    return this.get();
  }
}

function relay(get) {
  return get();
}

function tainted_handed_and_given_back() {
  exec(relay(() => process.argv[2]));
}

function clean_read_of_another_cell() {
  return new Cell(() => process.argv[2]).read();
}

function clean_relay_of_another() {
  return relay(() => process.argv[2]).length;
}

function plain() {
  exec(new Cell(() => 'ls').read());
  exec(relay(() => 'ls'));
}

// the environment put in an object makes no setting of the object's other keys
function job_mode() {
  const job = { env: process.env, mode: 'quiet' };
  return job.mode + job.env.HOME_OF_JOB;
}

module.exports = { tainted_field_of_a_class, tainted_field_of_a_prototype, clean_field_checked_before, tainted_handed_and_given_back,
  clean_read_of_another_cell, clean_relay_of_another, plain, job_mode };
