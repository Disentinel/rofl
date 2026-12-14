import java.io.IOException;
import java.io.UncheckedIOException;

public class Lib {
    public static int fail(String why) {
        throw new IllegalStateException(why);
    }

    public static void failIo(String why) {
        Probe.seen("A30");
        fail(why);
        Probe.seen("N30");
    }

    public static void stop(int code) {
        System.exit(code);
    }

    public static void ioFail() {
        throw new UncheckedIOException(new IOException("io"));
    }

    public static int publicApi(int x) {
        Probe.seen("A31");
        return scale(x);
    }

    private static int scale(int x) {
        return x * 2;
    }

    private static int orphan(int x) {
        Probe.seen("N31");
        return x;
    }
}
