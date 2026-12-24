import { LocalDriver, LambdaDriver, S3Driver, type StorageDriver, type LogicDriver } from './drivers';
import { ConfigService } from './config';

export abstract class DriverFactoryBase<TDriver> {
  private driver: TDriver | undefined;
  getCurrentDriver(): TDriver {
    if (!this.driver) this.driver = this.createDriver();
    return this.driver;
  }
  protected abstract createDriver(): TDriver;
}
export class StorageDriverFactory extends DriverFactoryBase<StorageDriver> {
  constructor(private readonly config: ConfigService) { super(); }
  protected createDriver(): StorageDriver {
    const storagePath = this.config.get('STORAGE_LOCAL_PATH');
    return new LocalDriver({ storagePath });
  }
}
export class LogicDriverFactory extends DriverFactoryBase<LogicDriver> {
  protected createDriver(): LogicDriver {
    return new LambdaDriver();
  }
}
export function s3Driver(): S3Driver {
  const bucket = process.env.S3_BUCKET;
  return new S3Driver({ bucket, region: 'eu' });
}
