// what a pattern leaves is the thing it took apart, without the names it took
function ran_left() {} function ran_spread() {} function ran_local() {}
function idle_taken() {}
function go(o: any) { o.go(); o.stop?.() }
function left({ stop, ...rest }: any) { go(rest) }
left({ go: ran_left, stop: idle_taken })
function spread({ stop, ...rest }: any) { go({ ...rest }) }
spread({ go: ran_spread, stop: idle_taken })
function local(o: any) { const { stop, ...rest } = o; go(rest) }
local({ go: ran_local, stop: idle_taken })
