import { usedThroughBarrel, loud } from "@demo/lib";
import type { Shape } from "@demo/lib";
import { usedDirect } from "../../lib/src/utils";
import { usedHidden } from "../../lib/src/hidden";
import * as whole from "../../lib/src/whole";
import * as table from "../../lib/src/table";
import * as typed from "../../lib/src/typed";
import { onlyItsOwn } from "./local";

export function run(s: Shape) {
  return usedThroughBarrel(usedDirect) + loud("x") + usedHidden() + whole.wholeA() + onlyItsOwn() + s.w;
}
export function onlyMainRuns(key: "tableA", of: typeof typed) { return table.tableA() + table[key]() + typed.typedA(); }
