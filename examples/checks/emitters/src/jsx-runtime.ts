// a runtime of one's own: an element runs the function it is of only when it is shown
type Tag = string | ((props: any) => any);
export class Element {
  constructor(private readonly tag: Tag, private readonly props: any) {}
  toString(): string { return typeof this.tag === 'function' ? String(this.tag(this.props)) : show_open(this.props.children); }
}
export function show_open(child: any): string { return Array.isArray(child) ? child.map((c) => show_open(c)).join('') : String(child instanceof Element ? child.toString() : child); }
const make = (tag: Tag, props: any) => new Element(tag, props);
export function jsx(tag: Tag, props: any) { return make(tag, { ...props }); }
export const jsxs = jsx;
