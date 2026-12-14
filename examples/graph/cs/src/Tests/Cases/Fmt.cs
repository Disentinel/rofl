namespace Tests.Cases {
  enum Mode { Plain, Loud }
  class Style { }
  static class FmtExt {
    public static string Fmt(this int n, Mode m) { return ""; }
    public static string Fmt(this int n, string culture) { return ""; }
    public static string Fmt(this int n, Style s) { return ""; }
  }
  class FmtUse {
    void Go(Mode m, string c, Style st, int count) {
      count.Fmt(m);
      count.Fmt(Mode.Loud);
      count.Fmt(c);
      5.Fmt(st);
      5.Fmt(new Style());
      var g = (Mode)count; 5.Fmt(g);
    }
  }
}
namespace Tests.Cases {
  class Foo { } class Bar { }
  class Conv { public static implicit operator Foo(Conv c) { return null; } }
  static class TakeExt {
    public static void Take(this object x, Foo f, int n) { }
    public static void Take(this object x, Bar b, string s) { }
  }
  class ConvUse { void Go(Conv cv, object x) { x.Take(cv, 1); } }
}
