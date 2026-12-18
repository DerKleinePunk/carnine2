import 'dart:async';

import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/foundation.dart';
import 'package:logging/logging.dart';

/// Where pairing a phone stands (#284).
enum PairingPhase {
  /// No pairing going on.
  idle,

  /// "Handy koppeln" was tapped, the backend opens the window.
  opening,

  /// The window is open: the car is visible, the phone has to find it.
  waiting,

  /// A phone asks: compare the code.
  confirm,

  /// "Code stimmt" was sent, the phone has to agree too.
  confirming,

  /// Done: [BluetoothController.pairingDevice] is paired.
  paired,

  /// Did not work: [BluetoothController.failure] says why.
  failed,

  /// The window did not open: as many phones as allowed are paired.
  limit,
}

/// Bluetooth for the whole interface (#284): the switch, pairing, the
/// paired phones, and whether a phone is connected (top bar).
///
/// Owned by the dashboard, because the options and the top bar use it.
class BluetoothController extends ChangeNotifier {
  BluetoothController({this._backend, Logger? logger})
    : _logger = logger ?? Logger('BluetoothController'),
      phone = PhonePlayer(backend: _backend);

  static const _errorDuration = Duration(seconds: 4);

  final BluetoothBackend? _backend;
  final Logger _logger;

  /// The connected phone as a player, for the media page and the start page.
  final PhonePlayer phone;

  StreamSubscription<BluetoothEvent>? _subscription;
  BluetoothStatus _status = BluetoothStatus.unknown;
  PairedDevices? _devices;
  PairingPhase _phase = PairingPhase.idle;
  int _secondsLeft = 0;
  String _passkey = '';
  String _pairingDevice = '';
  PairingFailure _failure = PairingFailure.unknown;
  Timer? _countdown;
  AppTextKey? _errorKey;
  Timer? _errorTimer;
  bool _busy = false;
  bool _disposed = false;

  BluetoothStatus get status => _status;

  /// The paired phones; `null` until loaded.
  PairedDevices? get devices => _devices;

  PairingPhase get phase => _phase;

  /// Seconds the pairing window stays open, counted down here.
  int get secondsLeft => _secondsLeft;

  /// The six digits to compare, while [phase] is [PairingPhase.confirm].
  String get passkey => _passkey;

  /// The phone being paired, as far as known.
  String get pairingDevice => _pairingDevice;

  PairingFailure get failure => _failure;

  /// Why the last action failed, shown briefly.
  AppTextKey? get errorKey => _errorKey;

  /// A switch or removal is under way.
  bool get busy => _busy;

  /// Listens to the backend from now on.
  void start() {
    final backend = _backend;
    if (backend == null || _subscription != null) {
      return;
    }
    _subscription = backend.events.listen(_onEvent);
  }

  void _onEvent(BluetoothEvent event) {
    final wasConnected = _status.connectedDevice;
    _status = event.status;
    phone.updateConnection(_status.connectedDevice);
    switch (event.type) {
      case BluetoothEventType.pairingWindowOpened:
        // A tap while it is open keeps it: the countdown starts again.
        if (_phase == PairingPhase.opening || _phase == PairingPhase.waiting) {
          _phase = PairingPhase.waiting;
          _startCountdown(event.seconds);
        }
      case BluetoothEventType.confirmPasskey:
        if (_phase != PairingPhase.idle) {
          _phase = PairingPhase.confirm;
          _passkey = event.passkey;
          _pairingDevice = event.device;
        }
      case BluetoothEventType.paired:
        if (_phase != PairingPhase.idle) {
          _phase = PairingPhase.paired;
          if (event.device.isNotEmpty) {
            _pairingDevice = event.device;
          }
          _stopCountdown();
        }
        unawaited(loadDevices());
      case BluetoothEventType.pairingFailed:
        if (_phase != PairingPhase.idle && _phase != PairingPhase.paired) {
          _fail(event.failure);
        }
      case BluetoothEventType.pairingWindowClosed:
        _stopCountdown();
        if (_phase == PairingPhase.opening ||
            _phase == PairingPhase.waiting ||
            _phase == PairingPhase.confirm ||
            _phase == PairingPhase.confirming) {
          _fail(PairingFailure.timeout);
        }
      case BluetoothEventType.deviceConnected ||
          BluetoothEventType.deviceDisconnected:
        unawaited(loadDevices());
      case BluetoothEventType.statusSnapshot ||
          BluetoothEventType.adapterUnavailable ||
          BluetoothEventType.adapterAvailable ||
          BluetoothEventType.enabledChanged ||
          BluetoothEventType.other:
        break;
      case BluetoothEventType.phoneTrackChanged:
        phone.updateTrack(event.track);
    }
    if (wasConnected != _status.connectedDevice) {
      _logger.info(
        _status.phoneConnected
            ? 'Phone connected: ${_status.connectedDevice}'
            : 'Phone disconnected',
      );
    }
    _notify();
  }

