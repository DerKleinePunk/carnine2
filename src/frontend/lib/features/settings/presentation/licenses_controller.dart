import 'dart:async';

import 'package:carnine_frontend/features/settings/data/license_source.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/foundation.dart';
import 'package:logging/logging.dart';

/// One entry of the page "Lizenzen" (#123): a heading and its text.
class LicensePageEntry {
  LicensePageEntry({required this.text, this.titleKey, this.title = ''});

  /// Our own heading in every language, for the texts known today.
  final AppTextKey? titleKey;

  /// The backend's German heading, for a text that came later.
  final String title;
  final String text;

  /// Split once: the longest texts run to tens of thousands of lines.
  late final List<String> lines = text.split('\n');

  final Map<int, List<String>> _wrapped = {};

  /// [lines] broken at word boundaries to at most [columns] characters, so
  /// that every line on screen has the same height. Kept per width.
  List<String> wrapped(int columns) =>
      _wrapped[columns] ??= [for (final l in lines) ...wrapLine(l, columns)];

  String heading(AppLocalizations l10n) {
    final key = titleKey;
    return key == null ? title : l10n.text(key);
  }
}

/// The backend's headings we know, in our own words in every language.
const Map<String, AppTextKey> knownLicenseTitles = {
  'Quellcode-Angebot (GPL/LGPL)': AppTextKey.licenseSourceOffer,
  'CarNine Backend': AppTextKey.licenseBackend,
  'Rust-Bibliotheken im Backend': AppTextKey.licenseRustCrates,
  'CarNine Oberfläche': AppTextKey.licenseInterface,
  'ivi-homescreen (Flutter-Embedder)': AppTextKey.licenseIviHomescreen,
  'MapLibre (Karte)': AppTextKey.licenseMapLibre,
  'Valhalla (Routing)': AppTextKey.licenseValhalla,
  'Stimme (Ansagen)': AppTextKey.licenseVoice,
};

/// The licences of the system from the backend, then the interface's own
/// Flutter and Dart licences, which are always there. Which text is open.
class LicensesController extends ChangeNotifier {
  LicensesController({
    required this._flutterLicenses,
    this._source,
    Logger? logger,
  }) : _logger = logger ?? Logger('LicensesController');

  final Future<String> Function() _flutterLicenses;
  final LicenseSource? _source;
  final Logger _logger;

  List<LicensePageEntry> _system = const [];
  LicensePageEntry? _flutter;
  bool _isLoading = false;
  bool _systemFailed = false;
  LicensePageEntry? _selected;
  bool _disposed = false;

  bool get isLoading => _isLoading;

  /// The backend did not answer; its texts are missing until a retry.
  bool get systemFailed => _systemFailed;

  /// The system's texts first, then Flutter's.
  List<LicensePageEntry> get entries => [..._system, ?_flutter];

  /// The text shown, `null` while the list is.
  LicensePageEntry? get selected => _selected;

  Future<void> load() async {
    _isLoading = true;
    _notify();
    await Future.wait([_loadSystem(), _loadFlutter()]);
    _isLoading = false;
    _notify();
  }

  /// Asks the backend again after it failed.
  Future<void> retry() async {
    _isLoading = true;
    _notify();
    await _loadSystem();
    _isLoading = false;
    _notify();
  }

  void open(LicensePageEntry entry) {
    _selected = entry;
    _notify();
  }

  /// Back from a text to the list.
  void closeEntry() {
    if (_selected == null) {
      return;
    }
    _selected = null;
    _notify();
  }

  Future<void> _loadSystem() async {
    final source = _source;
    if (source == null) {
      return;
    }
    try {
      final texts = await source.loadLicenses();
      _system = [for (final t in texts) _entryOf(t)];
      _systemFailed = false;
    } on Object catch (error) {
      _logger.warning('Licences of the system not loaded: $error');
      _systemFailed = true;
    }
  }

  Future<void> _loadFlutter() async {
    try {
      _flutter = LicensePageEntry(
        titleKey: AppTextKey.licenseFlutter,
        text: await _flutterLicenses(),
      );
    } on Object catch (error) {
      _logger.warning('Flutter licences not loaded: $error');
    }
  }

  static LicensePageEntry _entryOf(LicenseText text) => LicensePageEntry(
    titleKey: knownLicenseTitles[text.title],
    title: text.title,
    text: text.text,
  );

  void _notify() {
    if (!_disposed) {
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}

/// One line broken at spaces to at most [columns] characters; a word longer
/// than that is cut. The indentation of the line stays on every piece.
List<String> wrapLine(String line, int columns) {
  if (line.length <= columns || columns < 8) {
    return [line];
  }
  final indent = line.substring(0, line.length - line.trimLeft().length);
  final keepIndent = columns - indent.length >= 8;
  final lead = keepIndent ? indent : '';
  final room = columns - lead.length;
  final out = <String>[];
  var current = '';
  for (var word in line.trim().split(' ')) {
    while (word.length > room) {
      if (current.isNotEmpty) {
        out.add(current);
        current = '';
      }
      out.add(word.substring(0, room));
      word = word.substring(room);
    }
    if (current.isEmpty) {
      current = word;
    } else if (current.length + 1 + word.length <= room) {
      current = '$current $word';
    } else {
      out.add(current);
      current = word;
    }
  }
  out.add(current);
  return [for (final piece in out) '$lead$piece'];
}
