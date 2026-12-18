// Runs every method of src/ with inputs of their own identity and asserts expected.rofl, as far as a run shows it:
// javac -d /tmp/js src/lib/*.java verify/Verify.java && java -ea -cp /tmp/js Verify
import java.lang.reflect.Field;
import java.nio.file.*;
import lib.*;

public class Verify {
    static String t(String s) { return new String(s); }

    static Object field(Object o, Class<?> c, String f) throws Exception {
        Field x = c.getDeclaredField(f);
        x.setAccessible(true);
        return x.get(o);
    }

    public static void main(String[] a) throws Exception {
        String x = t("x");
        assert Basic.ident(x) == x;
        String p = t("a"), q = t("b");
        assert Basic.pick(p, q) == p && Basic.pick(p, q) != q;
        assert Basic.via(x) == x;
        assert Basic.drop(x) == 0;
        String low = t("s");
        assert Basic.upper(low) != low;
        assert Basic.over(x) == x;
        assert Basic.over(p, q) == q && Basic.over(p, q) != p;
        assert Basic.overOne(x) == x;
        assert Basic.overTwo(p, q) == q && Basic.overTwo(p, q) != p;
        assert Basic.first(x) == x;
        assert Basic.firstOf(p, q) == p && Basic.firstOf(q, p) == q;
        Path dir = Files.createTempDirectory("sums");
        Path f1 = Files.writeString(dir.resolve("one"), "1");
        Basic.remove(f1);
        assert !Files.exists(f1);
        Path f2 = Files.writeString(dir.resolve("two"), "2");
        Basic.clean(f2);
        assert !Files.exists(f2);
        Path src = Files.writeString(dir.resolve("src"), "S"), dst = dir.resolve("dst");
        Basic.backup(src, dst);
        assert Files.readString(dst).equals("S") && Files.readString(src).equals("S");
        assert Basic.last(x, 3) == x;
        assert Basic.even(x, 4) == x && Basic.odd(x, 3) == x;
        assert Basic.even(x, 3) != x;
        Box b = new Box(x);
        assert field(b, Box.class, "val") == x && b.get() == x;
        b.put(p);
        assert field(b, Box.class, "item") == p && b.take() == p;
        b.keep(q);
        assert field(b, Box.class, "item") == q && field(b, Box.class, "val") == x;
        assert b.twice(p) == p;
        Box m = Box.make(x);
        assert field(m, Box.class, "val") == x;
        Crate c = new Crate(p);
        assert field(c, Box.class, "val") == p;
        assert Names.crateVal(q) == q;
        String s = t("s");
        assert new Plain().name(s) == s && new Fixed().name(s) != s;
        assert Names.describe(new Plain(), s) == s;
        assert Names.apply(z -> z, s) == s;
        assert Names.run(x) == x;
        System.out.println("expected.rofl holds as far as a run shows it");
    }
}
