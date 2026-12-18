using System;
using System.IO;
using System.Threading.Tasks;

namespace Fixture;

public class AppError : Exception
{
    public AppError(string m) : base(m) { }
}

public class ConfigError : AppError
{
    public ConfigError(string m) : base(m) { }
}

public static class Lib
{
    public static void Check(int n)
    {
        if (n < 0)
            throw new ArgumentOutOfRangeException(nameof(n), "negative");
    }

    public static string Load(string path)
    {
        return File.ReadAllText(path);
    }

    public static int Port(string s)
    {
        try
        {
            return int.Parse(s);
        }
        catch (FormatException)
        {
            return 80;
        }
    }

    public static async Task<string> LoadAsync(string path)
    {
        await Task.Yield();
        throw new InvalidDataException("no data in " + path);
    }

    public static async void FireAndForget()
    {
        await Task.Yield();
        throw new InvalidOperationException("in async void");
    }
}

public interface IParser
{
    int Parse(string s);
}

public class Strict : IParser
{
    public int Parse(string s)
    {
        throw new FormatException("strict: " + s);
    }
}
