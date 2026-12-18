import { useEffect } from 'react';
function MyComponent(props) {
  useEffect(() => {}, [props?.attribute.method()]);
}
