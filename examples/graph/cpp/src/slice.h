// a header of a C++ tree: its class is read as C++, not as C
class Slice {
 public:
  int size() const { return n_; }
  bool empty() const { return size() == 0; }
 private:
  int n_ = 0;
};
