// Runs verify/Run.java (every case of src/App.java, then Tool.main) under JDI and prints what the JVM saw, as facts:
//   javac -d /tmp/je src/*.java verify/Run.java && java -cp /tmp/je Trace.java src
//   ran(Case)               the case ran
//   escaped(Case, Class)    an exception left it, of Class (its class and each base, to Throwable)
//   rethrown(Case, How)     what left it left from a handler of the case: the exception the handler took (same), a new
//                           one with it as its cause (wrapped), a new one without it (hidden)
//   handled(File, Line)     the `catch` at Line of File took an exception: a handler of the corpus, not a finally
//   unhandled(Case, thread) an exception ended a thread the case started; unhandled(main, main): it left a main
import com.sun.jdi.*;
import com.sun.jdi.connect.*;
import com.sun.jdi.event.*;
import com.sun.jdi.request.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

public class Trace {
    static final Set<String> SRC = Set.of("App", "Lib", "Tool", "AppError", "ConfigError", "Lib$Strict");
    static final Map<String, List<String>> lines = new HashMap<>();
    static final Set<String> out = new TreeSet<>();

    static boolean isCatch(Location l) throws Exception {
        String line = lines.get(l.sourceName()).get(l.lineNumber() - 1);
        return line.contains("catch (");
    }

    static String caseOf(List<StackFrame> fs) {
        String c = null;
        for (StackFrame f : fs) {
            Method m = f.location().method();
            String t = m.declaringType().name(), n = m.name();
            if (t.equals("App") && n.startsWith("lambda$")) c = n.split("\\$")[1];
            else if (t.equals("App") && m.isPublic() && m.isStatic() && m.argumentTypeNames().isEmpty()) c = n;
            else if (t.equals("Tool") && n.equals("main")) c = "main";
        }
        return c;
    }

    static int caseIdx(List<StackFrame> fs, String c) {
        int at = -1;
        for (int i = 0; i < fs.size(); i++) {
            Method m = fs.get(i).location().method();
            String t = m.declaringType().name(), n = m.name();
            if ((t.equals("App") || t.equals("Tool")) && (n.equals(c) || n.startsWith("lambda$" + c + "$"))) at = i;
        }
        return at;
    }

    static String simple(String n) {
        return n.substring(Math.max(n.lastIndexOf('.'), n.lastIndexOf('$')) + 1);
    }

    public static void main(String[] a) throws Exception {
        try (DirectoryStream<Path> ds = Files.newDirectoryStream(Paths.get(a[0]), "*.java")) {
            for (Path p : ds) lines.put(p.getFileName().toString(), Files.readAllLines(p));
        }
        LaunchingConnector lc = Bootstrap.virtualMachineManager().defaultConnector();
        Map<String, Connector.Argument> args = lc.defaultArguments();
        args.get("main").setValue("Run");
        args.get("options").setValue("-cp " + System.getProperty("java.class.path"));
        VirtualMachine vm = lc.launch(args);
        EventRequestManager rm = vm.eventRequestManager();
        ExceptionRequest er = rm.createExceptionRequest(null, true, true);
        er.setSuspendPolicy(EventRequest.SUSPEND_EVENT_THREAD);
        er.enable();
        Thread reader = new Thread(() -> {
            try (BufferedReader r = new BufferedReader(new InputStreamReader(vm.process().getInputStream()))) {
                for (String l; (l = r.readLine()) != null; )
                    if (l.startsWith("RAN ")) synchronized (out) { out.add("ran(\"" + l.substring(4) + "\")."); }
            } catch (IOException e) {
            }
        });
        reader.start();
        Map<String, Set<Long>> caught = new HashMap<>();
        vm.resume();
        loop:
        while (true) {
            EventSet es = vm.eventQueue().remove();
            for (Event e : es) {
                if (e instanceof VMDisconnectEvent) break loop;
                if (!(e instanceof ExceptionEvent ev)) continue;
                List<StackFrame> fs = ev.thread().frames();
                String c = caseOf(fs);
                if (c == null) continue;
                int ci = caseIdx(fs, c);
                Location cl = ev.catchLocation();
                int at = -1;
                if (cl != null) for (int i = 0; i < fs.size() && at < 0; i++) if (fs.get(i).location().method().equals(cl.method())) at = i;
                ObjectReference x = ev.exception();
                Set<Long> took = caught.computeIfAbsent(c, k -> new HashSet<>());
                if (cl != null && at <= ci) {
                    if (SRC.contains(cl.declaringType().name()) && isCatch(cl)) {
                        took.add(x.uniqueID());
                        synchronized (out) { out.add("handled(\"" + cl.sourceName() + "\", " + cl.lineNumber() + ")."); }
                    }
                    continue;
                }
                synchronized (out) {
                    if (cl == null && !c.equals("main")) { out.add("unhandled(\"" + c + "\", thread)."); continue; }
                    if (c.equals("main")) out.add("unhandled(\"main\", main).");
                    for (ClassType t = (ClassType) x.referenceType(); t != null; t = t.superclass()) {
                        if (t.name().equals("java.lang.Object")) break;
                        out.add("escaped(\"" + c + "\", \"" + simple(t.name()) + "\").");
                    }
                    String how = null;
                    if (took.contains(x.uniqueID())) how = "same";
                    else {
                        Field cause = ((ClassType) vm.classesByName("java.lang.Throwable").get(0)).fieldByName("cause");
                        for (ObjectReference y = x; ; ) {
                            Value v = y.getValue(cause);
                            if (!(v instanceof ObjectReference z) || z.uniqueID() == y.uniqueID()) break;
                            if (took.contains(z.uniqueID())) { how = "wrapped"; break; }
                            y = z;
                        }
                        if (how == null && !took.isEmpty()) how = "hidden";
                    }
                    if (how != null) out.add("rethrown(\"" + c + "\", " + how + ").");
                }
            }
            es.resume();
        }
        reader.join();
        for (String l : out) System.out.println(l);
    }
}
