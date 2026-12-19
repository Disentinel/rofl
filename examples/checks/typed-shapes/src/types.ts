import type { Scene } from "./index";
export type Cb<P> = (props: { scene: Scene; p: P }) => void;
export interface Props { scene: Scene }
export class App {
  scene: Scene;
  constructor(s: Scene) { this.scene = s; }
}
export default App;
export type AppProps = { scene: App["scene"] };
