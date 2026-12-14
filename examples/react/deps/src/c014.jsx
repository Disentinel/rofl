import { useEffect, useImperativeHandle, useLayoutEffect } from 'react';
function MyComponent(props) {
  useEffect(() => {});
  useLayoutEffect(() => {});
  useImperativeHandle(props.innerRef, () => {});
}
