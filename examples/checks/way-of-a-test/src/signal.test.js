import { asText, make } from './draw.js'
import { signal } from './signal.js'
test('signal', () => { const s = signal(1); asText(make(function shown() { return s.v })) })
