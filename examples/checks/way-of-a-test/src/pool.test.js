import { keep, Many, One, taken } from './pool.js'
test('one', () => { keep(new One()); taken().close(1) })
test('many', () => { keep(new Many()); taken().close(2) })
test('inner', (t) => { keep(new One()); t.test('of one', () => { taken().close(3) }) })
