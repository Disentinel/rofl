// The shapes of a race (domains/cs/software/code/js/rules/js-races.rofl), each cut from a race that was found in a
// package and mended. `raced_KIND` holds the race, `mended_KIND` the same code as its mend left it.
import fs from 'node:fs';
import fse from 'fs-extra';
import { EventEmitter } from 'node:events';
import { Readable } from 'node:stream';

// socket.io: both openings and each ping lay the timer, and only the last is cleared
export function raced_timer_laid_twice() {
  class Pinger {
    onOpen() {
      this.lay();
    }
    onPing() {
      this.lay();
    }
    lay() {
      this.timer = setTimeout(() => {
        this.emit('ping');
      }, 25000);
    }
    emit(what) {
      this.last = what;
    }
    onClose() {
      clearTimeout(this.timer);
    }
  }
  return new Pinger();
}
export function mended_timer_laid_twice() {
  class Pinger {
    onOpen() {
      this.lay();
    }
    onPing() {
      this.lay();
    }
    lay() {
      clearTimeout(this.timer);
      this.timer = setTimeout(() => {
        this.emit('ping');
      }, 25000);
    }
    emit(what) {
      this.last = what;
    }
    onClose() {
      clearTimeout(this.timer);
    }
  }
  return new Pinger();
}

// engine.io-client: closed while it was opening, and opened all the same
export function raced_state_set_back(transport) {
  class Link {
    constructor() {
      this.state = 'opening';
      transport.on('open', this.onOpen.bind(this));
    }
    onOpen() {
      this.state = 'open';
    }
    close() {
      if (this.state === 'opening' || this.state === 'open') this.state = 'closing';
    }
  }
  return new Link();
}
export function mended_state_set_back(transport) {
  class Link {
    constructor() {
      this.state = 'opening';
      transport.on('open', this.onOpen.bind(this));
    }
    onOpen() {
      if (this.state !== 'opening') return;
      this.state = 'open';
    }
    close() {
      if (this.state === 'opening' || this.state === 'open') this.state = 'closing';
    }
  }
  return new Link();
}

// kue: `job` is true while the next one is fetched, and the shutdown fails `true`
export function raced_stand_in_used(queue) {
  class Worker {
    fetch() {
      this.job = true;
      queue.take((job) => {
        this.job = job;
      });
    }
    shutdown() {
      if (this.job) {
        this.failed(this.job, 'Shutdown');
      }
    }
    failed(job, why) {
      job.error(why);
    }
  }
  return new Worker();
}
export function mended_stand_in_used(queue) {
  class Worker {
    fetch() {
      this.job = true;
      queue.take((job) => {
        this.job = job;
      });
    }
    shutdown() {
      if (this.job) {
        if (this.job !== true) this.failed(this.job, 'Shutdown');
      }
    }
    failed(job, why) {
      job.error(why);
    }
  }
  return new Worker();
}

// grpc-js: a server bound while it is shut down joins a list whose servers have been closed
export function raced_added_after_sweep(listen) {
  class Server {
    constructor() {
      this.servers = [];
    }
    bind(port) {
      setTimeout(() => {
        this.servers.push(listen(port));
      }, 1);
    }
    stop() {
      for (const s of this.servers) {
        s.close();
      }
      this.servers = [];
    }
  }
  return new Server();
}
export function mended_added_after_sweep(listen) {
  class Server {
    constructor() {
      this.servers = [];
      this.stopped = false;
    }
    bind(port) {
      setTimeout(() => {
        if (this.stopped) return;
        this.servers.push(listen(port));
      }, 1);
    }
    stop() {
      this.stopped = true;
      for (const s of this.servers) {
        s.close();
      }
      this.servers = [];
    }
  }
  return new Server();
}

// hls.js: the retry is a timer nobody keeps, so an aborted load begins again
export function raced_loose_timer() {
  class Loader {
    load() {
      this.request = new XMLHttpRequest();
      this.request.onloadend = this.onEnd.bind(this);
    }
    onEnd() {
      setTimeout(this.load.bind(this), 1000);
    }
    abort() {
      if (this.request) {
        this.request.abort();
      }
    }
  }
  return new Loader();
}
export function mended_loose_timer() {
  class Loader {
    load() {
      this.request = new XMLHttpRequest();
      this.request.onloadend = this.onEnd.bind(this);
    }
    onEnd() {
      this.retry = setTimeout(this.load.bind(this), 1000);
    }
    abort() {
      clearTimeout(this.retry);
      if (this.request) {
        this.request.abort();
      }
    }
  }
  return new Loader();
}

