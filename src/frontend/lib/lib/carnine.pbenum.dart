// This is a generated file - do not edit.
//
// Generated from carnine.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports

import 'dart:core' as $core;

import 'package:protobuf/protobuf.dart' as $pb;

class UpdateState extends $pb.ProtobufEnum {
  static const UpdateState UPDATE_STATE_UNSPECIFIED =
      UpdateState._(0, _omitEnumNames ? '' : 'UPDATE_STATE_UNSPECIFIED');

  /// [update] enabled is off.
  static const UpdateState UPDATE_STATE_DISABLED =
      UpdateState._(1, _omitEnumNames ? '' : 'UPDATE_STATE_DISABLED');

  /// Not checked yet.
  static const UpdateState UPDATE_STATE_IDLE =
      UpdateState._(2, _omitEnumNames ? '' : 'UPDATE_STATE_IDLE');
  static const UpdateState UPDATE_STATE_CHECKING =
      UpdateState._(3, _omitEnumNames ? '' : 'UPDATE_STATE_CHECKING');
  static const UpdateState UPDATE_STATE_UP_TO_DATE =
      UpdateState._(4, _omitEnumNames ? '' : 'UPDATE_STATE_UP_TO_DATE');

  /// available_version can be downloaded.
  static const UpdateState UPDATE_STATE_AVAILABLE =
      UpdateState._(5, _omitEnumNames ? '' : 'UPDATE_STATE_AVAILABLE');

  /// Could not check, or the newest release cannot be used; see problem.
  static const UpdateState UPDATE_STATE_UNAVAILABLE =
      UpdateState._(6, _omitEnumNames ? '' : 'UPDATE_STATE_UNAVAILABLE');
  static const UpdateState UPDATE_STATE_DOWNLOADING =
      UpdateState._(7, _omitEnumNames ? '' : 'UPDATE_STATE_DOWNLOADING');

  /// Downloaded and verified, ready to install.
  static const UpdateState UPDATE_STATE_READY =
      UpdateState._(8, _omitEnumNames ? '' : 'UPDATE_STATE_READY');
  static const UpdateState UPDATE_STATE_INSTALLING =
      UpdateState._(9, _omitEnumNames ? '' : 'UPDATE_STATE_INSTALLING');

  /// The last install succeeded; installed_version is the new one.
  static const UpdateState UPDATE_STATE_INSTALLED =
      UpdateState._(10, _omitEnumNames ? '' : 'UPDATE_STATE_INSTALLED');
  static const UpdateState UPDATE_STATE_FAILED =
      UpdateState._(11, _omitEnumNames ? '' : 'UPDATE_STATE_FAILED');

  static const $core.List<UpdateState> values = <UpdateState>[
    UPDATE_STATE_UNSPECIFIED,
    UPDATE_STATE_DISABLED,
    UPDATE_STATE_IDLE,
    UPDATE_STATE_CHECKING,
    UPDATE_STATE_UP_TO_DATE,
    UPDATE_STATE_AVAILABLE,
    UPDATE_STATE_UNAVAILABLE,
    UPDATE_STATE_DOWNLOADING,
    UPDATE_STATE_READY,
    UPDATE_STATE_INSTALLING,
    UPDATE_STATE_INSTALLED,
    UPDATE_STATE_FAILED,
  ];

  static final $core.List<UpdateState?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 11);
  static UpdateState? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const UpdateState._(super.value, super.name);
}

/// Why something did not work, for a text in the UI's language. detail has
/// the technical reason in English.
class UpdateProblem extends $pb.ProtobufEnum {
  static const UpdateProblem UPDATE_PROBLEM_NONE =
      UpdateProblem._(0, _omitEnumNames ? '' : 'UPDATE_PROBLEM_NONE');
  static const UpdateProblem UPDATE_PROBLEM_NO_NETWORK =
      UpdateProblem._(1, _omitEnumNames ? '' : 'UPDATE_PROBLEM_NO_NETWORK');

  /// The server's certificate looks expired or not yet valid: the clock.
  static const UpdateProblem UPDATE_PROBLEM_CLOCK =
      UpdateProblem._(2, _omitEnumNames ? '' : 'UPDATE_PROBLEM_CLOCK');

  /// The newest release is not signed yet.
  static const UpdateProblem UPDATE_PROBLEM_NOT_SIGNED =
      UpdateProblem._(3, _omitEnumNames ? '' : 'UPDATE_PROBLEM_NOT_SIGNED');

  /// Signature or checksum wrong; nothing of it is installed.
  static const UpdateProblem UPDATE_PROBLEM_BAD_SIGNATURE =
      UpdateProblem._(4, _omitEnumNames ? '' : 'UPDATE_PROBLEM_BAD_SIGNATURE');

  /// The server answered, but not as expected.
  static const UpdateProblem UPDATE_PROBLEM_SERVER =
      UpdateProblem._(5, _omitEnumNames ? '' : 'UPDATE_PROBLEM_SERVER');

  /// The device has no update keys.
  static const UpdateProblem UPDATE_PROBLEM_NO_KEYS =
      UpdateProblem._(6, _omitEnumNames ? '' : 'UPDATE_PROBLEM_NO_KEYS');

  /// Writing the download failed (disk full).
  static const UpdateProblem UPDATE_PROBLEM_STORAGE =
      UpdateProblem._(7, _omitEnumNames ? '' : 'UPDATE_PROBLEM_STORAGE');

