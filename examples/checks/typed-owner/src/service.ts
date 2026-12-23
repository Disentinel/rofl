import { StorageDriverFactory, LogicDriverFactory } from './factory';
import { IQueue } from './config';
import { type StorageDriver } from './drivers';

export class QueueService {
  add(job: string): void {}
}
export class FileService {
  constructor(
    private readonly storageFactory: StorageDriverFactory,
    private readonly logicFactory: LogicDriverFactory,
    @IQueue('files') private readonly filesQueue: QueueService,
    @IQueue('mail') private readonly mailQueue: QueueService,
  ) {}
  async removeFile(path: string) {
    const driver = this.storageFactory.getCurrentDriver();
    await driver.delete({ path });
    await this.storageFactory.getCurrentDriver().delete({ path });
    await this.logicFactory.getCurrentDriver().delete(path);
    this.filesQueue.add('removed');
    this.mailQueue.add('notify');
    new Set<string>().add(path);
  }
  async removeWith(driver: StorageDriver) {
    await driver.delete({ path: 'x' });
  }
}
