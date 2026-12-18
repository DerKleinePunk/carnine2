import 'dart:io';

import 'package:carnine_frontend/data/services/carnine_grpc_service.dart';
import 'package:carnine_frontend/lib/carnine.pbgrpc.dart' as pb;
import 'package:flutter_test/flutter_test.dart';
import 'package:grpc/grpc.dart';

/// The backend's side of SetPowerSupplyServiceMode (#233).
class _SystemService extends pb.SystemServiceBase {
  final List<bool> requests = [];

  @override
  Future<pb.PowerSupplyStatus> setPowerSupplyServiceMode(
    ServiceCall call,
    pb.PowerSupplyServiceModeRequest request,
  ) async {
    requests.add(request.enabled);
    return pb.PowerSupplyStatus(serviceMode: request.enabled);
  }

  // Not used here.
  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw GrpcError.unimplemented();
}

void main() {
  late _SystemService service;
  late Server server;
  late CarnineGrpcService backend;

  setUp(() async {
    service = _SystemService();
    server = Server.create(services: [service]);
    await server.serve(address: InternetAddress.loopbackIPv4, port: 0);
    final port = server.port ?? 0;
    backend = CarnineGrpcService(
      channelFactory: () => ClientChannel(
        InternetAddress.loopbackIPv4,
        port: port,
        options: const ChannelOptions(
          credentials: ChannelCredentials.insecure(),
        ),
      ),
    );
  });

  tearDown(() => server.shutdown());

  test('on for "Beenden", off at start, as the backend gets it', () async {
    await backend.setPowerSupplyServiceMode(enabled: true);
    await backend.setPowerSupplyServiceMode(enabled: false);

    expect(service.requests, [true, false]);
  });
}
