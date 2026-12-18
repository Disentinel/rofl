import { useMemo } from 'react';
function Component() {
  var foo = {};
  useMemo(() => foo, [foo]);
}
