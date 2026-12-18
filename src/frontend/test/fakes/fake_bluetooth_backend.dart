import 'dart:async';

import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';

/// The backend's `BluetoothService` for tests: events are pushed with
/// [emit], every call is recorded.
class FakeBluetoothBackend implements BluetoothBackend {
  final StreamController<BluetoothEvent> _events =
      StreamController<BluetoothEvent>.broadcast();

  BluetoothStatus status = const BluetoothStatus(
    enabled: true,
    available: true,
  );
  PairedDevices devices = const PairedDevices();
  PhoneTrack track = PhoneTrack.none;

  /// Thrown by the next calls that change something.
  Object? error;

  /// [startPairing] fails as at the limit.
  bool atLimit = false;

  final List<bool> enabledCalls = [];
  final List<bool> confirmations = [];
  final List<String> removed = [];
  final List<PhoneCommand> commands = [];
  int startCalls = 0;
  int cancelCalls = 0;
  int listCalls = 0;

  /// Pushes an event with [type]; the status is [status] after [update].
  void emit(
    BluetoothEventType type, {
    BluetoothStatus? update,
    int seconds = 0,
    String passkey = '',
    String device = '',
    PairingFailure failure = PairingFailure.unknown,
    PhoneTrack track = PhoneTrack.none,
  }) {
    if (update != null) {
      status = update;
    }
    _events.add(
      BluetoothEvent(
        type: type,
        status: status,
        seconds: seconds,
        passkey: passkey,
        device: device,
        failure: failure,
        track: track,
      ),
    );
  }

  @override
  Stream<BluetoothEvent> get events => _events.stream;

  void _throwIfFailing() {
    final failure = error;
    if (failure != null) {
      throw failure;
    }
  }

  @override
  Future<BluetoothStatus> setEnabled(bool enabled) async {
    enabledCalls.add(enabled);
    _throwIfFailing();
    status = BluetoothStatus(
      enabled: enabled,
      available: status.available,
      connectedDevice: enabled ? status.connectedDevice : '',
    );
    return status;
  }

  @override
  Future<void> startPairing() async {
    startCalls++;
    if (atLimit) {
      throw const PairingLimitReached();
    }
    _throwIfFailing();
  }

  @override
  Future<void> cancelPairing() async {
    cancelCalls++;
  }

  @override
  Future<void> confirmPairing({required bool accept}) async {
    confirmations.add(accept);
    _throwIfFailing();
  }

  @override
  Future<PairedDevices> pairedDevices() async {
    listCalls++;
    return devices;
  }

  @override
  Future<void> removeDevice(String address) async {
    removed.add(address);
    _throwIfFailing();
    devices = PairedDevices(
      devices: [
        for (final d in devices.devices)
          if (d.address != address) d,
      ],
      maxDevices: devices.maxDevices,
    );
  }

  @override
  Future<void> controlPhone(PhoneCommand command) async {
    commands.add(command);
    _throwIfFailing();
  }

  @override
  Future<PhoneTrack> phoneTrack() async => track;

  @override
  Future<void> dispose() => _events.close();
}