// solid-query: the refetch put off in the subscription runs after it ended
export function raced_put_off_outlives(observer, refetch) {
  let unsubscribe = null;
  const start = () => {
    unsubscribe = observer.subscribe(() => {
      queueMicrotask(() => refetch());
    });
  };
  const stop = () => {
    if (unsubscribe) unsubscribe();
  };
  return { start, stop };
}
export function mended_put_off_outlives(observer, refetch) {
  let unsubscribe = null;
  const start = () => {
    unsubscribe = observer.subscribe(() => {
      queueMicrotask(() => {
        if (unsubscribe) refetch();
      });
    });
  };
  const stop = () => {
    if (unsubscribe) unsubscribe();
    unsubscribe = null;
  };
  return { start, stop };
}

// grpc-js: cancelled while the metadata was fetched, and the call is made all the same
export function raced_made_past_the_closer(connect, metadata) {
  class Call {
    constructor() {
      this.child = null;
      this.ended = false;
    }
    start() {
      if (this.ended) return;
      metadata().then((m) => {
        this.child = connect(m);
      });
    }
    cancel() {
      this.ended = true;
      if (this.child) {
        this.child.cancel();
      }
    }
  }
  return new Call();
}
export function mended_made_past_the_closer(connect, metadata) {
  class Call {
    constructor() {
      this.child = null;
      this.ended = false;
    }
    start() {
      if (this.ended) return;
      metadata().then((m) => {
        if (this.ended) return;
        this.child = connect(m);
      });
    }
    cancel() {
      this.ended = true;
      if (this.child) {
        this.child.cancel();
      }
    }
  }
  return new Call();
}

// pg-query-stream: rows come after the stream was closed
export function raced_pushed_after_end(fetch) {
  class Rows extends Readable {
    _read() {
      if (this.closing) return;
      setImmediate(() => {
        const row = fetch();
        this.push(row);
      });
    }
    close() {
      this.closing = true;
      setImmediate(() => {
        this.push(null);
      });
    }
  }
  return new Rows();
}
export function mended_pushed_after_end(fetch) {
  class Rows extends Readable {
    _read() {
      if (this.closing) return;
      setImmediate(() => {
        const row = fetch();
        if (this.closing) return;
        this.push(row);
      });
    }
    close() {
      this.closing = true;
      setImmediate(() => {
        this.push(null);
      });
    }
  }
  return new Rows();
}

// pouchdb: the last write of a batch does not ask whether the replication was called off
export function raced_one_turn_forgets(state, target) {
  const write = () => {
    if (state.cancelled) {
      return;
    }
    target.write().then(() => {
      target.mark();
    });
    target.write().then(() => {
      if (state.cancelled) {
        return;
      }
      target.mark();
    });
  };
  const first = () => target.write().then(() => {
    if (state.cancelled) {
      return;
    } write();
  });
  return first;
}

// got: an error and a retry come of one request; the promise is settled, and the request made again
export function raced_begun_again(send) {
  return new Promise((resolve, reject) => {
    const make = (n) => {
      const request = send(n);
      request.on('error', (error) => {
        reject(error);
      });
      request.once('retry', (count) => {
        make(count);
      });
    };
    make(0);
  });
}
export function mended_begun_again(send) {
  let settled = false;
  const settle = () => {
    settled = true;
  };
  return new Promise((resolve, reject) => {
    const make = (n) => {
      const request = send(n);
      request.on('error', (error) => {
        settle();
        reject(error);
      });
      request.once('retry', (count) => {
        if (settled) {
          return;
        }
        make(count);
      });
    };
    make(0);
  });
}

// shaka-player: the reference asks the template for its address after the index let go of it
class Reference {
  constructor(uris) {
    this.uris = uris;
  }
}
export function raced_kept_callback(template) {
  class Index {
    constructor() {
      this.template = template;
    }
    get() {
      if (!this.template) {
        return null;
      } return new Reference(() => this.template.media);
    }
    release() {
      this.template = null;
    }
  }
  return new Index();
}
export function mended_kept_callback(template) {
  class Index {
    constructor() {
      this.template = template;
    }
    get() {
      if (!this.template) {
        return null;
      } const t = this.template;
      return new Reference(() => t.media);
    }
    release() {
      this.template = null;
    }
  }
  return new Index();
}

