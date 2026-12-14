#include "base.hpp"
#include "checker.hpp"
namespace app {
void Base::log(int m) {}
int helper() { return 1; }
template <typename T> T twice(T x) { return x; }
int apply(int (*fn)(int), int v) { return (*fn)(v); }
class Server : public Base {
  util::Checker checker;
 public:
  void run() {
    start(1);
    checker.check("x");
    checker.util::Checker::check("y");
    util::Checker::make();
    helper();
    auto* c = new util::Checker();
    this->start(2);
    twice<int>(2);
    util::Checker::build<int>();
    std::min<int>(1, 2);
    static_cast<int>(3);
    char* buf = new char[4];
    start(static_cast<int>(2.5) + int(3.5));
  }
  void start(int n) { log(n); }
};
}
