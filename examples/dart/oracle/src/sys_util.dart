import 'dart:io';
import 'dart:isolate';
import 'dart:math' as math;

// Each reaches the disk, the environment, the host, the clock, the generator, the console, a process or the network.
String readConfig(String p) => File(p).readAsStringSync();
Future<List<String>> readLines(String p) => File(p).readAsLines();
void saveText(String p, String s) => File(p).writeAsStringSync(s);
void appendLog(String p, String s) => File(p).writeAsStringSync(s, mode: FileMode.append);
bool exists(String p) => File(p).existsSync();
int size(String p) => File(p).lengthSync();
void remove(String p) => File(p).deleteSync();
void makeDir(String p) => Directory(p).createSync();
List<FileSystemEntity> listDir(String p) => Directory(p).listSync();
String tmpDir() => Directory.systemTemp.path;
String cwd() => Directory.current.path;
String? home() => Platform.environment['HOME'];
String hostName() => Platform.localHostname;
int cores() => Platform.numberOfProcessors;
String osVersion() => Platform.operatingSystemVersion;
String osName() => Platform.operatingSystem;
DateTime now() => DateTime.now();
int elapsed() {
  final w = Stopwatch()..start();
  return w.elapsedMicroseconds;
}
void nap() => sleep(const Duration(milliseconds: 100));
int roll() => math.Random().nextInt(6);
int secureByte() => math.Random.secure().nextInt(256);
void say(String s) => print(s);
void warn(String s) => stderr.writeln(s);
String? ask() => stdin.readLineSync();
ProcessResult run(String cmd) => Process.runSync(cmd, []);
ProcessResult shell(String cmd) => Process.runSync(cmd, [], runInShell: true);
void quit() => exit(2);
Future<HttpClientRequest> fetch(String u) => HttpClient().getUrl(Uri.parse(u));
Future<Socket> connect() => Socket.connect(InternetAddress.loopbackIPv4, 80);
Future<ServerSocket> listen() => ServerSocket.bind(InternetAddress.anyIPv4, 8080);
Future<List<InternetAddress>> lookup(String h) => InternetAddress.lookup(h);
Future<Isolate> spawnWorker() => Isolate.spawn(work, 1);
void work(int n) {}
bool killIt(int pid) => Process.killPid(pid);
RandomAccessFile openRead(String p) => File(p).openSync();
RandomAccessFile openWrite(String p) => File(p).openSync(mode: FileMode.writeOnly);
