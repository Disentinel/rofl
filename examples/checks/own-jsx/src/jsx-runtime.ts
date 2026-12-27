// a runtime of the program's own: an element is a call of it, and what the element is of runs where the runtime draws it
class Node {
  constructor(public tag: any, public props: any) {}
  ran_on_an_element() { return this.props }
  idle_never_called() {}
  draw() { return this.tag.call(null, this.props) }
}
export function jsx(tag: any, props: any) { return new Node(tag, props) }
export { jsx as jsxs }
