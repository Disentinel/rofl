// Run src/App.java as the JVM runs it, for X of 0, 1, 2, 6, and check expected.rofl against what ran:
// javac -d /tmp/jc src/*.java && java -cp /tmp/jc Trace.java src expected.rofl
// A method is entered (JDI MethodEntry) and returned (MethodExit: a normal return, never a throw); a probe is seen.
import com.sun.jdi.*;
import com.sun.jdi.connect.*;
import com.sun.jdi.event.*;
import com.sun.jdi.request.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.regex.*;

public class Trace {
    static String name(Method m) {
        String t = m.declaringType().name().replace('$', '.');
        String n = m.name();
        if (n.equals("<init>")) n = t.substring(t.lastIndexOf('.') + 1);
        if (n.startsWith("lambda$")) n = n.split("\\$")[1];
        return t + "." + n;
    }

    public static void main(String[] a) throws Exception {
        String cp = System.getProperty("java.class.path");
        List<Set<String>> seenRuns = new ArrayList<>(), enteredRuns = new ArrayList<>();
        Set<String> returned = new HashSet<>();
        for (String x : List.of("0", "1", "2", "6")) {
            LaunchingConnector lc = Bootstrap.virtualMachineManager().defaultConnector();
            Map<String, Connector.Argument> args = lc.defaultArguments();
            args.get("main").setValue("App " + x);
            args.get("options").setValue("-cp " + cp);
            VirtualMachine vm = lc.launch(args);
            Set<String> entered = new HashSet<>(), seen = new HashSet<>();
            EventRequestManager rm = vm.eventRequestManager();
            for (String f : List.of("App", "App$*", "Lib", "Probe")) {
                MethodEntryRequest en = rm.createMethodEntryRequest();
                en.addClassFilter(f);
                en.enable();
                MethodExitRequest ex = rm.createMethodExitRequest();
                ex.addClassFilter(f);
                ex.enable();
            }
            Thread out = new Thread(() -> {
                try (BufferedReader r = new BufferedReader(new InputStreamReader(vm.process().getInputStream()))) {
                    for (String l; (l = r.readLine()) != null; )
                        if (l.startsWith("SEEN ")) synchronized (seen) { seen.add(l.substring(5)); }
                } catch (IOException e) {
                }
            });
            out.start();
            vm.resume();
            loop:
            while (true) {
                EventSet es = vm.eventQueue().remove();
                for (Event e : es) {
                    if (e instanceof MethodEntryEvent me) entered.add(name(me.method()));
                    else if (e instanceof MethodExitEvent mx && !mx.method().name().startsWith("lambda$")) returned.add(name(mx.method()));
                    else if (e instanceof VMDisconnectEvent) break loop;
                }
                es.resume();
            }
            out.join();
            seenRuns.add(seen);
            enteredRuns.add(entered);
        }
        // each probe and the method around it, read from the source: the nearest declaration above it at a lower indent
        Map<String, String> around = new HashMap<>();
        Pattern decl = Pattern.compile("^(\\s*)(?:(?:public|private|protected|static|final)\\s+)*(?:class\\s+(\\w+)|[\\w<>\\[\\]]+\\s+(\\w+)\\s*\\(|(\\w+)\\s*\\()");
        Pattern probe = Pattern.compile("Probe\\.seen\\(\"(\\w+)\"\\)");
        try (DirectoryStream<Path> ds = Files.newDirectoryStream(Paths.get(a[0]), "*.java")) {
            for (Path p : ds) {
                Deque<String[]> stack = new ArrayDeque<>();
                String file = p.getFileName().toString().replace(".java", "");
                for (String l : Files.readAllLines(p)) {
                    Matcher d = decl.matcher(l);
                    int ind = l.length() - l.stripLeading().length();
                    if (d.find() && l.stripTrailing().endsWith("{") && !l.contains(" new ") && !l.strip().startsWith("if")
                            && !l.strip().startsWith("for") && !l.strip().startsWith("while") && !l.strip().startsWith("switch")
                            && !l.strip().startsWith("synchronized") && !l.strip().startsWith("try") && !l.strip().startsWith("catch")
                            && !l.strip().startsWith("do")) {
                        while (!stack.isEmpty() && Integer.parseInt(stack.peek()[0]) >= ind) stack.pop();
                        String n = d.group(2) != null ? d.group(2) : d.group(3) != null ? d.group(3) : d.group(4);
                        stack.push(new String[]{"" + ind, n, d.group(2) != null ? "class" : "method"});
                    }
                    Matcher m = probe.matcher(l);
                    while (m.find()) {
                        List<String> parts = new ArrayList<>();
                        Iterator<String[]> it = stack.descendingIterator();
                        while (it.hasNext()) parts.add(it.next()[1]);
                        around.put(m.group(1), String.join(".", parts));
                    }
                }
            }
        }
        String text = Files.readString(Paths.get(a[1]));
        Matcher m = Pattern.compile("\\b(always|maybe|never|never_returns|reached|unreached)\\(\"([^\"]+)\"\\)").matcher(text);
        List<String> bad = new ArrayList<>();
        Set<String> said = new HashSet<>();
        while (m.find()) {
            String kind = m.group(1), arg = m.group(2);
            if (List.of("always", "maybe", "never").contains(kind)) {
                said.add(arg);
                String fn = around.get(arg);
                if (fn == null) { bad.add(arg + ": no such probe"); continue; }
                List<Boolean> ran = new ArrayList<>();
                boolean any = false;
                for (int i = 0; i < seenRuns.size(); i++) {
                    if (enteredRuns.get(i).contains(fn)) ran.add(seenRuns.get(i).contains(arg));
                    any |= seenRuns.get(i).contains(arg);
                }
                boolean ok = switch (kind) {
                    case "always" -> !ran.isEmpty() && !ran.contains(false);
                    case "never" -> !any;
                    default -> ran.contains(false) && ran.contains(true);
                };
                if (!ok) bad.add(kind + "(" + arg + "): ran " + ran + " in " + fn);
            } else if (kind.equals("never_returns")) {
                if (returned.contains(arg) || enteredRuns.stream().noneMatch(e -> e.contains(arg))) bad.add("never_returns(" + arg + "): returned, or never entered");
            } else if (kind.equals("reached")) {
                if (!enteredRuns.stream().allMatch(e -> e.contains(arg))) bad.add("reached(" + arg + ") not entered on every run");
            } else if (enteredRuns.stream().anyMatch(e -> e.contains(arg))) bad.add("unreached(" + arg + ") entered");
        }
        for (String t : new TreeSet<>(around.keySet())) if (!said.contains(t)) bad.add(t + ": a probe expected.rofl does not judge");
        System.out.println(said.size() + " probes, " + seenRuns.size() + " runs");
        bad.forEach(b -> System.out.println("WRONG " + b));
        System.exit(bad.isEmpty() ? 0 : 1);
    }
}
