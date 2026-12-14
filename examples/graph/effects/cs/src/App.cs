using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Threading;
using System.Threading.Tasks;

namespace Demo
{
    public class Api
    {
        private readonly HttpClient _client = new HttpClient();

        public Task<string> Fetch(string url) => _client.GetStringAsync(url);
        public Task<HttpResponseMessage> Post(HttpClient c, string url) => c.PostAsync(url, null);
        public void Dial(string host) { new TcpClient().Connect(host, 80); }
        public void Serve() { var l = new TcpListener(IPAddress.Any, 80); l.Start(); }
        public IPAddress[] Resolve(string h) => Dns.GetHostAddresses(h);
    }

    public static class Disk
    {
        public static string Read(string p) => File.ReadAllText(p);
        public static void Write(string p) { File.WriteAllText(p, "x"); }
        public static void Drop(string p) { File.Delete(p); }
        public static bool Has(string p) => File.Exists(p);
        public static string[] List(string d) => Directory.GetFiles(d);
        public static void MakeDir(string d) { Directory.CreateDirectory(d); }
        public static string Temp() => Path.GetTempFileName();
        public static long Size(FileInfo f) => f.Length;
        public static void Kill(FileInfo f) { f.Delete(); }
        public static void Open(string p) { new FileStream(p, FileMode.Open).Dispose(); }
    }

    public static class Os
    {
        public static string Home() => Environment.GetEnvironmentVariable("HOME");
        public static void SetHome(string v) { Environment.SetEnvironmentVariable("HOME", v); }
        public static void Quit() { Environment.Exit(1); }
        public static void Run(string cmd) { Process.Start(cmd); }
        public static void Nap() { Thread.Sleep(10); }
        public static Task Later() => Task.Delay(10);
        public static Stopwatch Watch() => Stopwatch.StartNew();
        public static Guid Id() => Guid.NewGuid();
        public static int Roll() => new Random().Next();
        public static int Shared() => Random.Shared.Next(6);
        public static byte[] Key() => RandomNumberGenerator.GetBytes(16);
        public static void Say(string s) { Console.WriteLine(s); }
        public static string Ask() => Console.ReadLine();
        public static int Pure(int a) => a + 1;
    }

    public class Flow
    {
        public void RetryAll(Api api) { api.Fetch("u"); Os.Nap(); }
        public string Own() => Disk.Read("x");
    }
}
