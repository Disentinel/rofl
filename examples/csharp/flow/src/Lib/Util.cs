using System;

namespace Lib
{
    public static class Util
    {
        public static string Name = "T6";
        public static string last;

        public static string Ident(string x)
        {
            return x;
        }

        public static string Pick(string a) => a;

        public static string Pick(string k, string b) => b;

        public static string Apply(Func<string, string> fn, string s)
        {
            return fn(s);
        }

        public static void Keep(string y)
        {
            last = y;
        }

        public static string Kept() => last;

        public static bool TryTake(string key, out string got)
        {
            got = key;
            return true;
        }

        public static void Fill(ref string slot)
        {
            slot = "T16";
        }

        public static string Pair(string first, string second)
        {
            return first;
        }

        public static string Opt(string a, string b = "T20")
        {
            return b;
        }
    }
}