  void _fail(PairingFailure failure) {
    _phase = PairingPhase.failed;
    _failure = failure;
    _stopCountdown();
  }

  void _startCountdown(int seconds) {
    _countdown?.cancel();
    _secondsLeft = seconds;
    _countdown = Timer.periodic(const Duration(seconds: 1), (_) {
      if (_secondsLeft > 0) {
        _secondsLeft--;
        _notify();
      }
    });
  }

  void _stopCountdown() {
    _countdown?.cancel();
    _countdown = null;
    _secondsLeft = 0;
  }

  /// Switches Bluetooth on or off; the backend keeps it.
  Future<void> setEnabled(bool enabled) async {
    final backend = _backend;
    if (backend == null || _busy) {
      return;
    }
    _busy = true;
    _notify();
    try {
      _status = await backend.setEnabled(enabled);
      phone.updateConnection(_status.connectedDevice);
      _logger.info('Bluetooth ${enabled ? 'on' : 'off'}');
      if (enabled) {
        unawaited(loadDevices());
      }
    } on Object catch (error) {
      _logger.warning('Switching Bluetooth failed: $error');
      _showError();
    } finally {
      _busy = false;
      _notify();
    }
  }

  /// Reads the paired phones.
  Future<void> loadDevices() async {
    final backend = _backend;
    if (backend == null) {
      return;
    }
    try {
      _devices = await backend.pairedDevices();
      _notify();
    } on Object catch (error) {
      _logger.info('The paired phones are not available: $error');
    }
  }

  /// Forgets [device]; it has to be paired anew to come back.
  Future<void> removeDevice(PairedDevice device) async {
    final backend = _backend;
    if (backend == null || _busy) {
      return;
    }
    _busy = true;
    _notify();
    try {
      await backend.removeDevice(device.address);
      _logger.info('Phone removed: ${device.name}');
      await loadDevices();
    } on Object catch (error) {
      _logger.warning('Removing ${device.name} failed: $error');
      _showError();
    } finally {
      _busy = false;
      _notify();
    }
  }

  /// "Handy koppeln": opens the window.
  Future<void> startPairing() async {
    final backend = _backend;
    if (backend == null) {
      return;
    }
    _phase = PairingPhase.opening;
    _passkey = '';
    _pairingDevice = '';
    _failure = PairingFailure.unknown;
    _notify();
    try {
      await backend.startPairing();
      if (_phase == PairingPhase.opening) {
        _phase = PairingPhase.waiting;
        if (_countdown == null) {
          _startCountdown(_status.pairingSecondsLeft);
        }
        _notify();
      }
    } on PairingLimitReached {
      _phase = PairingPhase.limit;
      _notify();
    } on Object catch (error) {
      _logger.warning('Opening the pairing window failed: $error');
      if (_phase == PairingPhase.opening) {
        _fail(PairingFailure.unknown);
        _notify();
      }
    }
  }

  /// "Code stimmt": the phone shows the same code.
  Future<void> confirmCode() async {
    final backend = _backend;
    if (backend == null || _phase != PairingPhase.confirm) {
      return;
    }
    _phase = PairingPhase.confirming;
    _notify();
    try {
      await backend.confirmPairing(accept: true);
    } on Object catch (error) {
      _logger.warning('Confirming the code failed: $error');
      if (_phase == PairingPhase.confirming) {
        _fail(PairingFailure.unknown);
        _notify();
      }
    }
  }

  /// "Abbrechen" in the dialog: a code is refused, an open window closed.
  /// The dialog goes; what the backend reports after it is not shown.
  Future<void> cancelPairing() async {
    final backend = _backend;
    final phase = _phase;
    _phase = PairingPhase.idle;
    _stopCountdown();
    _notify();
    if (backend == null) {
      return;
    }
    try {
      switch (phase) {
        case PairingPhase.confirm:
          await backend.confirmPairing(accept: false);
        case PairingPhase.opening ||
            PairingPhase.waiting ||
            PairingPhase.confirming:
          await backend.cancelPairing();
        case PairingPhase.idle ||
            PairingPhase.paired ||
            PairingPhase.failed ||
            PairingPhase.limit:
          break;
      }
    } on Object catch (error) {
      _logger.info('Cancelling the pairing: $error');
    }
  }

  /// The dialog closed after the end ("Fertig").
  void closePairing() {
    if (_phase == PairingPhase.idle) {
      return;
    }
    _phase = PairingPhase.idle;
    _stopCountdown();
    _notify();
  }

  void _showError() {
    _errorKey = AppTextKey.mediaCommandFailed;
    _errorTimer?.cancel();
    _errorTimer = Timer(_errorDuration, () {
      _errorKey = null;
      _notify();
    });
  }

  void _notify() {
    if (!_disposed) {
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    _countdown?.cancel();
    _errorTimer?.cancel();
    phone.dispose();
    unawaited(_subscription?.cancel());
    unawaited(_backend?.dispose());
    super.dispose();
  }
}
