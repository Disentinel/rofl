// The same between callbacks: a function handed on runs in another turn, and finds what other turns left there. The
// word before `_` owes as in app.js; `stale` a place asked about before the turn and used after it, `path` a file asked
// about in one turn and changed in a later one, and their twins `fresh` and `once`.
import * as fs from "node:fs";
import { get } from "somewhere";

let token = null;
let asking = false;
let ready = false;

// two callers find no token and both ask for one
export function race_token(next) {
  if (token === null) {
    get("/token", (err, body) => {
      token = body;
      next(token);
    });
  } else next(token);
}
// the first caller takes the place before it waits
export function atomic_marked(next) {
  if (asking) return;
  asking = true;
  get("/token", () => {
    asking = false;
    next();
  });
}
// it looks again when its turn comes
export function atomic_again(next) {
  if (token) return next(token);
  get("/token", (err, body) => {
    if (!token) token = body;
    next(token);
  });
}
// whoever runs it writes the same, and nobody decides by it
export async function atomic_constant() {
  console.log(ready);
  await get("/ready");
  ready = true;
}
// the binding is made anew for each run
export function atomic_own(load) {
  let body = load();
  (async () => {
    body = await get(body);
  })();
  return () => body;
}
export function forget() {
  token = null;
}

class Line {
  constructor(url) {
    this.url = url;
    this.socket = get(url);
  }
  close() {
    this.socket = null;
  }
  stale(m) {
    if (!this.socket) return;
    setTimeout(() => {
      this.socket.send(m);
    }, 10);
  }
  fresh(m) {
    const self = this;
    setTimeout(function () {
      if (self.socket) self.socket.send(m);
    }, 10);
  }
  // nobody writes the url but the one who makes the line
  fixed(m) {
    if (!this.url) return;
    setTimeout(() => m(this.url.length), 10);
  }
}
export function stale_socket(m) {
  new Line("a").stale(m);
}
export function fresh_socket(m) {
  const line = new Line("b");
  line.fresh(m);
  line.fixed(m);
  line.close();
}

export function path_made(dir, done) {
  fs.stat(dir, (err) => {
    if (err) fs.mkdir(dir, done);
    else done();
  });
}
function create(file, done) {
  fs.writeFile(file, "", done);
}
export function path_handed(name, done) {
  fs.exists(name, (there) => {
    if (!there) create(name, done);
  });
}
export async function path_awaited(name) {
  const { size } = await fs.promises.stat(name);
  if (size > 100) await fs.promises.unlink(name);
}
// another file, and one turn
export function once_other(name, copy, done) {
  fs.stat(name, () => fs.unlink(copy, done));
}
export function once_written(name, done) {
  fs.writeFile(name, "x", { flag: "wx" }, done);
}

// atomic: the place is taken in the turn that found it free, and given back in a later one
let engaged = false;
export function atomic_taken(work) {
  if (engaged) {
    return;
  }
  engaged = true;
  setTimeout(() => { engaged = false; work(); }, 5);
}
// ..and what the later turn empties it does not fill
let link = fs.createWriteStream("log");
export function atomic_emptied(work) {
  if (!link) {
    return;
  }
  setTimeout(() => { link = null; work(); }, 5);
}
// race: with braces too
let loaded = null;
export function race_braces(url, done) {
  if (loaded) {
    done(loaded);
    return;
  }
  fs.readFile(url, (err, text) => { loaded = text; done(text); });
}
// atomic: taken right after the call, in the same turn
let queued = false;
export function atomic_after(work) {
  if (!queued) {
    setTimeout(() => { queued = work(); }, 5);
    queued = true;
  }
}
// race: taken at once in one arm alone
let shown = null;
export function race_arm(delay, show) {
  if (!shown) {
    if (delay > 0) {
      setTimeout(() => { shown = show(); }, delay);
    } else {
      shown = show();
    }
  }
}
