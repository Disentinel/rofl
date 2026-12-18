import { useMemo } from 'react';
function Component() {
  const foo = class {};
  useMemo(() => foo, [foo]);
}
