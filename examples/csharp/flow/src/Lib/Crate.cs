namespace Lib
{
    public class Crate : Box
    {
        public Crate(string v) : base(v)
        {
        }

        public Crate(string first, string second) : this(second)
        {
        }
    }
}
