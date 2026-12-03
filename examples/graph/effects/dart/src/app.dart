import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:http/http.dart' as http;

class Api {
  final http.Client client;
  Api(this.client);

  Future<http.Response> fetch(Uri u) => client.get(u);
  Future<http.Response> post(Uri u) => http.post(u, body: 'x');
  Future<http.Response> put(http.Client c, Uri u) => c.put(u);
  Future<Socket> dial(String host) => Socket.connect(host, 80);
  Future<HttpServer> serve() => HttpServer.bind('0.0.0.0', 80);
  Future<List<InternetAddress>> resolve(String h) => InternetAddress.lookup(h);
  void raw(Uri u) { HttpClient().getUrl(u); }
}

String slurp(String p) => File(p).readAsStringSync();
Future<void> spill(String p) => File(p).writeAsString('x');
void drop(File f) { f.deleteSync(); }
bool has(String p) => File(p).existsSync();
Stream<FileSystemEntity> list(Directory d) => d.list();
void makeDir(String p) { Directory(p).createSync(recursive: true); }

String? home() => Platform.environment['HOME'];
void quit() { exit(1); }
Future<ProcessResult> run(String cmd) => Process.run(cmd, []);
void nap() { sleep(const Duration(seconds: 1)); }
Future<void> later() => Future.delayed(const Duration(seconds: 1));
void tick(void Function(Timer) f) { Timer.periodic(const Duration(seconds: 1), f); }
DateTime stamp() => DateTime.now();
Stopwatch watch() { final s = Stopwatch(); s.start(); return s; }
int roll() => Random().nextInt(6);
int secure() => Random.secure().nextInt(6);
void say(String s) { print(s); }
void out(String s) { stdout.writeln(s); }
String? ask() => stdin.readLineSync();
int pure(int a) => a + 1;

void retryAll(Api api, Uri u) { api.fetch(u); nap(); }
String own() => slurp('x');

class Wrapped {
  HttpClient? _inner;
  Wrapped([HttpClient? inner]) : _inner = inner ?? HttpClient();
  Future<void> send(Uri u) async {
    final req = await _inner!.openUrl('GET', u);
    await req.close();
  }
}
