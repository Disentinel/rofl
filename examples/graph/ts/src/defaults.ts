import greet from "./lib/greet";
import Maker from "./lib/maker";
import axios from "axios";
import { Buffer } from "node:buffer";
export class Kit { build() { return 2; } }
export function run2() {
  greet("x");
  const m = new Maker();
  m.build();
  const body = new FormData();
  body.build();
  axios.build();
  setTimeout(greet, 1);
}
