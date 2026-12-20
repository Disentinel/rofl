import { cmp, backoff } from '#util/versions';
import { sendPing } from '#ws';
export function check(v: string) { return cmp(v, '1') < 0; }
const opts: { delay?: (i: number) => number } = {};
export const delay = opts.delay ?? backoff;
export function ping(ws: WebSocket) { sendPing(ws); }
