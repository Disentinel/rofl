import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Arrays;
import java.util.Comparator;

// Runs every case of App (a public static method with no parameter), then Tool.main with no argument, each alone;
// prints RAN <case> before each. What left each case and where it was caught Trace.java sees from outside (JDI).
public class Run {
    public static void main(String[] a) throws Exception {
        Thread.setDefaultUncaughtExceptionHandler((t, e) -> { });
        Method[] ms = App.class.getDeclaredMethods();
        Arrays.sort(ms, Comparator.comparing(Method::getName));
        for (Method m : ms) {
            if (!Modifier.isPublic(m.getModifiers()) || !Modifier.isStatic(m.getModifiers()) || m.getParameterCount() != 0) continue;
            System.out.println("RAN " + m.getName());
            try {
                m.invoke(null);
            } catch (InvocationTargetException e) {
            }
        }
        System.out.println("RAN main");
        try {
            Tool.class.getMethod("main", String[].class).invoke(null, (Object) new String[0]);
        } catch (InvocationTargetException e) {
        }
    }
}
