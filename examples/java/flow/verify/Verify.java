import util.*;

// what Java itself says of the fixture: the results run() reaches, checked by running it (java -ea)
public class Verify {
    public static void main(String[] args) {
        Box box = new Box(Util.ident("T1"));
        assert box.get().equals("T1");
        assert Util.pick("T2").equals("T2");
        assert Util.pick("T3", "T4").equals("T4");
        Box other = new Box("T0");
        other.put("T5");
        assert other.take().equals("T5");
        assert Util.NAME.equals("T6");
        assert box.twice("T8").equals("T8");
        assert Util.apply(z -> z, "T10").equals("T10");
        other.tag = "T11";
        assert other.show().equals("T11");
        assert other.mode().equals("T12");
        assert new Crate("T13").get().equals("T13");
        Util.keep("T14");
        assert Util.kept().equals("T14");
        assert app.Main.run().equals("T1");
        System.out.println("ok");
    }
}
