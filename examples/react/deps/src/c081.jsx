import { useEffect, useState } from 'react';
function Podcasts() {
  useEffect(() => {
    setPodcasts([]);
  }, []);
  let [podcasts, setPodcasts] = useState(null);
}
