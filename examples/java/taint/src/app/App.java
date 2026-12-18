package app;

import java.io.BufferedReader;
import java.io.FileInputStream;
import java.io.FileWriter;
import java.io.InputStreamReader;
import java.io.ObjectInputStream;
import java.net.URI;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;

public class App {
    public static void taintedEnvExec() throws Exception {
        Runtime.getRuntime().exec(new String[] {"echo", System.getenv("NAME")}).waitFor();
    }

    public static void taintedStdinShell() throws Exception {
        String s = new BufferedReader(new InputStreamReader(System.in)).readLine();
        new ProcessBuilder("sh", "-c", "echo " + s).start().waitFor();
    }

    public static void taintedFileSql() throws Exception {
        String name = Files.readString(Path.of("in.txt")).trim();
        Connection conn = DriverManager.getConnection("jdbc:trace:db");
        Statement st = conn.createStatement();
        st.executeQuery("SELECT * FROM users WHERE name = '" + name + "'");
    }

    public static void taintedEnvPath() throws Exception {
        String out = System.getenv("OUT");
        FileWriter w = new FileWriter(out);
        w.write("x");
        w.close();
    }

    public static void taintedGetenvDelete() throws Exception {
        Path p = Path.of("tmp", System.getenv("NAME"));
        Files.deleteIfExists(p);
    }

    public static void taintedNetworkExec() throws Exception {
        byte[] body = URI.create("http://127.0.0.1:18431/data").toURL().openStream().readAllBytes();
        String word = new String(body);
        Runtime.getRuntime().exec("echo " + word).waitFor();
    }

    public static void taintedFormatRequest() throws Exception {
        String q = new BufferedReader(new InputStreamReader(System.in)).readLine();
        String url = String.format("http://127.0.0.1:18431/q?x=%s", q);
        URI.create(url).toURL().openStream().close();
    }

    public static void taintedHelper() throws Exception {
        Helpers.run(System.getenv("NAME"));
    }

    public static void taintedWrap() throws Exception {
        String cmd = Helpers.wrap(System.getenv("NAME"));
        Runtime.getRuntime().exec(cmd).waitFor();
    }

    public static void taintedField() throws Exception {
        Holder h = new Holder(new BufferedReader(new InputStreamReader(System.in)).readLine());
        Runtime.getRuntime().exec("echo " + h.cmd()).waitFor();
    }

    public static void taintedLambda() throws Exception {
        Function<String, String> f = s -> "echo " + s;
        Runtime.getRuntime().exec(f.apply(System.getenv("NAME"))).waitFor();
    }

    public static void taintedBuilder() throws Exception {
        StringBuilder sb = new StringBuilder();
        sb.append("echo ");
        sb.append(new BufferedReader(new InputStreamReader(System.in)).readLine());
        Runtime.getRuntime().exec(sb.toString()).waitFor();
    }

    public static void taintedList() throws Exception {
        List<String> cmd = new ArrayList<>();
        cmd.add("echo");
        cmd.add(System.getenv("NAME"));
        new ProcessBuilder(cmd).start().waitFor();
    }

    public static void taintedClassName() throws Exception {
        Class.forName(new BufferedReader(new InputStreamReader(System.in)).readLine());
    }

    public static void taintedDeserialize() throws Exception {
        ObjectInputStream in = new ObjectInputStream(new FileInputStream("obj.bin"));
        in.readObject();
        in.close();
    }

    public static void cleanConst() throws Exception {
        Runtime.getRuntime().exec("echo hi").waitFor();
    }

    public static void cleanParseInt() throws Exception {
        int n = Integer.parseInt(System.getenv("NUM"));
        Runtime.getRuntime().exec("echo " + n).waitFor();
    }

    public static void cleanLength() throws Exception {
        String s = new BufferedReader(new InputStreamReader(System.in)).readLine();
        Runtime.getRuntime().exec("echo " + s.length()).waitFor();
    }

    public static void cleanPrepared() throws Exception {
        String name = Files.readString(Path.of("in.txt")).trim();
        Connection conn = DriverManager.getConnection("jdbc:trace:db");
        PreparedStatement ps = conn.prepareStatement("SELECT * FROM users WHERE name = ?");
        ps.setString(1, name);
        ps.executeQuery();
    }

    public static void cleanEquals() throws Exception {
        String s = new BufferedReader(new InputStreamReader(System.in)).readLine();
        if (s.equals("yes")) {
            Runtime.getRuntime().exec("echo yes").waitFor();
        }
    }

    public static void cleanHelperDrop() throws Exception {
        String cmd = Helpers.drop(System.getenv("NAME"));
        Runtime.getRuntime().exec(cmd).waitFor();
    }

    public static void cleanOtherArg() throws Exception {
        String cmd = Helpers.pick(System.getenv("NAME"), "echo safe");
        Runtime.getRuntime().exec(cmd).waitFor();
    }

    public static void cleanFieldOther() throws Exception {
        Pair p = new Pair(new BufferedReader(new InputStreamReader(System.in)).readLine(), "safe");
        Runtime.getRuntime().exec("echo " + p.second()).waitFor();
    }

    public static void cleanStdout() throws Exception {
        System.out.println(System.getenv("NAME"));
    }
}