// kue: the worker says it is down with its last request on the way, and the queue then ends the client
export function raced_told_too_soon(client) {
  const shared = { client };
  const down = (fn) => {
    shared.client.lpush('jobs', 1);
    fn();
  };
  return () => down(() => {
    shared.client.quit();
  });
}
export function mended_told_too_soon(client) {
  const shared = { client };
  const down = (fn) => {
    shared.client.lpush('jobs', 1, fn);
  };
  return () => down(() => {
    shared.client.quit();
  });
}

// Ghost: two requests find the file not built and both build it
export function raced_disk_work_twice() {
  class Assets {
    constructor() {
      this.ready = false;
    }
    async load() {
      await fs.promises.writeFile('app.js', 'x');
      this.ready = true;
    }
    async serve() {
      if (!this.ready) {
        await this.load();
      } return 'app.js';
    }
  }
  return new Assets();
}
export function mended_disk_work_twice() {
  class Assets {
    constructor() {
      this.ready = false;
    }
    load() {
      if (!this.loading) this.loading = fs.promises.writeFile('app.js', 'x').then(() => {
        this.ready = true;
      });
      return this.loading;
    }
    async serve() {
      if (!this.ready) {
        await this.load();
      } return 'app.js';
    }
  }
  return new Assets();
}

// jest: two processes find no cache directory, and the second to make it fails
export function raced_two_processes_make(dir) {
  if (!fs.existsSync(dir)) {
    fs.mkdirSync(dir);
  }
}
export function mended_two_processes_make(dir) {
  try {
    fs.mkdirSync(dir);
  } catch (error) {
    if (error.code !== 'EEXIST') throw error;
  }
}

// mongodb: the last chunk and the end of the stream both see zero, and the file is written twice
export function raced_closed_twice(files) {
  const s = { open: 0, ended: false };
  const check = () => {
    if (s.ended && s.open === 0) {
      files.insert({}, (error) => {
        if (error) throw error;
      });
    }
  };
  const write = (chunk) => {
    s.open += 1;
    files.put(chunk, () => {
      --s.open;
      check();
    });
  };
  const end = () => {
    s.ended = true;
    check();
  };
  return { write, end };
}
export function mended_closed_twice(files) {
  const s = { open: 0, ended: false, done: false };
  const check = () => {
    if (s.done) return;
    if (s.ended && s.open === 0) {
      s.done = true;
      files.insert({}, (error) => {
        if (error) throw error;
      });
    }
  };
  const write = (chunk) => {
    s.open += 1;
    files.put(chunk, () => {
      --s.open;
      check();
    });
  };
  const end = () => {
    s.ended = true;
    check();
  };
  return { write, end };
}

// socket.io: two clients ask for one namespace, and the second made lies over the first
export function raced_filled_by_helper(allow) {
  const server = { rooms: new Map() };
  const create = (name) => {
    server.rooms.set(name, new EventEmitter());
  };
  const check = (name) => {
    allow(name, (err, ok) => {
      if (ok) {
        create(name);
      }
    });
  };
  return (name) => {
    if (server.rooms.has(name)) {
      return;
    }
    check(name);
  };
}
export function mended_filled_by_helper(allow) {
  const server = { rooms: new Map() };
  const create = (name) => {
    server.rooms.set(name, new EventEmitter());
  };
  const check = (name) => {
    allow(name, (err, ok) => {
      if (server.rooms.has(name)) {
        return;
      }
      if (ok) {
        create(name);
      }
    });
  };
  return (name) => {
    if (server.rooms.has(name)) {
      return;
    }
    check(name);
  };
}

// puppeteer: two screenshots at once, each under the viewport of the other
export function raced_setting_shared(client) {
  class Page {
    constructor() {
      this.client = client;
    }
    async shot(clip) {
      await this.client.send('Emulation.forceViewport', clip);
      const data = await this.client.send('Page.captureScreenshot');
      await this.client.send('Emulation.resetViewport');
      return data;
    }
  }
  return new Page();
}
export function mended_setting_shared(client) {
  class Page {
    constructor() {
      this.client = client;
      this.line = Promise.resolve();
    }
    shot(clip) {
      this.line = this.line.then(this.take.bind(this, clip));
      return this.line;
    }
    async take(clip) {
      await this.client.send('Emulation.forceViewport', clip);
      const data = await this.client.send('Page.captureScreenshot');
      await this.client.send('Emulation.resetViewport');
      return data;
    }
  }
  return new Page();
}

// serverless: the command ends while the file is still being renamed
export function raced_disk_change_unwaited(dir) {
  fse.rename(`${dir}/gitignore`, `${dir}/.gitignore`);
  return dir;
}
export function mended_disk_change_unwaited(dir) {
  fse.renameSync(`${dir}/gitignore`, `${dir}/.gitignore`);
  return dir;
}

