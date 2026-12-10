import 'package:carnine_frontend/app/app_theme.dart';
import 'package:carnine_frontend/features/settings/data/license_source.dart';
import 'package:carnine_frontend/features/settings/presentation/models/settings_option_item.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_content.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_controller.dart';
import 'package:carnine_frontend/l10n/app_language_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

class _Source implements LicenseSource {
  _Source(this.texts);

  final List<LicenseText> texts;
  Object? error;

  @override
  Future<List<LicenseText>> loadLicenses() async {
    final failure = error;
    if (failure != null) {
      throw failure;
    }
    return texts;
  }
}

final _rust = LicenseText(
  package: 'carnine-backend',
  title: 'Rust-Bibliotheken im Backend',
  // As long as the real one: tens of thousands of lines.
  text: [for (var i = 0; i < 40000; i++) 'crate line $i'].join('\n'),
);
const _maplibre = LicenseText(
  package: 'carnine-frontend',
  title: 'MapLibre (Karte)',
  text: 'MapLibre Native',
);

/// A heading the backend brings later, not known to the interface yet.
const _newOne = LicenseText(
  package: 'carnine-backend',
  title: 'Etwas Neues (Test)',
  text: 'Neu',
);

Future<void> _open(
  WidgetTester tester,
  LicenseSource? source, {
  Locale locale = const Locale('de'),
}) async {
  tester.view.physicalSize = const Size(1024, 600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.resetPhysicalSize);
  addTearDown(tester.view.resetDevicePixelRatio);
  final settings = SettingsController(
    initialSection: SettingsSection.diagnostics,
  );
  addTearDown(settings.dispose);
  final language = AppLanguageController();
  addTearDown(language.dispose);

  await tester.pumpWidget(
    MaterialApp(
      theme: CarnineTheme.dark,
      locale: locale,
      supportedLocales: AppLocalizations.supportedLocales,
      localizationsDelegates: const [
        AppLocalizations.delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
      ],
      home: Scaffold(
        body: SettingsContent(
          languageController: language,
          controller: settings,
          licenseSource: source,
          flutterLicenses: () async => 'flutter_test\n\nBSD-3-Clause',
          onRestart: () {},
          onExit: () {},
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.byIcon(Icons.gavel));
  await tester.pumpAndSettle();
}

Future<void> _back(WidgetTester tester, String label) async {
  await tester.tap(find.byTooltip(label));
  await tester.pumpAndSettle();
}

void main() {
  group('the page "Lizenzen" (#123)', () {
    testWidgets('lists the system, then Flutter', (tester) async {
      await _open(tester, _Source([_rust, _maplibre]));

      final rows = [
        'Rust-Bibliotheken im Backend',
        'MapLibre (Karte)',
        'Flutter und Dart-Pakete',
      ];
      for (final row in rows) {
        expect(find.text(row), findsOneWidget, reason: row);
      }
      double top(String text) => tester.getTopLeft(find.text(text)).dy;
      expect(top(rows[1]), greaterThan(top(rows[0])));
      expect(top(rows[2]), greaterThan(top(rows[1])));
      expect(find.byTooltip('Zurück zu System'), findsOneWidget);
    });

    testWidgets('a tap opens the text; back to the list, then to System', (
      tester,
    ) async {
      await _open(tester, _Source([_rust]));

      await tester.tap(find.text('Rust-Bibliotheken im Backend'));
      await tester.pumpAndSettle();
      expect(find.text('crate line 0'), findsOneWidget);
      expect(
        find.text('crate line 39999'),
        findsNothing,
        reason: 'only what is on screen is built',
      );
      expect(tester.takeException(), isNull);

      await _back(tester, 'Zurück zu Lizenzen');
      expect(find.text('crate line 0'), findsNothing);
      expect(find.text('Flutter und Dart-Pakete'), findsOneWidget);

      await _back(tester, 'Zurück zu System');
      expect(find.text('Lizenzen'), findsOneWidget, reason: 'the tile');
      expect(find.text('Neustart'), findsOneWidget);
    });

    testWidgets('the long text jumps to its end at once', (tester) async {
      await _open(tester, _Source([_rust]));
      await tester.tap(find.text('Rust-Bibliotheken im Backend'));
      await tester.pumpAndSettle();

      final list = find.byKey(const ValueKey('license-text'));
      final scrollable = tester.state<ScrollableState>(
        find.descendant(of: list, matching: find.byType(Scrollable)),
      );
      // Every line the same height: straight to the end, as when the
      // scrollbar is dragged, without laying out the lines on the way.
      scrollable.position.jumpTo(scrollable.position.maxScrollExtent);
      await tester.pumpAndSettle();

      expect(find.text('crate line 39999'), findsOneWidget);
    });

    testWidgets('the known headings in English, a new one as sent', (
      tester,
    ) async {
      await _open(
        tester,
        _Source([_rust, _maplibre, _newOne]),
        locale: const Locale('en'),
      );

      expect(find.text('Rust libraries in the backend'), findsOneWidget);
      expect(find.text('Flutter and Dart packages'), findsOneWidget);
      expect(find.text('MapLibre (map)'), findsOneWidget, reason: '#318');
      expect(find.text('MapLibre (Karte)'), findsNothing);
      expect(find.text('Etwas Neues (Test)'), findsOneWidget);
    });

    testWidgets('without the backend: a notice, Flutter, and a retry', (
      tester,
    ) async {
      final source = _Source([_maplibre])..error = StateError('away');
      await _open(tester, source);

      expect(
        find.text('Die Lizenzen des Systems sind gerade nicht verfügbar.'),
        findsOneWidget,
      );
      expect(find.text('Flutter und Dart-Pakete'), findsOneWidget);
      expect(find.text('MapLibre (Karte)'), findsNothing);

      source.error = null;
      await tester.tap(find.text('Erneut versuchen'));
      await tester.pumpAndSettle();

      expect(find.byKey(const ValueKey('licenses-unavailable')), findsNothing);
      expect(find.text('MapLibre (Karte)'), findsOneWidget);
    });
  });

  group('every language fits "Lizenzen" at 1024x600 (#123)', () {
    for (final locale in AppLocalizations.supportedLocales) {
      testWidgets(locale.languageCode, (tester) async {
        final source = _Source([_rust])..error = StateError('away');
        await _open(tester, source, locale: locale);
        expect(tester.takeException(), isNull, reason: 'list with notice');

        source.error = null;
        await tester.tap(find.byType(TextButton));
        await tester.pumpAndSettle();
        await tester.tap(find.byIcon(Icons.description).first);
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull, reason: 'a text');
      });
    }
  });
}
