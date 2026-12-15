import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Objects;

// Every public static method of App with no parameter is a case; verify/Run.java runs each in turn.
public class App {
    static void log(String s) {
        System.out.println(s);
    }

    // a throw of a class of the JDK, of the corpus, a checked one
    public static void failThrow() {
        throw new IllegalStateException("thrown");
    }

    public static void failCustom() {
        throw new ConfigError("custom");
    }

    public static void failChecked() throws IOException {
        throw new IOException("checked");
    }

    // a call of the JDK that throws on bad input or when the disk does
    public static void failParse() {
        log("n=" + Integer.parseInt("x"));
    }

    public static void failOpen() throws IOException {
        InputStream in = new FileInputStream("/nonexistent/app.cfg");
        in.close();
    }

    public static void failRead() throws IOException {
        log(Files.readString(Path.of("/nonexistent/app.cfg")));
    }

    public static void failNull() {
        Objects.requireNonNull(null, "value");
    }

    // across calls: a helper of the corpus that throws, a method through an interface
    public static void failHelper() {
        Lib.check(-1);
    }

    public static void failLoad() throws IOException {
        log(Lib.load("/nonexistent/app.cfg"));
    }

    public static void failVirtual() {
        Lib.Parser p = new Lib.Strict();
        p.parse("x");
    }

    // a handler that takes another class, a nested try whose inner handler takes another class
    public static void failWrongCatch() {
        try {
            throw new IllegalArgumentException("wrong");
        } catch (IllegalStateException e) {
            log("never");
        }
    }

    public static void failNestedTry() {
        try {
            try {
                Integer.parseInt("x");
            } catch (ArithmeticException e) {
                log("never");
            }
        } finally {
            log("finally");
        }
    }

    // what a handler lets out: the one it took, a new one around it, a new one that drops it
    public static void failRethrow() {
        try {
            Lib.check(-2);
        } catch (RuntimeException e) {
            log("rethrow");
            throw e;
        }
    }

    public static void failMultiRethrow() throws IOException {
        try {
            Files.readString(Path.of("/nonexistent/app.cfg"));
        } catch (IOException | IllegalStateException e) {
            throw e;
        }
    }

    public static void failWrapped() {
        try {
            Files.readString(Path.of("/nonexistent/app.cfg"));
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
    }

    public static void failHidden() {
        try {
            Integer.parseInt("x");
        } catch (NumberFormatException e) {
            throw new IllegalStateException("bad number");
        }
    }

    // handled: by its class, by a base of the corpus, by a base of the JDK, by Exception, around a resource
    public static void okCaught() {
        try {
            Integer.parseInt("x");
        } catch (NumberFormatException e) {
            log("caught");
        }
    }

    public static void okCatchBase() {
        try {
            throw new ConfigError("base");
        } catch (AppError e) {
            log("app error");
        }
    }

    public static void okCatchJdkBase() {
        try {
            Lib.check(-3);
        } catch (RuntimeException e) {
            log("runtime");
        }
    }

    public static void okCatchException() {
        try {
            Files.readString(Path.of("/nonexistent/app.cfg"));
        } catch (Exception e) {
            log("exception");
        }
    }

    public static void okResource() {
        try (InputStream in = new FileInputStream("/nonexistent/app.cfg")) {
            log("read " + in.read());
        } catch (IOException e) {
            log("no file");
        }
    }

    public static void okInCallee() {
        log("port " + Lib.port("x"));
    }

    // swallowed: an empty handler, one with a comment alone, a finally that returns
    public static void okSwallowed() {
        try {
            Integer.parseInt("x");
        } catch (NumberFormatException e) {
        }
    }

    public static void okIgnored() {
        try {
            Files.delete(Path.of("/nonexistent/app.cfg"));
        } catch (IOException ignored) {
            // nothing to delete
        }
    }

    @SuppressWarnings("finally")
    public static void okFinallyReturn() {
        try {
            throw new IllegalStateException("dropped");
        } finally {
            return;
        }
    }

    // declared but never thrown
    public static void okDeclared() throws IOException {
        log("fine");
    }

    // a thread whose body throws dies alone; one whose body catches does not
    public static void threadDies() throws InterruptedException {
        Thread t = new Thread(() -> {
            throw new IllegalStateException("in thread");
        });
        t.start();
        t.join();
    }

    public static void threadOk() throws InterruptedException {
        Thread t = new Thread(() -> {
            try {
                Integer.parseInt("x");
            } catch (NumberFormatException e) {
                log("thread caught");
            }
        });
        t.start();
        t.join();
    }
}