  /// Not now: the car moves, or a check or download is running.
  static const UpdateProblem UPDATE_PROBLEM_NOT_NOW =
      UpdateProblem._(8, _omitEnumNames ? '' : 'UPDATE_PROBLEM_NOT_NOW');

  /// Installing failed; detail has the end of apt's output.
  static const UpdateProblem UPDATE_PROBLEM_INSTALL =
      UpdateProblem._(9, _omitEnumNames ? '' : 'UPDATE_PROBLEM_INSTALL');

  static const $core.List<UpdateProblem> values = <UpdateProblem>[
    UPDATE_PROBLEM_NONE,
    UPDATE_PROBLEM_NO_NETWORK,
    UPDATE_PROBLEM_CLOCK,
    UPDATE_PROBLEM_NOT_SIGNED,
    UPDATE_PROBLEM_BAD_SIGNATURE,
    UPDATE_PROBLEM_SERVER,
    UPDATE_PROBLEM_NO_KEYS,
    UPDATE_PROBLEM_STORAGE,
    UPDATE_PROBLEM_NOT_NOW,
    UPDATE_PROBLEM_INSTALL,
  ];

  static final $core.List<UpdateProblem?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 9);
  static UpdateProblem? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const UpdateProblem._(super.value, super.name);
}

class ReverseGearSourceKind extends $pb.ProtobufEnum {
  static const ReverseGearSourceKind REVERSE_GEAR_SOURCE_UNSPECIFIED =
      ReverseGearSourceKind._(
          0, _omitEnumNames ? '' : 'REVERSE_GEAR_SOURCE_UNSPECIFIED');
  static const ReverseGearSourceKind REVERSE_GEAR_SOURCE_NONE =
      ReverseGearSourceKind._(
          1, _omitEnumNames ? '' : 'REVERSE_GEAR_SOURCE_NONE');
  static const ReverseGearSourceKind REVERSE_GEAR_SOURCE_GPIO =
      ReverseGearSourceKind._(
          2, _omitEnumNames ? '' : 'REVERSE_GEAR_SOURCE_GPIO');
  static const ReverseGearSourceKind REVERSE_GEAR_SOURCE_DEMO =
      ReverseGearSourceKind._(
          3, _omitEnumNames ? '' : 'REVERSE_GEAR_SOURCE_DEMO');
  static const ReverseGearSourceKind REVERSE_GEAR_SOURCE_CAN =
      ReverseGearSourceKind._(
          4, _omitEnumNames ? '' : 'REVERSE_GEAR_SOURCE_CAN');

  static const $core.List<ReverseGearSourceKind> values =
      <ReverseGearSourceKind>[
    REVERSE_GEAR_SOURCE_UNSPECIFIED,
    REVERSE_GEAR_SOURCE_NONE,
    REVERSE_GEAR_SOURCE_GPIO,
    REVERSE_GEAR_SOURCE_DEMO,
    REVERSE_GEAR_SOURCE_CAN,
  ];

  static final $core.List<ReverseGearSourceKind?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 4);
  static ReverseGearSourceKind? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const ReverseGearSourceKind._(super.value, super.name);
}

class ReverseGear extends $pb.ProtobufEnum {
  static const ReverseGear REVERSE_GEAR_UNSPECIFIED =
      ReverseGear._(0, _omitEnumNames ? '' : 'REVERSE_GEAR_UNSPECIFIED');
  static const ReverseGear REVERSE_GEAR_UNKNOWN =
      ReverseGear._(1, _omitEnumNames ? '' : 'REVERSE_GEAR_UNKNOWN');
  static const ReverseGear REVERSE_GEAR_OUT =
      ReverseGear._(2, _omitEnumNames ? '' : 'REVERSE_GEAR_OUT');
  static const ReverseGear REVERSE_GEAR_IN =
      ReverseGear._(3, _omitEnumNames ? '' : 'REVERSE_GEAR_IN');

  static const $core.List<ReverseGear> values = <ReverseGear>[
    REVERSE_GEAR_UNSPECIFIED,
    REVERSE_GEAR_UNKNOWN,
    REVERSE_GEAR_OUT,
    REVERSE_GEAR_IN,
  ];

  static final $core.List<ReverseGear?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static ReverseGear? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const ReverseGear._(super.value, super.name);
}

/// Where the lanes before a maneuver are shown (#304).
class LaneGuidanceStyle extends $pb.ProtobufEnum {
  /// Never saved: the frontend's default, small in the turn card.
  static const LaneGuidanceStyle LANE_GUIDANCE_STYLE_UNSPECIFIED =
      LaneGuidanceStyle._(
          0, _omitEnumNames ? '' : 'LANE_GUIDANCE_STYLE_UNSPECIFIED');

  /// Small, at the bottom of the turn card.
  static const LaneGuidanceStyle LANE_GUIDANCE_STYLE_BANNER =
      LaneGuidanceStyle._(
          1, _omitEnumNames ? '' : 'LANE_GUIDANCE_STYLE_BANNER');

  /// Large, over the map.
  static const LaneGuidanceStyle LANE_GUIDANCE_STYLE_LARGE =
      LaneGuidanceStyle._(2, _omitEnumNames ? '' : 'LANE_GUIDANCE_STYLE_LARGE');

