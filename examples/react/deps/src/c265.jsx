import { useMemo } from 'react';
function Foo(section) {
  const foo = {};
  console.log(foo);
  useMemo(() => {
    console.log(foo);
  }, [foo]);
}
