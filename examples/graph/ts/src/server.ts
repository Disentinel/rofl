import { Base } from "./base";
import { Checker } from "./util/checker";
import * as util from "./util/checker";

export class Server extends Base {
  private checker = new Checker();
  run(): void {
    this.start(1);
    this.checker.check("x");
    Checker.make().check("y");
    util.helper();
  }
  start(n: number) { this.log(n); }
}
