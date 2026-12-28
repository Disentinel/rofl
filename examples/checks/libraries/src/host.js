// what the host runs under a key of its options, and names of the host taken by a pattern
const https = require('https');
const http = require('http');
const net = require('net');
const { performance } = require('node:perf_hooks');
const { setInterval } = global;

function plain_conn(o) { return net.connect(o); }
function put_dial(options) {
  const opts = { port: 1, createConnection: undefined, ...options };
  opts.createConnection = opts.createConnection || plain_conn;
  const request = opts.secure ? https.request : http.request;
  return request(opts);
}
function url_dial(url) { return http.get(url, { createConnection: () => plain_conn(1) }); }
function bare_net(url) { return http.get(url, { headers: {} }); }
function now_clock() { return performance.now(); }
function every_sleep() { setInterval(() => 1, 10); }

exports.tick = function () { return performance.now(); };
function own_clock() { return exports.tick(); }
