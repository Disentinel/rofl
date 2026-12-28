import { asText, make, onPage } from './draw.js'
test('text', () => { asText(make(function text() { return 'a' })) })
test('page', () => { onPage(make(function page() { return 'b' })) })
test('both', () => { const node = make(function both() { return 'c' }); asText(node); onPage(node) })
