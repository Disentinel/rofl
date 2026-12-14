// Text, numbers, dates and containers in the manner of commons-lang's and Spring's utilities: memory only.
import java.math.BigDecimal;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Base64;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Collectors;

public class TextUtil {
    private static final Pattern WORD = Pattern.compile("[a-z0-9]+");

    public static String slugify(String title) {
        String lower = title.toLowerCase(Locale.ROOT).trim();
        return String.join("-", lower.split("[^a-z0-9]+"));
    }

    public static Map<String, Integer> wordCounts(String text) {
        Map<String, Integer> counts = new HashMap<>();
        Matcher m = WORD.matcher(text);
        while (m.find()) {
            counts.merge(m.group(), 1, Integer::sum);
        }
        return counts;
    }

    public static String digest(String text) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-256");
        byte[] hash = md.digest(text.getBytes(StandardCharsets.UTF_8));
        return Base64.getEncoder().encodeToString(hash);
    }

    public static BigDecimal average(List<BigDecimal> xs) {
        BigDecimal sum = BigDecimal.ZERO;
        for (BigDecimal x : xs) {
            sum = sum.add(x);
        }
        return sum.divide(BigDecimal.valueOf(xs.size()), 2, RoundingMode.HALF_UP);
    }

    public static String isoDay(String text) {
        LocalDate day = LocalDate.parse(text, DateTimeFormatter.ofPattern("dd.MM.yyyy"));
        return day.plusDays(1).toString();
    }

    public static List<String> sortedKeys(Map<String, Integer> m) {
        List<String> keys = new ArrayList<>(m.keySet());
        Collections.sort(keys);
        return keys;
    }

    public static String joinUpper(List<String> xs) {
        return xs.stream().map(s -> s.toUpperCase(Locale.ROOT)).collect(Collectors.joining(","));
    }

    public static int parsePort(String s) {
        return Optional.ofNullable(s).map(Integer::parseInt).orElse(8080);
    }

    public static String padLeft(String s, int width) {
        StringBuilder sb = new StringBuilder();
        for (int i = s.length(); i < width; i++) {
            sb.append(' ');
        }
        return sb.append(s).toString();
    }
}
