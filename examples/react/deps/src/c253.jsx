import { useMemo } from 'react';
function Component() {
  const foo = true ? {} : "fine";
  useMemo(() => foo, [foo]);
}
