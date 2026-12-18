import 'dart:async';

import 'package:logging/logging.dart';

/// Switches the car power supply's service mode (#233, backend #36). After
/// "Beenden" the console has the device, and without the backend's sign of
/// life the supply would cut the power within seconds; the service mode
/// turns its watchdog off. The next start of the frontend turns it back on.
///
/// Without a power supply the backend answers just the same, so nothing
/// here asks whether there is one. A failure is only logged: it must never
/// keep the frontend from ending or starting.
class PowerSupplyHold {
  PowerSupplyHold({
    required this._setServiceMode,
    this.exitTimeout = const Duration(seconds: 2),
    Logger? logger,
  }) : _logger = logger ?? Logger('PowerSupplyHold');

  final Future<void> Function({required bool enabled}) _setServiceMode;
  final Logger _logger;

  /// How long "Beenden" waits for the backend at most.
  final Duration exitTimeout;

  /// Before the frontend ends: the supply stays on for the console.
  Future<void> holdForExit() async {
    try {
      await _setServiceMode(enabled: true).timeout(exitTimeout);
      _logger.info('Power supply held in its service mode for the console');
    } on Object catch (error) {
      _logger.warning(
        'Power supply service mode not set, exiting anyway: $error',
      );
    }
  }

  /// At start: the supply's watchdog watches again.
  Future<void> releaseAtStart() async {
    try {
      await _setServiceMode(enabled: false);
      _logger.info('Power supply service mode left');
    } on Object catch (error) {
      _logger.warning('Power supply service mode not left: $error');
    }
  }
}
