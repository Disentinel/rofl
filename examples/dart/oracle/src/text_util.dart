import 'dart:convert';
import 'dart:math' as math;
import 'dart:typed_data';

// Text, numbers, collections, encodings, dates and durations given: memory only.
String slugify(String s) => s.toLowerCase().replaceAll(RegExp(r'[^a-z0-9]+'), '-');
Map<String, int> wordCounts(String text) {
  final counts = <String, int>{};
  for (final w in text.split(' ')) {
    counts[w] = (counts[w] ?? 0) + 1;
  }
  return counts;
}
double average(List<num> xs) => xs.fold<num>(0, (a, b) => a + b) / xs.length;
int parsePort(String s) => int.tryParse(s) ?? 80;
String padLeft(String s, int n) => s.padLeft(n, '0');
List<String> sortedKeys(Map<String, int> m) => m.keys.toList()..sort();
String joinUpper(List<String> xs) => xs.map((x) => x.toUpperCase()).join(',');
String hex(int n) => n.toRadixString(16);
int fib(int n) => n < 2 ? n : fib(n - 1) + fib(n - 2);
num clampIt(num x, num lo, num hi) => x.clamp(lo, hi);
List<String> lines(String s) => const LineSplitter().convert(s);
List<String> emails(String s) => RegExp(r'[\w.]+@[\w.]+').allMatches(s).map((m) => m.group(0)!).toList();
String trimmed(String s) => s.trim();
String encode(String s) => base64Encode(utf8.encode(s));
String decodeB64(String s) => utf8.decode(base64Decode(s));
String toJson(Map<String, Object?> m) => jsonEncode(m);
Object? fromJson(String s) => jsonDecode(s);
String host(String u) => Uri.parse(u).host;
String? query(String u) => Uri.parse(u).queryParameters['q'];
String epoch(int ms) => DateTime.fromMillisecondsSinceEpoch(ms, isUtc: true).toIso8601String();
int timeout() => const Duration(seconds: 3).inMilliseconds;
String money(double v) => v.toStringAsFixed(2);
Uint8List bytes(String s) => Uint8List.fromList(utf8.encode(s));
double root(double x) => math.sqrt(x);
int seeded() => math.Random(42).nextInt(10);
List<int> uniq(List<int> xs) => xs.toSet().toList();
