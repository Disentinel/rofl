import java.io.IOException;
import java.io.UncheckedIOException;
import java.util.List;
import java.util.function.IntSupplier;

public class App {
    static int x;

    public static void main(String[] args) {
        Probe.seen("A1");
        x = Integer.parseInt(args[0]);
        branches(x);
        try {
            callsFail(x);
        } catch (IllegalStateException e) {
            Probe.seen("M1");
        }
        tries(x);
        resources(x);
        switches(x);
        loops(x);
        lambdas(x);
        labeled(x);
        new Box(x).run();
        Lib.publicApi(x);
        Bag.Builder b = new Bag.Builder();
        b.add(x);
        Probe.seen("A29");
        try {
            new Bag().add(x);
        } catch (UnsupportedOperationException e) {
            Probe.seen("A32");
        }
        try {
            uncaught();
        } catch (UncheckedIOException e) {
            Probe.seen("A2");
        }
        try {
            alwaysThrows(x);
        } catch (RuntimeException e) {
            Probe.seen("A3");
        }
        synchronized (App.class) {
            Probe.seen("A4");
        }
        exits(x);
        Probe.seen("N1");
    }

    // if/else, &&, ?:, loops, a do-while's body runs once, if (false)
    static void branches(int x) {
        Probe.seen("A5");
        if (x > 1) {
            Probe.seen("M2");
        } else {
            Probe.seen("M3");
        }
        boolean b = x > 0 && Probe.seen("M4");
        boolean c = x > 2 ? Probe.seen("M5") : Probe.seen("M6");
        for (int i = 0; i < x; i++) {
            Probe.seen("M7");
        }
        for (int v : new int[x]) {
            Probe.seen("M8");
        }
        while (x > 5) {
            Probe.seen("M9");
            break;
        }
        do {
            Probe.seen("A6");
        } while (false);
        if (false) {
            Probe.seen("N2");
        }
        Probe.seen("A7");
    }

    // a call of a method that always throws, under a guard: the rest of the arm never runs, the step after the if may not
    static void callsFail(int x) {
        Probe.seen("A8");
        if (x == 6) {
            Lib.fail("six");
            Probe.seen("N3");
        }
        Probe.seen("M10");
    }

    // try: a handler may not run, finally always; a throw caught for sure; a handler the body cannot reach
    static int tries(int x) {
        try {
            Probe.seen("A9");
            if (x == 1) {
                throw new IllegalArgumentException("one");
            }
            Probe.seen("M11");
        } catch (IllegalArgumentException | IllegalStateException e) {
            Probe.seen("M12");
        } finally {
            Probe.seen("A10");
        }
        try {
            throw new NumberFormatException("nan");
        } catch (IllegalArgumentException e) {
            Probe.seen("A11");
        }
        Probe.seen("A12");
        try {
            int quiet = 1;
        } catch (RuntimeException e) {
            Probe.seen("N4");
        }
        try {
            Lib.fail("caught");
            Probe.seen("N5");
        } catch (IllegalStateException e) {
            Probe.seen("A13");
        }
        Probe.seen("A14");
        try {
            Lib.failIo("io");
        } catch (Exception e) {
            Probe.seen("A15");
        }
        return x;
    }

    // try-with-resources: the body runs and the resource closes
    static void resources(int x) {
        try (Res r = new Res(x)) {
            Probe.seen("A16");
            r.use();
        } catch (IOException e) {
            Probe.seen("M13");
        }
        Probe.seen("A17");
    }

    // switch: fall-through, a case that returns, arrows, a switch expression
    static int switches(int x) {
        switch (x) {
            case 0:
                Probe.seen("M14");
            case 1:
                Probe.seen("M15");
                break;
            case 6: {
                Probe.seen("M16");
                break;
            }
            default:
                Probe.seen("M17");
        }
        switch (x) {
            case 1 -> Probe.seen("M18");
            default -> Probe.seen("M19");
        }
        int r = switch (x) {
            case 2 -> 20;
            default -> {
                Probe.seen("M20");
                yield 1;
            }
        };
        Probe.seen("A18");
        if (x == 2) {
            return r;
        }
        Probe.seen("M21");
        return 0;
    }

    // while (true) and for (;;) with a break of their own: what follows runs
    static void loops(int x) {
        int n = 0;
        while (true) {
            Probe.seen("A19");
            if (n++ >= x) {
                break;
            }
        }
        for (;;) {
            if (x >= 0) {
                break;
            }
        }
        Probe.seen("A20");
    }

    // a lambda's body runs when it is called
    static void lambdas(int x) {
        IntSupplier s = () -> {
            Probe.seen("M22");
            return x;
        };
        if (x > 1) {
            s.getAsInt();
        }
        List.of(1, 2).forEach(v -> Probe.seen("M23"));
        Probe.seen("A21");
    }

    // a labelled break leaves the outer while (true): what follows runs
    static void labeled(int x) {
        outer:
        while (true) {
            for (int i = 0; ; i++) {
                if (i >= x) {
                    break outer;
                }
            }
        }
        Probe.seen("A22");
    }

    static void uncaught() {
        try {
            Lib.ioFail();
        } catch (IllegalArgumentException e) {
            Probe.seen("N6");
        }
        Probe.seen("N7");
    }

    // every way out throws: an if whose arms throw, a switch whose cases fall into a throwing default
    static void alwaysThrows(int x) {
        switch (x) {
            case 1:
                Probe.seen("M24");
            case 2:
                Lib.fail("two");
            default:
                throw new IllegalArgumentException("other");
        }
    }

    static void exits(int x) {
        Probe.seen("A23");
        Lib.stop(0);
        Probe.seen("N9");
    }

    private static void neverCalled() {
        Probe.seen("N10");
    }

    static class Box {
        private final int v;

        Box(int v) {
            Probe.seen("A24");
            this.v = v;
        }

        void run() {
            Probe.seen("A25");
            helper();
        }

        private void helper() {
            Probe.seen("A26");
        }

        private void unused() {
            Probe.seen("N11");
        }
    }

    // a final method that always throws, and a builder's method of the same name that returns
    static class Bag {
        public final void add(int v) {
            throw new UnsupportedOperationException();
        }

        static class Builder {
            void add(int v) {
                Probe.seen("A28");
            }
        }
    }

    static class Res implements AutoCloseable {
        private final int v;

        Res(int v) {
            this.v = v;
        }

        void use() throws IOException {
            if (v == 6) {
                throw new IOException("six");
            }
        }

        @Override
        public void close() {
            Probe.seen("A27");
        }
    }
}
