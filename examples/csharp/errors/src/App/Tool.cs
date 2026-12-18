namespace Fixture;

public static class Tool
{
    // a program whose Main lets a failure out ends with it
    static void Main(string[] args)
    {
        int n = int.Parse(args.Length > 0 ? args[0] : "x");
        System.Console.WriteLine(n);
    }
}
