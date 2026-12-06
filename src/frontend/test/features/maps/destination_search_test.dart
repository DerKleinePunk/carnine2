import 'package:carnine_frontend/core/keyboard/on_screen_keyboard_controller.dart';
import 'package:carnine_frontend/core/keyboard/on_screen_keyboard_scope.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/destination_search.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:local_map/local_map.dart';

Widget _harness(
  List<GeocoderResult> results, {
  LatLng? near,
  String? shown,
  ValueChanged<String>? onChanged,
  bool locked = false,
  Locale locale = const Locale('de'),
  OnScreenKeyboardController? keyboard,
}) {
  final board = keyboard ?? OnScreenKeyboardController();
  if (keyboard == null) {
    addTearDown(board.dispose);
  }
  return MaterialApp(
    locale: locale,
    supportedLocales: AppLocalizations.supportedLocales,
    localizationsDelegates: const [
      AppLocalizations.delegate,
      GlobalMaterialLocalizations.delegate,
      GlobalWidgetsLocalizations.delegate,
      GlobalCupertinoLocalizations.delegate,
    ],
    home: OnScreenKeyboardScope(
      controller: board,
      child: Scaffold(
        body: DestinationSearch(
          results: results,
          searching: false,
          near: near,
          shownDestination: shown,
          locked: locked,
          onChanged: onChanged ?? (_) {},
          onSelected: (_) {},
        ),
      ),
    ),
  );
}

