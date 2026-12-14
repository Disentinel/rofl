const fs = require('fs');
const { execSync } = require('child_process');
import os from 'os';

function readIt(p) { return fs.readFileSync(p); }
function run() { execSync('ls'); }
function host() { return os.hostname(); }
function complain(m) { console.error(m); process.stderr.write(m); }
function named() { return [1].map(fs.readFileSync); }
module.exports = { readIt, run, host, complain, named };
