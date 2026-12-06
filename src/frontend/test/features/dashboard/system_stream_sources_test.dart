import 'dart:async';
import 'dart:io';

import 'package:carnine_frontend/core/platform/grpc_endpoint.dart';
import 'package:carnine_frontend/features/dashboard/data/cpu_temperature_source.dart';
import 'package:carnine_frontend/features/dashboard/data/reverse_gear_source.dart';
import 'package:carnine_frontend/features/dashboard/data/thermal_status_source.dart';
import 'package:carnine_frontend/lib/carnine.pbgrpc.dart' as pb;
import 'package:flutter_test/flutter_test.dart';
import 'package:grpc/grpc.dart';
import 'package:logging/logging.dart';

/// A backend that restarts twice. Per stream, connection 1 sends one message
/// and ends; connection 2 ends at once (the retry during the outage fails);
/// connection 3 sends one message and ends (back, then the second outage);
/// connection 4 sends one message and stays open.
class _RestartingSystemService extends pb.SystemServiceBase {
  final hold = Completer<void>();
  final connections = <String, int>{};

  Stream<T> _stream<T>(String name, List<T> messages) async* {
    final n = connections[name] = (connections[name] ?? 0) + 1;
    switch (n) {
      case 1:
        yield messages[0];
      case 2:
        break;
      case 3:
        yield messages[1];
      default:
        yield messages[2];
        await hold.future;
    }
  }

  @override
  Stream<pb.SystemMetrics> streamSystemMetrics(
    ServiceCall call,
    pb.Empty request,
  ) => _stream('metrics', [
    pb.SystemMetrics(cpuTemperatureCelsius: 51.5),
    pb.SystemMetrics(),
    pb.SystemMetrics(cpuTemperatureCelsius: 49),
  ]);

  @override
  Stream<pb.ThermalStatus> streamThermalStatus(
    ServiceCall call,
    pb.Empty request,
  ) => _stream('thermal', [
    pb.ThermalStatus(overheated: true, cpuTemperatureCelsius: 86),
    pb.ThermalStatus(overheated: false),
    pb.ThermalStatus(overheated: true, cpuTemperatureCelsius: 88),
  ]);

  @override
  Stream<pb.ReverseGearStatus> streamReverseGear(
    ServiceCall call,
    pb.Empty request,
  ) => _stream('reverse', [
    pb.ReverseGearStatus(
      configured: true,
      gear: pb.ReverseGear.REVERSE_GEAR_IN,
    ),
    pb.ReverseGearStatus(
      configured: true,
      gear: pb.ReverseGear.REVERSE_GEAR_OUT,
    ),
    pb.ReverseGearStatus(),
  ]);

  // Not used here.
  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw GrpcError.unimplemented();
}

/// A channel whose shutdown fails, to see that dispose swallows it.
class _BrokenShutdownChannel extends ClientChannel {
  _BrokenShutdownChannel(int port)
    : super(
        InternetAddress.loopbackIPv4,
        port: port,
        options: const ChannelOptions(
          credentials: ChannelCredentials.insecure(),
        ),
      );

  @override
  Future<void> shutdown() async {
    await super.shutdown();
    throw StateError('shutdown failed');
  }
}

