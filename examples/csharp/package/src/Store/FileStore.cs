using System.IO;

namespace Acme.Store
{
    public sealed class FileStore : Handler
    {
        private readonly string _path;

        public FileStore(string path) { _path = path; }

        public override void Write(string line) { File.AppendAllText(_path, line); }

        public string Read() => File.ReadAllText(_path);
    }

    public record Entry(string Key, string Value)
    {
        public string Show() => Key + "=" + Value;
    }
}
