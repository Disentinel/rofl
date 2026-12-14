using System;
using System.IO;

namespace Lib
{
    public static class Util
    {
        public static void Fail(string why)
        {
            Probe.Seen("A42");
            throw new InvalidOperationException(why);
        }

        public static void FailIo(string why)
        {
            Probe.Seen("A43");
            throw new IOException(why);
        }

        public static void Stop(int code)
        {
            Probe.Seen("A30");
            Environment.Exit(code);
            Probe.Seen("N30");
        }

        public static void IoFail()
        {
            Probe.Seen("A44");
            FailIo("io");
        }

        public static int PublicApi(int x)
        {
            Probe.Seen("A31");
            return x;
        }

        // a region of conditional compilation the build keeps: the method returns
        public static int Built(int x)
        {
            Probe.Seen("A51");
#if !LEAVE_OUT
            return x;
#endif
            throw new InvalidOperationException("left out");
        }

        public static string Need(string s)
        {
            return s ?? throw new ArgumentNullException(nameof(s));
        }

        private static void Orphan()
        {
            Probe.Seen("N31");
        }
    }
}
