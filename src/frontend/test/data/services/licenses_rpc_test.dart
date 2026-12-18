import 'dart:io';

import 'package:carnine_frontend/data/services/carnine_grpc_service.dart';
import 'package:carnine_frontend/lib/carnine.pbgrpc.dart' as pb;
import 'package:flutter_test/flutter_test.dart';
import 'package:grpc/grpc.dart';

/// The backend's side of GetLicenses (#123).
class _SystemService extends pb.SystemServiceBase {
  @override
  Future<pb.LicenseList> getLicenses(ServiceCall call, pb.Empty request) async {
    return pb.LicenseList(
      documents: [
        pb.LicenseDocument(
          package: 'carnine',
          title: 'Quellcode-Angebot (GPL/LGPL)',
          text: 'Angebot',
        ),
        pb.LicenseDocument(
          package: 'carnine-backend',
          title: 'Rust-Bibliotheken im Backend',
          text: 'MIT',
        ),
      ],
    );
  }

  // Not used here.
  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw GrpcError.unimplemented();
}

void main() {
  late Server server;
  late CarnineGrpcService backend;

  setUp(() async {
    server = Server.create(services: [_SystemService()]);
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

  test('the licences as the backend sends them, in its order', () async {
    final texts = await backend.loadLicenses();

    expect([for (final t in texts) t.package], ['carnine', 'carnine-backend']);
    expect(texts.first.title, 'Quellcode-Angebot (GPL/LGPL)');
    expect(texts.last.text, 'MIT');
  });
}
