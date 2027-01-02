import { API_SECRET } from './secrets';
import { requireEnv } from './env';

export const sign = (text: string) => hash({ key: API_SECRET, text });
export const keyed = () => {
  const key = requireEnv('API_KEY');
  return hash({ key, text: '' });
};
const hash = (o: { key?: string; text: string }) => o.text;
