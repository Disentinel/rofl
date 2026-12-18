namespace App
{
    public class Holder
    {
        private readonly string cmd;

        public Holder(string cmd)
        {
            this.cmd = cmd;
        }

        public string Cmd()
        {
            return cmd;
        }
    }

    public class Pair
    {
        public string First { get; }
        public string Second { get; }

        public Pair(string first, string second)
        {
            First = first;
            Second = second;
        }
    }
}
