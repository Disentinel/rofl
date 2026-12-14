namespace Lib
{
    public class Box
    {
        public string val;
        public string item;
        private string label;

        public Box(string v)
        {
            this.val = v;
        }

        public string Get() => val;

        public void Put(string item)
        {
            this.item = item;
        }

        public string Take()
        {
            return item;
        }

        public void Keep(string k)
        {
            Put(k);
        }

        public string Twice(string t) => Wrap(t);

        public string Wrap(string w)
        {
            return w;
        }

        public static Box Make(string m) => new Box(m);

        public string Label
        {
            get => label;
            set => label = value;
        }

        public void SetLabel(string x)
        {
            Label = x;
        }

        public string ShowLabel() => Label;
    }

    public class Crate : Box
    {
        public Crate(string c) : base(c)
        {
        }
    }
}
