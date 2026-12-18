import { useMemo } from 'react';
function Component() {
  const foo = function bar(){};
  useMemo(() => foo, [foo]);
}
