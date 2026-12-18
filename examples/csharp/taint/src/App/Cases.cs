using System;
using System.Collections.Generic;
using System.Data.Common;
using System.Diagnostics;
using System.IO;
using System.Net.Http;
using System.Runtime.Serialization;
using System.Text;

namespace App
{
    public static class Cases
    {
        public static void TaintedEnvExec()
        {
            Process.Start("echo", Environment.GetEnvironmentVariable("NAME")).WaitForExit();
        }

        public static void TaintedStdinShell()
        {
            string s = Console.ReadLine();
            Process.Start(new ProcessStartInfo("sh", new[] { "-c", "echo " + s })).WaitForExit();
        }

        public static void TaintedFileSql()
        {
            string name = File.ReadAllText("in.txt").Trim();
            DbConnection conn = DbProviderFactories.GetFactory("Trace").CreateConnection();
            DbCommand cmd = conn.CreateCommand();
            cmd.CommandText = "SELECT * FROM users WHERE name = '" + name + "'";
            cmd.ExecuteReader();
        }

        public static void TaintedEnvPath()
        {
            string output = Environment.GetEnvironmentVariable("OUT");
            File.WriteAllText(output, "x");
        }

        public static void TaintedEnvDelete()
        {
            string p = Path.Combine("tmp", Environment.GetEnvironmentVariable("NAME"));
            File.Delete(p);
        }

        public static void TaintedNetworkExec()
        {
            string word = new HttpClient().GetStringAsync("http://127.0.0.1:18431/data").Result;
            Process.Start("echo", "got " + word).WaitForExit();
        }

        public static void TaintedFormatRequest()
        {
            string q = Console.ReadLine();
            string url = string.Format("http://127.0.0.1:18431/q?x={0}", q);
            new HttpClient().GetStringAsync(url).Wait();
        }

        public static void TaintedHelper()
        {
            Helpers.Run(Environment.GetEnvironmentVariable("NAME"));
        }

        public static void TaintedWrap()
        {
            string cmd = Helpers.Wrap(Environment.GetEnvironmentVariable("NAME"));
            Process.Start("echo", cmd).WaitForExit();
        }

        public static void TaintedField()
        {
            Holder h = new Holder(Console.ReadLine());
            Process.Start("echo", "got " + h.Cmd()).WaitForExit();
        }

        public static void TaintedLambda()
        {
            Func<string, string> f = s => "got " + s;
            Process.Start("echo", f(Environment.GetEnvironmentVariable("NAME"))).WaitForExit();
        }

        public static void TaintedBuilder()
        {
            StringBuilder sb = new StringBuilder();
            sb.Append("got ");
            sb.Append(Console.ReadLine());
            Process.Start("echo", sb.ToString()).WaitForExit();
        }

        public static void TaintedList()
        {
            List<string> args = new List<string>();
            args.Add("got");
            args.Add(Environment.GetEnvironmentVariable("NAME"));
            Process.Start("echo", args).WaitForExit();
        }

        public static void TaintedTypeName()
        {
            Type.GetType(Console.ReadLine(), true);
        }

        public static void TaintedDeserialize()
        {
            DataContractSerializer ser = new DataContractSerializer(typeof(Doc));
            using (FileStream f = File.OpenRead("doc.xml"))
            {
                ser.ReadObject(f);
            }
        }

        public static void TaintedStartInfo()
        {
            Process p = new Process();
            p.StartInfo.FileName = "echo";
            p.StartInfo.ArgumentList.Add(Environment.GetEnvironmentVariable("NAME"));
            p.Start();
            p.WaitForExit();
        }

        public static void TaintedInitializer()
        {
            ProcessStartInfo psi = new ProcessStartInfo { FileName = "echo", Arguments = "got " + Console.ReadLine() };
            Process.Start(psi).WaitForExit();
        }

        public static void CleanConst()
        {
            Process.Start("echo", "hi").WaitForExit();
        }

        public static void CleanParseInt()
        {
            int n = int.Parse(Environment.GetEnvironmentVariable("NUM"));
            Process.Start("echo", "got " + n).WaitForExit();
        }

        public static void CleanLength()
        {
            string s = Console.ReadLine();
            Process.Start("echo", "got " + s.Length).WaitForExit();
        }

        public static void CleanEquals()
        {
            string s = Console.ReadLine();
            if (s.Equals("yes"))
            {
                Process.Start("echo", "yes").WaitForExit();
            }
        }

        public static void CleanParameter()
        {
            string name = File.ReadAllText("in.txt").Trim();
            DbConnection conn = DbProviderFactories.GetFactory("Trace").CreateConnection();
            DbCommand cmd = conn.CreateCommand();
            cmd.CommandText = "SELECT * FROM users WHERE name = @name";
            DbParameter p = cmd.CreateParameter();
            p.ParameterName = "@name";
            p.Value = name;
            cmd.Parameters.Add(p);
            cmd.ExecuteReader();
        }

        public static void CleanHelperDrop()
        {
            string cmd = Helpers.Drop(Environment.GetEnvironmentVariable("NAME"));
            Process.Start("echo", cmd).WaitForExit();
        }

        public static void CleanOtherArg()
        {
            string cmd = Helpers.Pick(Environment.GetEnvironmentVariable("NAME"), "safe");
            Process.Start("echo", cmd).WaitForExit();
        }

        public static void CleanFieldOther()
        {
            Pair p = new Pair(Console.ReadLine(), "safe");
            Process.Start("echo", "got " + p.Second).WaitForExit();
        }

        public static void CleanStdout()
        {
            Console.WriteLine(Environment.GetEnvironmentVariable("NAME"));
        }
    }
}
