/// How the lanes before a maneuver are shown (#305): small at the bottom of
/// the turn card, or large over the map.
enum LaneGuidanceSize { small, large }

/// The saved lane guidance; `null` and 0 where nothing was saved, then the
/// defaults apply.
class LaneGuidanceSetting {
  const LaneGuidanceSetting({this.size, this.meters = 0});

  final LaneGuidanceSize? size;

  /// From how many meters before a maneuver the lanes show.
  final int meters;
}

/// Where the lane guidance is kept: `UiState.lane_guidance_style` and
/// `UiState.lane_guidance_meters` in the backend (#304). The frontend stores
/// nothing itself.
abstract interface class LaneGuidanceStore {
  Future<LaneGuidanceSetting> loadLaneGuidance();

  Future<void> saveLaneGuidanceSize(LaneGuidanceSize size);

  /// The backend refuses below 200 and above 5000.
  Future<void> saveLaneGuidanceMeters(int meters);
}
