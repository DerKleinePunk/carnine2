/// One licence text of what the device ships (#123), as the backend reads
/// it from `/usr/share/doc`.
class LicenseText {
  const LicenseText({
    required this.package,
    required this.title,
    required this.text,
  });

  /// The Debian package it belongs to, e.g. "carnine-backend".
  final String package;

  /// The backend's heading, in German.
  final String title;
  final String text;
}

/// Where the licence texts of the system come from: `GetLicenses` in the
/// backend. The interface's own Dart and engine licences are not in it.
abstract interface class LicenseSource {
  /// In the order to show them; empty where none are installed (WSL).
  Future<List<LicenseText>> loadLicenses();
}
