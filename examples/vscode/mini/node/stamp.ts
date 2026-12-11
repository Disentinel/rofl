import * as fs from 'fs';
import { promises } from 'fs';

export function stamp(fd: number): void {
	fs.write(fd, 'x', () => {});
}

export async function touch(): Promise<void> {
	await promises.utimes('/tmp/stamp', 0, 0);
}
