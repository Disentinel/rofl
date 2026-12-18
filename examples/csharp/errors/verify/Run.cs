// Run.cs — runs one case of the fixture (`Run Case`), or names them all (`Run`), and writes what .NET saw of it to
// $ERR_OUT as facts of expected.rofl: escaped, rethrown, handled (by Trace.Caught, which instrument.py put at the head
// of every handler), unhandled, lost, ran.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Threading;
using System.Threading.Tasks;

public static class Trace
{
    static readonly List<(Exception, string)> took = new();
    static string Out => Environment.GetEnvironmentVariable("ERR_OUT") ?? "/tmp/cs-errors.out";
    public static void Line(string s) { lock (took) File.AppendAllText(Out, s + "\n"); }
    public static void Caught(string file, int line, Exception e)
    {
        Line($"handled(\"{file}\", {line}).");
        if (e != null) lock (took) took.Add((e, Origin(e)));
    }
    static string Origin(Exception e) => (e.StackTrace ?? "").Split('\n')[0].Trim();
    public static string How(Exception x)
    {
        lock (took)
        {
            if (took.Count == 0) return null;
            foreach (var (e, o) in took)
                if (ReferenceEquals(e, x)) return (x.StackTrace ?? "").Contains(o) ? "same" : "reset";
            for (var i = x.InnerException; i != null; i = i.InnerException)
                if (took.Any(t => ReferenceEquals(t.Item1, i))) return "wrapped";
            return "hidden";
        }
    }
}

public static class Run
{
    static void Main(string[] args)
    {
        var app = typeof(Fixture.App);
        var cases = app.GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => m.GetParameters().Length == 0)
            .Select(m => m.Name).OrderBy(n => n, StringComparer.Ordinal).ToList();
        if (args.Length == 0) { foreach (var c in cases.Append("main")) Console.WriteLine(c); return; }
        var name = args[0];
        AppDomain.CurrentDomain.UnhandledException += (_, a) =>
            Trace.Line($"unhandled(\"{name}\", {(Thread.CurrentThread.IsThreadPoolThread ? "async_void" : "thread")}).");
        TaskScheduler.UnobservedTaskException += (_, a) => { Trace.Line($"lost(\"{name}\")."); a.SetObserved(); };
        Trace.Line($"ran(\"{name}\").");
        Exception x = null;
        try
        {
            if (name == "main")
                typeof(Fixture.Tool).GetMethod("Main", BindingFlags.NonPublic | BindingFlags.Static)
                    .Invoke(null, BindingFlags.DoNotWrapExceptions, null, new object[] { new string[0] }, null);
            else if (app.GetMethod(name).Invoke(null, BindingFlags.DoNotWrapExceptions, null, null, null) is Task t)
                t.GetAwaiter().GetResult();
        }
        catch (Exception e) { x = e; }
        if (x != null && name == "main") Trace.Line("unhandled(\"main\", main).");
        else if (x != null)
        {
            for (var ty = x.GetType(); ty != null && ty != typeof(object); ty = ty.BaseType)
                Trace.Line($"escaped(\"{name}\", \"{ty.Name}\").");
            var how = Trace.How(x);
            if (how != null) Trace.Line($"rethrown(\"{name}\", {how}).");
        }
        Thread.Sleep(200);
        for (int i = 0; i < 3; i++) { GC.Collect(); GC.WaitForPendingFinalizers(); }
        Thread.Sleep(100);
    }
}
