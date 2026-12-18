/// Bluetooth as the backend's `BluetoothService` tells it (#225, #284):
/// the radio, pairing by comparing a code, the paired phones and what the
/// phone plays. The interface only shows it.
library;

/// Whether Bluetooth is on and usable, and what goes on.
class BluetoothStatus {
  const BluetoothStatus({
    this.enabled = false,
    this.available = false,
    this.pairingSecondsLeft = 0,
    this.connectedDevice = '',
  });

  /// Before the backend answered: off and not usable.
  static const BluetoothStatus unknown = BluetoothStatus();

  /// Switched on in the options (saved by the backend).
  final bool enabled;

  /// An adapter is there and bluetoothd answers.
  final bool available;

  /// 0 while the pairing window is closed.
  final int pairingSecondsLeft;

  /// Name of the phone connected now, empty without one.
  final String connectedDevice;

  bool get phoneConnected => connectedDevice.isNotEmpty;
}

enum BluetoothEventType {
  /// The status when the stream opens.
  statusSnapshot,
  pairingWindowOpened,

  /// The six digits to compare with the phone.
  confirmPasskey,
  paired,
  pairingFailed,
  pairingWindowClosed,
  deviceConnected,
  deviceDisconnected,
  adapterUnavailable,
  adapterAvailable,
  enabledChanged,
  phoneTrackChanged,

  /// A type this interface does not know yet; only its status counts.
  other,
}

/// Why pairing did not work.
enum PairingFailure {
  /// "Abbrechen": the codes did not match.
  rejected,

  /// The window ran out before the code was confirmed.
  timeout,

  /// The phone or BlueZ gave up.
  cancelled,
  unknown,
}

/// What the phone plays, as far as it tells (AVRCP).
class PhoneTrack {
  const PhoneTrack({
    this.address = '',
    this.title = '',
    this.artist = '',
    this.album = '',
    this.duration = Duration.zero,
    this.position = Duration.zero,
    this.status = '',
  });

  static const PhoneTrack none = PhoneTrack();

  /// Empty without a phone that has a player.
  final String address;
  final String title;
  final String artist;
  final String album;

  /// Zero when the phone does not tell.
  final Duration duration;

  /// As of this message; the phone reports it on changes only.
  final Duration position;

  /// "playing", "paused", "stopped", … or empty.
  final String status;

  bool get isPlaying => status == 'playing';
}

/// One event of the stream, always with the status after it.
class BluetoothEvent {
  const BluetoothEvent({
    required this.type,
    required this.status,
    this.seconds = 0,
    this.passkey = '',
    this.device = '',
    this.failure = PairingFailure.unknown,
    this.track = PhoneTrack.none,
  });

  final BluetoothEventType type;
  final BluetoothStatus status;

  /// [BluetoothEventType.pairingWindowOpened]: how long it stays open.
  final int seconds;

  /// [BluetoothEventType.confirmPasskey]: six digits.
  final String passkey;

  /// The phone's name, where the event has one.
  final String device;
  final PairingFailure failure;
  final PhoneTrack track;
}

class PairedDevice {
  const PairedDevice({
    required this.address,
    required this.name,
    this.connected = false,
  });

  /// AA:BB:CC:DD:EE:FF.
  final String address;
  final String name;
  final bool connected;
}

class PairedDevices {
  const PairedDevices({this.devices = const [], this.maxDevices = 5});

  final List<PairedDevice> devices;

  /// The backend refuses a further one at this count.
  final int maxDevices;

  bool get full => devices.length >= maxDevices;
}

enum PhoneCommand { play, pause, next, previous }

/// The window does not open: as many phones are paired as allowed.
class PairingLimitReached implements Exception {
  const PairingLimitReached();
}

/// The backend's `BluetoothService`; a fake in tests.
abstract interface class BluetoothBackend {
  /// The status first, then every event, for as long as someone listens;
  /// it reconnects when the backend goes away.
  Stream<BluetoothEvent> get events;

  Future<BluetoothStatus> setEnabled(bool enabled);

  /// Throws [PairingLimitReached] when no further phone may be paired.
  Future<void> startPairing();

  Future<void> cancelPairing();

  /// The answer to the code: the phone shows the same ([accept]) or not.
  Future<void> confirmPairing({required bool accept});

  Future<PairedDevices> pairedDevices();

  Future<void> removeDevice(String address);

  Future<void> controlPhone(PhoneCommand command);

  Future<PhoneTrack> phoneTrack();

  Future<void> dispose();
}
