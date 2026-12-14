package util;

import java.util.function.Function;

public class Util {
    public static String NAME = "T6";
    public static String last;

    public static String ident(String x) {
        return x;
    }

    public static String pick(String a) {
        return a;
    }

    public static String pick(String k, String b) {
        return b;
    }

    public static String apply(Function<String, String> f, String s) {
        return f.apply(s);
    }

    public static void keep(String y) {
        last = y;
    }

    public static String kept() {
        return last;
    }
}
