import 'dart:async';

import 'package:carnine_frontend/features/maps/data/lane_guidance_store.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/turn_by_turn_card.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/foundation.dart';
import 'package:local_map/local_map.dart';
import 'package:logging/logging.dart';

/// How and from where on the lanes before a maneuver show (#305), set in the
/// options and kept by the backend. A change shows on the map at once.
///
/// Owned by the dashboard, because the map page and the options use it.
class LaneGuidanceController extends ChangeNotifier {
  LaneGuidanceController({
    this._store,
    this.loadRetryDelays = defaultLoadRetryDelays,
    Logger? logger,
  }) : _logger = logger ?? Logger('LaneGuidanceController');

  /// What the map has when nothing was saved: small in the turn card, from
  /// 2 km on (#159).
  static const LaneGuidanceSize defaultSize = LaneGuidanceSize.small;
  static const int defaultMeters = 2000;

  /// The distances the options offer. On the motorway 500 m are about 15 s
  /// at 120 km/h.
  static const List<int> meterChoices = [500, 1000, 2000];

  /// The pauses between attempts to read the setting while the backend is
  /// not up yet (the interface can start faster than it).
  static const List<Duration> defaultLoadRetryDelays = [
    Duration(seconds: 1),
    Duration(seconds: 2),
    Duration(seconds: 5),
    Duration(seconds: 10),
    Duration(seconds: 30),
  ];

  static const _errorDuration = Duration(seconds: 4);

  final LaneGuidanceStore? _store;
  final List<Duration> loadRetryDelays;
  final Logger _logger;

  LaneGuidanceSize _size = defaultSize;
  int _meters = defaultMeters;
  bool _sizeChangedByUser = false;
  bool _metersChangedByUser = false;
  AppTextKey? _errorKey;
  Timer? _errorTimer;
  Timer? _retryTimer;
  bool _disposed = false;

  LaneGuidanceSize get size => _size;

  /// From how many meters before a maneuver the lanes show.
  int get meters => _meters;

  /// Why the last change failed, shown briefly.
  AppTextKey? get errorKey => _errorKey;

  /// The lanes stay in the turn card; otherwise they are large over the map.
  bool get lanesInCard => _size == LaneGuidanceSize.small;

  /// The lanes to show large over the map for [maneuver], [meters] ahead,
  /// or `null`: small in the card, too far, or none of them right.
  List<RoutingLane>? largeLanes(RoutingManeuver maneuver, double meters) {
    if (lanesInCard) {
      return null;
    }
    return lanesToShow(maneuver, meters, within: _meters.toDouble());
  }

  /// Reads the saved setting. While the backend is away it tries again a few
  /// times; what the user chose in the meantime is not overwritten. Without
  /// an answer the defaults stay.
  Future<void> load() async {
    final store = _store;
    if (store == null) {
      return;
    }
    for (var attempt = 0; ; attempt++) {
      try {
        final saved = await store.loadLaneGuidance();
        if (_disposed) {
          return;
        }
        final size = saved.size;
        if (!_sizeChangedByUser && size != null) {
          _size = size;
        }
        if (!_metersChangedByUser && saved.meters > 0) {
          _meters = saved.meters;
        }
        notifyListeners();
        return;
      } on Object catch (error) {
        _logger.info('The lane guidance is not available yet: $error');
        if (attempt >= loadRetryDelays.length || _disposed) {
          return;
        }
        final retry = Completer<void>();
        _retryTimer = Timer(loadRetryDelays[attempt], retry.complete);
        await retry.future;
        if (_disposed) {
          return;
        }
      }
    }
  }

  /// The user picks small or large: the map follows at once, and it is
  /// saved. If saving fails, the choice goes back.
  Future<void> setSize(LaneGuidanceSize size) async {
    _sizeChangedByUser = true;
    final previous = _size;
    if (size == previous) {
      return;
    }
    _size = size;
    notifyListeners();
    await _save(
      () async => _store?.saveLaneGuidanceSize(size),
      undo: () => _size = previous,
      what: 'size ${size.name}',
    );
  }

  /// The user picks the distance; as [setSize].
  Future<void> setMeters(int meters) async {
    _metersChangedByUser = true;
    final previous = _meters;
    if (meters == previous) {
      return;
    }
    _meters = meters;
    notifyListeners();
    await _save(
      () async => _store?.saveLaneGuidanceMeters(meters),
      undo: () => _meters = previous,
      what: '$meters m',
    );
  }

  Future<void> _save(
    Future<void> Function() save, {
    required VoidCallback undo,
    required String what,
  }) async {
    try {
      await save();
      _logger.info('Lane guidance: $what');
    } on Object catch (error) {
      _logger.warning('Saving the lane guidance ($what) failed: $error');
      if (_disposed) {
        return;
      }
      undo();
      _errorKey = AppTextKey.mediaCommandFailed;
      _errorTimer?.cancel();
      _errorTimer = Timer(_errorDuration, dismissError);
      notifyListeners();
    }
  }

  void dismissError() {
    if (_errorKey == null || _disposed) {
      return;
    }
    _errorTimer?.cancel();
    _errorKey = null;
    notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _errorTimer?.cancel();
    _retryTimer?.cancel();
    super.dispose();
  }
}
