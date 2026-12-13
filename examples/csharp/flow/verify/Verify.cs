using System;
using Lib;

// what C# itself says of the fixture: the results Run() reaches, checked by running it (dotnet run)
static class Verify
{
    static void Check(bool ok, string what) { if (!ok) throw new Exception(what); }

    static void Main()
    {
        var box = new Box(Util.Ident("T1"));
        Check(box.Get() == "T1", "T1");
        Check(Util.Pick("T2") == "T2", "T2");
        Check(Util.Pick("T3", "T4") == "T4", "T4");
        var other = new Box("T0");
        other.Put("T5");
        Check(other.Take() == "T5", "T5");
        Check(Util.Name == "T6", "T6");
        Check(box.Twice("T8") == "T8", "T8");
        Check(Util.Apply(z => z, "T10") == "T10", "T10");
        other.Tag = "T11";
        Check(other.Show() == "T11", "T11");
        Check(other.Mode == "T12", "T12");
        Check(new Crate("T13").Get() == "T13", "T13");
        Check(new Crate("T23", "T24").Get() == "T24", "T24");
        Util.Keep("T14");
        Check(Util.Kept() == "T14", "T14");
        Check(Util.TryTake("T7", out string w) && w == "T7", "T7");
        string f = "T0";
        Util.Fill(ref f);
        Check(f == "T16", "T16");
        Check(Util.Pair(second: "T18", first: "T17") == "T17", "T17");
        Check(Util.Opt("T19") == "T20", "T20");
        other.Label = "T22";
        Check(other.Label == "T22", "T22");
        Func<string, string> id = y => y;
        Check(id("T21") == "T21", "T21");
        Check(App.Program.Run() == "T1", "Run");
        Console.WriteLine("ok");
    }
}
