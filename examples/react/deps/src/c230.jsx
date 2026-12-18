import { useEffect } from 'react';
function Thing() {
  useEffect(() => {
    const fetchData = async () => {};
    fetchData();
  }, [fetchData]);
}
