export function homeFn() { return 1; }
export const homeConst = 5;
export class HomeClass {}
export interface HomeType { a: number }
export type HomeInType = { b: HomeType };
export enum HomeEnum { A }
const renamed = 3;
const deadListed = renamed;
function inner() { return homeFn() + homeConst; }
export { renamed as homeRenamed, deadListed, inner as deadInner };
export function deadRecursive(n: number): number { return n ? deadRecursive(n - 1) : 0; }
export const deadArrow = (n: number): number => (n ? deadArrow(n - 1) : 0);
export function deadShadow() { return 1; }
function other(deadShadow: number) { return deadShadow; }
export type DeadTree = { kids: DeadTree[]; of: HomeInType };
export const deadUses = [HomeEnum.A, other(1), new HomeClass()];
