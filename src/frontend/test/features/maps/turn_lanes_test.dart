import 'package:carnine_frontend/features/maps/presentation/widgets/turn_by_turn_card.dart';
import 'package:carnine_frontend/l10n/app_language_option.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:local_map/local_map.dart';

/// Festhalle/A 648: left goes, the middle is right, right is wrong.
final _festhalle = [
  RoutingLane.fromMasks(directions: 16, valid: 16),
  RoutingLane.fromMasks(directions: 48, active: 16),
  RoutingLane.fromMasks(directions: 32),
];

RoutingManeuver _maneuver(List<RoutingLane> lanes) => RoutingManeuver(
  instruction: 'Leicht links in Richtung Festhalle.',
  lengthKm: 1,
  timeSeconds: 40,
  type: 16,
  streetNames: const ['A 648'],
  lanes: lanes,
);

Widget _harness(
  RoutingManeuver maneuver,
  double meters, {
  Locale locale = const Locale('de'),
  double laneMeters = defaultLaneGuidanceMeters,
  bool showLanes = true,
}) {
  return _app(
    locale: locale,
    child: TurnByTurnCard(
      maneuver: maneuver,
      meters: meters,
      laneMeters: laneMeters,
      showLanes: showLanes,
    ),
  );
}

Widget _app({required Widget child, Locale locale = const Locale('de')}) {
  return MaterialApp(
    locale: locale,
    supportedLocales: AppLocalizations.supportedLocales,
    localizationsDelegates: const [
      AppLocalizations.delegate,
      GlobalMaterialLocalizations.delegate,
      GlobalWidgetsLocalizations.delegate,
      GlobalCupertinoLocalizations.delegate,
    ],
    home: Scaffold(
      body: Align(alignment: Alignment.topLeft, child: child),
    ),
  );
}

final _lanes = find.byKey(const ValueKey('turn-lanes'));

double _cardWidth(WidgetTester tester) =>
    tester.getSize(find.byType(TurnByTurnCard)).width;

