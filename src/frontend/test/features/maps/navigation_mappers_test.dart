import 'package:carnine_frontend/features/maps/data/navigation_mappers.dart';
import 'package:carnine_frontend/features/maps/domain/navigation_failure.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/maneuver_icon.dart';
import 'package:carnine_frontend/lib/carnine.pb.dart' as pb;
import 'package:fixnum/fixnum.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:grpc/grpc.dart';

void main() {
  group('routeFromProto', () {
    test('converts SI units to the library model', () {
      final route = routeFromProto(
        pb.Route(
          geometry: [
            pb.LatLon(latitude: 50, longitude: 9),
            pb.LatLon(latitude: 50.1, longitude: 9.1),
          ],
          distanceMeters: 12345,
          durationSeconds: 600.6,
          maneuvers: [
            pb.Maneuver(
              instruction: 'Rechts abbiegen.',
              lengthMeters: 450,
              timeSeconds: 30.4,
              type: 10,
              beginShapeIndex: 1,
              streetNames: ['Lindenallee'],
            ),
          ],
        ),
      );

      expect(route.geometry, hasLength(2));
      expect(route.geometry[1].lon, 9.1);
      expect(route.distanceMeters, 12345);
      expect(route.durationSeconds, 601);
      final maneuver = route.maneuvers.single;
      expect(maneuver.lengthKm, closeTo(0.45, 1e-9));
      expect(maneuver.timeSeconds, 30);
      expect(maneuver.type, 10);
      expect(maneuver.beginShapeIndex, 1);
      expect(maneuver.streetNames, ['Lindenallee']);
      expect(maneuver.verbalAlert, isNull, reason: 'not sent');
    });

    test('carries the spoken texts for the announcements', () {
      final maneuver = routeFromProto(
        pb.Route(
          geometry: [pb.LatLon(latitude: 50, longitude: 9)],
          maneuvers: [
            pb.Maneuver(
              instruction: 'Biegen Sie rechts ab.',
              verbalAlert: 'Rechts auf Lindenallee abbiegen.',
              verbalPre:
                  'Rechts auf Lindenallee abbiegen. Dann weiter auf B 62.',
            ),
          ],
        ),
      ).maneuvers.single;

      expect(maneuver.verbalAlert, 'Rechts auf Lindenallee abbiegen.');
      expect(
        maneuver.verbalPre,
        'Rechts auf Lindenallee abbiegen. Dann weiter auf B 62.',
      );
      expect(maneuver.verbalPost, isNull);
    });

    test('passes the lanes on, the middle one right (#159)', () {
      // Festhalle/A 648: left goes, the middle is right, right is wrong.
      final lanes = routeFromProto(
        pb.Route(
          geometry: [pb.LatLon(latitude: 50, longitude: 9)],
          maneuvers: [
            pb.Maneuver(
              lanes: [
                pb.Lane(directions: 16, valid: 16),
                pb.Lane(directions: 48, active: 16),
                pb.Lane(directions: 32),
              ],
            ),
          ],
        ),
      ).maneuvers.single.lanes;

      expect(lanes, hasLength(3));
      expect([for (final l in lanes) l.active], [false, true, false]);
      expect([for (final l in lanes) l.valid], [true, true, false]);
      expect(lanes[1].indications, ['slight left', 'slight right']);
      expect(lanes[1].validIndication, 'slight left');
    });

    test('without lanes from the backend there are none', () {
      final maneuver = routeFromProto(
        pb.Route(
          geometry: [pb.LatLon(latitude: 50, longitude: 9)],
          maneuvers: [pb.Maneuver(instruction: 'Rechts abbiegen.')],
        ),
      ).maneuvers.single;

      expect(maneuver.lanes, isEmpty);
    });
  });

  group('positionFromProto', () {
    test('passes only real fixes on, optional fields stay null', () {
      final noFix = pb.PositionFix(fixState: pb.FixState.FIX_STATE_NO_FIX);
      expect(positionFromProto(noFix), isNull);

      final bare = positionFromProto(
        pb.PositionFix(
          fixState: pb.FixState.FIX_STATE_FIX,
          location: pb.LatLon(latitude: 50.4, longitude: 9.36),
        ),
      );
      expect(bare?.position.latitude, 50.4);
      expect(bare?.headingDegrees, isNull);
      expect(bare?.speedMps, isNull);
      expect(bare?.timestampUtc, isNull);
    });

    test('heading, speed and GPS time are carried over', () {
      final fix = positionFromProto(
        pb.PositionFix(
          fixState: pb.FixState.FIX_STATE_FIX,
          location: pb.LatLon(latitude: 50.4, longitude: 9.36),
          headingDegrees: 87.5,
          speedMps: 13.9,
          timestampUtcMs: Int64(1758700000000),
        ),
      );
      expect(fix?.headingDegrees, 87.5);
      expect(fix?.speedMps, 13.9);
      expect(fix?.timestampUtc?.isUtc, isTrue);
      expect(fix?.timestampUtc?.millisecondsSinceEpoch, 1758700000000);
    });
  });

  test('placeFromProto maps the place type to the library string', () {
    final place = placeFromProto(
      pb.Place(
        name: 'Alsfeld',
        location: pb.LatLon(latitude: 50.75, longitude: 9.27),
        zoom: 12,
        type: pb.PlaceType.PLACE_TYPE_TRANSPORTATION_NAME,
      ),
    );
    expect(place.type, 'transportation_name');
    expect(place.detail, isNull);
    expect(place.area, isNull);
    expect(place.zoom, 12);
  });

  test('placeFromProto keeps the area the hit belongs to', () {
    final place = placeFromProto(
      pb.Place(name: 'Hauptstraße', area: 'Alsfeld'),
    );
    expect(place.area, 'Alsfeld');
  });

  test('locationNameFromProto is null when the backend knows nothing', () {
    expect(locationNameFromProto(pb.LocationName()), isNull);
    final name = locationNameFromProto(
      pb.LocationName(street: 'Obergasse', locality: 'Alsfeld'),
    );
    expect(name?.label, 'Obergasse, Alsfeld');
    expect(name?.district, isNull);
  });

  group('navigationFailureFrom', () {
    test('ADR-021 status codes to failure kinds', () {
      expect(
        navigationFailureFrom(const GrpcError.unavailable()).kind,
        NavigationFailureKind.offline,
      );
      expect(
        navigationFailureFrom(const GrpcError.notFound('no route')).kind,
        NavigationFailureKind.notFound,
      );
      expect(
        navigationFailureFrom(const GrpcError.failedPrecondition()).kind,
        NavigationFailureKind.noPosition,
      );
      expect(
        navigationFailureFrom(
          const GrpcError.permissionDenied('trade fair mode'),
        ).kind,
        NavigationFailureKind.notAllowed,
        reason: 'an own destination in trade fair mode (#174)',
      );
      expect(
        navigationFailureFrom(const GrpcError.internal()).kind,
        NavigationFailureKind.unknown,
      );
    });

    test('transport errors count as offline', () {
      expect(
        navigationFailureFrom(Exception('socket')).kind,
        NavigationFailureKind.offline,
      );
    });
  });

  group('turn card helpers', () {
    test('maneuverIcon covers turns and destination', () {
      expect(maneuverIcon(10), Icons.turn_right);
      expect(maneuverIcon(15), Icons.turn_left);
      expect(maneuverIcon(4), Icons.flag);
      expect(maneuverIcon(null), Icons.straight);
    });
  });
}
