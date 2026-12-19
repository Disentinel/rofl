export function usedThroughBarrel(x: number) { return x + 1; }
export function publicOnly(x: number) { return x * 2; }
export const usedDirect = 3;
export function usedOnlyHere() { return usedDirect; }
export const viaLocal = usedOnlyHere();
