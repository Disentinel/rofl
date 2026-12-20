export function graceTime(): number {
  const raw = process.env.GRACE_TIME;
  return parseInt(raw ?? '60');
}
export function useGrace(): void {
  setTimeout(() => {}, graceTime());
}
