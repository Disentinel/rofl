// shapes the grammar cannot read, and what a call on a library type or an interface reaches
#include "slice.h"
class EXPORT Reader : public Source {
 public:
  virtual bool Valid() const = 0;
  virtual Reader* Next() = 0;
  int count() const { return n_; }
  explicit Reader(int n) : n_(n) {}
 private:
  int n_;
};
class Source { public: int size() { return 1; } };
class Tester {
 public:
  void put(int k) {}
  void get();
};
void Tester::get() { put(1); }
TEST_F(Tester, Works) { put(2); get(); }
template <class K> class Box { public: class Iter { public: int next() { return 1; } }; void each(K k) { k.size(); } };
int use(Reader* r, std::string s, Slice sl, Box<int>::Iter it) {
  r->Valid();
  r->count();
  r->Next()->count();
  r->size();
  s.size();
  sl.size();
  return it.next();
}
