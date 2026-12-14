namespace App {
  public static class Ext {
    public static string Shout(this string s) { return s; }
    public static int Twice(this int n) { return n; }
    public static string Twice(this string s) { return s; }
    public static int Half(this int? n) { return 0; }
    public static string Lift(this string? s) { return s; }
    public static string Pad(this string s) { return s; }
    public static string Pad(this string s, int n) { return s; }
    public static string Join(this string s, params int[] xs) { return s; }
    public static string Join(this string s, string sep) { return s; }
  }
  class Use {
    void Go(string name, int? maybe, int count) {
      name.Shout();
      "lit".Shout();
      var v = "x"; v.Twice();
      count.Twice();
      maybe.Twice();
      "lit".Lift();
      count.Half();
      name.Pad();
      name.Join(1, 2, 3);
      name.Join(",");
    }
  }
}