  static const $core.List<LaneGuidanceStyle> values = <LaneGuidanceStyle>[
    LANE_GUIDANCE_STYLE_UNSPECIFIED,
    LANE_GUIDANCE_STYLE_BANNER,
    LANE_GUIDANCE_STYLE_LARGE,
  ];

  static final $core.List<LaneGuidanceStyle?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 2);
  static LaneGuidanceStyle? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const LaneGuidanceStyle._(super.value, super.name);
}

class LibraryEventType extends $pb.ProtobufEnum {
  static const LibraryEventType LIBRARY_EVENT_TYPE_UNSPECIFIED =
      LibraryEventType._(
          0, _omitEnumNames ? '' : 'LIBRARY_EVENT_TYPE_UNSPECIFIED');
  static const LibraryEventType LIBRARY_SCAN_STARTED =
      LibraryEventType._(1, _omitEnumNames ? '' : 'LIBRARY_SCAN_STARTED');
  static const LibraryEventType LIBRARY_PROGRESS =
      LibraryEventType._(2, _omitEnumNames ? '' : 'LIBRARY_PROGRESS');
  static const LibraryEventType LIBRARY_ERROR =
      LibraryEventType._(3, _omitEnumNames ? '' : 'LIBRARY_ERROR');
  static const LibraryEventType LIBRARY_SCAN_COMPLETED =
      LibraryEventType._(4, _omitEnumNames ? '' : 'LIBRARY_SCAN_COMPLETED');
  static const LibraryEventType LIBRARY_MUSIC_FOUND =
      LibraryEventType._(5, _omitEnumNames ? '' : 'LIBRARY_MUSIC_FOUND');
  static const LibraryEventType LIBRARY_IMPORT_STARTED =
      LibraryEventType._(6, _omitEnumNames ? '' : 'LIBRARY_IMPORT_STARTED');
  static const LibraryEventType LIBRARY_IMPORT_PROGRESS =
      LibraryEventType._(7, _omitEnumNames ? '' : 'LIBRARY_IMPORT_PROGRESS');
  static const LibraryEventType LIBRARY_IMPORT_COMPLETED =
      LibraryEventType._(8, _omitEnumNames ? '' : 'LIBRARY_IMPORT_COMPLETED');
  static const LibraryEventType PLAYLIST_CREATED =
      LibraryEventType._(9, _omitEnumNames ? '' : 'PLAYLIST_CREATED');
  static const LibraryEventType PLAYLIST_ENTRY_ADDED =
      LibraryEventType._(10, _omitEnumNames ? '' : 'PLAYLIST_ENTRY_ADDED');

  /// A volume announced with LIBRARY_MUSIC_FOUND is no longer mounted;
  /// source_path names it.
  static const LibraryEventType LIBRARY_MUSIC_GONE =
      LibraryEventType._(11, _omitEnumNames ? '' : 'LIBRARY_MUSIC_GONE');

  /// ffprobe/ffmpeg cannot be started: scans import file names only, without
  /// artist, duration and cover. Sent after LIBRARY_SCAN_STARTED, and replayed
  /// to new subscribers while the last check failed.
  static const LibraryEventType LIBRARY_METADATA_TOOL_MISSING =
      LibraryEventType._(
          12, _omitEnumNames ? '' : 'LIBRARY_METADATA_TOOL_MISSING');

  /// playlist_id and the new playlist_name.
  static const LibraryEventType PLAYLIST_RENAMED =
      LibraryEventType._(13, _omitEnumNames ? '' : 'PLAYLIST_RENAMED');

  /// playlist_id names the playlist that is gone.
  static const LibraryEventType PLAYLIST_DELETED =
      LibraryEventType._(14, _omitEnumNames ? '' : 'PLAYLIST_DELETED');

  /// playlist_id names the playlist that lost an entry.
  static const LibraryEventType PLAYLIST_ENTRY_REMOVED =
      LibraryEventType._(15, _omitEnumNames ? '' : 'PLAYLIST_ENTRY_REMOVED');

  static const $core.List<LibraryEventType> values = <LibraryEventType>[
    LIBRARY_EVENT_TYPE_UNSPECIFIED,
    LIBRARY_SCAN_STARTED,
    LIBRARY_PROGRESS,
    LIBRARY_ERROR,
    LIBRARY_SCAN_COMPLETED,
    LIBRARY_MUSIC_FOUND,
    LIBRARY_IMPORT_STARTED,
    LIBRARY_IMPORT_PROGRESS,
    LIBRARY_IMPORT_COMPLETED,
    PLAYLIST_CREATED,
    PLAYLIST_ENTRY_ADDED,
    LIBRARY_MUSIC_GONE,
    LIBRARY_METADATA_TOOL_MISSING,
    PLAYLIST_RENAMED,
    PLAYLIST_DELETED,
    PLAYLIST_ENTRY_REMOVED,
  ];

  static final $core.List<LibraryEventType?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 15);
  static LibraryEventType? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const LibraryEventType._(super.value, super.name);
}

