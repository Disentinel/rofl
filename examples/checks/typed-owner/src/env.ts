export const env = (name: string): string | undefined => {
  if (typeof window !== 'undefined') return undefined;
  return (typeof process !== 'undefined' ? process?.env?.[name] : undefined) as string | undefined;
};
export function requireEnv(name: string): string {
  const value = env(name);
  if (!value) throw new Error(`${name} is unset`);
  return value;
}
