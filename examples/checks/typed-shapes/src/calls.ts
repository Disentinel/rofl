import type { Scene } from "./index";
import type { Cb, Props, AppProps } from "./types";
import type App from "./types";
export const byIndex = (scene: Scene) => { scene.mutateElement(1); };
export const byProps = ({ scene }: Props) => { scene.mutateElement(2); };
export const byLiteral = ({ scene }: { scene: Scene }) => { scene.mutateElement(3); };
export function byLocal(props: Props) { const { scene } = props; scene.mutateElement(4); }
export const byAlias: Cb<number> = ({ scene, p }) => { scene.mutateElement(p); };
export const byFnType: (props: { scene: Scene }) => void = ({ scene }) => { scene.mutateElement(6); };
export function byKey(app: AppProps) { app.scene.mutateElement(7); }
export function byDefault(s: App["scene"]) { s.mutateElement(8); }
export function nested({ inner: { scene } }: { inner: Props }) { scene.mutateElement(9); }
