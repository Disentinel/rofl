import { useCallback } from 'react';
function useCustomCallback(callback, deps) {
  return useCallback(callback, deps)
}
