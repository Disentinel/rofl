// Runs one case of src/ with every outside input marked, and prints `hit KIND MARK` for each sink that saw a marker and
// that only this process can see: an SQL string (a JDBC driver of its own), a request (an HTTP server of its own), a
// class name (the ClassNotFoundException), a deserialized object (Marker's readObject). A command and a path are seen
// by trace.py from the system calls. Driven by trace.py, which says how to build it.
import com.sun.net.httpserver.HttpServer;
import java.io.*;
import java.lang.reflect.*;
import java.net.InetSocketAddress;
import java.nio.file.*;
import java.sql.*;
import java.util.Properties;
import java.util.logging.Logger;

public class Run {
    static final String[] MARKS = {"zqenvq", "zqstdinq", "zqargvq", "zqfileq", "zqnetq"};

    static void hit(String kind, Object said) {
        if (said == null) return;
        for (String m : MARKS) if (said.toString().contains(m)) System.out.println("hit " + kind + " " + m);
    }

    public static class Marker implements Serializable {
        final String mark;
        Marker(String mark) { this.mark = mark; }
        private void readObject(ObjectInputStream in) throws IOException, ClassNotFoundException {
            in.defaultReadObject();
            hit("deserialize", mark);
        }
    }

    static class TraceDriver implements Driver {
        public Connection connect(String url, Properties p) {
            if (!url.startsWith("jdbc:trace:")) return null;
            return (Connection) proxy(Connection.class);
        }
        public boolean acceptsURL(String url) { return url.startsWith("jdbc:trace:"); }
        public DriverPropertyInfo[] getPropertyInfo(String u, Properties p) { return new DriverPropertyInfo[0]; }
        public int getMajorVersion() { return 1; }
        public int getMinorVersion() { return 0; }
        public boolean jdbcCompliant() { return false; }
        public Logger getParentLogger() { return null; }
    }

    static Object proxy(Class<?> type) {
        return Proxy.newProxyInstance(Run.class.getClassLoader(), new Class<?>[] {type}, (self, m, args) -> {
            String n = m.getName();
            if (args != null && args.length > 0 && (n.startsWith("execute") || n.startsWith("prepare") || n.equals("addBatch")))
                hit("sql", args[0]);
            Class<?> r = m.getReturnType();
            if (r.isInterface()) return proxy(r);
            if (r == boolean.class) return false;
            if (r == int.class) return 0;
            if (r == long.class) return 0L;
            return null;
        });
    }

    public static void main(String[] a) throws Exception {
        Files.writeString(Path.of("in.txt"), "zqfileq\n");
        try (ObjectOutputStream o = new ObjectOutputStream(new FileOutputStream("obj.bin"))) {
            o.writeObject(new Marker("zqfileq"));
        }
        DriverManager.registerDriver(new TraceDriver());
        HttpServer server = HttpServer.create(new InetSocketAddress("127.0.0.1", 18431), 0);
        server.createContext("/", x -> {
            hit("request", x.getRequestURI());
            byte[] body = "zqnetq".getBytes();
            x.sendResponseHeaders(200, body.length);
            x.getResponseBody().write(body);
            x.close();
        });
        server.start();
        try {
            Class<?> c = Class.forName("app." + a[0]);
            if (a[1].equals("main")) c.getMethod("main", String[].class).invoke(null, (Object) new String[] {"zqargvq"});
            else c.getMethod(a[1]).invoke(null);
        } catch (InvocationTargetException e) {
            Throwable t = e.getCause();
            if (t instanceof ClassNotFoundException) hit("code", t.getMessage());
            else System.out.println("threw " + t);
        } finally {
            server.stop(0);
        }
    }
}
