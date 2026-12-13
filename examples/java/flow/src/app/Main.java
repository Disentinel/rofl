package app;

import util.Box;
import util.Crate;
import util.Util;

public class Main {
    public static String run() {
        String t1 = "T1";
        String a = t1;
        String b = "T2";
        String c = Util.ident(a);
        Box box = new Box(c);
        String d = box.get();
        String e = Util.pick(b);
        String e2 = Util.pick("T3", "T4");
        Box other = new Box("T0");
        other.put("T5");
        String g = other.take();
        String n = Util.NAME;
        String s = box.twice("T8");
        String r = Util.apply(z -> z, "T10");
        other.tag = "T11";
        String h = other.show();
        String i = other.mode();
        Crate crate = new Crate("T13");
        String k = crate.get();
        Util.keep("T14");
        String l = Util.kept();
        return d;
    }

    static String quiet() {
        String q = "T9";
        String u = q;
        return "T15";
    }
}
