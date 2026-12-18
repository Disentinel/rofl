// A program whose main lets an exception out: the JVM prints it and exits with 1.
public class Tool {
    public static void main(String[] args) {
        Lib.check(args.length - 1);
    }
}
