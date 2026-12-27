// The taint fixture: each function is one case, its name says the answer the model owes.
const { exec, spawn } = require('child_process');
const fs = require('fs');
const http = require('http');
const mysql = require('mysql');
const { runShell } = require('./run');
const { toPort } = require('./clean');

function tainted_env_exec() {
  const dir = process.env.TARGET_DIR;
  exec('ls ' + dir);
}

function tainted_argv_write() {
  const out = process.argv[2];
  fs.writeFileSync(out, 'hello');
}

function tainted_file_eval() {
  const code = fs.readFileSync('plugin.js', 'utf8');
  eval(code);
}

function tainted_template_spawn() {
  const { BRANCH } = process.env;
  spawn('sh', ['-c', `git checkout ${BRANCH}`]);
}

function tainted_field_exec() {
  const opts = { cmd: process.env.CMD };
  exec(opts.cmd);
}

function tainted_callback_exec() {
  fs.readFile('job.txt', 'utf8', (err, text) => {
    exec(text.trim());
  });
}

function tainted_cross_file() {
  runShell(process.argv[3]);
}

function tainted_sql() {
  const db = mysql.createConnection({});
  db.query("SELECT * FROM users WHERE name = '" + process.env.USER + "'");
}

function tainted_request_fetch() {
  http.createServer((req, res) => {
    fetch(req.url);
  });
}

function clean_constant_exec() {
  exec('ls /tmp');
}

function clean_number_exec() {
  const n = Number(process.env.COUNT);
  exec('head -n ' + n);
}

function clean_sanitizer_cross_file() {
  const port = toPort(process.env.PORT);
  exec('nc -l ' + port);
}

function clean_sql_parameters() {
  const db = mysql.createConnection({});
  db.query('SELECT * FROM users WHERE name = ?', [process.env.USER]);
}

function clean_length_exec() {
  exec('sleep ' + (process.argv.length - 1));
}

function tainted_replace_exec() {
  exec('ls X'.replace('X', process.env.PART));
}

function clean_asked_exec() {
  exec('test ' + 'abc'.includes(process.env.PART));
}

function lost_package() {
  require('other-pkg').go(process.env.PART);
}

function lost_param(f) {
  f(process.argv[4]);
}

function lost_list() {
  const all = [];
  all.push(process.env.PART);
  exec(all.join(' '));
}
