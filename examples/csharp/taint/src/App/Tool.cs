using System.Diagnostics;

namespace App
{
    public static class Tool
    {
        public static void Main(string[] args)
        {
            Process.Start("echo", "got " + args[0]).WaitForExit();
        }
    }
}