void main() {
  testWidgets('a hit shows type, area and distance', (tester) async {
    await tester.pumpWidget(
      _harness([
        GeocoderResult(
          name: 'Hauptstraße',
          location: const LatLng(50.751, 9.270),
          zoom: 14,
          type: 'transportation_name',
          area: 'Alsfeld',
        ),
        GeocoderResult(
          name: 'Hessen',
          location: const LatLng(50.61, 9.03),
          zoom: 4,
          type: 'place',
          detail: 'state',
        ),
      ], near: const LatLng(50.740, 9.270)),
    );
    // The localizations load asynchronously.
    await tester.pump();
    expect(find.text('Straße · Alsfeld · 1,2 km'), findsOneWidget);
    expect(find.text('Gebiet · 22 km'), findsOneWidget);
  });

  testWidgets('without a fix the distance is left out', (tester) async {
    await tester.pumpWidget(
      _harness([
        GeocoderResult(
          name: 'Alsfeld',
          location: const LatLng(50.752, 9.268),
          zoom: 8,
          type: 'place',
          detail: 'town',
        ),
      ]),
    );
    await tester.pump();
    expect(find.text('Ort'), findsOneWidget);
  });

  group('the destination of the replay route (#127)', () {
    String fieldText(WidgetTester tester) =>
        tester.widget<TextField>(find.byType(TextField)).controller!.text;

    testWidgets('the name stands in the field and starts no search', (
      tester,
    ) async {
      final searches = <String>[];
      await tester.pumpWidget(
        _harness(const [], shown: 'Kunsthalle Montez', onChanged: searches.add),
      );
      await tester.pump();

      expect(find.text('Kunsthalle Montez'), findsOneWidget);
      expect(searches, isEmpty);
    });

    testWidgets('a tap into the field with the name starts no search (#211)', (
      tester,
    ) async {
      final searches = <String>[];
      await tester.pumpWidget(
        _harness(const [], shown: 'Kunsthalle Montez', onChanged: searches.add),
      );
      await tester.pump();

      await tester.tap(find.byType(TextField));
      await tester.pumpAndSettle();

      expect(searches, isEmpty);
    });

    testWidgets('the name that arrives later is written without a search', (
      tester,
    ) async {
      final searches = <String>[];
      await tester.pumpWidget(_harness(const [], onChanged: searches.add));
      await tester.pump();
      expect(fieldText(tester), isEmpty);

      await tester.pumpWidget(
        _harness(const [], shown: 'Kunsthalle Montez', onChanged: searches.add),
      );
      await tester.pump();

      expect(fieldText(tester), 'Kunsthalle Montez');
      expect(searches, isEmpty);
    });

    testWidgets('after Abbrechen the field is empty again, without a search', (
      tester,
    ) async {
      final searches = <String>[];
      await tester.pumpWidget(
        _harness(const [], shown: 'Kunsthalle Montez', onChanged: searches.add),
      );
      await tester.pump();

      await tester.pumpWidget(_harness(const [], onChanged: searches.add));
      await tester.pump();

      expect(fieldText(tester), isEmpty);
      expect(searches, isEmpty);
    });

    testWidgets('a destination chosen meanwhile is not wiped', (tester) async {
      await tester.pumpWidget(_harness(const [], shown: 'Kunsthalle Montez'));
      await tester.pump();
      tester.widget<TextField>(find.byType(TextField)).controller!.text =
          'Alsfeld';

      await tester.pumpWidget(_harness(const []));
      await tester.pump();

      expect(fieldText(tester), 'Alsfeld');
    });

    testWidgets('the X clears the name and asks for no results, a typed '
        'text searches as always', (tester) async {
      final searches = <String>[];
      await tester.pumpWidget(
        _harness(const [], shown: 'Kunsthalle Montez', onChanged: searches.add),
      );
      await tester.pump();

      await tester.tap(find.byIcon(Icons.close));
      await tester.pump();
      expect(fieldText(tester), isEmpty);
      expect(searches.last, '');

      tester.widget<TextField>(find.byType(TextField)).controller!.text =
          'Haupt';
      await tester.pump();
      expect(searches.last, 'Haupt');
    });

    testWidgets('the same name again does not write the field twice', (
      tester,
    ) async {
      await tester.pumpWidget(_harness(const [], shown: 'Kunsthalle Montez'));
      await tester.pump();
      tester.widget<TextField>(find.byType(TextField)).controller!.text =
          'Kunsthalle Montez, Honsellstraße';

      await tester.pumpWidget(_harness(const [], shown: 'Kunsthalle Montez'));
      await tester.pump();

      // Nothing changed on the page, so the user's edit stays.
      expect(fieldText(tester), 'Kunsthalle Montez, Honsellstraße');
    });
  });

  group('locked in trade fair mode (#174)', () {
    const note = 'Im Messe-Modus sind keine eigenen Ziele möglich.';

    testWidgets('the tour destination stands grey, with a lock, no field', (
      tester,
    ) async {
      await tester.pumpWidget(
        _harness(const [], shown: 'Montez', locked: true),
      );
      await tester.pump();

      expect(find.text('Montez'), findsOneWidget);
      expect(find.byIcon(Icons.lock_outline), findsOneWidget);
      expect(find.byType(TextField), findsNothing);
      expect(find.byIcon(Icons.close), findsNothing, reason: 'no X');
    });

    testWidgets('a tap opens no keyboard and says why, for a while', (
      tester,
    ) async {
      final keyboard = OnScreenKeyboardController();
      addTearDown(keyboard.dispose);
      final searches = <String>[];
      await tester.pumpWidget(
        _harness(
          const [],
          shown: 'Montez',
          locked: true,
          keyboard: keyboard,
          onChanged: searches.add,
        ),
      );
      await tester.pump();

      await tester.tap(find.byKey(const ValueKey('destination-locked')));
      await tester.pump();

      expect(keyboard.isOpen, isFalse);
      expect(searches, isEmpty);
      expect(find.text(note), findsOneWidget);

      await tester.pump(DestinationSearch.lockedNoteDuration);
      expect(find.text(note), findsNothing);
    });

    testWidgets('after Abbrechen it shows the placeholder, still locked', (
      tester,
    ) async {
      await tester.pumpWidget(_harness(const [], locked: true));
      await tester.pump();

      expect(find.text('Ziel eingeben'), findsOneWidget);
      expect(find.byType(TextField), findsNothing);
    });

    testWidgets('unlocked again it is the field, with the text kept', (
      tester,
    ) async {
      await tester.pumpWidget(
        _harness(const [], shown: 'Montez', locked: true),
      );
      await tester.pump();

      await tester.pumpWidget(_harness(const [], shown: 'Montez'));
      await tester.pump();

      expect(find.byType(TextField), findsOneWidget);
      expect(fieldTextOf(tester), 'Montez');
      expect(find.byIcon(Icons.lock_outline), findsNothing);
    });

    for (final locale in AppLocalizations.supportedLocales) {
      testWidgets('${locale.languageCode}: the note fits', (tester) async {
        tester.view.physicalSize = const Size(1024, 600);
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);
        await tester.pumpWidget(
          _harness(const [], shown: 'Montez', locked: true, locale: locale),
        );
        await tester.pump();

        await tester.tap(find.byKey(const ValueKey('destination-locked')));
        await tester.pump();

        expect(tester.takeException(), isNull);
        await tester.pump(DestinationSearch.lockedNoteDuration);
      });
    }
  });
}

String fieldTextOf(WidgetTester tester) =>
    tester.widget<TextField>(find.byType(TextField)).controller?.text ?? '';
