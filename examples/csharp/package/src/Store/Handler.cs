using System;

namespace Acme.Store
{
    public abstract class Handler
    {
        public abstract void Write(string line);

        public void Handle(string line) { Write(line.Trim()); }

        public void Each(Action<string> each) { each("line"); }
    }
}
