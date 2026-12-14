import { useLayoutEffect } from 'react';
function Component() {
  const foo = {};
  useLayoutEffect(() => {
    console.log(foo);
  }, [foo]);
}