class PlaybackSource extends $pb.ProtobufEnum {
  static const PlaybackSource PLAYBACK_SOURCE_UNSPECIFIED =
      PlaybackSource._(0, _omitEnumNames ? '' : 'PLAYBACK_SOURCE_UNSPECIFIED');
  static const PlaybackSource PLAYBACK_SOURCE_LIBRARY =
      PlaybackSource._(1, _omitEnumNames ? '' : 'PLAYBACK_SOURCE_LIBRARY');
  static const PlaybackSource PLAYBACK_SOURCE_PHONE =
      PlaybackSource._(2, _omitEnumNames ? '' : 'PLAYBACK_SOURCE_PHONE');

  static const $core.List<PlaybackSource> values = <PlaybackSource>[
    PLAYBACK_SOURCE_UNSPECIFIED,
    PLAYBACK_SOURCE_LIBRARY,
    PLAYBACK_SOURCE_PHONE,
  ];

  static final $core.List<PlaybackSource?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 2);
  static PlaybackSource? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PlaybackSource._(super.value, super.name);
}

class PlayerEventType extends $pb.ProtobufEnum {
  static const PlayerEventType PLAYER_EVENT_TYPE_UNSPECIFIED =
      PlayerEventType._(
          0, _omitEnumNames ? '' : 'PLAYER_EVENT_TYPE_UNSPECIFIED');
  static const PlayerEventType PLAYER_SNAPSHOT =
      PlayerEventType._(1, _omitEnumNames ? '' : 'PLAYER_SNAPSHOT');
  static const PlayerEventType PLAYER_POSITION_CHANGED =
      PlayerEventType._(2, _omitEnumNames ? '' : 'PLAYER_POSITION_CHANGED');
  static const PlayerEventType PLAYER_PLAYBACK_STARTED =
      PlayerEventType._(3, _omitEnumNames ? '' : 'PLAYER_PLAYBACK_STARTED');
  static const PlayerEventType PLAYER_RESUMED =
      PlayerEventType._(4, _omitEnumNames ? '' : 'PLAYER_RESUMED');
  static const PlayerEventType PLAYER_PAUSED =
      PlayerEventType._(5, _omitEnumNames ? '' : 'PLAYER_PAUSED');
  static const PlayerEventType PLAYER_STOPPED =
      PlayerEventType._(6, _omitEnumNames ? '' : 'PLAYER_STOPPED');
  static const PlayerEventType PLAYER_TRACK_CHANGED =
      PlayerEventType._(7, _omitEnumNames ? '' : 'PLAYER_TRACK_CHANGED');
  static const PlayerEventType PLAYER_ERROR =
      PlayerEventType._(8, _omitEnumNames ? '' : 'PLAYER_ERROR');
  static const PlayerEventType PLAYER_QUEUE_FINISHED =
      PlayerEventType._(9, _omitEnumNames ? '' : 'PLAYER_QUEUE_FINISHED');

  static const $core.List<PlayerEventType> values = <PlayerEventType>[
    PLAYER_EVENT_TYPE_UNSPECIFIED,
    PLAYER_SNAPSHOT,
    PLAYER_POSITION_CHANGED,
    PLAYER_PLAYBACK_STARTED,
    PLAYER_RESUMED,
    PLAYER_PAUSED,
    PLAYER_STOPPED,
    PLAYER_TRACK_CHANGED,
    PLAYER_ERROR,
    PLAYER_QUEUE_FINISHED,
  ];

  static final $core.List<PlayerEventType?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 9);
  static PlayerEventType? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PlayerEventType._(super.value, super.name);
}

class RepeatMode extends $pb.ProtobufEnum {
  static const RepeatMode REPEAT_MODE_UNSPECIFIED =
      RepeatMode._(0, _omitEnumNames ? '' : 'REPEAT_MODE_UNSPECIFIED');
  static const RepeatMode REPEAT_OFF =
      RepeatMode._(1, _omitEnumNames ? '' : 'REPEAT_OFF');
  static const RepeatMode REPEAT_QUEUE =
      RepeatMode._(2, _omitEnumNames ? '' : 'REPEAT_QUEUE');
  static const RepeatMode REPEAT_TRACK =
      RepeatMode._(3, _omitEnumNames ? '' : 'REPEAT_TRACK');

  static const $core.List<RepeatMode> values = <RepeatMode>[
    REPEAT_MODE_UNSPECIFIED,
    REPEAT_OFF,
    REPEAT_QUEUE,
    REPEAT_TRACK,
  ];

  static final $core.List<RepeatMode?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static RepeatMode? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const RepeatMode._(super.value, super.name);
}

class AudioEventType extends $pb.ProtobufEnum {
  static const AudioEventType AUDIO_EVENT_TYPE_UNSPECIFIED =
      AudioEventType._(0, _omitEnumNames ? '' : 'AUDIO_EVENT_TYPE_UNSPECIFIED');
  static const AudioEventType AUDIO_READY =
      AudioEventType._(1, _omitEnumNames ? '' : 'AUDIO_READY');
  static const AudioEventType AUDIO_SOURCE_STARTED =
      AudioEventType._(2, _omitEnumNames ? '' : 'AUDIO_SOURCE_STARTED');
  static const AudioEventType AUDIO_SOURCE_PAUSE_REQUESTED =
      AudioEventType._(3, _omitEnumNames ? '' : 'AUDIO_SOURCE_PAUSE_REQUESTED');
  static const AudioEventType AUDIO_SOURCE_RESUME_REQUESTED = AudioEventType._(
      4, _omitEnumNames ? '' : 'AUDIO_SOURCE_RESUME_REQUESTED');
  static const AudioEventType AUDIO_SOURCE_STOP_REQUESTED =
      AudioEventType._(5, _omitEnumNames ? '' : 'AUDIO_SOURCE_STOP_REQUESTED');
  static const AudioEventType AUDIO_DECODER_STOPPED =
      AudioEventType._(6, _omitEnumNames ? '' : 'AUDIO_DECODER_STOPPED');
  static const AudioEventType AUDIO_SOURCE_REMOVED =
      AudioEventType._(7, _omitEnumNames ? '' : 'AUDIO_SOURCE_REMOVED');
  static const AudioEventType AUDIO_DEVICE_CHANGED =
      AudioEventType._(8, _omitEnumNames ? '' : 'AUDIO_DEVICE_CHANGED');
  static const AudioEventType AUDIO_ERROR =
      AudioEventType._(9, _omitEnumNames ? '' : 'AUDIO_ERROR');

