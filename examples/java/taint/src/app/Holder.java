package app;

public class Holder {
    private final String cmd;

    public Holder(String cmd) {
        this.cmd = cmd;
    }

    public String cmd() {
        return cmd;
    }
}
