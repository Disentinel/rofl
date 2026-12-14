import { useMemo } from 'react';
function Foo() {
  const foo = <>Hi!</>;
  useMemo(() => {
    console.log(foo);
  }, [foo]);
}
