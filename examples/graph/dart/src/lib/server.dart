import 'base.dart';
import 'util/checker.dart';
import 'util/checker.dart' as util;

class Server extends Base {
  final Checker checker = Checker();
  void run() {
    start(1);
    checker.check("x");
    Checker.make();
    util.helper();
    this.start(2);
  }
  void start(int n) { log(n); }
}
