#include "base.hpp"
#include "checker.hpp"
namespace app {
void Base::log(int m) {}
int helper() { return 1; }
class Server : public Base {
  util::Checker checker;
 public:
  void run() {
    start(1);
    checker.check("x");
    util::Checker::make();
    helper();
    auto* c = new util::Checker();
    this->start(2);
  }
  void start(int n) { log(n); }
};
}
