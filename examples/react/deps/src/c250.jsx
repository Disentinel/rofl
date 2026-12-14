import { useMemo } from 'react';
function Component() {
  const foo = () => {};
  useMemo(() => foo, [foo]);
}
