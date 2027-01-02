import { env } from './env';

export const API_SECRET = env('API_SECRET');
export const hosts = () => (env('API_HOSTS') ?? '').split(',');
export const idle = env('API_IDLE');
