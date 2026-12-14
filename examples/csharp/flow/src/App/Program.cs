using System;
using Lib;

namespace App
{
    public static class Program
    {
        public static string Run()
        {
            string t1 = "T1";
            string a = t1;
            string b = "T2";
            string c = Util.Ident(a);
            var box = new Box(c);
            string d = box.Get();
            string e = Util.Pick(b);
            string e2 = Util.Pick("T3", "T4");
            var other = new Box("T0");
            other.Put("T5");
            string g = other.Take();
            string n = Util.Name;
            string s = box.Twice("T8");
            string r = Util.Apply(z => z, "T10");
            other.Tag = "T11";
            string h = other.Show();
            string i = other.Mode;
            var crate = new Crate("T13");
            string k = crate.Get();
            Util.Keep("T14");
            string l = Util.Kept();
            Util.TryTake("T7", out string w);
            string f = "T0";
            Util.Fill(ref f);
            string p = Util.Pair(second: "T18", first: "T17");
            string o = Util.Opt("T19");
            other.Label = "T22";
            string lb = other.Label;
            Func<string, string> id = y => y;
            string v = id("T21");
            var twin = new Crate("T23", "T24");
            string tw = twin.Get();
            return d;
        }

        static string Quiet()
        {
            string q = "T9";
            string u = q;
            return "T15";
        }
    }
}
