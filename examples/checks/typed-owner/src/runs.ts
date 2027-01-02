export const handler = async () => {
  const job = await import('./jobs');
  return job.runJob();
};
export const stop = async () => (await import('./jobs')).stopJob();
export const names = async () => {
  const all = await import('./all');
  return Object.keys(all);
};
