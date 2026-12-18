import 'package:carnine_frontend/features/media/presentation/widgets/collections/scan_status_bar.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

Widget _harness(ScanStatusBar bar) {
  return MaterialApp(
    locale: const Locale('de'),
    supportedLocales: AppLocalizations.supportedLocales,
    localizationsDelegates: const [
      AppLocalizations.delegate,
      GlobalMaterialLocalizations.delegate,
      GlobalWidgetsLocalizations.delegate,
      GlobalCupertinoLocalizations.delegate,
    ],
    home: Scaffold(body: bar),
  );
}

void main() {
  testWidgets('shows nothing when no scan runs and none failed', (
    tester,
  ) async {
    await tester.pumpWidget(
      _harness(
        const ScanStatusBar(
          isScanning: false,
          processed: 0,
          imported: 0,
          failedPath: null,
        ),
      ),
    );
    await tester.pump();
    expect(find.byType(DecoratedBox), findsNothing);
    expect(find.byType(Text), findsNothing);
  });

  testWidgets('a scan that has not counted anything yet says it runs', (
    tester,
  ) async {
    await tester.pumpWidget(
      _harness(
        const ScanStatusBar(
          isScanning: true,
          processed: 0,
          imported: 0,
          failedPath: null,
        ),
      ),
    );
    await tester.pump();
    expect(find.text('Scan läuft …'), findsOneWidget);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    expect(find.byIcon(Icons.error_outline), findsNothing);
  });

  testWidgets('a running scan shows what it processed and imported', (
    tester,
  ) async {
    await tester.pumpWidget(
      _harness(
        const ScanStatusBar(
          isScanning: true,
          processed: 120,
          imported: 7,
          failedPath: null,
        ),
      ),
    );
    await tester.pump();
    expect(find.text('120 verarbeitet, 7 importiert'), findsOneWidget);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
  });

  testWidgets('only imported files counted is progress too', (tester) async {
    await tester.pumpWidget(
      _harness(
        const ScanStatusBar(
          isScanning: true,
          processed: 0,
          imported: 3,
          failedPath: null,
        ),
      ),
    );
    await tester.pump();
    expect(find.text('0 verarbeitet, 3 importiert'), findsOneWidget);
  });

  testWidgets('a failed scan shows the error without a spinner', (
    tester,
  ) async {
    await tester.pumpWidget(
      _harness(
        const ScanStatusBar(
          isScanning: false,
          processed: 40,
          imported: 2,
          failedPath: '/media/usb0',
        ),
      ),
    );
    await tester.pump();
    expect(find.text('Scan fehlgeschlagen'), findsOneWidget);
    expect(find.byIcon(Icons.error_outline), findsOneWidget);
    expect(find.byType(CircularProgressIndicator), findsNothing);
  });

  testWidgets('while a new scan runs, an old failure is not shown', (
    tester,
  ) async {
    await tester.pumpWidget(
      _harness(
        const ScanStatusBar(
          isScanning: true,
          processed: 0,
          imported: 0,
          failedPath: '/media/usb0',
        ),
      ),
    );
    await tester.pump();
    expect(find.text('Scan läuft …'), findsOneWidget);
    expect(find.text('Scan fehlgeschlagen'), findsNothing);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    expect(find.byIcon(Icons.error_outline), findsNothing);
  });
}
