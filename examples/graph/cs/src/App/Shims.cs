namespace System {
  static class Shims {
    extension(ArgumentNullException) {
      public static void ThrowIfNull(object? argument) {}
    }
  }
}
