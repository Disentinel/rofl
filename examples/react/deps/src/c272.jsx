import { useMemo } from 'react';
function Foo() {
  class Bar {};
  useMemo(() => {
    console.log(new Bar());
  }, [Bar]);
}