  /// No output device to play on (#56): the backend runs on without sound.
  /// A newly opened stream starts with this instead of AUDIO_READY. It stays
  /// so until AUDIO_OUTPUT_AVAILABLE - a UI shows it for as long.
  static const AudioEventType AUDIO_OUTPUT_UNAVAILABLE =
      AudioEventType._(10, _omitEnumNames ? '' : 'AUDIO_OUTPUT_UNAVAILABLE');

  /// The output opened again, on the next start after it was missing.
  static const AudioEventType AUDIO_OUTPUT_AVAILABLE =
      AudioEventType._(11, _omitEnumNames ? '' : 'AUDIO_OUTPUT_AVAILABLE');

  static const $core.List<AudioEventType> values = <AudioEventType>[
    AUDIO_EVENT_TYPE_UNSPECIFIED,
    AUDIO_READY,
    AUDIO_SOURCE_STARTED,
    AUDIO_SOURCE_PAUSE_REQUESTED,
    AUDIO_SOURCE_RESUME_REQUESTED,
    AUDIO_SOURCE_STOP_REQUESTED,
    AUDIO_DECODER_STOPPED,
    AUDIO_SOURCE_REMOVED,
    AUDIO_DEVICE_CHANGED,
    AUDIO_ERROR,
    AUDIO_OUTPUT_UNAVAILABLE,
    AUDIO_OUTPUT_AVAILABLE,
  ];

  static final $core.List<AudioEventType?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 11);
  static AudioEventType? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const AudioEventType._(super.value, super.name);
}

/// The power supply's state machine (STATE_* in firmware/powersupply/).
class PowerSupplyState extends $pb.ProtobufEnum {
  static const PowerSupplyState POWER_SUPPLY_STATE_UNSPECIFIED =
      PowerSupplyState._(
          0, _omitEnumNames ? '' : 'POWER_SUPPLY_STATE_UNSPECIFIED');

  /// Everything off, waiting for the ignition.
  static const PowerSupplyState POWER_SUPPLY_STATE_IDLE =
      PowerSupplyState._(1, _omitEnumNames ? '' : 'POWER_SUPPLY_STATE_IDLE');

  /// Display and HDMI splitter on, power-on delay running.
  static const PowerSupplyState POWER_SUPPLY_STATE_POWER_ON =
      PowerSupplyState._(
          2, _omitEnumNames ? '' : 'POWER_SUPPLY_STATE_POWER_ON');

  /// The Pi has power and time to boot; the watchdog does not count yet.
  static const PowerSupplyState POWER_SUPPLY_STATE_PI_BOOT =
      PowerSupplyState._(3, _omitEnumNames ? '' : 'POWER_SUPPLY_STATE_PI_BOOT');

  /// Normal operation; the watchdog counts.
  static const PowerSupplyState POWER_SUPPLY_STATE_RUN =
      PowerSupplyState._(4, _omitEnumNames ? '' : 'POWER_SUPPLY_STATE_RUN');

  /// Ignition off (or the watchdog fired): amplifier off, the Pi's power goes
  /// off when the supply's timer runs out.
  static const PowerSupplyState POWER_SUPPLY_STATE_POWER_OFF =
      PowerSupplyState._(
          5, _omitEnumNames ? '' : 'POWER_SUPPLY_STATE_POWER_OFF');

  static const $core.List<PowerSupplyState> values = <PowerSupplyState>[
    POWER_SUPPLY_STATE_UNSPECIFIED,
    POWER_SUPPLY_STATE_IDLE,
    POWER_SUPPLY_STATE_POWER_ON,
    POWER_SUPPLY_STATE_PI_BOOT,
    POWER_SUPPLY_STATE_RUN,
    POWER_SUPPLY_STATE_POWER_OFF,
  ];

  static final $core.List<PowerSupplyState?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 5);
  static PowerSupplyState? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PowerSupplyState._(super.value, super.name);
}

class FixState extends $pb.ProtobufEnum {
  static const FixState FIX_STATE_UNSPECIFIED =
      FixState._(0, _omitEnumNames ? '' : 'FIX_STATE_UNSPECIFIED');

  /// Source is alive but has no valid position; PositionFix.location is unset.
  static const FixState FIX_STATE_NO_FIX =
      FixState._(1, _omitEnumNames ? '' : 'FIX_STATE_NO_FIX');
  static const FixState FIX_STATE_FIX =
      FixState._(2, _omitEnumNames ? '' : 'FIX_STATE_FIX');

