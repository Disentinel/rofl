// whoever hands the node in, the cast names the one object its type is; and a table whose rows are objects
export const block = {
  is: true,
  draw(node: any, tools: any) {
    const { p: patch, o: { put } } = tools;
    patch(node.kids);
    put(node);
  },
  drop: leave as typeof leave,
};
function leave(node: any, { o: { cut } }: any) { cut(node); }
const patch = (x: any) => x;
const ops = { put: (x: any) => x, cut: (x: any) => x };
const tools = { p: patch, o: ops };
export function render(node: any) {
  (node.type as typeof block).draw(node, tools);
  const { type } = node;
  (type as typeof block).drop(node, tools);
}
// what is written in sight is what it is, whatever the cast says
const plain = { draw: (x: any) => x } as unknown as typeof block;
plain.draw(1, tools);
enum K { A = 'a', B = 'b', C = 'c' }
const told: Record<string, { say: any; link?: any }> = {
  [K.A]: { say: (x: any) => x, link: () => 'l' },
  [K.B]: { say: 'plain' },
  [K.C]: { say: (x: any) => x + 1 },
};
export function warn(key: string, ...args: any[]) {
  const { say } = told[key];
  return typeof say === 'function' ? say(...args) : say;
}
export function link(key: string) {
  const row = told[key];
  return row.link && row.link();
}
