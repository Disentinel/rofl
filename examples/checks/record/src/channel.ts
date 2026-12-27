export interface IChannel { call(command: string, args?: any): Promise<any>; }
export namespace ProxyChannel {
  export function toService<T extends object>(channel: IChannel): T {
    return new Proxy({}, { get(_t: T, name: PropertyKey) { return async (...args: any[]) => channel.call(name as string, args); } }) as T;
  }
}