  static const $core.List<FixState> values = <FixState>[
    FIX_STATE_UNSPECIFIED,
    FIX_STATE_NO_FIX,
    FIX_STATE_FIX,
  ];

  static final $core.List<FixState?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 2);
  static FixState? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const FixState._(super.value, super.name);
}

class PositionSourceKind extends $pb.ProtobufEnum {
  static const PositionSourceKind POSITION_SOURCE_KIND_UNSPECIFIED =
      PositionSourceKind._(
          0, _omitEnumNames ? '' : 'POSITION_SOURCE_KIND_UNSPECIFIED');
  static const PositionSourceKind POSITION_SOURCE_NONE =
      PositionSourceKind._(1, _omitEnumNames ? '' : 'POSITION_SOURCE_NONE');
  static const PositionSourceKind POSITION_SOURCE_SERIAL =
      PositionSourceKind._(2, _omitEnumNames ? '' : 'POSITION_SOURCE_SERIAL');
  static const PositionSourceKind POSITION_SOURCE_REPLAY =
      PositionSourceKind._(3, _omitEnumNames ? '' : 'POSITION_SOURCE_REPLAY');

  static const $core.List<PositionSourceKind> values = <PositionSourceKind>[
    POSITION_SOURCE_KIND_UNSPECIFIED,
    POSITION_SOURCE_NONE,
    POSITION_SOURCE_SERIAL,
    POSITION_SOURCE_REPLAY,
  ];

  static final $core.List<PositionSourceKind?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static PositionSourceKind? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PositionSourceKind._(super.value, super.name);
}

class PlaceType extends $pb.ProtobufEnum {
  static const PlaceType PLACE_TYPE_UNSPECIFIED =
      PlaceType._(0, _omitEnumNames ? '' : 'PLACE_TYPE_UNSPECIFIED');
  static const PlaceType PLACE_TYPE_PLACE =
      PlaceType._(1, _omitEnumNames ? '' : 'PLACE_TYPE_PLACE');
  static const PlaceType PLACE_TYPE_POI =
      PlaceType._(2, _omitEnumNames ? '' : 'PLACE_TYPE_POI');
  static const PlaceType PLACE_TYPE_MOUNTAIN_PEAK =
      PlaceType._(3, _omitEnumNames ? '' : 'PLACE_TYPE_MOUNTAIN_PEAK');
  static const PlaceType PLACE_TYPE_WATER_NAME =
      PlaceType._(4, _omitEnumNames ? '' : 'PLACE_TYPE_WATER_NAME');
  static const PlaceType PLACE_TYPE_TRANSPORTATION_NAME =
      PlaceType._(5, _omitEnumNames ? '' : 'PLACE_TYPE_TRANSPORTATION_NAME');

  static const $core.List<PlaceType> values = <PlaceType>[
    PLACE_TYPE_UNSPECIFIED,
    PLACE_TYPE_PLACE,
    PLACE_TYPE_POI,
    PLACE_TYPE_MOUNTAIN_PEAK,
    PLACE_TYPE_WATER_NAME,
    PLACE_TYPE_TRANSPORTATION_NAME,
  ];

  static final $core.List<PlaceType?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 5);
  static PlaceType? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PlaceType._(super.value, super.name);
}

/// A turn instruction cuts an information short; an information never
/// interrupts a turn instruction.
class AnnouncementPriority extends $pb.ProtobufEnum {
  static const AnnouncementPriority ANNOUNCEMENT_PRIORITY_UNSPECIFIED =
      AnnouncementPriority._(
          0, _omitEnumNames ? '' : 'ANNOUNCEMENT_PRIORITY_UNSPECIFIED');
  static const AnnouncementPriority ANNOUNCEMENT_PRIORITY_MANEUVER =
      AnnouncementPriority._(
          1, _omitEnumNames ? '' : 'ANNOUNCEMENT_PRIORITY_MANEUVER');
  static const AnnouncementPriority ANNOUNCEMENT_PRIORITY_INFO =
      AnnouncementPriority._(
          2, _omitEnumNames ? '' : 'ANNOUNCEMENT_PRIORITY_INFO');

  static const $core.List<AnnouncementPriority> values = <AnnouncementPriority>[
    ANNOUNCEMENT_PRIORITY_UNSPECIFIED,
    ANNOUNCEMENT_PRIORITY_MANEUVER,
    ANNOUNCEMENT_PRIORITY_INFO,
  ];

  static final $core.List<AnnouncementPriority?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 2);
  static AnnouncementPriority? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const AnnouncementPriority._(super.value, super.name);
}

/// Video norm of the camera signal.
class CameraNorm extends $pb.ProtobufEnum {
  static const CameraNorm CAMERA_NORM_UNSPECIFIED =
      CameraNorm._(0, _omitEnumNames ? '' : 'CAMERA_NORM_UNSPECIFIED');
  static const CameraNorm CAMERA_NORM_NTSC =
      CameraNorm._(1, _omitEnumNames ? '' : 'CAMERA_NORM_NTSC');
  static const CameraNorm CAMERA_NORM_PAL =
      CameraNorm._(2, _omitEnumNames ? '' : 'CAMERA_NORM_PAL');

  static const $core.List<CameraNorm> values = <CameraNorm>[
    CAMERA_NORM_UNSPECIFIED,
    CAMERA_NORM_NTSC,
    CAMERA_NORM_PAL,
  ];

