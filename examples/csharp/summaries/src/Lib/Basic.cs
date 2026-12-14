using System.IO;
using System.Threading.Tasks;

namespace Lib
{
    public static class Basic
    {
        public static string last;

        public static string Ident(string x)
        {
            return x;
        }

        public static string Pick(string a, string b)
        {
            string r = a;
            return r;
        }

        public static string Via(string y) => Ident(y);

        public static int Drop(string z)
        {
            Ident(z);
            return 0;
        }

        public static string Upper(string s) => s.ToUpper();

        public static string Over(string a) => a;

        public static string Over(string k, string b) => b;

        public static string OverOne(string o) => Over(o);

        public static string OverTwo(string o, string p) => Over(o, p);

        public static string Pair(string first, string second) => first;

        public static string Swapped(string u, string v) => Pair(second: u, first: v);

        public static string Opt(string a, string b = "dflt") => b;

        public static string OptVia(string w) => Opt(w);

        public static string First(params string[] xs) => xs[0];

        public static string FirstOf(string u, string v) => First(u, v);

        public static bool TryTake(string key, out string got)
        {
            got = key;
            return true;
        }

        public static string TakeVia(string t)
        {
            TryTake(t, out string g);
            return g;
        }

        public static void Assign(ref string slot, string v)
        {
            slot = v;
        }

        public static string AssignVia(string q)
        {
            string s = "none";
            Assign(ref s, q);
            return s;
        }

        public static void Store(string y)
        {
            last = y;
        }

        public static void Remove(string p) => File.Delete(p);

        public static void Clean(string q)
        {
            Remove(q);
        }

        public static void Backup(string src, string dst)
        {
            File.Copy(src, dst);
        }

        public static string Last(string acc, int n)
        {
            if (n == 0)
            {
                return acc;
            }
            return Last(acc, n - 1);
        }

        public static string Even(string v, int n)
        {
            if (n == 0)
            {
                return v;
            }
            return Odd(v, n - 1);
        }

        public static string Odd(string v, int n)
        {
            if (n == 0)
            {
                return "odd";
            }
            return Even(v, n - 1);
        }

        public static async Task<string> EchoAsync(string e)
        {
            await Task.Yield();
            return e;
        }

        public static async Task<string> AwaitVia(string h)
        {
            return await EchoAsync(h);
        }

        public static string Twin(this string s) => s;

        public static string ExtVia(string m) => m.Twin();
    }
}
