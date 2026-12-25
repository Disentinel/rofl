import { Emitter } from './event';
declare const process: any;

// what a listener does is done by who fires its emitter, and by no one who fires another; what an emitter's options do,
// by who subscribes to that emitter. A function's name says after `_` what it must be found to do; `open`: a call below it
// runs a listener it does not know, and the model says which call
export class Model {
  private readonly _onSaved = new Emitter();
  readonly onSaved = this._onSaved.event;
  private readonly _onQuiet = new Emitter();
  readonly onQuiet = this._onQuiet.event;
  private readonly _onWatched = new Emitter({ onFirst: () => { startWatching_net(); } });
  readonly onWatched = this._onWatched.event;
  save_stdout() { this._onSaved.fire(1); }
  quiet_none() { this._onQuiet.fire(2); }
  watched_none() { this._onWatched.fire(3); }
}
function startWatching_net() { fetch('/watch'); }
export function listenSaved_none(m: Model) { m.onSaved(e => { console.log(e); }); }
export function listenQuiet_none(m: Model) { m.onQuiet(e => { count(e); }); }
export function listenWatched_net(m: Model) { m.onWatched(e => { count(e); }); }
function count(e: any) { return e + 1; }
export function start_none() {
  const m = new Model(); listenSaved_none(m); listenQuiet_none(m); return m;
}
export function begin_open() { listenWatched_net(new Model()); }
export function use_open() { start_none().save_stdout(); }
