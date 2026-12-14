// Process, file, clock and network chores in the manner of Maven's and Gradle's utilities: each reaches outside.
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.net.InetAddress;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.time.Instant;
import java.time.LocalDateTime;
import java.util.List;
import java.util.UUID;

public class SysUtil {
    public static String readConfig(String path) throws IOException {
        return Files.readString(Path.of(path));
    }

    public static void writeLines(String path, List<String> lines) throws IOException {
        Files.write(Paths.get(path), lines);
    }

    public static String homeCache() {
        String xdg = System.getenv("XDG_CACHE_HOME");
        return xdg != null ? xdg : System.getProperty("user.home") + "/.cache";
    }

    public static String gitHead() throws Exception {
        Process p = new ProcessBuilder("git", "rev-parse", "HEAD").start();
        try (BufferedReader r = new BufferedReader(new InputStreamReader(p.getInputStream()))) {
            return r.readLine();
        }
    }

    public static long elapsed(long since) {
        return System.nanoTime() - since;
    }

    public static String stamp() {
        return Instant.now().toString();
    }

    public static String today() {
        return LocalDateTime.now().toLocalDate().toString();
    }

    public static void warn(String msg) {
        System.err.println("warning: " + msg);
    }

    public static void banner(String name) {
        System.out.println("== " + name + " ==");
    }

    public static String resolve(String host) throws Exception {
        return InetAddress.getByName(host).getHostAddress();
    }

    public static String fetch(String url) throws Exception {
        HttpClient client = HttpClient.newHttpClient();
        HttpRequest req = HttpRequest.newBuilder(URI.create(url)).build();
        return client.send(req, HttpResponse.BodyHandlers.ofString()).body();
    }

    public static String token() {
        return UUID.randomUUID().toString();
    }

    public static void quitWith(int code) {
        System.exit(code);
    }

    public static String lower(String s) {
        return s.toLowerCase();
    }
}
