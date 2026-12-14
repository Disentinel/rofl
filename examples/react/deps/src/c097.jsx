import { useMemo } from 'react';
function useFoo(foo){
  return useMemo(() => foo, [foo]);
}
