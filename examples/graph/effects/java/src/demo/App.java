package demo;

import java.io.FileInputStream;
import java.io.IOException;
import java.net.Socket;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;

public class App {
    static byte[] load(Path p) throws IOException {
        return Files.readAllBytes(p);
    }

    static String home() {
        return System.getenv("HOME");
    }

    static void open(java.io.File f) throws IOException {
        new FileInputStream(f).close();
    }

    static void now() throws InterruptedException {
        System.currentTimeMillis();
        Thread.sleep(10);
    }

    static void say() {
        System.out.println("x");
    }

    static void dial() throws IOException {
        new Socket("h", 80);
    }

    static void stop() {
        System.exit(1);
    }

    static void run() throws IOException {
        Runtime.getRuntime().exec("ls");
        new ProcessBuilder("ls").start();
    }

    static void main2() throws Exception {
        load(Paths.get("a"));
        home();
    }

    static void complain(String m) {
        System.err.println(m);
        new Thread(() -> {}).start();
    }
}