  static final $core.List<CameraNorm?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 2);
  static CameraNorm? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const CameraNorm._(super.value, super.name);
}

class ControlType extends $pb.ProtobufEnum {
  static const ControlType CONTROL_TYPE_UNSPECIFIED =
      ControlType._(0, _omitEnumNames ? '' : 'CONTROL_TYPE_UNSPECIFIED');

  /// On / off.
  static const ControlType CONTROL_TYPE_SWITCH =
      ControlType._(1, _omitEnumNames ? '' : 'CONTROL_TYPE_SWITCH');

  /// A level between min and max.
  static const ControlType CONTROL_TYPE_SLIDER =
      ControlType._(2, _omitEnumNames ? '' : 'CONTROL_TYPE_SLIDER');

  static const $core.List<ControlType> values = <ControlType>[
    CONTROL_TYPE_UNSPECIFIED,
    CONTROL_TYPE_SWITCH,
    CONTROL_TYPE_SLIDER,
  ];

  static final $core.List<ControlType?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 2);
  static ControlType? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const ControlType._(super.value, super.name);
}

class InstallSettingKind extends $pb.ProtobufEnum {
  static const InstallSettingKind INSTALL_SETTING_KIND_UNSPECIFIED =
      InstallSettingKind._(
          0, _omitEnumNames ? '' : 'INSTALL_SETTING_KIND_UNSPECIFIED');

  /// "true" or "false".
  static const InstallSettingKind INSTALL_SETTING_KIND_BOOL =
      InstallSettingKind._(
          1, _omitEnumNames ? '' : 'INSTALL_SETTING_KIND_BOOL');

  /// A whole number between min and max, in unit.
  static const InstallSettingKind INSTALL_SETTING_KIND_INTEGER =
      InstallSettingKind._(
          2, _omitEnumNames ? '' : 'INSTALL_SETTING_KIND_INTEGER');

  /// One of choices.
  static const InstallSettingKind INSTALL_SETTING_KIND_CHOICE =
      InstallSettingKind._(
          3, _omitEnumNames ? '' : 'INSTALL_SETTING_KIND_CHOICE');

  /// Free text up to max_length characters.
  static const InstallSettingKind INSTALL_SETTING_KIND_TEXT =
      InstallSettingKind._(
          4, _omitEnumNames ? '' : 'INSTALL_SETTING_KIND_TEXT');

  /// One of choices (the sound cards of this machine), or another card id
  /// that is not plugged in right now.
  static const InstallSettingKind INSTALL_SETTING_KIND_SOUND_CARD =
      InstallSettingKind._(
          5, _omitEnumNames ? '' : 'INSTALL_SETTING_KIND_SOUND_CARD');

  static const $core.List<InstallSettingKind> values = <InstallSettingKind>[
    INSTALL_SETTING_KIND_UNSPECIFIED,
    INSTALL_SETTING_KIND_BOOL,
    INSTALL_SETTING_KIND_INTEGER,
    INSTALL_SETTING_KIND_CHOICE,
    INSTALL_SETTING_KIND_TEXT,
    INSTALL_SETTING_KIND_SOUND_CARD,
  ];

  static final $core.List<InstallSettingKind?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 5);
  static InstallSettingKind? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const InstallSettingKind._(super.value, super.name);
}

class BluetoothEventType extends $pb.ProtobufEnum {
  static const BluetoothEventType BLUETOOTH_EVENT_TYPE_UNSPECIFIED =
      BluetoothEventType._(
          0, _omitEnumNames ? '' : 'BLUETOOTH_EVENT_TYPE_UNSPECIFIED');

  /// The status when the stream opens.
  static const BluetoothEventType BLUETOOTH_STATUS_SNAPSHOT =
      BluetoothEventType._(
          1, _omitEnumNames ? '' : 'BLUETOOTH_STATUS_SNAPSHOT');

  /// seconds: how long the window stays open.
  static const BluetoothEventType BLUETOOTH_PAIRING_WINDOW_OPENED =
      BluetoothEventType._(
          2, _omitEnumNames ? '' : 'BLUETOOTH_PAIRING_WINDOW_OPENED');

  /// passkey: the six digits to compare with the phone; answer with
  /// ConfirmPairing. device: the phone's name.
  static const BluetoothEventType BLUETOOTH_CONFIRM_PASSKEY =
      BluetoothEventType._(
          3, _omitEnumNames ? '' : 'BLUETOOTH_CONFIRM_PASSKEY');

  /// device: the phone's name.
  static const BluetoothEventType BLUETOOTH_PAIRED =
      BluetoothEventType._(4, _omitEnumNames ? '' : 'BLUETOOTH_PAIRED');

