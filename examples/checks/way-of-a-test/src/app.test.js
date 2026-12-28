import { connect } from 'somewhere'
import { App, Told } from './app.js'
test('asks', () => { const app = new App().put(() => 'asks'); app.ask() })
test('only looks', () => { const app = new App().put(() => 'looks'); expect(app.kept.length).toBe(1) })
test('hands the asking away', async () => { const app = new App().put(() => 'hands'); await connect({ ask: app.ask }).page.get() })
test('is told of', () => { new Told().put(() => 'told') })
