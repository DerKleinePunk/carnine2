import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/bluetooth_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:fake_async/fake_async.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fakes/fake_bluetooth_backend.dart';

void main() {
  late FakeBluetoothBackend backend;
  late BluetoothController controller;

  setUp(() {
    backend = FakeBluetoothBackend();
    controller = BluetoothController(backend: backend)..start();
  });

  tearDown(() => controller.dispose());

  Future<void> settle() => Future<void>.delayed(Duration.zero);

  group('the status (#284)', () {
    test('comes with every event, the snapshot first', () async {
      backend.emit(
        BluetoothEventType.statusSnapshot,
        update: const BluetoothStatus(
          enabled: true,
          available: true,
          connectedDevice: 'Galaxy A55',
        ),
      );
      await settle();

      expect(controller.status.enabled, isTrue);
      expect(controller.status.phoneConnected, isTrue);

      backend.emit(
        BluetoothEventType.deviceDisconnected,
        update: const BluetoothStatus(enabled: true, available: true),
        device: 'Galaxy A55',
      );
      await settle();
      expect(controller.status.phoneConnected, isFalse);
      expect(backend.listCalls, 1, reason: 'the list is read again');
    });

    test('without a backend: off and not usable', () {
      final none = BluetoothController()..start();
      addTearDown(none.dispose);
      expect(none.status.available, isFalse);
      expect(none.status.enabled, isFalse);
    });

    test('the switch is sent, the answer counts', () async {
      await controller.setEnabled(false);
      expect(backend.enabledCalls, [false]);
      expect(controller.status.enabled, isFalse);
    });

    test('a switch that fails says so for a while', () {
      fakeAsync((async) {
        backend.error = StateError('refused');
        controller.setEnabled(false);
        async.flushMicrotasks();
        expect(controller.errorKey, AppTextKey.mediaCommandFailed);
        async.elapse(const Duration(seconds: 5));
        expect(controller.errorKey, isNull);
      });
    });

    test('removing a phone reads the list again', () async {
      backend.devices = const PairedDevices(
        devices: [PairedDevice(address: 'AA', name: 'Galaxy A55')],
      );
      await controller.loadDevices();
      expect(controller.devices?.devices, hasLength(1));

      await controller.removeDevice(controller.devices!.devices.first);

      expect(backend.removed, ['AA']);
      expect(controller.devices?.devices, isEmpty);
    });
  });

  group('pairing (#284)', () {
    test('window, code, "Code stimmt", paired', () {
      fakeAsync((async) {
        // Inside the fake time, so that the countdown runs on it.
        final backend = FakeBluetoothBackend();
        final controller = BluetoothController(backend: backend)..start();
        controller.startPairing();
        expect(controller.phase, PairingPhase.opening);
        async.flushMicrotasks();
        backend.emit(BluetoothEventType.pairingWindowOpened, seconds: 120);
        async.flushMicrotasks();

        expect(controller.phase, PairingPhase.waiting);
        expect(controller.secondsLeft, 120);
        async.elapse(const Duration(seconds: 18));
        expect(controller.secondsLeft, 102);

        backend.emit(
          BluetoothEventType.confirmPasskey,
          passkey: '530525',
          device: 'Galaxy A55',
        );
        async.flushMicrotasks();
        expect(controller.phase, PairingPhase.confirm);
        expect(controller.passkey, '530525');
        expect(controller.pairingDevice, 'Galaxy A55');

        controller.confirmCode();
        async.flushMicrotasks();
        expect(controller.phase, PairingPhase.confirming);
        expect(backend.confirmations, [true]);

        backend.emit(BluetoothEventType.paired, device: 'Galaxy A55');
        async.flushMicrotasks();
        expect(controller.phase, PairingPhase.paired);
        expect(controller.secondsLeft, 0);
        expect(backend.listCalls, 1);

        controller.closePairing();
        expect(controller.phase, PairingPhase.idle);
        controller.dispose();
      });
    });

    test('the window runs out: failed, time', () {
      fakeAsync((async) {
        controller.startPairing();
        async.flushMicrotasks();
        backend.emit(BluetoothEventType.pairingWindowOpened, seconds: 120);
        async.flushMicrotasks();

        backend.emit(BluetoothEventType.pairingWindowClosed);
        async.flushMicrotasks();

        expect(controller.phase, PairingPhase.failed);
        expect(controller.failure, PairingFailure.timeout);
      });
    });

    test('the phone gives up: failed with its reason', () {
      fakeAsync((async) {
        controller.startPairing();
        async.flushMicrotasks();
        backend.emit(BluetoothEventType.confirmPasskey, passkey: '000042');
        async.flushMicrotasks();
        backend.emit(
          BluetoothEventType.pairingFailed,
          failure: PairingFailure.cancelled,
        );
        async.flushMicrotasks();

        expect(controller.phase, PairingPhase.failed);
        expect(controller.failure, PairingFailure.cancelled);
      });
    });

    test('"Abbrechen" at the code refuses it; what follows is not shown', () {
      fakeAsync((async) {
        controller.startPairing();
        async.flushMicrotasks();
        backend.emit(BluetoothEventType.confirmPasskey, passkey: '123456');
        async.flushMicrotasks();

        controller.cancelPairing();
        async.flushMicrotasks();
        expect(backend.confirmations, [false]);
        expect(controller.phase, PairingPhase.idle);

        backend.emit(
          BluetoothEventType.pairingFailed,
          failure: PairingFailure.rejected,
        );
        async.flushMicrotasks();
        expect(controller.phase, PairingPhase.idle);
      });
    });

    test('"Abbrechen" while waiting closes the window', () {
      fakeAsync((async) {
        controller.startPairing();
        async.flushMicrotasks();
        controller.cancelPairing();
        async.flushMicrotasks();

        expect(backend.cancelCalls, 1);
        expect(controller.phase, PairingPhase.idle);
      });
    });

    test('at five phones the window does not open', () async {
      backend.atLimit = true;
      await controller.startPairing();
      expect(controller.phase, PairingPhase.limit);
    });

    test('"Noch einmal" after a failure starts anew', () {
      fakeAsync((async) {
        controller.startPairing();
        async.flushMicrotasks();
        backend.emit(BluetoothEventType.pairingWindowClosed);
        async.flushMicrotasks();
        expect(controller.phase, PairingPhase.failed);

        controller.startPairing();
        async.flushMicrotasks();
        expect(backend.startCalls, 2);
        expect(controller.phase, PairingPhase.waiting);
      });
    });
  });
}
