namespace Lib
{
    public class Box
    {
        private string val;
        private string item;
        private string mode = "T12";
        private string label;
        public string Tag { get; set; }

        public Box(string val)
        {
            this.val = val;
        }

        public string Get() => val;

        public void Put(string item)
        {
            this.item = item;
        }

        public string Take()
        {
            return this.item;
        }

        public string Show()
        {
            return Tag;
        }

        public string Mode
        {
            get { string m = mode; return m; }
        }

        public string Label
        {
            get => label;
            set { label = value; }
        }

        public string Twice(string v)
        {
            return Wrap(v);
        }

        string Wrap(string ww)
        {
            return ww;
        }
    }
}
