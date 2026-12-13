package util;

public class Box {
    private String val;
    private String item;
    private String mode = "T12";
    public String tag;

    public Box(String val) {
        this.val = val;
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

    public String show() {
        return tag;
    }

    public String mode() {
        String m = mode;
        return m;
    }

    public String twice(String v) {
        return wrap(v);
    }

    String wrap(String w) {
        return w;
    }
}
