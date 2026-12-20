export interface StorageDriver {
  delete(params: { path: string }): Promise<void>;
}
export interface LogicDriver {
  delete(id: string): Promise<void>;
}
export class LocalDriver implements StorageDriver {
  constructor(private options: { storagePath: string }) {}
  async delete(params: { path: string }): Promise<void> {
    await remove(join(this.options.storagePath, params.path));
  }
}
export class S3Driver implements StorageDriver {
  async delete(params: { path: string }): Promise<void> {}
}
export class LambdaDriver implements LogicDriver {
  async delete(id: string): Promise<void> {}
}
declare function remove(p: string): Promise<void>;
declare function join(a: string, b: string): string;
