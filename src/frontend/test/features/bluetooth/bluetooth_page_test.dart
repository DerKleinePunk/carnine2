import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/data/grpc_bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/bluetooth_controller.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/widgets/bluetooth_page.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/widgets/pairing_dialog.dart';
import 'package:carnine_frontend/features/dashboard/presentation/widgets/carnine_top_bar.dart';
import 'package:carnine_frontend/features/settings/presentation/models/settings_option_item.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_content.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_controller.dart';
import 'package:carnine_frontend/l10n/app_language_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/lib/carnine.pb.dart' as pb;
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fakes/fake_bluetooth_backend.dart';

Widget _app(Widget child, {Locale locale = const Locale('de')}) => MaterialApp(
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

void _screen(WidgetTester tester) {
  tester.view.physicalSize = const Size(1024, 600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.resetPhysicalSize);
  addTearDown(tester.view.resetDevicePixelRatio);
}

const _galaxy = PairedDevice(
  address: 'AA:BB:CC:DD:EE:01',
  name: 'Galaxy A55',
  connected: true,
);
const _pixel = PairedDevice(address: 'AA:BB:CC:DD:EE:02', name: 'Pixel 8');

void main() {
  late FakeBluetoothBackend backend;
  late BluetoothController controller;

  setUp(() {
    backend = FakeBluetoothBackend()
      ..devices = const PairedDevices(devices: [_galaxy, _pixel]);
    controller = BluetoothController(backend: backend);
  });

  tearDown(() => controller.dispose());

  /// The page with the backend's status pushed as the stream's first event.
  Future<void> openPage(
    WidgetTester tester, {
    BluetoothStatus status = const BluetoothStatus(
      enabled: true,
      available: true,
    ),
    Locale locale = const Locale('de'),
  }) async {
    _screen(tester);
    controller.start();
    backend.emit(BluetoothEventType.statusSnapshot, update: status);
    await tester.pumpWidget(
      _app(
        Padding(
          padding: const EdgeInsets.fromLTRB(120, 100, 24, 0),
          child: BluetoothPage(controller: controller),
        ),
        locale: locale,
      ),
    );
    await tester.pumpAndSettle();
  }

  group('the page Bluetooth (#284)', () {
    testWidgets('the switch, "Handy koppeln" and the phones', (tester) async {
      await openPage(tester);

      expect(find.byKey(const ValueKey('bluetooth-switch')), findsOneWidget);
      expect(find.text('Handy koppeln'), findsOneWidget);
      expect(find.text('Gekoppelte Handys (2/5)'), findsOneWidget);
      expect(find.text('Galaxy A55'), findsOneWidget);
      expect(find.text('Pixel 8'), findsOneWidget);
      expect(find.text('Verbunden'), findsOneWidget, reason: 'only Galaxy');
      expect(find.text('Entfernen'), findsNWidgets(2));
    });

    testWidgets('the switch turns it off', (tester) async {
      await openPage(tester);

      await tester.tap(find.byKey(const ValueKey('bluetooth-switch')));
      await tester.pumpAndSettle();

      expect(backend.enabledCalls, [false]);
      expect(
        find.text('Schalten Sie Bluetooth ein, um ein Handy zu koppeln.'),
        findsOneWidget,
      );
    });

    testWidgets('without an adapter: grey, with a note', (tester) async {
      await openPage(tester, status: const BluetoothStatus());

      expect(find.text('Kein Bluetooth-Adapter gefunden.'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('bluetooth-switch')));
      await tester.tap(find.byKey(const ValueKey('bluetooth-pair')));
      await tester.pumpAndSettle();
      expect(backend.enabledCalls, isEmpty);
      expect(backend.startCalls, 0);
      expect(find.byType(PairingDialog), findsNothing);
    });

    testWidgets('"Entfernen" asks first, then forgets the phone', (
      tester,
    ) async {
      await openPage(tester);

      final row = find.byKey(
        const ValueKey('bluetooth-device-AA:BB:CC:DD:EE:02'),
      );
      await tester.tap(
        find.descendant(of: row, matching: find.text('Entfernen')),
      );
      await tester.pumpAndSettle();
      expect(find.text('„Pixel 8“ entfernen?'), findsOneWidget);
      // CarNine cannot forget the pairing on the phone; it has to be done
      // there too, or the phone cannot pair again (#324).
      expect(
        find.text(
          'Entkoppeln Sie CarNine danach auch am Handy (Bluetooth-Einstellungen '
          '→ „carnine“ → Entkoppeln). Sonst lässt sich das Handy nicht neu '
          'koppeln.',
        ),
        findsOneWidget,
      );

      await tester.tap(find.text('Abbrechen'));
      await tester.pumpAndSettle();
      expect(backend.removed, isEmpty);

      await tester.tap(
        find.descendant(of: row, matching: find.text('Entfernen')),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('bluetooth-remove-confirm')));
      await tester.pumpAndSettle();

      expect(backend.removed, ['AA:BB:CC:DD:EE:02']);
      expect(find.text('Pixel 8'), findsNothing);
      expect(find.text('Gekoppelte Handys (1/5)'), findsOneWidget);
    });

    testWidgets('no phone yet: says so', (tester) async {
      backend.devices = const PairedDevices();
      await openPage(tester);

      expect(find.text('Noch kein Handy gekoppelt.'), findsOneWidget);
    });

    testWidgets('five phones: no further one, with why', (tester) async {
      backend.devices = PairedDevices(
        devices: [
          for (var i = 0; i < 5; i++)
            PairedDevice(address: 'AA:$i', name: 'Handy $i'),
        ],
      );
      await openPage(tester);

      expect(
        find.text(
          'Es sind schon 5 Handys gekoppelt. Bitte entfernen Sie zuerst eines.',
        ),
        findsOneWidget,
      );
      await tester.tap(find.byKey(const ValueKey('bluetooth-pair')));
      await tester.pumpAndSettle();
      expect(backend.startCalls, 0);
    });
  });

  group('the pairing dialog (#284)', () {
    Future<void> openDialog(WidgetTester tester) async {
      await openPage(tester);
      await tester.tap(find.byKey(const ValueKey('bluetooth-pair')));
      await tester.pump();
      backend.emit(BluetoothEventType.pairingWindowOpened, seconds: 120);
      await tester.pump();
    }

    testWidgets('the countdown from 2:00 while the phone looks', (
      tester,
    ) async {
      await openDialog(tester);

      expect(backend.startCalls, 1);
      expect(find.text('noch 2:00'), findsOneWidget);
      expect(find.textContaining('„carnine“'), findsOneWidget);
      await tester.pump(const Duration(seconds: 18));
      expect(find.text('noch 1:42'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('pairing-cancel')));
      await tester.pumpAndSettle();
      expect(backend.cancelCalls, 1);
      expect(find.byType(PairingDialog), findsNothing);
    });

    testWidgets('the code very large, "Code stimmt", then paired', (
      tester,
    ) async {
      await openDialog(tester);

      backend.emit(
        BluetoothEventType.confirmPasskey,
        passkey: '530525',
        device: 'Galaxy A55',
      );
      await tester.pump();
      expect(find.text('530 525'), findsOneWidget);
      expect(find.text('Zeigt das Handy denselben Code?'), findsOneWidget);
      final code = tester.widget<Text>(
        find.byKey(const ValueKey('pairing-passkey')),
      );
      expect(code.style?.fontSize, greaterThanOrEqualTo(56));

      await tester.tap(find.byKey(const ValueKey('pairing-confirm')));
      await tester.pump();
      expect(backend.confirmations, [true]);

      backend.emit(BluetoothEventType.paired, device: 'Galaxy A55');
      await tester.pump();
      expect(find.text('Gekoppelt: Galaxy A55'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('pairing-done')));
      await tester.pumpAndSettle();
      expect(find.byType(PairingDialog), findsNothing);
      expect(controller.phase, PairingPhase.idle);
    });

    testWidgets('"Abbrechen" at the code refuses it', (tester) async {
      await openDialog(tester);
      backend.emit(BluetoothEventType.confirmPasskey, passkey: '000042');
      await tester.pump();

      await tester.tap(find.byKey(const ValueKey('pairing-cancel')));
      await tester.pumpAndSettle();

      expect(backend.confirmations, [false]);
      expect(find.byType(PairingDialog), findsNothing);
    });

    testWidgets('failed, with why, and "Noch einmal"', (tester) async {
      await openDialog(tester);
      backend.emit(BluetoothEventType.pairingWindowClosed);
      await tester.pump();

      expect(find.text('Koppeln fehlgeschlagen.'), findsOneWidget);
      expect(find.text('Die Zeit ist abgelaufen.'), findsOneWidget);
      expect(
        find.text(
          'War das Handy schon einmal gekoppelt? Dann entkoppeln Sie CarNine '
          'zuerst am Handy.',
        ),
        findsOneWidget,
        reason: 'no code came: often an old pairing on the phone (#324)',
      );

      await tester.tap(find.byKey(const ValueKey('pairing-retry')));
      await tester.pump();
      expect(backend.startCalls, 2);
      expect(find.text('Koppeln fehlgeschlagen.'), findsNothing);

      await tester.tap(find.byKey(const ValueKey('pairing-cancel')));
      await tester.pumpAndSettle();
    });
  });

  group('the row on Geräte and the top bar (#284)', () {
    testWidgets('Geräte → Bluetooth opens the page', (tester) async {
      _screen(tester);
      controller.start();
      final settings = SettingsController(
        initialSection: SettingsSection.devices,
      );
      addTearDown(settings.dispose);
      final language = AppLanguageController();
      addTearDown(language.dispose);
      await tester.pumpWidget(
        _app(
          SettingsContent(
            languageController: language,
            controller: settings,
            bluetoothController: controller,
            onRestart: () {},
            onExit: () {},
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Handy-App'), findsNothing);
      await tester.tap(find.text('Bluetooth'));
      await tester.pumpAndSettle();

      expect(find.byType(BluetoothPage), findsOneWidget);
      expect(find.byTooltip('Zurück zu Geräten'), findsOneWidget);
    });

    testWidgets('a connected phone shows in the top bar', (tester) async {
      final semantics = tester.ensureSemantics();
      await tester.pumpWidget(
        _app(const CarnineTopBar(connectedPhone: 'Galaxy A55')),
      );
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('top-bar-phone')), findsOneWidget);
      expect(
        find.bySemanticsLabel('Handy verbunden: Galaxy A55'),
        findsOneWidget,
      );

      await tester.pumpWidget(_app(const CarnineTopBar()));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('top-bar-phone')), findsNothing);
      semantics.dispose();
    });
  });

  group('the hint to unpair on the phone (#324)', () {
    for (final failure in [
      PairingFailure.rejected,
      PairingFailure.cancelled,
      PairingFailure.unknown,
    ]) {
      testWidgets('not when it failed otherwise: ${failure.name}', (
        tester,
      ) async {
        await openPage(tester);
        await tester.tap(find.byKey(const ValueKey('bluetooth-pair')));
        await tester.pump();
        backend.emit(BluetoothEventType.confirmPasskey, passkey: '530525');
        await tester.pump();
        backend.emit(BluetoothEventType.pairingFailed, failure: failure);
        await tester.pump();

        expect(find.byKey(const ValueKey('pairing-failed')), findsOneWidget);
        expect(find.byKey(const ValueKey('pairing-hint-unpair')), findsNothing);

        await tester.tap(find.byKey(const ValueKey('pairing-done')));
        await tester.pumpAndSettle();
      });
    }
  });

  group('every language fits at 1024x600 (#284)', () {
    for (final locale in AppLocalizations.supportedLocales) {
      testWidgets('${locale.languageCode}: page, code and failure', (
        tester,
      ) async {
        await openPage(tester, locale: locale);
        expect(tester.takeException(), isNull);

        await tester.tap(find.byKey(const ValueKey('bluetooth-pair')));
        await tester.pump();
        backend.emit(BluetoothEventType.pairingWindowOpened, seconds: 120);
        await tester.pump();
        expect(tester.takeException(), isNull);
        backend.emit(BluetoothEventType.confirmPasskey, passkey: '530525');
        await tester.pump();
        expect(tester.takeException(), isNull);
        // The longest failure: with the hint to unpair on the phone (#324).
        backend.emit(
          BluetoothEventType.pairingFailed,
          failure: PairingFailure.timeout,
        );
        await tester.pump();
        expect(tester.takeException(), isNull);
        expect(
          find.byKey(const ValueKey('pairing-hint-unpair')),
          findsOneWidget,
        );

        final text = AppLocalizations(locale);
        for (final key in AppTextKey.values.where(
          (k) =>
              k.name.startsWith('bluetooth') ||
              k.name.startsWith('settingsDevicesBluetooth'),
        )) {
          expect(text.hasOwnText(key), isTrue, reason: key.name);
        }
        await tester.tap(find.byKey(const ValueKey('pairing-done')));
        await tester.pumpAndSettle();

        // The question before removing, with the longer text (#324).
        await tester.tap(
          find.descendant(
            of: find.byKey(
              const ValueKey('bluetooth-device-AA:BB:CC:DD:EE:02'),
            ),
            matching: find.byType(TextButton),
          ),
        );
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
        expect(
          find.text(text.text(AppTextKey.bluetoothRemoveBody)),
          findsOneWidget,
        );
        await tester.tap(
          find.byKey(const ValueKey('bluetooth-remove-confirm')),
        );
        await tester.pumpAndSettle();
      });
    }
  });

  group('from the backend (#284)', () {
    test('every event type the backend sends is known here', () {
      for (final type in pb.BluetoothEventType.values) {
        if (type == pb.BluetoothEventType.BLUETOOTH_EVENT_TYPE_UNSPECIFIED) {
          continue;
        }
        final event = bluetoothEventFromProto(pb.BluetoothEvent(event: type));
        expect(event.type, isNot(BluetoothEventType.other), reason: type.name);
      }
    });

    test('the code and the failure come across', () {
      final event = bluetoothEventFromProto(
        pb.BluetoothEvent(
          event: pb.BluetoothEventType.BLUETOOTH_PAIRING_FAILED,
          passkey: '000042',
          failure: pb.PairingFailure.PAIRING_FAILURE_REJECTED,
          status: pb.BluetoothStatus(
            enabled: true,
            available: true,
            connectedDevice: 'Galaxy A55',
          ),
        ),
      );
      expect(event.passkey, '000042');
      expect(event.failure, PairingFailure.rejected);
      expect(event.status.connectedDevice, 'Galaxy A55');
    });
  });
}
