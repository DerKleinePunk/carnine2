import 'dart:async';

import 'package:carnine_frontend/features/maps/data/lane_guidance_store.dart';
import 'package:carnine_frontend/features/maps/presentation/lane_guidance_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:local_map/local_map.dart';

class _FakeStore implements LaneGuidanceStore {
  LaneGuidanceSetting saved = const LaneGuidanceSetting();
  int loadFailures = 0;
  Object? saveError;
  Completer<void>? loadGate;
  final List<Object> saves = [];

  @override
  Future<LaneGuidanceSetting> loadLaneGuidance() async {
    await loadGate?.future;
    if (loadFailures > 0) {
      loadFailures--;
      throw StateError('backend away');
    }
    return saved;
  }

  @override
  Future<void> saveLaneGuidanceSize(LaneGuidanceSize size) async {
    final error = saveError;
    if (error != null) throw error;
    saves.add(size);
  }

  @override
  Future<void> saveLaneGuidanceMeters(int meters) async {
    final error = saveError;
    if (error != null) throw error;
    saves.add(meters);
  }
}

/// Festhalle/A 648: the middle lane is right.
final _lanes = [
  RoutingLane.fromMasks(directions: 16, valid: 16),
  RoutingLane.fromMasks(directions: 48, active: 16),
  RoutingLane.fromMasks(directions: 32),
];

final _maneuver = RoutingManeuver(
  instruction: 'Leicht links in Richtung Festhalle.',
  lengthKm: 1,
  timeSeconds: 40,
  type: 16,
  streetNames: const ['A 648'],
  lanes: _lanes,
);

void main() {
  late _FakeStore store;

  LaneGuidanceController create({LaneGuidanceStore? withStore}) {
    final controller = LaneGuidanceController(
      store: withStore,
      loadRetryDelays: const [Duration.zero, Duration.zero],
    );
    addTearDown(controller.dispose);
    return controller;
  }

  setUp(() => store = _FakeStore());

  group('the lane guidance (#305)', () {
    test('without anything saved: small in the card from 2 km on', () async {
      final controller = create(withStore: store);
      await controller.load();

      expect(controller.size, LaneGuidanceSize.small);
      expect(controller.meters, 2000);
      expect(controller.lanesInCard, isTrue);
      expect(controller.largeLanes(_maneuver, 500), isNull);
    });

    test('what was saved comes back after a restart', () async {
      store.saved = const LaneGuidanceSetting(
        size: LaneGuidanceSize.large,
        meters: 1000,
      );
      final controller = create(withStore: store);
      await controller.load();

      expect(controller.size, LaneGuidanceSize.large);
      expect(controller.meters, 1000);
      expect(controller.lanesInCard, isFalse);
    });

    test('a backend that is not up yet is asked again', () async {
      store
        ..loadFailures = 2
        ..saved = const LaneGuidanceSetting(meters: 500);
      final controller = create(withStore: store);
      await controller.load();

      expect(controller.meters, 500);
    });

    test('a choice made while loading is not overwritten', () async {
      store
        ..loadGate = Completer<void>()
        ..saved = const LaneGuidanceSetting(
          size: LaneGuidanceSize.small,
          meters: 500,
        );
      final controller = create(withStore: store);
      final loading = controller.load();

      await controller.setSize(LaneGuidanceSize.large);
      store.loadGate?.complete();
      await loading;

      expect(controller.size, LaneGuidanceSize.large);
      expect(controller.meters, 500, reason: 'not touched by the user');
    });

    test('a choice is saved and shows at once', () async {
      final controller = create(withStore: store);
      var notified = 0;
      controller.addListener(() => notified++);

      await controller.setSize(LaneGuidanceSize.large);
      await controller.setMeters(1000);

      expect(store.saves, [LaneGuidanceSize.large, 1000]);
      expect(notified, 2);
      expect(controller.size, LaneGuidanceSize.large);
      expect(controller.meters, 1000);
    });

    test('the same choice again saves nothing', () async {
      final controller = create(withStore: store);
      await controller.setMeters(2000);
      await controller.setSize(LaneGuidanceSize.small);

      expect(store.saves, isEmpty);
    });

    test('if saving fails the choice goes back, with a note', () async {
      store.saveError = StateError('refused');
      final controller = create(withStore: store);

      await controller.setSize(LaneGuidanceSize.large);
      await controller.setMeters(500);

      expect(controller.size, LaneGuidanceSize.small);
      expect(controller.meters, 2000);
      expect(controller.errorKey, AppTextKey.mediaCommandFailed);
      controller.dismissError();
      expect(controller.errorKey, isNull);
    });

    test('without a store (tests) the choice still works', () async {
      final controller = create();
      await controller.load();
      await controller.setSize(LaneGuidanceSize.large);

      expect(controller.size, LaneGuidanceSize.large);
    });
  });

  group('which lanes show large over the map (#305)', () {
    test('large: within the distance chosen', () async {
      final controller = create(withStore: store);
      await controller.setSize(LaneGuidanceSize.large);
      await controller.setMeters(1000);

      expect(controller.largeLanes(_maneuver, 1000), _lanes);
      expect(controller.largeLanes(_maneuver, 1200), isNull);
    });

    test('small: never over the map', () async {
      final controller = create(withStore: store);
      await controller.setMeters(1000);

      expect(controller.largeLanes(_maneuver, 300), isNull);
    });
  });
}
