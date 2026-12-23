import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
for (const f of ['symbol-key', 'below', 'super', 'prototype', 'method-by-name', 'on-a-function', 'handler', 'list-of-functions', 'event']) require('./' + f)();
(await import('./overloads-used.ts')).default();
