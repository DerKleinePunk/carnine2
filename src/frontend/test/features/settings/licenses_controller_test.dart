import 'package:carnine_frontend/features/settings/data/license_source.dart';
import 'package:carnine_frontend/features/settings/presentation/licenses_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

class _Source implements LicenseSource {
  _Source(this.texts);

  List<LicenseText> texts;
  Object? error;
  int calls = 0;

  @override
  Future<List<LicenseText>> loadLicenses() async {
    calls++;
    final failure = error;
    if (failure != null) {
      throw failure;
    }
    return texts;
  }
}

const _offer = LicenseText(
  package: 'carnine',
  title: 'Quellcode-Angebot (GPL/LGPL)',
  text: 'Angebot',
);
const _maplibre = LicenseText(
  package: 'carnine-frontend',
  title: 'MapLibre (Karte)',
  text: 'MapLibre\nZeile 2',
);

/// A heading the backend brings later, not known to the interface yet.
const _newOne = LicenseText(
  package: 'carnine-backend',
  title: 'Etwas Neues (Test)',
  text: 'Neu',
);

Future<String> _flutter() async => 'flutter\nlicences';

void main() {
  group('the licences (#123)', () {
    test('the system first, then Flutter, in the backend order', () async {
      final controller = LicensesController(
        source: _Source([_offer, _maplibre]),
        flutterLicenses: _flutter,
      );
      addTearDown(controller.dispose);

      await controller.load();

      final entries = controller.entries;
      expect(
        [for (final e in entries) e.text],
        ['Angebot', 'MapLibre\nZeile 2', 'flutter\nlicences'],
      );
      expect(entries.last.titleKey, AppTextKey.licenseFlutter);
      expect(controller.systemFailed, isFalse);
      expect(controller.isLoading, isFalse);
    });

    test('a known heading gets our own, a new one stays the backend one', () {
      expect(
        knownLicenseTitles['Rust-Bibliotheken im Backend'],
        AppTextKey.licenseRustCrates,
      );
      expect(
        knownLicenseTitles['MapLibre (Karte)'],
        AppTextKey.licenseMapLibre,
        reason: '#318',
      );
    });

    test('headings: known ones by key, new ones as sent', () async {
      final controller = LicensesController(
        source: _Source([_offer, _maplibre, _newOne]),
        flutterLicenses: _flutter,
      );
      addTearDown(controller.dispose);
      await controller.load();

      expect(controller.entries[0].titleKey, AppTextKey.licenseSourceOffer);
      expect(controller.entries[1].titleKey, AppTextKey.licenseMapLibre);
      expect(controller.entries[2].titleKey, isNull);
      expect(controller.entries[2].title, 'Etwas Neues (Test)');
    });

    test('without the backend: Flutter only, marked, and a retry', () async {
      final source = _Source([_offer])..error = StateError('away');
      final controller = LicensesController(
        source: source,
        flutterLicenses: _flutter,
      );
      addTearDown(controller.dispose);

      await controller.load();
      expect(controller.systemFailed, isTrue);
      expect(controller.entries, hasLength(1));

      source.error = null;
      await controller.retry();
      expect(controller.systemFailed, isFalse);
      expect(controller.entries, hasLength(2));
      expect(source.calls, 2);
    });

    test('without a source (tests): Flutter only, nothing failed', () async {
      final controller = LicensesController(flutterLicenses: _flutter);
      addTearDown(controller.dispose);

      await controller.load();

      expect(controller.entries, hasLength(1));
      expect(controller.systemFailed, isFalse);
    });

    test('an empty list (WSL) is no failure', () async {
      final controller = LicensesController(
        source: _Source([]),
        flutterLicenses: _flutter,
      );
      addTearDown(controller.dispose);

      await controller.load();

      expect(controller.entries, hasLength(1));
      expect(controller.systemFailed, isFalse);
    });

    test('opening a text and back to the list', () async {
      final controller = LicensesController(
        source: _Source([_maplibre]),
        flutterLicenses: _flutter,
      );
      addTearDown(controller.dispose);
      await controller.load();

      controller.open(controller.entries.first);
      expect(controller.selected?.lines, ['MapLibre', 'Zeile 2']);
      controller.closeEntry();
      expect(controller.selected, isNull);
    });
  });

  group('lines broken to the width (#123)', () {
    test('a short line stays as it is', () {
      expect(wrapLine('MIT License', 20), ['MIT License']);
    });

    test('a long one breaks at spaces', () {
      expect(wrapLine('aaa bbb ccc ddd eee', 11), ['aaa bbb ccc', 'ddd eee']);
    });

    test('its indentation stays on every piece', () {
      expect(wrapLine('    aaa bbb ccc ddd', 12), [
        '    aaa bbb',
        '    ccc ddd',
      ]);
    });

    test('a word longer than the line is cut', () {
      expect(wrapLine('https://example.org/abcdefghij', 10), [
        'https://ex',
        'ample.org/',
        'abcdefghij',
      ]);
    });

    test('no piece is longer than the line', () {
      const text =
          'THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY '
          'KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE '
          'WARRANTIES OF MERCHANTABILITY';
      for (final piece in wrapLine(text, 40)) {
        expect(piece.length, lessThanOrEqualTo(40), reason: piece);
      }
      expect(wrapLine(text, 40).join(' '), text);
    });

    test('kept per width', () {
      final entry = LicensePageEntry(text: 'aaaaa bbbbb\nccc');
      expect(entry.wrapped(8), ['aaaaa', 'bbbbb', 'ccc']);
      expect(identical(entry.wrapped(8), entry.wrapped(8)), isTrue);
    });
  });
}
