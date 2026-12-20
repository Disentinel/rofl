export class ConfigService {
  get(key: string): string {
    return process.env[key] ?? '';
  }
}
export const IQueue = (name: string) => (target: object, key: string | undefined, index: number) => {};
