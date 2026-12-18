// What a page makes the browser do as it mounts: host elements with URL props, a component handing its prop down, an
// effect after commit, a script React creates inert and one it loads as a resource.
import { useEffect, useLayoutEffect } from 'react';
import { createRoot } from 'react-dom/client';

function Avatar({ src }) {
  return <img id="avatar" src={src} alt="" />;
}

function Frame() {
  return <iframe id="frame" src="/r/frame/a.html" title="frame" />;
}

function Feed() {
  useEffect(() => {
    fetch('/r/feed/items.txt');
  }, []);
  return <div id="feed">feed</div>;
}

function Measure() {
  useLayoutEffect(() => {
    fetch('/r/measure/size.txt');
  });
  return <div id="measure">measure</div>;
}

function Scripts() {
  return (
    <>
      <script id="script" src="/r/script/a.js" />
      <script id="asyncscript" async src="/r/asyncscript/a.js" />
    </>
  );
}

function Styles() {
  return <link id="style" rel="stylesheet" href="/r/style/a.css" precedence="default" />;
}

function Hidden({ show }) {
  return show ? <img id="hidden" src="/r/hidden/a.png" alt="" /> : <p id="nothing">nothing</p>;
}

function Lazy() {
  return (
    <div>
      <div style={{ height: '3000px' }} />
      <img id="lazy" loading="lazy" src="/r/lazy/a.png" alt="" />
    </div>
  );
}

function App() {
  return (
    <main>
      <img id="photo" src="/r/photo/a.png" alt="" />
      <Avatar src="/r/avatar/a.png" />
      <Frame />
      <Feed />
      <Measure />
      <Scripts />
      <Styles />
      <Hidden show={false} />
      <Lazy />
    </main>
  );
}

createRoot(document.getElementById('root')).render(<App />);
