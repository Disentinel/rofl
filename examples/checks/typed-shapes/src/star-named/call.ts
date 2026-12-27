import type { Thing, Other } from './index';
export function call(x: Thing, y: Other) { y.hot(); return x.hit(); }
