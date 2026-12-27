function ran_prop() {}
function idle_drawn_by_nobody() {}
function Shown({ go }: any) { go(); return 'x' }
function Card({ go }: any) { return <Shown go={go} /> }
const page = <Card go={ran_prop} /> as any
page.draw().draw()
const spare = { it: idle_drawn_by_nobody }
const plain = <Card go={ran_prop} />
plain.ran_on_an_element()
