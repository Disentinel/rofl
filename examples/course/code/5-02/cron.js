const jobs = require('./jobs');

function runNightly() {
  for (const job of jobs.nightly) job(30);
}

runNightly();
