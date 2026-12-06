import 'package:carnine_frontend/features/maps/presentation/format/traffic_format.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/traffic_pills.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/trip_status_bar.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:local_map/local_map.dart';

const _de = AppLocalizations(Locale('de'));

const _incident = TrafficIncident(
  id: '1',
  kind: TrafficIncidentKind.jam,
  road: 'A5',
  title: 'Stau',
);

/// A span from [start] to [end] metres along the route.
RouteTrafficSpan _span(
  double start,
  double end, {
  TrafficSeverity severity = TrafficSeverity.moderate,
  int delay = 480,
}) => RouteTrafficSpan(
  incident: _incident,
  startMeters: start,
  endMeters: end,
  points: const [],
  severity: severity,
  delaySeconds: delay,
);

RouteTraffic _traffic(List<RouteTrafficSpan> spans) =>
    RouteTraffic(spans: spans, notices: const [], report: TrafficReport.empty);

Widget _harness(Widget child, {Locale locale = const Locale('de')}) =>
    MaterialApp(
      locale: locale,
      supportedLocales: AppLocalizations.supportedLocales,
      localizationsDelegates: const [
        AppLocalizations.delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
      ],
      home: Scaffold(body: child),
    );

void main() {
  group('the delay under the arrival (#179)', () {
    test('none without a delay', () {
      expect(trafficDelayNote(_de, 0), isNull);
    });

    test('minutes, and hours past the hour', () {
      expect(trafficDelayNote(_de, 720), '+12 min Stau');
      expect(trafficDelayNote(_de, 3900), '+1 h 5 min Stau');
    });
  });

  group('the next jam', () {
    test('ahead: where, how long, what it costs', () {
      final note = nextTrafficNote(_de, _traffic([_span(14200, 17300)]), 10000);

      expect(note?.text, 'Stau in 4,2 km · 3,1 km lang · +8 min');
      expect(note?.severity, TrafficSeverity.moderate);
    });

    test('without a loss from the source, the loss is left out', () {
      final note = nextTrafficNote(
        _de,
        _traffic([_span(14200, 17300, delay: 0)]),
        10000,
      );

      expect(note?.text, 'Stau in 4,2 km · 3,1 km lang');
    });

    test('a closure says so, without length', () {
      final note = nextTrafficNote(
        _de,
        _traffic([_span(14200, 17300, severity: TrafficSeverity.closed)]),
        10000,
      );

      expect(note?.text, 'Sperrung in 4,2 km');
    });

    test('inside the jam: how much is left of it', () {
      final note = nextTrafficNote(_de, _traffic([_span(9000, 11200)]), 10000);

      expect(note?.text, 'Im Stau, noch 1,2 km');
    });

    test('a jam behind gives way to the next one', () {
      final note = nextTrafficNote(
        _de,
        _traffic([_span(2000, 4000), _span(19000, 20000)]),
        10000,
      );

      expect(note?.text, startsWith('Stau in 9,0 km'));
    });
  });

  group('named only when near enough to drive round it', () {
    test('a jam from 10 km plus its length', () {
      // 3 km long: from 13 km ahead.
      final traffic = _traffic([_span(23000, 26000)]);

      expect(nextTrafficNote(_de, traffic, 9900), isNull);
      expect(
        nextTrafficNote(_de, traffic, 10000)?.text,
        startsWith('Stau in 13 km'),
      );
    });

    test('a long jam earlier, but not before 25 km', () {
      // 12 km long: from 22 km ahead.
      expect(
        nextTrafficNote(_de, _traffic([_span(22000, 34000)]), 0),
        isNotNull,
      );
      expect(nextTrafficNote(_de, _traffic([_span(22100, 34100)]), 0), isNull);
      // 30 km long: still only from 25 km.
      expect(
        nextTrafficNote(_de, _traffic([_span(25000, 55000)]), 0),
        isNotNull,
      );
      expect(nextTrafficNote(_de, _traffic([_span(25100, 55100)]), 0), isNull);
    });

    test('a closure from 25 km', () {
      RouteTraffic closure(double start) => _traffic([
        _span(start, start + 500, severity: TrafficSeverity.closed),
      ]);

      expect(nextTrafficNote(_de, closure(25100), 0), isNull);
      expect(
        nextTrafficNote(_de, closure(25000), 0)?.text,
        'Sperrung in 25 km',
      );
    });

    test('slow traffic only from 3 km', () {
      RouteTraffic slow(double start) => _traffic([
        _span(start, start + 4000, severity: TrafficSeverity.light),
      ]);

      expect(nextTrafficNote(_de, slow(3100), 0), isNull);
      expect(
        nextTrafficNote(_de, slow(3000), 0)?.severity,
        TrafficSeverity.light,
      );
    });

    test('slow traffic not yet named does not hide a jam behind it', () {
      final note = nextTrafficNote(
        _de,
        _traffic([
          _span(5000, 7000, severity: TrafficSeverity.light),
          _span(9000, 12000),
        ]),
        0,
      );

      expect(note?.text, startsWith('Stau in 9,0 km'));
    });

    test('inside a jam it is always named', () {
      final note = nextTrafficNote(
        _de,
        _traffic([_span(0, 40000, severity: TrafficSeverity.light)]),
        1000,
      );

      expect(note?.text, 'Im Stau, noch 39 km');
    });

    test('nothing ahead, or no traffic: nothing', () {
      expect(
        nextTrafficNote(_de, _traffic([_span(2000, 4000)]), 10000),
        isNull,
      );
      expect(nextTrafficNote(_de, null, 0), isNull);
    });

    test('the colours are the ones of the map', () {
      expect(trafficColor(TrafficSeverity.light), AppColors.trafficLight);
      expect(trafficColor(TrafficSeverity.closed), AppColors.trafficClosed);
    });
  });

  group('the pills on the map', () {
    testWidgets('the next jam with a dot in its colour', (tester) async {
      await tester.pumpWidget(
        _harness(
          const TrafficAheadPill(
            note: TrafficNote(
              text: 'Stau in 4,2 km',
              severity: TrafficSeverity.heavy,
            ),
          ),
        ),
      );
      await tester.pump();

      expect(find.text('Stau in 4,2 km'), findsOneWidget);
      final dot = tester.widget<Container>(
        find
            .descendant(
              of: find.byKey(const ValueKey('traffic-ahead')),
              matching: find.byType(Container),
            )
            .first,
      );
      expect((dot.decoration as BoxDecoration?)?.color, AppColors.trafficHeavy);
    });

    testWidgets('without a note nothing', (tester) async {
      await tester.pumpWidget(_harness(const TrafficAheadPill(note: null)));
      await tester.pump();

      expect(find.byKey(const ValueKey('traffic-ahead')), findsNothing);
    });

    testWidgets('REC while recording', (tester) async {
      await tester.pumpWidget(_harness(const RecordingPill()));
      await tester.pump();

      expect(find.text('REC'), findsOneWidget);
      expect(find.bySemanticsLabel('Fahrt wird aufgezeichnet'), findsOneWidget);
    });
  });

  group('the trip bar with a delay', () {
    Future<void> show(WidgetTester tester, int delay) async {
      tester.view.physicalSize = const Size(1024, 600);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);
      await tester.pumpWidget(
        _harness(
          Align(
            alignment: Alignment.bottomCenter,
            child: TripStatusBar(
              remainingMeters: 46000,
              remainingSeconds: 2340,
              share: 0.3,
              onCancel: () {},
              clock: DateTime(2026, 12, 6, 13, 27),
              delaySeconds: delay,
            ),
          ),
        ),
      );
      await tester.pump();
    }

    testWidgets('arrival and duration include it, the note says how much', (
      tester,
    ) async {
      await show(tester, 720);

      // 13:27 + 39 min + 12 min.
      expect(find.text('14:18', findRichText: true), findsOneWidget);
      expect(find.text('51 min', findRichText: true), findsOneWidget);
      expect(find.text('+12 min Stau'), findsOneWidget);
    });

    testWidgets('without a delay it is as before', (tester) async {
      await show(tester, 0);

      expect(find.text('14:06', findRichText: true), findsOneWidget);
      expect(find.textContaining('Stau'), findsNothing);
    });

    testWidgets('as wide as the page allows, the track takes the rest', (
      tester,
    ) async {
      await show(tester, 0);

      // At 1024 the bar has room: nothing is scaled.
      expect(tester.getSize(find.byType(TripStatusBar)).width, 1024);
      expect(tester.getSize(find.text('ABBRECHEN')).height, greaterThan(0));
      final box = tester.renderObject<RenderBox>(find.text('ABBRECHEN'));
      expect(box.localToGlobal(Offset.zero).dx, greaterThan(800));
    });
  });

  group('every language fits at night (#266 pull)', () {
    for (final locale in AppLocalizations.supportedLocales) {
      testWidgets('${locale.languageCode}: arrival tomorrow, long trip', (
        tester,
      ) async {
        tester.view.physicalSize = const Size(1024, 600);
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);
        await tester.pumpWidget(
          _harness(
            locale: locale,
            Center(
              child: SizedBox(
                width: 756,
                child: TripStatusBar(
                  remainingMeters: 498000,
                  remainingSeconds: 17000,
                  share: 0.3,
                  onCancel: () {},
                  clock: DateTime(2026, 12, 6, 22),
                  delaySeconds: 3900,
                ),
              ),
            ),
          ),
        );
        await tester.pump();

        expect(tester.takeException(), isNull);
        expect(tester.getSize(find.byType(TripStatusBar)).width, 756);
      });
    }
  });

  group('every language fits', () {
    for (final locale in AppLocalizations.supportedLocales) {
      testWidgets('${locale.languageCode}: pill and trip bar', (tester) async {
        tester.view.physicalSize = const Size(1024, 600);
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);
        final l10n = AppLocalizations(locale);
        await tester.pumpWidget(
          _harness(
            locale: locale,
            SizedBox(
              width: 756,
              child: Column(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  TrafficAheadPill(
                    note: nextTrafficNote(
                      l10n,
                      _traffic([_span(14200, 17300, delay: 3900)]),
                      10000,
                    ),
                  ),
                  const RecordingPill(),
                  TripStatusBar(
                    remainingMeters: 498000,
                    remainingSeconds: 17000,
                    share: 0.3,
                    onCancel: () {},
                    // By day: the test must not depend on the hour it runs.
                    clock: DateTime(2026, 12, 6, 10),
                    delaySeconds: 3900,
                  ),
                ],
              ),
            ),
          ),
        );
        await tester.pump();

        expect(tester.takeException(), isNull);
      });
    }
  });
}
