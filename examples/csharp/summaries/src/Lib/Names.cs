using System;

namespace Lib
{
    public interface INamer
    {
        string Name(string s);
    }

    public class Plain : INamer
    {
        public string Name(string s) => s;
    }

    public class Fixed : INamer
    {
        public string Name(string s) => "fixed";
    }

    public static class Names
    {
        public static string Describe(INamer n, string v) => n.Name(v);

        public static string Apply(Func<string, string> f, string s)
        {
            return f(s);
        }

        public static string Run(string r) => Apply(z => z, r);

        public static string CrateVal(string c)
        {
            Crate k = new Crate(c);
            return k.Get();
        }
    }
}
