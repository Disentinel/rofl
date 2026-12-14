package lib;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

public class Basic {
    public static String ident(String x) {
        return x;
    }

    public static String pick(String a, String b) {
        String r = a;
        return r;
    }

    public static String via(String y) {
        return ident(y);
    }

    public static int drop(String z) {
        ident(z);
        return 0;
    }

    public static String upper(String s) {
        return s.toUpperCase();
    }

    public static String over(String a) {
        return a;
    }

    public static String over(String k, String b) {
        return b;
    }

    public static String overOne(String o) {
        return over(o);
    }

    public static String overTwo(String o, String p) {
        return over(o, p);
    }

    public static String first(String... xs) {
        return xs[0];
    }

    public static String firstOf(String u, String v) {
        return first(u, v);
    }

    public static void remove(Path p) throws IOException {
        Files.delete(p);
    }

    public static void clean(Path q) throws IOException {
        remove(q);
    }

    public static void backup(Path src, Path dst) throws IOException {
        Files.copy(src, dst);
    }

    public static String last(String acc, int n) {
        if (n == 0) {
            return acc;
        }
        return last(acc, n - 1);
    }

    public static String even(String v, int n) {
        if (n == 0) {
            return v;
        }
        return odd(v, n - 1);
    }

    public static String odd(String v, int n) {
        if (n == 0) {
            return "odd";
        }
        return even(v, n - 1);
    }
}
