namespace Tests.Cases {
  class UseTests {
    void Go(List<int> xs, string s, Bag bag) {
      var c = new Checker();
      c.Check("a");
      xs.Add(1);
      bag.Add(1);
      s.Shout();
      string.Join(",", xs);
      Console.WriteLine(s);
      ArgumentNullException.ThrowIfNull(s);
    }
  }
  class Bag { public void Add(int x) {} }
  class Pile { public void Add(int x, int y) {} public void Join(int a, int b, int c) {} }
}
