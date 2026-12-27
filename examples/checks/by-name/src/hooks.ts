// the member is run through a cast, by the name it was given
type Hooks = { created?: Function; mounted?: Function };
const text: Hooks = { created: (el: string) => el, mounted: (el: string) => el };
const radio: Hooks = { created: (el: string) => el + 1 };
function pick(tag: string) {
  switch (tag) { case 'text': return text; default: return radio; }
}
function run(tag: string, hook: keyof Hooks) {
  const fn = pick(tag)[hook] as Function | undefined;
  fn && fn(tag);
}
run('text', 'created');
run('radio', 'created');
run('text', 'mounted');
