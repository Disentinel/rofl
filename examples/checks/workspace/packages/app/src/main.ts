import { mutate } from "@acme/core";
import { helper } from "@acme/core/util";
import { special } from "@acme/core/special";
import { local } from "@/lib/local";
import { old } from "legacy-lib";
import { render } from "react";

export function run(): void {
  mutate(1);
  helper();
  special();
  local();
  old();
  render();
}
