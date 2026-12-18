import 'dart:async';

import 'package:carnine_frontend/core/platform/grpc_endpoint.dart';
import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/lib/carnine.pbgrpc.dart' as pb;
import 'package:grpc/grpc.dart';
import 'package:logging/logging.dart';

/// [BluetoothBackend] on the backend's `BluetoothService` (#225).
///
/// The event stream runs while someone listens and reconnects after
/// [retryDelay] when it breaks, like the power supply stream. Every other
/// call opens its own short channel.
class GrpcBluetoothBackend implements BluetoothBackend {
  GrpcBluetoothBackend({
    ClientChannel Function()? streamChannelFactory,
    ClientChannel Function()? callChannelFactory,
    this.retryDelay = const Duration(seconds: 2),
    Logger? logger,
  }) : _streamChannelFactory = streamChannelFactory ?? _longLivedChannel,
       _callChannelFactory = callChannelFactory ?? _shortChannel,
       _logger = logger ?? Logger('GrpcBluetoothBackend') {
    _controller = StreamController<BluetoothEvent>.broadcast(
      onListen: _connect,
      onCancel: _disconnect,
    );
  }

  final ClientChannel Function() _streamChannelFactory;
  final ClientChannel Function() _callChannelFactory;
  final Duration retryDelay;
  final Logger _logger;
  late final StreamController<BluetoothEvent> _controller;
  ClientChannel? _channel;
  StreamSubscription<pb.BluetoothEvent>? _subscription;
  Timer? _retry;

  /// Logged once per outage, not on every retry.
  bool _broken = false;

  @override
  Stream<BluetoothEvent> get events => _controller.stream;

  void _connect() {
    _retry = null;
    final channel = _channel ??= _streamChannelFactory();
    _subscription = pb.BluetoothServiceClient(channel)
        .streamBluetoothEvents(pb.Empty())
        .listen(
          _onEvent,
          onError: _onBroken,
          onDone: () => _onBroken('stream closed'),
          cancelOnError: true,
        );
  }

  void _onEvent(pb.BluetoothEvent event) {
    if (_broken) {
      _broken = false;
      _logger.info('Bluetooth stream back');
    }
    _controller.add(bluetoothEventFromProto(event));
  }

  void _onBroken(Object reason) {
    _subscription = null;
    if (!_controller.hasListener) {
      return;
    }
    if (!_broken) {
      _broken = true;
      _logger.warning('Bluetooth stream lost, retrying: $reason');
    }
    _retry ??= Timer(retryDelay, () async {
      await _shutdownChannel();
      if (_controller.hasListener) {
        _connect();
      }
    });
  }

  Future<void> _disconnect() async {
    _retry?.cancel();
    _retry = null;
    await _subscription?.cancel();
    _subscription = null;
  }

  Future<void> _shutdownChannel() async {
    final channel = _channel;
    _channel = null;
    try {
      await channel?.shutdown();
    } on Object catch (error) {
      _logger.fine('Error shutting down the Bluetooth channel: $error');
    }
  }

  /// One call on its own channel, closed afterwards.
  Future<T> _call<T>(
    Future<T> Function(pb.BluetoothServiceClient client) body,
  ) async {
    final channel = _callChannelFactory();
    try {
      return await body(pb.BluetoothServiceClient(channel));
    } finally {
      await channel.shutdown();
    }
  }

  static void _check(pb.CommandResponse response) {
    if (!response.success) {
      throw StateError(response.message);
    }
  }

  @override
  Future<BluetoothStatus> setEnabled(bool enabled) => _call(
    (client) async => bluetoothStatusFromProto(
      await client.setBluetoothEnabled(
        pb.SetBluetoothEnabledRequest(enabled: enabled),
      ),
    ),
  );

  @override
  Future<void> startPairing() => _call((client) async {
    try {
      _check(await client.startPairing(pb.Empty()));
    } on GrpcError catch (error) {
      if (error.code == StatusCode.resourceExhausted) {
        throw const PairingLimitReached();
      }
      rethrow;
    }
  });

  @override
  Future<void> cancelPairing() =>
      _call((client) async => _check(await client.cancelPairing(pb.Empty())));

  @override
  Future<void> confirmPairing({required bool accept}) => _call(
    (client) async => _check(
      await client.confirmPairing(pb.ConfirmPairingRequest(accept: accept)),
    ),
  );

  @override
  Future<PairedDevices> pairedDevices() => _call((client) async {
    final list = await client.listPairedDevices(pb.Empty());
    return PairedDevices(
      devices: [
        for (final d in list.devices)
          PairedDevice(
            address: d.address,
            name: d.name,
            connected: d.connected,
          ),
      ],
      maxDevices: list.maxDevices == 0 ? 5 : list.maxDevices,
    );
  });

