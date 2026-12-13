// Text, digests, numbers, dates and collections in the manner of a web app's helpers: memory only, the culture said.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

public static class TextUtil
{
    public static string Slugify(string title)
    {
        var lower = title.Trim().ToLowerInvariant();
        return Regex.Replace(lower, "[^a-z0-9]+", "-").Trim('-');
    }

    public static Dictionary<string, int> WordCounts(string text)
    {
        var counts = new Dictionary<string, int>();
        foreach (var w in text.Split(' ', StringSplitOptions.RemoveEmptyEntries))
        {
            counts.TryGetValue(w, out var n);
            counts[w] = n + 1;
        }
        return counts;
    }

    public static string Digest(string text)
    {
        var bytes = SHA256.HashData(Encoding.UTF8.GetBytes(text));
        return Convert.ToHexString(bytes);
    }

    public static double Average(List<double> xs)
    {
        return xs.Count == 0 ? 0 : xs.Sum() / xs.Count;
    }

    public static string IsoDay(int year, int month, int day)
    {
        return new DateOnly(year, month, day).ToString("yyyy-MM-dd", CultureInfo.InvariantCulture);
    }

    public static List<string> SortedKeys(Dictionary<string, int> map)
    {
        var keys = map.Keys.ToList();
        keys.Sort(StringComparer.Ordinal);
        return keys;
    }

    public static string JoinUpper(IEnumerable<string> parts)
    {
        return string.Join(",", parts.Select(p => p.ToUpperInvariant()));
    }

    public static int ParsePort(string s)
    {
        return int.Parse(s, NumberStyles.Integer, CultureInfo.InvariantCulture);
    }

    public static string PadLeft(string s, int width)
    {
        var sb = new StringBuilder();
        for (var i = s.Length; i < width; i++) sb.Append(' ');
        sb.Append(s);
        return sb.ToString();
    }

    public static int Clamp(int x, int lo, int hi)
    {
        return Math.Clamp(x, lo, hi);
    }
}
