import 'package:flutter/foundation.dart';

/// Recording the drive (#35): the GPS positions go to a file in the
/// backend's `navigation.track_directory`. Only the serial source (a GPS
/// mouse) writes; the switch survives restarts, kept by the backend.
abstract interface class TrackRecording implements Listenable {
  /// A recording folder is set up; without one the switch cannot be used.
  bool get trackRecordingAvailable;

  /// The switch is on.
  bool get trackRecordingEnabled;

  /// The file written to right now; empty while nothing is written (switch
  /// off, the replay, or no position yet).
  String get trackFile;

  /// The position comes from the replay, which never writes a file.
  bool get trackFromReplay;

  /// Switches it at once. `false` when the backend did not take it.
  Future<bool> setTrackRecording({required bool enabled});
}