void main() {
  late _RestartingSystemService service;
  late Server server;
  late int port;
  late List<LogRecord> records;
  late Logger logger;
  late List<ClientChannel> channels;

  ClientChannel channel() {
    final channel = ClientChannel(
      InternetAddress.loopbackIPv4,
      port: port,
      options: const ChannelOptions(credentials: ChannelCredentials.insecure()),
    );
    channels.add(channel);
    return channel;
  }

  setUp(() async {
    service = _RestartingSystemService();
    server = Server.create(services: [service]);
    await server.serve(address: InternetAddress.loopbackIPv4, port: 0);
    port = server.port!;
    records = [];
    channels = [];
    logger = Logger.detached('SystemSourcesTest')..level = Level.ALL;
    logger.onRecord.listen(records.add);
  });

  tearDown(() async {
    if (!service.hold.isCompleted) {
      service.hold.complete();
    }
    await server.shutdown();
  });

  List<String> logged(Level level) => [
    for (final r in records)
      if (r.level == level) r.message,
  ];

  const retry = Duration(milliseconds: 20);

  // Two outages, the first with a failed retry: each outage is logged once
  // when it starts and once when the stream is back, and every retry gets a
  // fresh channel.
  test('CPU temperature: reconnects, logs each outage once', () async {
    final source = GrpcCpuTemperatureSource(
      channelFactory: channel,
      retryDelay: retry,
      logger: logger,
    );
    final temperatures = await source.temperatures.take(3).toList();
    await source.dispose();

    // The second sample has no reading: the board has no thermal zone.
    expect(temperatures, [51.5, null, 49]);
    expect(service.connections['metrics'], 4);
    expect(logged(Level.WARNING), [
      'System metrics stream lost, retrying: stream closed',
      'System metrics stream lost, retrying: stream closed',
    ]);
    expect(logged(Level.INFO), [
      'System metrics stream back',
      'System metrics stream back',
    ]);
    expect(channels, hasLength(4));
  });

  test('thermal status: reconnects, logs each outage once', () async {
    final source = GrpcThermalStatusSource(
      channelFactory: channel,
      retryDelay: retry,
      logger: logger,
    );
    final statuses = await source.statuses.take(3).toList();
    await source.dispose();

    expect(statuses.map((s) => s.overheated), [true, false, true]);
    expect(statuses.map((s) => s.cpuCelsius), [86, null, 88]);
    expect(service.connections['thermal'], 4);
    expect(logged(Level.WARNING), [
      'Thermal status stream lost, retrying: stream closed',
      'Thermal status stream lost, retrying: stream closed',
    ]);
    expect(logged(Level.INFO), [
      'Thermal status stream back',
      'Thermal status stream back',
    ]);
    expect(channels, hasLength(4));
  });

  test('reverse gear: reconnects, logs each outage once', () async {
    final source = GrpcReverseGearSource(
      channelFactory: channel,
      retryDelay: retry,
      logger: logger,
    );
    final statuses = await source.statuses.take(3).toList();
    await source.dispose();

    expect(statuses.map((s) => s.gear), [
      ReverseGear.engaged,
      ReverseGear.out,
      ReverseGear.unknown,
    ]);
    // Without a configured source the status is "none".
    expect(statuses.last.configured, isFalse);
    expect(service.connections['reverse'], 4);
    expect(logged(Level.WARNING), [
      'Reverse gear stream lost, retrying: stream closed',
      'Reverse gear stream lost, retrying: stream closed',
    ]);
    expect(logged(Level.INFO), [
      'Reverse gear stream back',
      'Reverse gear stream back',
    ]);
    expect(channels, hasLength(4));
  });

  group('a failing channel shutdown is only logged', () {
    test('CPU temperature', () async {
      final source = GrpcCpuTemperatureSource(
        channelFactory: () => _BrokenShutdownChannel(port),
        logger: logger,
      );
      await source.temperatures.first;
      await source.dispose();
      expect(logged(Level.FINE), [
        'Error shutting down the system metrics channel: '
            'Bad state: shutdown failed',
      ]);
    });

    test('thermal status', () async {
      final source = GrpcThermalStatusSource(
        channelFactory: () => _BrokenShutdownChannel(port),
        logger: logger,
      );
      await source.statuses.first;
      await source.dispose();
      expect(logged(Level.FINE), [
        'Error shutting down the thermal status channel: '
            'Bad state: shutdown failed',
      ]);
    });

    test('reverse gear', () async {
      final source = GrpcReverseGearSource(
        channelFactory: () => _BrokenShutdownChannel(port),
        logger: logger,
      );
      await source.statuses.first;
      await source.dispose();
      expect(logged(Level.FINE), [
        'Error shutting down the reverse gear channel: '
            'Bad state: shutdown failed',
      ]);
    });
  });

  group('without a channel factory the sources use GrpcEndpoint', () {
    final original = GrpcEndpoint.environment;
    setUp(() {
      GrpcEndpoint.environment = () => {
        'CARNINE_TCP_ADDRESS': '127.0.0.1:$port',
      };
    });
    tearDown(() => GrpcEndpoint.environment = original);

    test('and reach the backend at CARNINE_TCP_ADDRESS', () async {
      final cpu = GrpcCpuTemperatureSource(logger: logger);
      final thermal = GrpcThermalStatusSource(logger: logger);
      final reverse = GrpcReverseGearSource(logger: logger);

      expect(await cpu.temperatures.first, 51.5);
      expect((await thermal.statuses.first).overheated, isTrue);
      expect((await reverse.statuses.first).gear, ReverseGear.engaged);

      await cpu.dispose();
      await thermal.dispose();
      await reverse.dispose();
    });
  });
}
