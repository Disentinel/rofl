import { useEffect } from 'react';
function MyComponent(props) {
  useEffect(() => {
    if (props?.onChange) {
      props?.onChange();
    }
  }, []);
}
