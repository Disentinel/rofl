using System;
using System.IO;
using Lib;

// what C# itself says of the fixture: each sums and never of expected.rofl that one run can show (dotnet run)
static class Verify
{
    static void Check(bool ok, string what) { if (!ok) throw new Exception(what); }

    static void Main()
    {
        Check(Basic.Ident("x") == "x", "Ident");
        Check(Basic.Pick("a", "b") == "a", "Pick");
        Check(Basic.Via("y") == "y", "Via");
        Check(Basic.Drop("z") == 0, "Drop");
        Check(Basic.Upper("s") == "S", "Upper");
        Check(Basic.Over("a") == "a" && Basic.Over("k", "b") == "b", "Over");
        Check(Basic.OverOne("o") == "o" && Basic.OverTwo("o", "p") == "p", "OverOne/Two");
        Check(Basic.Pair("first", "second") == "first", "Pair");
        Check(Basic.Swapped("u", "v") == "v", "Swapped");
        Check(Basic.Opt("a", "b") == "b" && Basic.OptVia("w") == "dflt", "Opt");
        Check(Basic.First("xs0", "xs1") == "xs0", "First");
        Check(Basic.FirstOf("u", "v") == "u", "FirstOf");
        Check(Basic.TryTake("key", out string got) && got == "key", "TryTake");
        Check(Basic.TakeVia("t") == "t", "TakeVia");
        string slot = "old";
        Basic.Assign(ref slot, "v");
        Check(slot == "v", "Assign");
        Check(Basic.AssignVia("q") == "q", "AssignVia");
        Basic.Store("y");
        Check(Basic.last == "y", "Store");

        string dir = Path.Combine(Path.GetTempPath(), "rofl-summaries-" + Guid.NewGuid());
        Directory.CreateDirectory(dir);
        string p = Path.Combine(dir, "p"), q = Path.Combine(dir, "q"), src = Path.Combine(dir, "src"), dst = Path.Combine(dir, "dst");
        File.WriteAllText(p, "p"); File.WriteAllText(q, "q"); File.WriteAllText(src, "src");
        Basic.Remove(p);
        Check(!File.Exists(p), "Remove");
        Basic.Clean(q);
        Check(!File.Exists(q), "Clean");
        Basic.Backup(src, dst);
        Check(File.ReadAllText(dst) == "src" && File.Exists(src), "Backup");
        Directory.Delete(dir, true);

        Check(Basic.Last("acc", 3) == "acc", "Last");
        Check(Basic.Even("v", 2) == "v" && Basic.Odd("v", 1) == "v", "Even/Odd");
        Check(Basic.EchoAsync("e").Result == "e", "EchoAsync");
        Check(Basic.AwaitVia("h").Result == "h", "AwaitVia");
        Check("s".Twin() == "s" && Basic.ExtVia("m") == "m", "Twin");

        var box = new Box("v");
        Check(box.val == "v" && box.Get() == "v", "Box");
        box.Put("item");
        Check(box.item == "item" && box.Take() == "item", "Put/Take");
        box.Keep("k");
        Check(box.item == "k" && box.val == "v", "Keep");
        Check(box.Twice("t") == "t" && box.Wrap("w") == "w", "Twice/Wrap");
        Check(Box.Make("m").val == "m", "Make");
        box.Label = "value";
        Check(box.Label == "value", "Label");
        box.SetLabel("x");
        Check(box.ShowLabel() == "x", "SetLabel/ShowLabel");
        Check(new Crate("c").val == "c", "Crate");
        Check(Names.CrateVal("c") == "c", "CrateVal");

        Check(new Plain().Name("s") == "s" && new Fixed().Name("s") == "fixed", "Name");
        Check(Names.Describe(new Plain(), "v") == "v" && Names.Describe(new Fixed(), "v") == "fixed", "Describe");
        Check(Names.Apply(z => z, "s") == "s" && Names.Apply(z => "other", "s") == "other", "Apply");
        Check(Names.Run("r") == "r", "Run");
        Console.WriteLine("ok");
    }
}