  /// failure: why.
  static const BluetoothEventType BLUETOOTH_PAIRING_FAILED =
      BluetoothEventType._(5, _omitEnumNames ? '' : 'BLUETOOTH_PAIRING_FAILED');
  static const BluetoothEventType BLUETOOTH_PAIRING_WINDOW_CLOSED =
      BluetoothEventType._(
          6, _omitEnumNames ? '' : 'BLUETOOTH_PAIRING_WINDOW_CLOSED');
  static const BluetoothEventType BLUETOOTH_DEVICE_CONNECTED =
      BluetoothEventType._(
          7, _omitEnumNames ? '' : 'BLUETOOTH_DEVICE_CONNECTED');
  static const BluetoothEventType BLUETOOTH_DEVICE_DISCONNECTED =
      BluetoothEventType._(
          8, _omitEnumNames ? '' : 'BLUETOOTH_DEVICE_DISCONNECTED');
  static const BluetoothEventType BLUETOOTH_ADAPTER_UNAVAILABLE =
      BluetoothEventType._(
          9, _omitEnumNames ? '' : 'BLUETOOTH_ADAPTER_UNAVAILABLE');
  static const BluetoothEventType BLUETOOTH_ADAPTER_AVAILABLE =
      BluetoothEventType._(
          10, _omitEnumNames ? '' : 'BLUETOOTH_ADAPTER_AVAILABLE');

  /// Switched on or off; see status.
  static const BluetoothEventType BLUETOOTH_ENABLED_CHANGED =
      BluetoothEventType._(
          11, _omitEnumNames ? '' : 'BLUETOOTH_ENABLED_CHANGED');

  /// track: the phone's title, artist, status or position changed.
  static const BluetoothEventType BLUETOOTH_PHONE_TRACK_CHANGED =
      BluetoothEventType._(
          12, _omitEnumNames ? '' : 'BLUETOOTH_PHONE_TRACK_CHANGED');

  static const $core.List<BluetoothEventType> values = <BluetoothEventType>[
    BLUETOOTH_EVENT_TYPE_UNSPECIFIED,
    BLUETOOTH_STATUS_SNAPSHOT,
    BLUETOOTH_PAIRING_WINDOW_OPENED,
    BLUETOOTH_CONFIRM_PASSKEY,
    BLUETOOTH_PAIRED,
    BLUETOOTH_PAIRING_FAILED,
    BLUETOOTH_PAIRING_WINDOW_CLOSED,
    BLUETOOTH_DEVICE_CONNECTED,
    BLUETOOTH_DEVICE_DISCONNECTED,
    BLUETOOTH_ADAPTER_UNAVAILABLE,
    BLUETOOTH_ADAPTER_AVAILABLE,
    BLUETOOTH_ENABLED_CHANGED,
    BLUETOOTH_PHONE_TRACK_CHANGED,
  ];

  static final $core.List<BluetoothEventType?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 12);
  static BluetoothEventType? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const BluetoothEventType._(super.value, super.name);
}

class PairingFailure extends $pb.ProtobufEnum {
  static const PairingFailure PAIRING_FAILURE_UNSPECIFIED =
      PairingFailure._(0, _omitEnumNames ? '' : 'PAIRING_FAILURE_UNSPECIFIED');

  /// "Abbrechen" on the screen: the codes did not match.
  static const PairingFailure PAIRING_FAILURE_REJECTED =
      PairingFailure._(1, _omitEnumNames ? '' : 'PAIRING_FAILURE_REJECTED');

  /// The window ran out before the code was confirmed.
  static const PairingFailure PAIRING_FAILURE_TIMEOUT =
      PairingFailure._(2, _omitEnumNames ? '' : 'PAIRING_FAILURE_TIMEOUT');

  /// The phone or BlueZ gave up.
  static const PairingFailure PAIRING_FAILURE_CANCELLED =
      PairingFailure._(3, _omitEnumNames ? '' : 'PAIRING_FAILURE_CANCELLED');

  static const $core.List<PairingFailure> values = <PairingFailure>[
    PAIRING_FAILURE_UNSPECIFIED,
    PAIRING_FAILURE_REJECTED,
    PAIRING_FAILURE_TIMEOUT,
    PAIRING_FAILURE_CANCELLED,
  ];

  static final $core.List<PairingFailure?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static PairingFailure? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PairingFailure._(super.value, super.name);
}

class PhoneCommand extends $pb.ProtobufEnum {
  static const PhoneCommand PHONE_COMMAND_UNSPECIFIED =
      PhoneCommand._(0, _omitEnumNames ? '' : 'PHONE_COMMAND_UNSPECIFIED');
  static const PhoneCommand PHONE_COMMAND_PLAY =
      PhoneCommand._(1, _omitEnumNames ? '' : 'PHONE_COMMAND_PLAY');
  static const PhoneCommand PHONE_COMMAND_PAUSE =
      PhoneCommand._(2, _omitEnumNames ? '' : 'PHONE_COMMAND_PAUSE');
  static const PhoneCommand PHONE_COMMAND_NEXT =
      PhoneCommand._(3, _omitEnumNames ? '' : 'PHONE_COMMAND_NEXT');
  static const PhoneCommand PHONE_COMMAND_PREVIOUS =
      PhoneCommand._(4, _omitEnumNames ? '' : 'PHONE_COMMAND_PREVIOUS');

  static const $core.List<PhoneCommand> values = <PhoneCommand>[
    PHONE_COMMAND_UNSPECIFIED,
    PHONE_COMMAND_PLAY,
    PHONE_COMMAND_PAUSE,
    PHONE_COMMAND_NEXT,
    PHONE_COMMAND_PREVIOUS,
  ];

  static final $core.List<PhoneCommand?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 4);
  static PhoneCommand? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const PhoneCommand._(super.value, super.name);
}

const $core.bool _omitEnumNames =
    $core.bool.fromEnvironment('protobuf.omit_enum_names');