void main() {
  group('which lanes show (#159)', () {
    test('within 2 km the lanes of the maneuver', () {
      expect(lanesToShow(_maneuver(_festhalle), 2000), _festhalle);
    });

    test('further away none yet', () {
      expect(lanesToShow(_maneuver(_festhalle), 2001), isNull);
    });

    test('a shorter distance from the options (#305)', () {
      expect(lanesToShow(_maneuver(_festhalle), 500, within: 500), _festhalle);
      expect(lanesToShow(_maneuver(_festhalle), 501, within: 500), isNull);
    });

    test('without lanes none', () {
      expect(lanesToShow(_maneuver(const []), 500), isNull);
    });

    test('lanes without a right one: none, grey arrows do not help', () {
      final grey = [
        RoutingLane.fromMasks(directions: 2),
        RoutingLane.fromMasks(directions: 32),
      ];
      expect(lanesToShow(_maneuver(grey), 500), isNull);
    });
  });

  group('the lanes in the maneuver card (#159)', () {
    testWidgets('1.2 km before the exit they are under the street', (
      tester,
    ) async {
      await tester.pumpWidget(_harness(_maneuver(_festhalle), 1200));
      await tester.pumpAndSettle();

      expect(_lanes, findsOneWidget);
      expect(find.byKey(const ValueKey('lane-1')), findsOneWidget);
      expect(
        tester.getTopLeft(_lanes).dy,
        greaterThan(tester.getBottomLeft(find.text('A 648')).dy),
      );
      expect(_cardWidth(tester), 220, reason: 'three lanes fit');
    });

    testWidgets('3 km before the exit the card is as before', (tester) async {
      await tester.pumpWidget(_harness(_maneuver(_festhalle), 3000));
      await tester.pumpAndSettle();

      expect(_lanes, findsNothing);
      expect(_cardWidth(tester), 220);
    });

    testWidgets('read out as how many lanes are right', (tester) async {
      final semantics = tester.ensureSemantics();
      await tester.pumpWidget(_harness(_maneuver(_festhalle), 800));
      await tester.pumpAndSettle();

      expect(find.bySemanticsLabel('Richtige Spuren: 1 von 3'), findsOneWidget);
      semantics.dispose();
    });

    testWidgets('eight lanes are scaled down, the card stays as wide', (
      tester,
    ) async {
      final lanes = [
        for (var i = 0; i < 8; i++)
          RoutingLane.fromMasks(directions: 2, active: i == 0 ? 2 : 0),
      ];
      await tester.pumpWidget(_harness(_maneuver(lanes), 800));
      await tester.pumpAndSettle();

      expect(tester.takeException(), isNull, reason: 'no overflow');
      expect(_cardWidth(tester), 220, reason: 'clear of the search field');
      expect(
        tester.getSize(_lanes).width,
        lessThanOrEqualTo(220 - 36),
        reason: 'inside the card',
      );
    });

    for (final option in AppLanguageOptions.all) {
      testWidgets('the read-out text in ${option.locale}', (tester) async {
        await tester.pumpWidget(
          _harness(_maneuver(_festhalle), 800, locale: option.locale),
        );
        await tester.pumpAndSettle();
        final l10n = AppLocalizations.of(
          tester.element(find.byType(TurnByTurnCard)),
        );
        final text = l10n.lanesSemantic(count: 1, total: 3);

        expect(text, contains('1'));
        expect(text, contains('3'));
        expect(text, isNot(contains('{')));
      });
    }
  });

  group('the options for the lanes (#305)', () {
    testWidgets('from 500 m on: 800 m before the card has none yet', (
      tester,
    ) async {
      await tester.pumpWidget(
        _harness(_maneuver(_festhalle), 800, laneMeters: 500),
      );
      await tester.pumpAndSettle();
      expect(_lanes, findsNothing);

      await tester.pumpWidget(
        _harness(_maneuver(_festhalle), 400, laneMeters: 500),
      );
      await tester.pumpAndSettle();
      expect(_lanes, findsOneWidget);
    });

    testWidgets('large over the map: the card stays without lanes', (
      tester,
    ) async {
      await tester.pumpWidget(
        _harness(_maneuver(_festhalle), 400, showLanes: false),
      );
      await tester.pumpAndSettle();

      expect(_lanes, findsNothing);
      expect(find.text('A 648'), findsOneWidget);
    });
  });

  group('the large lanes over the map (#305)', () {
    final large = find.byKey(const ValueKey('large-lanes'));

    testWidgets('64 px a lane, read out as in the card', (tester) async {
      final semantics = tester.ensureSemantics();
      await tester.pumpWidget(
        _app(
          child: Center(child: LargeLaneGuidance(lanes: _festhalle)),
        ),
      );
      await tester.pumpAndSettle();

      expect(large, findsOneWidget);
      expect(
        tester.getSize(find.byKey(const ValueKey('lane-1'))).width,
        LargeLaneGuidance.laneWidth,
      );
      expect(find.bySemanticsLabel('Richtige Spuren: 1 von 3'), findsOneWidget);
      semantics.dispose();
    });

    testWidgets('eight lanes stay as wide as the search field', (tester) async {
      final lanes = [
        for (var i = 0; i < 8; i++)
          RoutingLane.fromMasks(directions: 2, active: i == 0 ? 2 : 0),
      ];
      await tester.pumpWidget(
        _app(
          child: Center(child: LargeLaneGuidance(lanes: lanes)),
        ),
      );
      await tester.pumpAndSettle();

      expect(tester.takeException(), isNull, reason: 'no overflow');
      expect(
        tester.getSize(find.byType(LargeLaneGuidance)).width,
        lessThanOrEqualTo(LargeLaneGuidance.maxWidth),
      );
    });
  });
}
