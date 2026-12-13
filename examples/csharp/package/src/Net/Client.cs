using System;
using System.Net.Http;

namespace Acme.Net
{
    public class Client
    {
        private readonly HttpClient _http;

        public Client() { _http = new HttpClient(); }

        public string Get(string url) => Fetch.Text(_http, url);

        public static string Home() => Environment.GetEnvironmentVariable("HOME");

        public int Next(int a) => a + 1;

        private void Hidden() { System.IO.File.Delete("x"); }

        protected void Guarded() { Console.WriteLine("guarded"); }
    }

    internal static class Fetch
    {
        internal static string Text(HttpClient h, string url) => h.GetStringAsync(url).Result;
    }

    internal class Secret
    {
        public void Burn() { System.IO.File.Delete("y"); }
    }
}