  @override
  Future<void> removeDevice(String address) => _call(
    (client) async => _check(
      await client.removePairedDevice(
        pb.RemovePairedDeviceRequest(address: address),
      ),
    ),
  );

  @override
  Future<void> controlPhone(PhoneCommand command) => _call(
    (client) async => _check(
      await client.controlPhone(
        pb.ControlPhoneRequest(
          command: switch (command) {
            PhoneCommand.play => pb.PhoneCommand.PHONE_COMMAND_PLAY,
            PhoneCommand.pause => pb.PhoneCommand.PHONE_COMMAND_PAUSE,
            PhoneCommand.next => pb.PhoneCommand.PHONE_COMMAND_NEXT,
            PhoneCommand.previous => pb.PhoneCommand.PHONE_COMMAND_PREVIOUS,
          },
        ),
      ),
    ),
  );

  @override
  Future<PhoneTrack> phoneTrack() => _call(
    (client) async =>
        phoneTrackFromProto(await client.getPhoneTrack(pb.Empty())),
  );

  @override
  Future<void> dispose() async {
    await _disconnect();
    await _shutdownChannel();
    await _controller.close();
  }

  static ClientChannel _longLivedChannel() =>
      GrpcEndpoint.createChannel(options: GrpcEndpoint.longLivedChannelOptions);

  static ClientChannel _shortChannel() => GrpcEndpoint.createChannel(
    options: const ChannelOptions(
      credentials: ChannelCredentials.insecure(),
      connectionTimeout: GrpcEndpoint.connectionLifetime,
    ),
  );
}

BluetoothStatus bluetoothStatusFromProto(pb.BluetoothStatus status) =>
    BluetoothStatus(
      enabled: status.enabled,
      available: status.available,
      pairingSecondsLeft: status.pairingSecondsLeft,
      connectedDevice: status.connectedDevice,
    );

PhoneTrack phoneTrackFromProto(pb.PhoneTrack track) => PhoneTrack(
  address: track.address,
  title: track.title,
  artist: track.artist,
  album: track.album,
  duration: Duration(milliseconds: track.durationMs),
  position: Duration(milliseconds: track.positionMs),
  status: track.status,
);

BluetoothEvent bluetoothEventFromProto(pb.BluetoothEvent event) =>
    BluetoothEvent(
      type: switch (event.event) {
        pb.BluetoothEventType.BLUETOOTH_STATUS_SNAPSHOT =>
          BluetoothEventType.statusSnapshot,
        pb.BluetoothEventType.BLUETOOTH_PAIRING_WINDOW_OPENED =>
          BluetoothEventType.pairingWindowOpened,
        pb.BluetoothEventType.BLUETOOTH_CONFIRM_PASSKEY =>
          BluetoothEventType.confirmPasskey,
        pb.BluetoothEventType.BLUETOOTH_PAIRED => BluetoothEventType.paired,
        pb.BluetoothEventType.BLUETOOTH_PAIRING_FAILED =>
          BluetoothEventType.pairingFailed,
        pb.BluetoothEventType.BLUETOOTH_PAIRING_WINDOW_CLOSED =>
          BluetoothEventType.pairingWindowClosed,
        pb.BluetoothEventType.BLUETOOTH_DEVICE_CONNECTED =>
          BluetoothEventType.deviceConnected,
        pb.BluetoothEventType.BLUETOOTH_DEVICE_DISCONNECTED =>
          BluetoothEventType.deviceDisconnected,
        pb.BluetoothEventType.BLUETOOTH_ADAPTER_UNAVAILABLE =>
          BluetoothEventType.adapterUnavailable,
        pb.BluetoothEventType.BLUETOOTH_ADAPTER_AVAILABLE =>
          BluetoothEventType.adapterAvailable,
        pb.BluetoothEventType.BLUETOOTH_ENABLED_CHANGED =>
          BluetoothEventType.enabledChanged,
        pb.BluetoothEventType.BLUETOOTH_PHONE_TRACK_CHANGED =>
          BluetoothEventType.phoneTrackChanged,
        _ => BluetoothEventType.other,
      },
      status: bluetoothStatusFromProto(event.status),
      seconds: event.seconds,
      passkey: event.passkey,
      device: event.device,
      failure: switch (event.failure) {
        pb.PairingFailure.PAIRING_FAILURE_REJECTED => PairingFailure.rejected,
        pb.PairingFailure.PAIRING_FAILURE_TIMEOUT => PairingFailure.timeout,
        pb.PairingFailure.PAIRING_FAILURE_CANCELLED => PairingFailure.cancelled,
        _ => PairingFailure.unknown,
      },
      track: phoneTrackFromProto(event.track),
    );
