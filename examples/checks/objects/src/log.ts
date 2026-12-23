import { createDecorator } from './inst';
export const ILog = createDecorator('log');
export const IStore = createDecorator('store');
export const IApp = createDecorator('app');
export class FileLog { warn(m: string) { return 1; } }
export class NullLog { warn(m: string) { return 2; } }
export class Store { save() { return 3; } }
