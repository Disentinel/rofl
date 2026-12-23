import { helper, Box } from "./checker";
import { helper as far } from "../util/checker";
export function near() { helper(); far(); Box.outer(); }
export function late(x) { x.log(1); x.make(); }
export class Pot { make() { return near(); } }
