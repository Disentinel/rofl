// Process, file, clock and network chores in the manner of a build tool's utilities: each reaches outside.
using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Threading.Tasks;

public static class SysUtil
{
    public static string ReadConfig(string path)
    {
        return File.ReadAllText(path);
    }

    public static void WriteLines(string path, string[] lines)
    {
        File.WriteAllLines(path, lines);
    }

    public static string HomeCache()
    {
        var xdg = Environment.GetEnvironmentVariable("XDG_CACHE_HOME");
        return xdg ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".cache");
    }

    public static string GitHead()
    {
        var info = new ProcessStartInfo("git", "rev-parse HEAD") { RedirectStandardOutput = true };
        using var p = Process.Start(info);
        return p.StandardOutput.ReadLine();
    }

    public static long Elapsed(long since)
    {
        return Stopwatch.GetTimestamp() - since;
    }

    public static long Stamp()
    {
        return DateTimeOffset.UtcNow.ToUnixTimeSeconds();
    }

    public static int Today()
    {
        return DateTime.Now.DayOfYear;
    }

    public static void Warn(string msg)
    {
        Console.Error.WriteLine("warning: " + msg);
    }

    public static void Banner(string name)
    {
        Console.WriteLine("== " + name + " ==");
    }

    public static string Resolve(string host)
    {
        return Dns.GetHostAddresses(host)[0].ToString();
    }

    public static async Task<string> Fetch(string url)
    {
        using var client = new HttpClient();
        return await client.GetStringAsync(url);
    }

    public static string Token()
    {
        return Guid.NewGuid().ToString();
    }

    public static void QuitWith(int code)
    {
        Environment.Exit(code);
    }

    public static string Lower(string s)
    {
        return s.ToLower();
    }

    public static int ParseCount(string s)
    {
        return int.Parse(s);
    }

    public static string Money(decimal amount)
    {
        return amount.ToString("C");
    }
}
