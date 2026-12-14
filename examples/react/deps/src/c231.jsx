import { useEffect, useState } from 'react';
function Hello() {
  const [state, setState] = useState(0);
  useEffect(() => {
    setState({});
  });
}
