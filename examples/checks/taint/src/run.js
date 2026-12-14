// a helper in another file: what it is handed reaches a shell
const { execSync } = require('child_process');

function runShell(cmd) {
  return execSync('bash -c ' + cmd);
}

module.exports = { runShell };
