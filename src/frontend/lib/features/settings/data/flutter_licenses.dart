import 'package:flutter/foundation.dart';

/// The interface's own Dart and engine licences (NOTICES.Z) as one text,
/// by package in alphabetical order (#123).
Future<String> flutterLicenseText() async {
  final byPackage = <String, List<String>>{};
  await for (final entry in LicenseRegistry.licenses) {
    final text = _paragraphs(entry);
    for (final package in entry.packages) {
      (byPackage[package] ??= []).add(text);
    }
  }
  final packages = byPackage.keys.toList()
    ..sort((a, b) => a.toLowerCase().compareTo(b.toLowerCase()));
  final buffer = StringBuffer();
  for (final package in packages) {
    buffer
      ..writeln(package)
      ..writeln()
      ..writeln(byPackage[package]?.join('\n\n'))
      ..writeln()
      ..writeln('─' * 24)
      ..writeln();
  }
  return buffer.toString();
}

String _paragraphs(LicenseEntry entry) => [
  for (final p in entry.paragraphs)
    '${'  ' * (p.indent > 0 ? p.indent : 0)}${p.text}',
].join('\n\n');
