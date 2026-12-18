using System.Diagnostics;

namespace App
{
    public static class Helpers
    {
        public static void Run(string x)
        {
            Process.Start("echo", "got " + x).WaitForExit();
        }

        public static string Wrap(string x)
        {
            return "got " + x;
        }

        public static string Drop(string x)
        {
            return "dropped";
        }

        public static string Pick(string a, string b)
        {
            return b;
        }
    }
}