// vscode-js-debug: two pauses come close, and the first goes on with the details of the second
export function raced_read_as_own(cdp, source) {
  class Thread {
    begin() {
      cdp.on('paused', async (event) => {
        this.details = { event };
        await source.load(event);
        this.show(this.details);
      });
    }
    show(d) {
      this.shown = d;
    }
  }
  return new Thread();
}
export function mended_read_as_own(cdp, source) {
  class Thread {
    begin() {
      cdp.on('paused', async (event) => {
        const details = { event };
        this.details = details;
        await source.load(event);
        this.show(details);
      });
    }
    show(d) {
      this.shown = d;
    }
  }
  return new Thread();
}

// swr: the older request lays its promise over the newer one, and reads the newer one's answer
const flying = {};
export async function raced_request_laid_over(key, fn, dedupe) {
  if (dedupe && flying[key]) {
    return flying[key];
  }
  flying[key] = fn(key);
  return await flying[key];
}
export async function mended_request_laid_over(key, fn) {
  if (flying[key]) {
    return flying[key];
  }
  flying[key] = fn(key);
  return await flying[key];
}

// Ghost: photos of the old search come into the list emptied for the new one
export function raced_answer_to_old_ask(Service, get) {
  return Service.extend({
    photos: null,
    next() {
      return get(this.term).then((list) => {
        this.photos.push(list);
      });
    },
    change(term) {
      this.set('term', term);
      this.photos = [];
    },
  });
}
export function mended_answer_to_old_ask(Service, get) {
  return Service.extend({
    photos: null,
    next() {
      const term = this.term;
      return get(term).then((list) => {
        if (term !== this.term) {
          return;
        }
        this.photos.push(list);
      });
    },
    change(term) {
      this.set('term', term);
      this.photos = [];
    },
  });
}

// fiware: one key waits for the value of another key of the same kind
export function raced_joined_other_ask(cache, kind, key, get, callback) {
  const value = cache[kind];
  if (value[key]) {
    callback(null, value[key]);
  } else if (cache.busy[kind]) {
    cache.channel.on(kind, callback);
  } else {
    cache.busy[kind] = true;
    get(callback);
  }
}
export function mended_joined_other_ask(cache, kind, key, get, callback) {
  const value = cache[kind];
  if (value[key]) {
    callback(null, value[key]);
  } else if (cache.busy[kind]) {
    cache.channel.on(kind, () => {
      callback(null, value[key]);
    });
  } else {
    cache.busy[kind] = true;
    get(callback);
  }
}

// vscode-js-debug: breakpoints of an older request are set after a newer one has taken them down
export function raced_list_laid_over(merge) {
  class Points {
    constructor() {
      this.byPath = new Map();
    }
    async set(path, wanted) {
      const result = merge(this.byPath.get(path), wanted);
      this.byPath.set(path, result.list);
      await Promise.all(result.old.map((b) => b.disable()));
      await Promise.all(result.fresh.map((b) => b.enable()));
    }
  }
  return new Points();
}
export function mended_list_laid_over(merge) {
  class Points {
    constructor() {
      this.byPath = new Map();
    }
    async set(path, wanted) {
      const result = merge(this.byPath.get(path), wanted);
      this.byPath.set(path, result.list);
      await Promise.all(result.old.map((b) => b.disable()));
      const now = this.byPath.get(path);
      await Promise.all(result.fresh.filter((b) => now.includes(b)).map((b) => b.enable()));
    }
  }
  return new Points();
}

// Apollo: an answer to the older variables sets the watch back to them
export function raced_word_of_older_ask(cache, link) {
  class Query {
    ask(options) {
      this.variables = options.variables;
      link(options).then((result) => {
        this.mark(result, options);
      });
    }
    mark(result, options) {
      this.watch(options.variables);
      this.result = result;
    }
    watch(variables = this.variables) {
      this.watched = cache.watch(variables);
    }
  }
  return new Query();
}
export function mended_word_of_older_ask(cache, link) {
  class Query {
    ask(options) {
      this.variables = options.variables;
      link(options).then((result) => {
        this.mark(result, options);
      });
    }
    mark(result, options) {
      if (this.variables === options.variables) {
        this.watch(options.variables);
      }
      this.result = result;
    }
    watch(variables = this.variables) {
      this.watched = cache.watch(variables);
    }
  }
  return new Query();
}
