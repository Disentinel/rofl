using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;

namespace Fixture;

// Every public static method of App with no parameter is a case; verify/Run.cs runs each in a process of its own.
public static class App
{
    const string Missing = "/nonexistent/app.cfg";
    const string Absent = "/tmp/rofl-errors-absent.cfg";

    static void Log(string s)
    {
        Console.WriteLine(s);
    }

    // a throw of a class of .NET, of the corpus
    public static void FailThrow()
    {
        throw new InvalidOperationException("thrown");
    }

    public static void FailCustom()
    {
        throw new ConfigError("custom");
    }

    // a call of .NET that throws on bad input, on a missing file, on null, on an empty sequence, on a missing key
    public static void FailParse()
    {
        Log("n=" + int.Parse("x"));
    }

    public static void FailOpen()
    {
        FileStream s = File.OpenRead(Missing);
        s.Dispose();
    }

    public static void FailRead()
    {
        Log(File.ReadAllText(Missing));
    }

    public static void FailNull()
    {
        string v = null;
        ArgumentNullException.ThrowIfNull(v, "value");
    }

    public static void FailFirst()
    {
        List<int> xs = new List<int>();
        Log("first " + xs.First());
    }

    public static void FailKey()
    {
        Dictionary<string, int> d = new Dictionary<string, int>();
        Log("k=" + d["k"]);
    }

    // across calls: a helper of the corpus that throws, a method through an interface
    public static void FailHelper()
    {
        Lib.Check(-1);
    }

    public static void FailLoad()
    {
        Log(Lib.Load(Missing));
    }

    public static void FailVirtual()
    {
        IParser p = new Strict();
        p.Parse("x");
    }

    // a handler that takes another class, a nested try whose inner handler takes another class
    public static void FailWrongCatch()
    {
        try
        {
            throw new ArgumentException("wrong");
        }
        catch (InvalidOperationException)
        {
            Log("never");
        }
    }

    public static void FailNestedTry()
    {
        try
        {
            try
            {
                int.Parse("x");
            }
            catch (ArithmeticException)
            {
                Log("never");
            }
        }
        finally
        {
            Log("finally");
        }
    }

    // a filter that lets the failure pass
    public static void FailFiltered()
    {
        try
        {
            File.ReadAllText(Missing);
        }
        catch (IOException e) when (e is FileNotFoundException)
        {
            Log("not found");
        }
    }

    // what a handler lets out: the one it took (`throw;`, `throw e;` that starts its trace again), a new one around
    // it, a new one that drops it
    public static void FailRethrow()
    {
        try
        {
            Lib.Check(-2);
        }
        catch (ArgumentException e)
        {
            Log("rethrow " + e.Message);
            throw;
        }
    }

    public static void FailRethrowReset()
    {
        try
        {
            Lib.Check(-2);
        }
        catch (ArgumentException e)
        {
            throw e;
        }
    }

    public static void FailWrapped()
    {
        try
        {
            File.ReadAllText(Missing);
        }
        catch (IOException e)
        {
            throw new InvalidOperationException("load", e);
        }
    }

    public static void FailHidden()
    {
        try
        {
            int.Parse("x");
        }
        catch (FormatException)
        {
            throw new InvalidOperationException("bad number");
        }
    }

    // an async method: what its awaited task fails with leaves it
    public static async Task FailAwait()
    {
        await Lib.LoadAsync(Missing);
    }

    // handled: by its class, by a base of the corpus, by a base of .NET, by Exception, by a bare catch, around a using,
    // by a filter that takes it, in the callee
    public static void OkCaught()
    {
        try
        {
            int.Parse("x");
        }
        catch (FormatException)
        {
            Log("caught");
        }
    }

    public static void OkCatchBase()
    {
        try
        {
            throw new ConfigError("base");
        }
        catch (AppError)
        {
            Log("app error");
        }
    }

    public static void OkCatchBclBase()
    {
        try
        {
            Lib.Check(-3);
        }
        catch (ArgumentException)
        {
            Log("argument");
        }
    }

    public static void OkCatchException()
    {
        try
        {
            File.ReadAllText(Missing);
        }
        catch (Exception)
        {
            Log("exception");
        }
    }

    public static void OkCatchAll()
    {
        try
        {
            throw new ConfigError("any");
        }
        catch
        {
            Log("anything");
        }
    }

    public static void OkUsing()
    {
        try
        {
            using FileStream s = File.OpenRead(Missing);
            Log("read " + s.ReadByte());
        }
        catch (IOException)
        {
            Log("no file");
        }
    }

    public static void OkFiltered()
    {
        try
        {
            File.ReadAllText(Absent);
        }
        catch (IOException e) when (e is FileNotFoundException)
        {
            Log("not found");
        }
    }

    public static void OkInCallee()
    {
        Log("port " + Lib.Port("x"));
    }

    public static void OkAwaitCaught()
    {
        try
        {
            Lib.LoadAsync(Missing).GetAwaiter().GetResult();
        }
        catch (InvalidDataException)
        {
            Log("no data");
        }
    }

    // swallowed: an empty handler, one with a comment alone
    public static void OkSwallowed()
    {
        try
        {
            int.Parse("x");
        }
        catch (FormatException)
        {
        }
    }

    public static void OkIgnored()
    {
        try
        {
            File.Delete(Missing);
        }
        catch (IOException)
        {
            // nothing to delete
        }
    }

    // a thread whose body throws ends the process; one whose body catches does not
    public static void ThreadDies()
    {
        Thread t = new Thread(() => throw new InvalidOperationException("in thread"));
        t.Start();
        t.Join();
    }

    public static void ThreadOk()
    {
        Thread t = new Thread(() =>
        {
            try
            {
                int.Parse("x");
            }
            catch (FormatException)
            {
                Log("thread caught");
            }
        });
        t.Start();
        t.Join();
    }

    // an `async void` that throws ends the process; a task nobody awaits loses its failure
    public static void AsyncVoidDies()
    {
        Lib.FireAndForget();
        Thread.Sleep(500);
    }

    public static void TaskLost()
    {
        Lib.LoadAsync(Missing);
        Log("not awaited");
    }
}
