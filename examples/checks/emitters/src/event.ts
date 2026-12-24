type Listener = (e: any) => void;
class Held { constructor(readonly value: Listener) {} }
export interface Options { onFirst?: () => void; onLast?: () => void; }
export class Emitter {
  private readonly _options?: Options;
  protected _listeners?: Held | (Held | undefined)[];
  private _event?: (l: Listener) => { dispose(): void };
  constructor(options?: Options) { this._options = options; }
  get event() {
    this._event ??= (callback: Listener) => {
      const held = new Held(callback);
      if (!this._listeners) { this._options?.onFirst?.(); this._listeners = held; }
      else if (this._listeners instanceof Held) { this._listeners = [this._listeners, held]; }
      else { this._listeners.push(held); }
      return { dispose: () => { this._remove(held); } };
    };
    return this._event;
  }
  private _remove(l: Held) { this._options?.onLast?.(); this._listeners = undefined; }
  private _deliver(l: Held | undefined, e: any) { if (!l) { return; } l.value(e); }
  fire(e: any) {
    if (!this._listeners) { return; }
    if (this._listeners instanceof Held) { this._deliver(this._listeners, e); }
    else { for (const l of this._listeners) { this._deliver(l, e); } }
  }
}
