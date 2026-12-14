import { useCallback } from 'react';
function Component() {
  const foo = {};
  useCallback(() => {
    console.log(foo);
  }, [foo]);
}
