import 'dart:async';
import 'dart:io';

import 'package:carnine_frontend/core/platform/grpc_endpoint.dart';
import 'package:carnine_frontend/features/controls/data/controls_repository.dart';
import 'package:carnine_frontend/features/controls/domain/control.dart';
import 'package:carnine_frontend/lib/carnine.pbgrpc.dart' as pb;
import 'package:flutter_test/flutter_test.dart';
import 'package:grpc/grpc.dart';
import 'package:logging/logging.dart';

/// Stand-in for the backend's `ControlService`.
class _FakeControlService extends pb.ControlServiceBase {
  final requests = <pb.SetControlStateRequest>[];
  final deadlines = <DateTime?>[];
  final states = StreamController<pb.ControlState>();
  bool streamCancelled = false;

  @override
  Future<pb.ControlList> getControls(ServiceCall call, pb.Empty request) async {
    deadlines.add(call.deadline);
    return pb.ControlList(
      controls: [
        pb.Control(
          id: 'light',
          name: 'Licht',
          type: pb.ControlType.CONTROL_TYPE_SWITCH,
        ),
        pb.Control(
          id: 'fan',
          name: 'Lüfter',
          type: pb.ControlType.CONTROL_TYPE_SLIDER,
          min: 20,
          max: 80,
        ),
        // A kind this frontend does not know.
        pb.Control(id: 'future', name: 'Neu'),
        // A slider without a usable range.
        pb.Control(
          id: 'dim',
          name: 'Dimmer',
          type: pb.ControlType.CONTROL_TYPE_SLIDER,
          min: 50,
          max: 50,
        ),
      ],
    );
  }

  @override
  Stream<pb.ControlState> streamControlStates(
    ServiceCall call,
    pb.Empty request,
  ) {
    states.onCancel = () => streamCancelled = true;
    return states.stream;
  }

  @override
  Future<pb.ControlState> setControlState(
    ServiceCall call,
    pb.SetControlStateRequest request,
  ) async {
    requests.add(request);
    deadlines.add(call.deadline);
    if (request.id == 'gone') {
      throw GrpcError.notFound('no control gone');
    }
    return pb.ControlState(
      id: request.id,
      available: true,
      on: request.hasOn() ? request.on : null,
      level: request.hasLevel() ? request.level : null,
    );
  }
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
  late _FakeControlService service;
  late Server server;
  late int port;
  late int channelsMade;
  late GrpcControlsRepository repository;

  ClientChannel channel() {
    channelsMade++;
    return ClientChannel(
      InternetAddress.loopbackIPv4,
      port: port,
      options: const ChannelOptions(credentials: ChannelCredentials.insecure()),
    );
  }

  setUp(() async {
    service = _FakeControlService();
    server = Server.create(services: [service]);
    await server.serve(address: InternetAddress.loopbackIPv4, port: 0);
    port = server.port!;
    channelsMade = 0;
    repository = GrpcControlsRepository(channelFactory: channel);
  });

  tearDown(() async {
    await repository.dispose();
    await server.shutdown();
  });

  test('loads the controls in order, unknown kinds left out', () async {
    final asked = DateTime.now();
    final controls = await repository.loadControls();

    expect(controls.map((c) => c.id), ['light', 'fan', 'dim']);
    expect(controls.map((c) => c.kind), [
      ControlKind.toggle,
      ControlKind.slider,
      ControlKind.slider,
    ]);
    expect(controls[1].min, 20);
    expect(controls[1].max, 80);
    // No usable range: 0 to 100.
    expect(controls[2].min, 0);
    expect(controls[2].max, 100);
    // Commands carry a deadline of about five seconds.
    final deadline = service.deadlines.single!;
    expect(
      deadline.difference(asked).inMilliseconds,
      inInclusiveRange(4000, 6000),
    );
  });

  test('switches and sets levels, returning the state in effect', () async {
    final on = await repository.setOn('light', on: true);
    final level = await repository.setLevel('fan', level: 42);

    expect(service.requests[0].id, 'light');
    expect(service.requests[0].on, isTrue);
    expect(service.requests[0].hasLevel(), isFalse);
    expect(service.requests[1].level, 42);
    expect(service.requests[1].hasOn(), isFalse);

    expect(on.isOn, isTrue);
    expect(on.level, isNull);
    expect(level.level, 42);
    expect(level.isOn, isNull);
    expect(service.deadlines, everyElement(isNotNull));
    // One channel for all calls.
    expect(channelsMade, 1);
  });

  test('a refused command fails with the backend error', () async {
    await expectLater(
      repository.setOn('gone', on: true),
      throwsA(
        isA<GrpcError>().having((e) => e.code, 'code', StatusCode.notFound),
      ),
    );
  });

  test('streams states, and an error ends the stream with it', () async {
    final received = <ControlValue>[];
    final error = Completer<Object>();
    repository.controlStates().listen(received.add, onError: error.complete);

    service.states
      ..add(pb.ControlState(id: 'light', available: true, on: true))
      ..add(pb.ControlState(id: 'fan', available: false, level: 10))
      ..addError(GrpcError.unavailable('relay board gone'));

    final failure = await error.future;
    expect(failure, isA<GrpcError>());
    expect(received.map((v) => v.id), ['light', 'fan']);
    expect(received[0].isOn, isTrue);
    expect(received[0].level, isNull);
    expect(received[1].isAvailable, isFalse);
    expect(received[1].level, 10);
    expect(received[1].isOn, isNull);
  });

  test('the stream ends when the backend closes it', () async {
    final done = Completer<void>();
    repository.controlStates().listen((_) {}, onDone: done.complete);
    service.states.add(pb.ControlState(id: 'light'));
    await service.states.close();
    await done.future;
  });

  test('cancelling the listener cancels the call', () async {
    final first = Completer<void>();
    final subscription = repository.controlStates().listen(
      (_) => first.isCompleted ? null : first.complete(),
    );
    service.states.add(pb.ControlState(id: 'light'));
    await first.future;
    await subscription.cancel();
    // The cancel travels to the server as a reset.
    for (var i = 0; i < 50 && !service.streamCancelled; i++) {
      await Future<void>.delayed(const Duration(milliseconds: 10));
    }
    expect(service.streamCancelled, isTrue);
  });

  test('after dispose the next call opens a new channel', () async {
    await repository.loadControls();
    await repository.dispose();
    await repository.loadControls();
    expect(channelsMade, 2);
  });

  test('a failing channel shutdown is only logged', () async {
    final records = <LogRecord>[];
    final logger = Logger.detached('ControlsTest')..level = Level.ALL;
    logger.onRecord.listen(records.add);
    final broken = GrpcControlsRepository(
      channelFactory: () => _BrokenShutdownChannel(port),
      logger: logger,
    );
    await broken.loadControls();
    await broken.dispose();
    expect(records.map((r) => r.message), [
      'Error shutting down the controls channel: Bad state: shutdown failed',
    ]);
  });

  group('without a channel factory', () {
    final original = GrpcEndpoint.environment;
    tearDown(() => GrpcEndpoint.environment = original);

    test('reaches the backend at CARNINE_TCP_ADDRESS', () async {
      GrpcEndpoint.environment = () => {
        'CARNINE_TCP_ADDRESS': '127.0.0.1:$port',
      };
      final viaEndpoint = GrpcControlsRepository();
      final controls = await viaEndpoint.loadControls();
      await viaEndpoint.dispose();
      expect(controls, hasLength(3));
    });
  });
}
