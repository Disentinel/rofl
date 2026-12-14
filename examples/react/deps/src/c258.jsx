import { useMemo } from 'react';
function Component() {
  let foo = {};
  useMemo(() => foo, [foo]);
}
