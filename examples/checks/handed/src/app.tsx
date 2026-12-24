import React, { memo, forwardRef } from 'react'
// an element runs what it is of, with what is written in it; an error of a component is not met by the `try` around its element
function ran_prop() {} function ran_whole() {} function ran_memo() {} function ran_ref() {} function ran_member() {}
function ran_child() {} function ran_spread_in() {} function ran_through() {} function ran_done() {} function ran_kid_of_two() {}
function idle_unread() {} function idle_named() {}
function App({ onSave }: any) { onSave(); return <button /> }
const Whole = (props: any) => { props.go(); return null }
const Memo = memo(({ go }: any) => { go(); return null })
const Ref = forwardRef((props: any, ref: any) => { props.go(); return null })
const Menu = { Item: ({ go }: any) => { go(); return null } }
function Child({ children }: any) { return children() }
function Two({ children }: any) { return <>{children}</> }
function Through({ named, ...rest }: any) { return <Whole {...rest} /> }
class Old extends React.Component<any> {
  componentDidMount() { this.ran_told() }
  ran_told() {}
  render() { this.props.done(); return null }
}
function Throws(): any { throw new Error('x') }
export function Page() {
  const more = { go: ran_spread_in }
  try {
    return <main>
      <App onSave={ran_prop} unread={idle_unread} />
      <Whole go={ran_whole} /> <Whole {...more} />
      <Memo go={ran_memo} /> <Ref go={ran_ref} /> <Menu.Item go={ran_member} />
      <Child>{() => ran_child()}</Child>
      <Two><Whole go={ran_kid_of_two} /><Throws /></Two>
      <Through go={ran_through} named={idle_named} />
      <Old done={ran_done} />
    </main>
  } catch (e) { return null }
}
