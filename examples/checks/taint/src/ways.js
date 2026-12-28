// What a function of the inside is handed. `held_*`: every caller has checked it, no way from the outside is owed (`way_in`).
// `open_*`: one caller has not, or somebody outside may call it. Each hands its parameter to a sink (`sinks_arg` names all of them).
const { exec } = require('child_process');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, 'files');

function held_by_its_caller(file) {
  return fs.readFileSync(file);
}

function held_two_calls_deep(file) {
  return held_by_its_caller(file);
}

function held_or_written_here(file) {
  return fs.readFileSync(file);
}

function held_by_what_it_opened(file) {
  return fs.createReadStream(file);
}

function open_by_one_caller(file) {
  return fs.readFileSync(file);
}

function open_never_checked(cmd) {
  exec(cmd);
}

function open_checked_for_another(cmd) {
  exec(cmd);
}

function open_not_always_opened(file) {
  return fs.createReadStream(file);
}

exports.open_given_out = function open_given_out(file) {
  return fs.readFileSync(file);
};

exports.serve = function serve(name) {
  const full = path.join(ROOT, name);
  open_by_one_caller(full);
  open_never_checked('ls ' + name);
  let stat;
  if (full.startsWith(ROOT)) stat = fs.statSync(full);
  if (stat) held_by_what_it_opened(full);
  let seen;
  if (full.startsWith(ROOT)) seen = 1;
  if (name.length) seen = 2;
  if (seen) open_not_always_opened(full);
  if (!full.startsWith(ROOT)) return;
  held_two_calls_deep(full);
  held_or_written_here(full);
  held_or_written_here(path.join(ROOT, 'index.html'));
  open_by_one_caller(full);
  open_checked_for_another('cat ' + full);
  exports.open_given_out(full);
};
