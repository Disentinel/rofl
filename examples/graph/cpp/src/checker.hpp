#pragma once
namespace app::util {
class Checker {
 public:
  bool check(const char* s) { return s != nullptr; }
  static Checker make() { return Checker(); }
};
}
