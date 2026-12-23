export function cmp(a: string, b: string) { return a < b ? -1 : 1; }
export function backoff(i: number) { return i * 2; }
export function never(i: number) { return i; }
