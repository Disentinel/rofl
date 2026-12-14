import { useMemo } from 'react';
function Component() {
  const foo = bar ?? {};
  useMemo(() => foo, [foo]);
}
