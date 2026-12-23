// several signatures, one body
export function pick(a: string): string;
export function pick(a: number): number;
export function pick(a: any): any { return a; }
export class Box { get(a: string): string; get(a: number): number; get(a: any): any { return a; } }
