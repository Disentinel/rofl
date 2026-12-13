namespace Acme
{
    public static class TextExtensions
    {
        public static string Shout(this string s) => s.ToUpper();

        public static string ShoutInvariant(string s) => s.ToUpperInvariant();
    }
}
