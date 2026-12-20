import * as paths from './paths';
export async function clean(dir: string) {
  const { rmPath } = await import('./paths');
  return rmPath(paths.joinPath(dir, 'x'));
}
