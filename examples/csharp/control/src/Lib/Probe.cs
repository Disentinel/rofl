using System;
using System.IO;
using System.Runtime.CompilerServices;

namespace Lib
{
    // every probe the fixture passes, with the method it is written in, appended to the file PROBE_OUT names
    public static class Probe
    {
        public static bool Seen(string tag, [CallerMemberName] string method = "")
        {
            var path = Environment.GetEnvironmentVariable("PROBE_OUT");
            if (path != null)
            {
                File.AppendAllText(path, tag + " " + method + "\n");
            }
            return true;
        }
    }
}
