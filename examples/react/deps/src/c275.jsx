import { useEffect, useEffectEvent } from 'react';
import * as React from 'react';
function MyComponent({ theme }) {
  const onStuff = useEffectEvent(() => {
    showNotification(theme);
  });
  useEffect(() => {
    onStuff();
  }, [onStuff]);
  React.useEffect(() => {
    onStuff();
  }, [onStuff]);
}
