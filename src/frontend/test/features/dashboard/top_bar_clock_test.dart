import 'package:carnine_frontend/features/dashboard/presentation/dashboard_controller.dart';
import 'package:carnine_frontend/features/dashboard/presentation/models/dashboard_nav_item.dart';
import 'package:carnine_frontend/features/dashboard/presentation/widgets/carnine_top_bar.dart';
import 'package:fake_async/fake_async.dart';
import 'package:clock/clock.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

import 'dashboard_page_restore_test.dart' show FakeUiStateStore;

void main() {
  late DateTime now;

  Widget clockApp(Locale locale) {
    return MaterialApp(
      locale: locale,
      supportedLocales: const [Locale('de'), Locale('en')],
      localizationsDelegates: const [
        GlobalMaterialLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
      ],
      home: const Scaffold(body: TopBarClock()),
    );
  }

  testWidgets('shows the time in 24-hour format for German', (tester) async {
    now = DateTime(2026, 9, 24, 14, 5, 30);
    await withClock(Clock(() => now), () async {
      await tester.pumpWidget(clockApp(const Locale('de')));
    });

    expect(find.text('14:05'), findsOneWidget);
  });

  testWidgets('shows AM/PM for English', (tester) async {
    now = DateTime(2026, 9, 24, 14, 5, 30);
    await withClock(Clock(() => now), () async {
      await tester.pumpWidget(clockApp(const Locale('en')));
    });

    expect(find.text('2:05 PM'), findsOneWidget);
  });

  testWidgets('changes exactly at the next minute boundary', (tester) async {
    now = DateTime(2026, 9, 24, 14, 5, 30);
    await withClock(Clock(() => now), () async {
      await tester.pumpWidget(clockApp(const Locale('de')));

      now = now.add(const Duration(seconds: 29));
      await tester.pump(const Duration(seconds: 29));
      expect(find.text('14:05'), findsOneWidget);

      now = now.add(const Duration(seconds: 1));
      await tester.pump(const Duration(seconds: 1));
      expect(find.text('14:06'), findsOneWidget);

      now = now.add(const Duration(minutes: 1));
      await tester.pump(const Duration(minutes: 1));
      expect(find.text('14:07'), findsOneWidget);
    });
  });

  group('not twice on the start page (#266)', () {
    Widget topBar({required bool showClock}) => MaterialApp(
      locale: const Locale('de'),
      supportedLocales: const [Locale('de')],
      localizationsDelegates: const [
        GlobalMaterialLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
      ],
      home: Scaffold(
        body: SizedBox(width: 800, child: CarnineTopBar(showClock: showClock)),
      ),
    );

    testWidgets('without the clock the icons move to the right edge', (
      tester,
    ) async {
      await tester.pumpWidget(topBar(showClock: true));
      final withClock = tester.getTopRight(find.byIcon(Icons.light_mode)).dx;
      expect(find.byType(TopBarClock), findsOneWidget);

      await tester.pumpWidget(topBar(showClock: false));

      expect(find.byType(TopBarClock), findsNothing);
      final without = tester.getTopRight(find.byIcon(Icons.light_mode)).dx;
      expect(without, greaterThan(withClock));
      // The bar's padding is all that is left on the right.
      expect(without, 800 - 24);
    });

    test('the dashboard hides it on the start page only', () {
      fakeAsync((async) {
        final dashboard = DashboardController(uiStateStore: FakeUiStateStore());

        for (final destination in DashboardDestination.values) {
          dashboard.showWithoutSaving(destination);
          expect(
            dashboard.showsTopBarClock,
            destination != DashboardDestination.home,
            reason: destination.name,
          );
        }
        dashboard.dispose();
        async.flushMicrotasks();
      });
    });
  });
}
