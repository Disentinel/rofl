import java.util.ArrayList;
import java.util.List;

public class Probe {
    public static final List<String> SEEN = new ArrayList<>();

    public static boolean seen(String tag) {
        SEEN.add(tag);
        System.out.println("SEEN " + tag);
        return true;
    }
}
