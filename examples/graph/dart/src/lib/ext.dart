import 'package:jni/jni.dart' as jni;

int lookup<T>() => 0;

void ext() {
  jni.lookup<int>();
  lookup<int>();
}
