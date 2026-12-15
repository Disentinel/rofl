import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

class AppError extends RuntimeException {
    AppError(String m) {
        super(m);
    }
}

class ConfigError extends AppError {
    ConfigError(String m) {
        super(m);
    }
}

public class Lib {
    public static void check(int n) {
        if (n < 0) throw new IllegalArgumentException("negative: " + n);
    }

    public static String load(String path) throws IOException {
        return Files.readString(Path.of(path));
    }

    public static int port(String s) {
        try {
            return Integer.parseInt(s);
        } catch (NumberFormatException e) {
            return 80;
        }
    }

    public interface Parser {
        int parse(String s);
    }

    public static class Strict implements Parser {
        public int parse(String s) {
            return Integer.parseInt(s);
        }
    }
}
