package app;

public class Helpers {
    public static void run(String x) throws Exception {
        Runtime.getRuntime().exec("echo " + x).waitFor();
    }

    public static String wrap(String x) {
        return "echo " + x;
    }

    public static String drop(String x) {
        return "echo dropped";
    }

    public static String pick(String a, String b) {
        return b;
    }
}
