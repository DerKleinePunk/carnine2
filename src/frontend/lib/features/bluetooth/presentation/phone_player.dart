import 'dart:async';

import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:clock/clock.dart';
import 'package:flutter/foundation.dart';
import 'package:logging/logging.dart';

/// The phone as a player (#284): what it plays, how far, and its buttons
/// play, pause, next and previous (AVRCP through the backend).
///
/// Fed by [BluetoothController], which owns it: the connected phone and each
/// `PHONE_TRACK_CHANGED`. Kept apart from it so the position ticking every
/// second does not rebuild the top bar.
class PhonePlayer extends ChangeNotifier {
  PhonePlayer({this._backend, Logger? logger})
    : _logger = logger ?? Logger('PhonePlayer');

  static const _tickInterval = Duration(seconds: 1);
  static const _errorDuration = Duration(seconds: 4);

  final BluetoothBackend? _backend;
  final Logger _logger;

  String _connectedDevice = '';
  PhoneTrack _track = PhoneTrack.none;
  DateTime? _anchorAt;
  Timer? _ticker;
  bool _busy = false;
  AppTextKey? _errorKey;
  Timer? _errorTimer;
  bool _disposed = false;

  /// The connected phone, empty without one.
  String get connectedDevice => _connectedDevice;
  bool get connected => _connectedDevice.isNotEmpty;

  PhoneTrack get track => _track;
  bool get isPlaying => _track.isPlaying;

  /// A button was sent and has not been answered yet.
  bool get busy => _busy;

  /// Why the last button failed, shown briefly.
  AppTextKey? get errorKey => _errorKey;

  /// Zero when the phone does not tell the length.
  Duration get duration => _track.duration;

  /// The phone reports the position on changes only; while it plays, the
  /// time since then is added, up to the length.
  Duration get position {
    final at = _anchorAt;
    var value = _track.position;
    if (_track.isPlaying && at != null) {
      value += clock.now().difference(at);
    }
    if (duration > Duration.zero && value > duration) {
      return duration;
    }
    return value;
  }

  double get progress => duration <= Duration.zero
      ? 0
      : (position.inMilliseconds / duration.inMilliseconds).clamp(0.0, 1.0);

  /// Whether the player shows the phone: the backend plays it and it is
  /// still connected. When the phone goes, the own music shows at once, also
  /// before the backend's snapshot arrives.
  bool isSourceOf(PlayerController player) => connected && player.isPhoneSource;

  /// The phone the Bluetooth status names now; called on every event.
  void updateConnection(String connectedDevice) {
    if (connectedDevice == _connectedDevice) {
      return;
    }
    _connectedDevice = connectedDevice;
    if (connectedDevice.isEmpty) {
      _setTrack(PhoneTrack.none);
    } else {
      unawaited(loadTrack());
    }
    _notify();
  }

  /// A `PHONE_TRACK_CHANGED`.
  void updateTrack(PhoneTrack track) {
    _setTrack(track);
    _notify();
  }

  /// Reads what the phone plays now.
  Future<void> loadTrack() async {
    final backend = _backend;
    if (backend == null) {
      return;
    }
    try {
      final track = await backend.phoneTrack();
      if (connected) {
        _setTrack(track);
        _notify();
      }
    } on Object catch (error) {
      _logger.info('The phone track is not available: $error');
    }
  }

  void _setTrack(PhoneTrack track) {
    _track = track;
    _anchorAt = clock.now();
    _ticker?.cancel();
    _ticker = track.isPlaying
        ? Timer.periodic(_tickInterval, (_) => _notify())
        : null;
  }

  Future<void> togglePlayPause() =>
      _send(isPlaying ? PhoneCommand.pause : PhoneCommand.play);

  Future<void> next() => _send(PhoneCommand.next);

  Future<void> previous() => _send(PhoneCommand.previous);

  Future<void> _send(PhoneCommand command) async {
    final backend = _backend;
    if (backend == null || _busy) {
      return;
    }
    _busy = true;
    _notify();
    try {
      await backend.controlPhone(command);
    } on Object catch (error) {
      _logger.warning('Phone command ${command.name} failed: $error');
      _errorKey = AppTextKey.mediaCommandFailed;
      _errorTimer?.cancel();
      _errorTimer = Timer(_errorDuration, dismissError);
    } finally {
      _busy = false;
      _notify();
    }
  }

  void dismissError() {
    _errorTimer?.cancel();
    if (_errorKey == null) {
      return;
    }
    _errorKey = null;
    _notify();
  }

  void _notify() {
    if (!_disposed) {
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    _ticker?.cancel();
    _errorTimer?.cancel();
    super.dispose();
  }
}
