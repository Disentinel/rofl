import { useMemo } from 'react';
function MyComponent({foo}) {
  return useMemo(() => foo, [foo])
}
