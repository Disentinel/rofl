package lib;

public class Box {
    protected String val;
    private String item;

    public Box(String v) {
        this.val = v;
    }

    public String get() {
        return val;
    }

    public void put(String item) {
        this.item = item;
    }

    public String take() {
        return this.item;
    }

    public void keep(String k) {
        put(k);
    }

    public String twice(String t) {
        return wrap(t);
    }

    String wrap(String w) {
        return w;
    }

    public static Box make(String m) {
        return new Box(m);
    }
}
