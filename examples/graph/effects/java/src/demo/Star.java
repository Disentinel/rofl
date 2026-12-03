package demo;

import static java.nio.file.Files.delete;

import java.io.BufferedReader;
import java.net.*;
import java.nio.file.*;
import java.time.Instant;
import java.util.Random;
import java.util.UUID;

public class Star {
    static void tidy(Path p) throws Exception {
        delete(p);
        Files.createDirectories(p);
    }

    static void qualified(Path p) throws Exception {
        java.nio.file.Files.readString(p);
    }

    static String reader(BufferedReader r) throws Exception {
        return r.readLine();
    }

    static void server() throws Exception {
        new ServerSocket(80);
        InetAddress.getByName("h");
    }

    static void rnd() {
        new Random().nextInt();
        UUID.randomUUID();
        Instant.now();
        Math.random();
    }
}
