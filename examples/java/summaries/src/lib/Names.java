package lib;

import java.util.function.Function;

public class Names {
    public static String describe(Namer n, String v) {
        return n.name(v);
    }

    public static String apply(Function<String, String> f, String s) {
        return f.apply(s);
    }

    public static String run(String r) {
        return apply(z -> z, r);
    }

    public static String crateVal(String c) {
        Crate k = new Crate(c);
        return k.get();
    }
}
