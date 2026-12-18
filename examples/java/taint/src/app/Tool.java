package app;

public class Tool {
    public static void main(String[] args) throws Exception {
        Runtime.getRuntime().exec("echo " + args[0]).waitFor();
    }
}
