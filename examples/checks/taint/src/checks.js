// The checks an input meets on its way. `clean_*`: the check or the cleaning is good for the sink after it, no path is owed.
// `tainted_*`: it looks like a check and is none, or is good for another kind of sink, or the value is written anew after it.
const { exec, execFile, spawn } = require('child_process');
const fs = require('fs');
const net = require('net');
const path = require('path');
const util = require('util');
const vm = require('vm');
const { isName, isBad, mustBeName, safeName } = require('./valid');

const ROOT = '/srv/files';
const run = util.promisify(exec);

function clean_digits_or_throw() {
  const port = process.env.PORT;
  if (!/^\d+$/.test(port)) throw new Error('port');
  exec('lsof -i:' + port);
}

function clean_inside_the_test() {
  const name = process.env.NAME;
  if (/^[a-z0-9_-]+$/i.test(name)) {
    exec('which ' + name);
  }
}

function clean_no_shell_signs() {
  const cmd = process.env.ARGS;
  if (/[`$&{}[;|]/g.test(cmd)) return;
  exec('curl ' + cmd);
}

function clean_const_holds_the_test() {
  const name = process.env.NAME;
  const good = /^\w+$/.test(name);
  if (!good) return;
  exec('which ' + name);
}

function clean_one_of_a_list() {
  const mode = process.env.MODE;
  if (!['fast', 'slow'].includes(mode)) return;
  exec('build --' + mode);
}

function clean_one_of_a_set() {
  const modes = new Set(['fast', 'slow']);
  const mode = process.env.MODE;
  exec('build --' + (modes.has(mode) ? mode : 'fast'));
}

function clean_case() {
  const mode = process.env.MODE;
  switch (mode) {
    case 'fast':
      exec('build --' + mode);
      break;
  }
}

function clean_is_ip() {
  const host = process.env.HOST;
  if (net.isIP(host)) exec('ping ' + host);
}

function clean_check_elsewhere() {
  const name = process.env.NAME;
  if (!isName(name)) return;
  exec('which ' + name);
}

function clean_bad_elsewhere() {
  const name = process.env.NAME;
  if (isBad(name)) return;
  exec('which ' + name);
}

function clean_must_be() {
  const name = process.env.NAME;
  mustBeName(name);
  exec('which ' + name);
}

function clean_given_back_clean() {
  exec('which ' + safeName(process.env.NAME));
}

function clean_written_over() {
  let name = process.env.NAME;
  if (!/^\w+$/.test(name)) {
    name = 'node';
  }
  exec('which ' + name);
}

function clean_if_there_is_one() {
  let name = process.env.NAME;
  if (name) {
    if (!/^\w+$/.test(name)) throw new Error(name);
  } else {
    name = 'node';
  }
  exec('which ' + name);
}

function clean_there_and_bad() {
  const name = process.env.NAME;
  if (name && !/^\w+$/.test(name)) throw new Error(name);
  exec('which ' + name);
}

function clean_replaced() {
  exec('which ' + process.env.NAME.replace(/[^\w]/g, ''));
}

function clean_reassigned_number() {
  let port = process.env.PORT;
  port = parseInt(port, 10);
  exec('lsof -i:' + port);
}

function clean_dots() {
  const p = process.argv[2];
  if (p.indexOf('..') !== -1) return;
  fs.readFileSync(ROOT + '/' + p);
}

function clean_under_root() {
  const full = path.join(ROOT, process.argv[2]);
  if (!full.startsWith(ROOT)) throw new Error('outside');
  fs.readFileSync(full);
}

function clean_relative() {
  const full = path.resolve(ROOT, process.argv[2]);
  const rel = path.relative(ROOT, full);
  if (rel.startsWith('..')) return;
  fs.readFileSync(full);
}

function clean_dots_taken_out() {
  let p = process.argv[2];
  while (p.indexOf('..') >= 0) p = p.replace('..', '');
  fs.readFileSync(ROOT + '/' + p);
}

function clean_basename() {
  fs.readFileSync(path.join(ROOT, path.basename(process.argv[2])));
}

function clean_normal_from_root() {
  fs.readFileSync(path.join(ROOT, path.normalize('/' + process.argv[2])));
}

function clean_member_replaced() {
  const at = { file: process.argv[2] };
  at.file = at.file.replace(/\.\./g, '');
  fs.readFileSync(ROOT + '/' + at.file);
}

// ---- no check, or not for this

function tainted_letter_somewhere() {
  const name = process.env.NAME;
  if (!/[a-z]/.test(name)) return;
  exec('which ' + name);
}

function tainted_dot_not_escaped() {
  const host = process.env.HOST;
  if (!/^([a-z0-9]+.)*[a-z0-9]+$/.test(host)) return;
  exec('ping ' + host);
}

function tainted_first_line_only() {
  const name = process.env.NAME;
  if (!/^\w+$/m.test(name)) return;
  exec('which ' + name);
}

function tainted_one_side_open() {
  const name = process.env.NAME;
  if (!/^a+$|b/.test(name)) return;
  exec('which ' + name);
}

function tainted_list_lets_signs() {
  const cmd = process.env.ARGS;
  if (/[;|]/.test(cmd)) return;
  exec('curl ' + cmd);
}

function tainted_dots_are_no_shell() {
  const p = process.argv[2];
  if (p.includes('..')) return;
  exec('cat ' + p);
}

function tainted_wrong_arm() {
  const name = process.env.NAME;
  if (/^\w+$/.test(name)) return;
  exec('which ' + name);
}

function tainted_after_the_arm() {
  const name = process.env.NAME;
  if (/^\w+$/.test(name)) {
    console.log('good');
  }
  exec('which ' + name);
}

function tainted_only_says_so() {
  const name = process.env.NAME;
  if (!/^\w+$/.test(name)) console.log('bad');
  exec('which ' + name);
}

function tainted_either_will_do(force) {
  const name = process.env.NAME;
  if (force || /^\w+$/.test(name)) exec('which ' + name);
}

function tainted_written_after() {
  let name = process.env.NAME;
  if (!/^\w+$/.test(name)) return;
  name = process.env.OTHER;
  exec('which ' + name);
}

function tainted_another_name() {
  const name = process.env.NAME;
  const other = process.env.OTHER;
  if (!/^\w+$/.test(name)) return;
  exec('which ' + other);
}

function tainted_prefix_not_in_order() {
  const full = ROOT + '/' + process.argv[2];
  if (!full.startsWith(ROOT)) return;
  fs.readFileSync(full);
}

function tainted_first_replaced() {
  exec('which ' + process.env.NAME.replace(/[^\w]/, ''));
}

function tainted_climb_taken_out_once() {
  fs.readFileSync(ROOT + '/' + process.argv[2].replace(/\.\.\//g, ''));
}

function tainted_seen_before() {
  const seen = [process.env.NAME];
  const name = process.env.OTHER;
  if (seen.includes(name)) exec('which ' + name);
}

function clean_every_dot_pair() {
  fs.readFileSync(ROOT + '/' + process.argv[2].replaceAll('..', ''));
}

function clean_path_of_an_address() {
  const at = new URL(process.argv[2], 'http://localhost').pathname;
  fs.readFileSync(ROOT + path.normalize(at));
}

// ---- the sinks beside `exec(` and `eval(`

function tainted_vm() {
  vm.runInNewContext(process.env.CODE);
}

function tainted_eval_by_itself() {
  (0, eval)(process.env.CODE);
}

function tainted_promised() {
  return run('ls ' + process.env.DIR);
}

function tainted_joined_on() {
  let cmd = 'ls';
  cmd += ' ' + process.env.DIR;
  exec(cmd);
}

function tainted_shell_asked_for() {
  spawn('ls', [process.env.DIR], { shell: true });
}

function argument_list() {
  execFile('ls', [process.env.DIR]);
}

function clean_two_dots_and_more() {
  fs.readFileSync(ROOT + '/' + process.argv[2].replace(/\.{2,}/g, ''));
}

function tainted_two_dots_and_a_letter() {
  fs.readFileSync(ROOT + '/' + process.argv[2].replace(/\.{2}x/g, ''));
}
