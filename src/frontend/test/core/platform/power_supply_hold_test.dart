import 'dart:async';

import 'package:carnine_frontend/core/platform/power_supply_hold.dart';
import 'package:fake_async/fake_async.dart';
import 'package:flutter_test/flutter_test.dart';

/// The backend's SetPowerSupplyServiceMode, as calls in a list.
class _Backend {
  final List<bool> calls = [];
  Object? error;
  Completer<void>? gate;

  Future<void> setServiceMode({required bool enabled}) async {
    calls.add(enabled);
    await gate?.future;
    final failure = error;
    if (failure != null) {
      throw failure;
    }
  }
}

void main() {
  late _Backend backend;
  late PowerSupplyHold hold;

  setUp(() {
    backend = _Backend();
    hold = PowerSupplyHold(setServiceMode: backend.setServiceMode);
  });

  test('"Beenden" holds the supply in its service mode', () async {
    await hold.holdForExit();

    expect(backend.calls, [true]);
  });

  test('the start lets it go again', () async {
    await hold.releaseAtStart();

    expect(backend.calls, [false]);
  });

  test('a failure is only logged, either way', () async {
    backend.error = StateError('backend away');

    await expectLater(hold.holdForExit(), completes);
    await expectLater(hold.releaseAtStart(), completes);
    expect(backend.calls, [true, false]);
  });

  test('"Beenden" waits 2 s at most for an answer', () {
    fakeAsync((async) {
      backend.gate = Completer<void>();
      var done = false;
      unawaited(hold.holdForExit().then((_) => done = true));

      async.elapse(const Duration(milliseconds: 1900));
      expect(done, isFalse);
      async.elapse(const Duration(milliseconds: 200));
      expect(done, isTrue);
    });
  });
}
