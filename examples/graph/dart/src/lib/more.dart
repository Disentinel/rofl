import 'dart:io';
import 'barrel.dart';
import 'pmain.dart' as pmain_alias;
import 'base.dart';

class Client {
  Client();
  Client.named(int x);
  factory Client.make() => Client.named(1);
  void get(int x) {}
  void close() {}
}

class Other {
  void get(int x) {}
  void close() {}
}

extension type Handle._(int p) {
  static bool isA(Object? o) => true;
  Handle.fromPointer(int p) : this._(p);
}

extension Shout on String {
  int shout(int a) => a;
}

void use(Other o, Sink s, dynamic d, Object w) {
  final c = Client.named(1);
  c.get(1);
  Client c2 = Client();
  c2.close();
  late Other k;
  k.get(2);
  Handle.fromPointer(1);
  isA(1);
  s.close();
  d.close();
  HttpServer.bind('x', 1);
  if (w is Client) w.get(1);
  Deep().go();
  Base().log(2);
  "x".shout(1);
}

abstract class Conn {
  Future finish();
}

abstract class Pipe {
  Future finish();
}

void shut(Conn c) {
  c.finish();
}

class Wide {
  int x = 0;
  int base() => 1;
  Wide.named() : x = 1 {
    base();
  }
  int use() {
    return [1].map((e) => base()).length;
  }
}

mixin Mx on Wide {
  void q() {
    base();
  }
}

extension type Rep(Conn rep) {
  void f() {
    rep.finish();
  }
}

void qual(Conn Function() mk, pmain_alias.Conn k) {
  k.finish();
}
