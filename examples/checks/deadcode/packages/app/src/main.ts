import { usedThroughBarrel, loud } from "@demo/lib";
import type { Shape } from "@demo/lib";
import { usedDirect } from "../../lib/src/utils";
import { usedHidden } from "../../lib/src/hidden";
import * as whole from "../../lib/src/whole";
import { onlyItsOwn } from "./local";

export function run(s: Shape) {
  return usedThroughBarrel(usedDirect) + loud("x") + usedHidden() + whole.wholeA() + onlyItsOwn() + s.w;
}
