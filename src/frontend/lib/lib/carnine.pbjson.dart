// This is a generated file - do not edit.
//
// Generated from carnine.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports
// ignore_for_file: unused_import

import 'dart:convert' as $convert;
import 'dart:core' as $core;
import 'dart:typed_data' as $typed_data;

@$core.Deprecated('Use updateStateDescriptor instead')
const UpdateState$json = {
  '1': 'UpdateState',
  '2': [
    {'1': 'UPDATE_STATE_UNSPECIFIED', '2': 0},
    {'1': 'UPDATE_STATE_DISABLED', '2': 1},
    {'1': 'UPDATE_STATE_IDLE', '2': 2},
    {'1': 'UPDATE_STATE_CHECKING', '2': 3},
    {'1': 'UPDATE_STATE_UP_TO_DATE', '2': 4},
    {'1': 'UPDATE_STATE_AVAILABLE', '2': 5},
    {'1': 'UPDATE_STATE_UNAVAILABLE', '2': 6},
    {'1': 'UPDATE_STATE_DOWNLOADING', '2': 7},
    {'1': 'UPDATE_STATE_READY', '2': 8},
    {'1': 'UPDATE_STATE_INSTALLING', '2': 9},
    {'1': 'UPDATE_STATE_INSTALLED', '2': 10},
    {'1': 'UPDATE_STATE_FAILED', '2': 11},
  ],
};

/// Descriptor for `UpdateState`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List updateStateDescriptor = $convert.base64Decode(
    'CgtVcGRhdGVTdGF0ZRIcChhVUERBVEVfU1RBVEVfVU5TUEVDSUZJRUQQABIZChVVUERBVEVfU1'
    'RBVEVfRElTQUJMRUQQARIVChFVUERBVEVfU1RBVEVfSURMRRACEhkKFVVQREFURV9TVEFURV9D'
    'SEVDS0lORxADEhsKF1VQREFURV9TVEFURV9VUF9UT19EQVRFEAQSGgoWVVBEQVRFX1NUQVRFX0'
    'FWQUlMQUJMRRAFEhwKGFVQREFURV9TVEFURV9VTkFWQUlMQUJMRRAGEhwKGFVQREFURV9TVEFU'
    'RV9ET1dOTE9BRElORxAHEhYKElVQREFURV9TVEFURV9SRUFEWRAIEhsKF1VQREFURV9TVEFURV'
    '9JTlNUQUxMSU5HEAkSGgoWVVBEQVRFX1NUQVRFX0lOU1RBTExFRBAKEhcKE1VQREFURV9TVEFU'
    'RV9GQUlMRUQQCw==');

@$core.Deprecated('Use updateProblemDescriptor instead')
const UpdateProblem$json = {
  '1': 'UpdateProblem',
  '2': [
    {'1': 'UPDATE_PROBLEM_NONE', '2': 0},
    {'1': 'UPDATE_PROBLEM_NO_NETWORK', '2': 1},
    {'1': 'UPDATE_PROBLEM_CLOCK', '2': 2},
    {'1': 'UPDATE_PROBLEM_NOT_SIGNED', '2': 3},
    {'1': 'UPDATE_PROBLEM_BAD_SIGNATURE', '2': 4},
    {'1': 'UPDATE_PROBLEM_SERVER', '2': 5},
    {'1': 'UPDATE_PROBLEM_NO_KEYS', '2': 6},
    {'1': 'UPDATE_PROBLEM_STORAGE', '2': 7},
    {'1': 'UPDATE_PROBLEM_NOT_NOW', '2': 8},
    {'1': 'UPDATE_PROBLEM_INSTALL', '2': 9},
  ],
};

/// Descriptor for `UpdateProblem`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List updateProblemDescriptor = $convert.base64Decode(
    'Cg1VcGRhdGVQcm9ibGVtEhcKE1VQREFURV9QUk9CTEVNX05PTkUQABIdChlVUERBVEVfUFJPQk'
    'xFTV9OT19ORVRXT1JLEAESGAoUVVBEQVRFX1BST0JMRU1fQ0xPQ0sQAhIdChlVUERBVEVfUFJP'
    'QkxFTV9OT1RfU0lHTkVEEAMSIAocVVBEQVRFX1BST0JMRU1fQkFEX1NJR05BVFVSRRAEEhkKFV'
    'VQREFURV9QUk9CTEVNX1NFUlZFUhAFEhoKFlVQREFURV9QUk9CTEVNX05PX0tFWVMQBhIaChZV'
    'UERBVEVfUFJPQkxFTV9TVE9SQUdFEAcSGgoWVVBEQVRFX1BST0JMRU1fTk9UX05PVxAIEhoKFl'
    'VQREFURV9QUk9CTEVNX0lOU1RBTEwQCQ==');

@$core.Deprecated('Use reverseGearSourceKindDescriptor instead')
const ReverseGearSourceKind$json = {
  '1': 'ReverseGearSourceKind',
  '2': [
    {'1': 'REVERSE_GEAR_SOURCE_UNSPECIFIED', '2': 0},
    {'1': 'REVERSE_GEAR_SOURCE_NONE', '2': 1},
    {'1': 'REVERSE_GEAR_SOURCE_GPIO', '2': 2},
    {'1': 'REVERSE_GEAR_SOURCE_DEMO', '2': 3},
    {'1': 'REVERSE_GEAR_SOURCE_CAN', '2': 4},
  ],
};

/// Descriptor for `ReverseGearSourceKind`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List reverseGearSourceKindDescriptor = $convert.base64Decode(
    'ChVSZXZlcnNlR2VhclNvdXJjZUtpbmQSIwofUkVWRVJTRV9HRUFSX1NPVVJDRV9VTlNQRUNJRk'
    'lFRBAAEhwKGFJFVkVSU0VfR0VBUl9TT1VSQ0VfTk9ORRABEhwKGFJFVkVSU0VfR0VBUl9TT1VS'
    'Q0VfR1BJTxACEhwKGFJFVkVSU0VfR0VBUl9TT1VSQ0VfREVNTxADEhsKF1JFVkVSU0VfR0VBUl'
    '9TT1VSQ0VfQ0FOEAQ=');

@$core.Deprecated('Use reverseGearDescriptor instead')
const ReverseGear$json = {
  '1': 'ReverseGear',
  '2': [
    {'1': 'REVERSE_GEAR_UNSPECIFIED', '2': 0},
    {'1': 'REVERSE_GEAR_UNKNOWN', '2': 1},
    {'1': 'REVERSE_GEAR_OUT', '2': 2},
    {'1': 'REVERSE_GEAR_IN', '2': 3},
  ],
};

/// Descriptor for `ReverseGear`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List reverseGearDescriptor = $convert.base64Decode(
    'CgtSZXZlcnNlR2VhchIcChhSRVZFUlNFX0dFQVJfVU5TUEVDSUZJRUQQABIYChRSRVZFUlNFX0'
    'dFQVJfVU5LTk9XThABEhQKEFJFVkVSU0VfR0VBUl9PVVQQAhITCg9SRVZFUlNFX0dFQVJfSU4Q'
    'Aw==');

@$core.Deprecated('Use laneGuidanceStyleDescriptor instead')
const LaneGuidanceStyle$json = {
  '1': 'LaneGuidanceStyle',
  '2': [
    {'1': 'LANE_GUIDANCE_STYLE_UNSPECIFIED', '2': 0},
    {'1': 'LANE_GUIDANCE_STYLE_BANNER', '2': 1},
    {'1': 'LANE_GUIDANCE_STYLE_LARGE', '2': 2},
  ],
};

/// Descriptor for `LaneGuidanceStyle`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List laneGuidanceStyleDescriptor = $convert.base64Decode(
    'ChFMYW5lR3VpZGFuY2VTdHlsZRIjCh9MQU5FX0dVSURBTkNFX1NUWUxFX1VOU1BFQ0lGSUVEEA'
    'ASHgoaTEFORV9HVUlEQU5DRV9TVFlMRV9CQU5ORVIQARIdChlMQU5FX0dVSURBTkNFX1NUWUxF'
    'X0xBUkdFEAI=');

@$core.Deprecated('Use libraryEventTypeDescriptor instead')
const LibraryEventType$json = {
  '1': 'LibraryEventType',
  '2': [
    {'1': 'LIBRARY_EVENT_TYPE_UNSPECIFIED', '2': 0},
    {'1': 'LIBRARY_SCAN_STARTED', '2': 1},
    {'1': 'LIBRARY_PROGRESS', '2': 2},
    {'1': 'LIBRARY_ERROR', '2': 3},
    {'1': 'LIBRARY_SCAN_COMPLETED', '2': 4},
    {'1': 'LIBRARY_MUSIC_FOUND', '2': 5},
    {'1': 'LIBRARY_IMPORT_STARTED', '2': 6},
    {'1': 'LIBRARY_IMPORT_PROGRESS', '2': 7},
    {'1': 'LIBRARY_IMPORT_COMPLETED', '2': 8},
    {'1': 'PLAYLIST_CREATED', '2': 9},
    {'1': 'PLAYLIST_ENTRY_ADDED', '2': 10},
    {'1': 'LIBRARY_MUSIC_GONE', '2': 11},
    {'1': 'LIBRARY_METADATA_TOOL_MISSING', '2': 12},
    {'1': 'PLAYLIST_RENAMED', '2': 13},
    {'1': 'PLAYLIST_DELETED', '2': 14},
    {'1': 'PLAYLIST_ENTRY_REMOVED', '2': 15},
  ],
};

/// Descriptor for `LibraryEventType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List libraryEventTypeDescriptor = $convert.base64Decode(
    'ChBMaWJyYXJ5RXZlbnRUeXBlEiIKHkxJQlJBUllfRVZFTlRfVFlQRV9VTlNQRUNJRklFRBAAEh'
    'gKFExJQlJBUllfU0NBTl9TVEFSVEVEEAESFAoQTElCUkFSWV9QUk9HUkVTUxACEhEKDUxJQlJB'
    'UllfRVJST1IQAxIaChZMSUJSQVJZX1NDQU5fQ09NUExFVEVEEAQSFwoTTElCUkFSWV9NVVNJQ1'
    '9GT1VORBAFEhoKFkxJQlJBUllfSU1QT1JUX1NUQVJURUQQBhIbChdMSUJSQVJZX0lNUE9SVF9Q'
    'Uk9HUkVTUxAHEhwKGExJQlJBUllfSU1QT1JUX0NPTVBMRVRFRBAIEhQKEFBMQVlMSVNUX0NSRU'
    'FURUQQCRIYChRQTEFZTElTVF9FTlRSWV9BRERFRBAKEhYKEkxJQlJBUllfTVVTSUNfR09ORRAL'
    'EiEKHUxJQlJBUllfTUVUQURBVEFfVE9PTF9NSVNTSU5HEAwSFAoQUExBWUxJU1RfUkVOQU1FRB'
    'ANEhQKEFBMQVlMSVNUX0RFTEVURUQQDhIaChZQTEFZTElTVF9FTlRSWV9SRU1PVkVEEA8=');

@$core.Deprecated('Use playbackSourceDescriptor instead')
const PlaybackSource$json = {
  '1': 'PlaybackSource',
  '2': [
    {'1': 'PLAYBACK_SOURCE_UNSPECIFIED', '2': 0},
    {'1': 'PLAYBACK_SOURCE_LIBRARY', '2': 1},
    {'1': 'PLAYBACK_SOURCE_PHONE', '2': 2},
  ],
};

/// Descriptor for `PlaybackSource`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List playbackSourceDescriptor = $convert.base64Decode(
    'Cg5QbGF5YmFja1NvdXJjZRIfChtQTEFZQkFDS19TT1VSQ0VfVU5TUEVDSUZJRUQQABIbChdQTE'
    'FZQkFDS19TT1VSQ0VfTElCUkFSWRABEhkKFVBMQVlCQUNLX1NPVVJDRV9QSE9ORRAC');

@$core.Deprecated('Use playerEventTypeDescriptor instead')
const PlayerEventType$json = {
  '1': 'PlayerEventType',
  '2': [
    {'1': 'PLAYER_EVENT_TYPE_UNSPECIFIED', '2': 0},
    {'1': 'PLAYER_SNAPSHOT', '2': 1},
    {'1': 'PLAYER_POSITION_CHANGED', '2': 2},
    {'1': 'PLAYER_PLAYBACK_STARTED', '2': 3},
    {'1': 'PLAYER_RESUMED', '2': 4},
    {'1': 'PLAYER_PAUSED', '2': 5},
    {'1': 'PLAYER_STOPPED', '2': 6},
    {'1': 'PLAYER_TRACK_CHANGED', '2': 7},
    {'1': 'PLAYER_ERROR', '2': 8},
    {'1': 'PLAYER_QUEUE_FINISHED', '2': 9},
  ],
};

/// Descriptor for `PlayerEventType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List playerEventTypeDescriptor = $convert.base64Decode(
    'Cg9QbGF5ZXJFdmVudFR5cGUSIQodUExBWUVSX0VWRU5UX1RZUEVfVU5TUEVDSUZJRUQQABITCg'
    '9QTEFZRVJfU05BUFNIT1QQARIbChdQTEFZRVJfUE9TSVRJT05fQ0hBTkdFRBACEhsKF1BMQVlF'
    'Ul9QTEFZQkFDS19TVEFSVEVEEAMSEgoOUExBWUVSX1JFU1VNRUQQBBIRCg1QTEFZRVJfUEFVU0'
    'VEEAUSEgoOUExBWUVSX1NUT1BQRUQQBhIYChRQTEFZRVJfVFJBQ0tfQ0hBTkdFRBAHEhAKDFBM'
    'QVlFUl9FUlJPUhAIEhkKFVBMQVlFUl9RVUVVRV9GSU5JU0hFRBAJ');

@$core.Deprecated('Use repeatModeDescriptor instead')
const RepeatMode$json = {
  '1': 'RepeatMode',
  '2': [
    {'1': 'REPEAT_MODE_UNSPECIFIED', '2': 0},
    {'1': 'REPEAT_OFF', '2': 1},
    {'1': 'REPEAT_QUEUE', '2': 2},
    {'1': 'REPEAT_TRACK', '2': 3},
  ],
};

/// Descriptor for `RepeatMode`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List repeatModeDescriptor = $convert.base64Decode(
    'CgpSZXBlYXRNb2RlEhsKF1JFUEVBVF9NT0RFX1VOU1BFQ0lGSUVEEAASDgoKUkVQRUFUX09GRh'
    'ABEhAKDFJFUEVBVF9RVUVVRRACEhAKDFJFUEVBVF9UUkFDSxAD');

@$core.Deprecated('Use audioEventTypeDescriptor instead')
const AudioEventType$json = {
  '1': 'AudioEventType',
  '2': [
    {'1': 'AUDIO_EVENT_TYPE_UNSPECIFIED', '2': 0},
    {'1': 'AUDIO_READY', '2': 1},
    {'1': 'AUDIO_SOURCE_STARTED', '2': 2},
    {'1': 'AUDIO_SOURCE_PAUSE_REQUESTED', '2': 3},
    {'1': 'AUDIO_SOURCE_RESUME_REQUESTED', '2': 4},
    {'1': 'AUDIO_SOURCE_STOP_REQUESTED', '2': 5},
    {'1': 'AUDIO_DECODER_STOPPED', '2': 6},
    {'1': 'AUDIO_SOURCE_REMOVED', '2': 7},
    {'1': 'AUDIO_DEVICE_CHANGED', '2': 8},
    {'1': 'AUDIO_ERROR', '2': 9},
    {'1': 'AUDIO_OUTPUT_UNAVAILABLE', '2': 10},
    {'1': 'AUDIO_OUTPUT_AVAILABLE', '2': 11},
  ],
};

/// Descriptor for `AudioEventType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List audioEventTypeDescriptor = $convert.base64Decode(
    'Cg5BdWRpb0V2ZW50VHlwZRIgChxBVURJT19FVkVOVF9UWVBFX1VOU1BFQ0lGSUVEEAASDwoLQV'
    'VESU9fUkVBRFkQARIYChRBVURJT19TT1VSQ0VfU1RBUlRFRBACEiAKHEFVRElPX1NPVVJDRV9Q'
    'QVVTRV9SRVFVRVNURUQQAxIhCh1BVURJT19TT1VSQ0VfUkVTVU1FX1JFUVVFU1RFRBAEEh8KG0'
    'FVRElPX1NPVVJDRV9TVE9QX1JFUVVFU1RFRBAFEhkKFUFVRElPX0RFQ09ERVJfU1RPUFBFRBAG'
    'EhgKFEFVRElPX1NPVVJDRV9SRU1PVkVEEAcSGAoUQVVESU9fREVWSUNFX0NIQU5HRUQQCBIPCg'
    'tBVURJT19FUlJPUhAJEhwKGEFVRElPX09VVFBVVF9VTkFWQUlMQUJMRRAKEhoKFkFVRElPX09V'
    'VFBVVF9BVkFJTEFCTEUQCw==');

@$core.Deprecated('Use powerSupplyStateDescriptor instead')
const PowerSupplyState$json = {
  '1': 'PowerSupplyState',
  '2': [
    {'1': 'POWER_SUPPLY_STATE_UNSPECIFIED', '2': 0},
    {'1': 'POWER_SUPPLY_STATE_IDLE', '2': 1},
    {'1': 'POWER_SUPPLY_STATE_POWER_ON', '2': 2},
    {'1': 'POWER_SUPPLY_STATE_PI_BOOT', '2': 3},
    {'1': 'POWER_SUPPLY_STATE_RUN', '2': 4},
    {'1': 'POWER_SUPPLY_STATE_POWER_OFF', '2': 5},
  ],
};

/// Descriptor for `PowerSupplyState`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List powerSupplyStateDescriptor = $convert.base64Decode(
    'ChBQb3dlclN1cHBseVN0YXRlEiIKHlBPV0VSX1NVUFBMWV9TVEFURV9VTlNQRUNJRklFRBAAEh'
    'sKF1BPV0VSX1NVUFBMWV9TVEFURV9JRExFEAESHwobUE9XRVJfU1VQUExZX1NUQVRFX1BPV0VS'
    'X09OEAISHgoaUE9XRVJfU1VQUExZX1NUQVRFX1BJX0JPT1QQAxIaChZQT1dFUl9TVVBQTFlfU1'
    'RBVEVfUlVOEAQSIAocUE9XRVJfU1VQUExZX1NUQVRFX1BPV0VSX09GRhAF');

@$core.Deprecated('Use fixStateDescriptor instead')
const FixState$json = {
  '1': 'FixState',
  '2': [
    {'1': 'FIX_STATE_UNSPECIFIED', '2': 0},
    {'1': 'FIX_STATE_NO_FIX', '2': 1},
    {'1': 'FIX_STATE_FIX', '2': 2},
  ],
};

/// Descriptor for `FixState`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List fixStateDescriptor = $convert.base64Decode(
    'CghGaXhTdGF0ZRIZChVGSVhfU1RBVEVfVU5TUEVDSUZJRUQQABIUChBGSVhfU1RBVEVfTk9fRk'
    'lYEAESEQoNRklYX1NUQVRFX0ZJWBAC');

@$core.Deprecated('Use positionSourceKindDescriptor instead')
const PositionSourceKind$json = {
  '1': 'PositionSourceKind',
  '2': [
    {'1': 'POSITION_SOURCE_KIND_UNSPECIFIED', '2': 0},
    {'1': 'POSITION_SOURCE_NONE', '2': 1},
    {'1': 'POSITION_SOURCE_SERIAL', '2': 2},
    {'1': 'POSITION_SOURCE_REPLAY', '2': 3},
  ],
};

/// Descriptor for `PositionSourceKind`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List positionSourceKindDescriptor = $convert.base64Decode(
    'ChJQb3NpdGlvblNvdXJjZUtpbmQSJAogUE9TSVRJT05fU09VUkNFX0tJTkRfVU5TUEVDSUZJRU'
    'QQABIYChRQT1NJVElPTl9TT1VSQ0VfTk9ORRABEhoKFlBPU0lUSU9OX1NPVVJDRV9TRVJJQUwQ'
    'AhIaChZQT1NJVElPTl9TT1VSQ0VfUkVQTEFZEAM=');

@$core.Deprecated('Use placeTypeDescriptor instead')
const PlaceType$json = {
  '1': 'PlaceType',
  '2': [
    {'1': 'PLACE_TYPE_UNSPECIFIED', '2': 0},
    {'1': 'PLACE_TYPE_PLACE', '2': 1},
    {'1': 'PLACE_TYPE_POI', '2': 2},
    {'1': 'PLACE_TYPE_MOUNTAIN_PEAK', '2': 3},
    {'1': 'PLACE_TYPE_WATER_NAME', '2': 4},
    {'1': 'PLACE_TYPE_TRANSPORTATION_NAME', '2': 5},
  ],
};

/// Descriptor for `PlaceType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List placeTypeDescriptor = $convert.base64Decode(
    'CglQbGFjZVR5cGUSGgoWUExBQ0VfVFlQRV9VTlNQRUNJRklFRBAAEhQKEFBMQUNFX1RZUEVfUE'
    'xBQ0UQARISCg5QTEFDRV9UWVBFX1BPSRACEhwKGFBMQUNFX1RZUEVfTU9VTlRBSU5fUEVBSxAD'
    'EhkKFVBMQUNFX1RZUEVfV0FURVJfTkFNRRAEEiIKHlBMQUNFX1RZUEVfVFJBTlNQT1JUQVRJT0'
    '5fTkFNRRAF');

@$core.Deprecated('Use announcementPriorityDescriptor instead')
const AnnouncementPriority$json = {
  '1': 'AnnouncementPriority',
  '2': [
    {'1': 'ANNOUNCEMENT_PRIORITY_UNSPECIFIED', '2': 0},
    {'1': 'ANNOUNCEMENT_PRIORITY_MANEUVER', '2': 1},
    {'1': 'ANNOUNCEMENT_PRIORITY_INFO', '2': 2},
  ],
};

/// Descriptor for `AnnouncementPriority`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List announcementPriorityDescriptor = $convert.base64Decode(
    'ChRBbm5vdW5jZW1lbnRQcmlvcml0eRIlCiFBTk5PVU5DRU1FTlRfUFJJT1JJVFlfVU5TUEVDSU'
    'ZJRUQQABIiCh5BTk5PVU5DRU1FTlRfUFJJT1JJVFlfTUFORVVWRVIQARIeChpBTk5PVU5DRU1F'
    'TlRfUFJJT1JJVFlfSU5GTxAC');

@$core.Deprecated('Use cameraNormDescriptor instead')
const CameraNorm$json = {
  '1': 'CameraNorm',
  '2': [
    {'1': 'CAMERA_NORM_UNSPECIFIED', '2': 0},
    {'1': 'CAMERA_NORM_NTSC', '2': 1},
    {'1': 'CAMERA_NORM_PAL', '2': 2},
  ],
};

/// Descriptor for `CameraNorm`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List cameraNormDescriptor = $convert.base64Decode(
    'CgpDYW1lcmFOb3JtEhsKF0NBTUVSQV9OT1JNX1VOU1BFQ0lGSUVEEAASFAoQQ0FNRVJBX05PUk'
    '1fTlRTQxABEhMKD0NBTUVSQV9OT1JNX1BBTBAC');

@$core.Deprecated('Use controlTypeDescriptor instead')
const ControlType$json = {
  '1': 'ControlType',
  '2': [
    {'1': 'CONTROL_TYPE_UNSPECIFIED', '2': 0},
    {'1': 'CONTROL_TYPE_SWITCH', '2': 1},
    {'1': 'CONTROL_TYPE_SLIDER', '2': 2},
  ],
};

/// Descriptor for `ControlType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List controlTypeDescriptor = $convert.base64Decode(
    'CgtDb250cm9sVHlwZRIcChhDT05UUk9MX1RZUEVfVU5TUEVDSUZJRUQQABIXChNDT05UUk9MX1'
    'RZUEVfU1dJVENIEAESFwoTQ09OVFJPTF9UWVBFX1NMSURFUhAC');

@$core.Deprecated('Use installSettingKindDescriptor instead')
const InstallSettingKind$json = {
  '1': 'InstallSettingKind',
  '2': [
    {'1': 'INSTALL_SETTING_KIND_UNSPECIFIED', '2': 0},
    {'1': 'INSTALL_SETTING_KIND_BOOL', '2': 1},
    {'1': 'INSTALL_SETTING_KIND_INTEGER', '2': 2},
    {'1': 'INSTALL_SETTING_KIND_CHOICE', '2': 3},
    {'1': 'INSTALL_SETTING_KIND_TEXT', '2': 4},
    {'1': 'INSTALL_SETTING_KIND_SOUND_CARD', '2': 5},
  ],
};

/// Descriptor for `InstallSettingKind`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List installSettingKindDescriptor = $convert.base64Decode(
    'ChJJbnN0YWxsU2V0dGluZ0tpbmQSJAogSU5TVEFMTF9TRVRUSU5HX0tJTkRfVU5TUEVDSUZJRU'
    'QQABIdChlJTlNUQUxMX1NFVFRJTkdfS0lORF9CT09MEAESIAocSU5TVEFMTF9TRVRUSU5HX0tJ'
    'TkRfSU5URUdFUhACEh8KG0lOU1RBTExfU0VUVElOR19LSU5EX0NIT0lDRRADEh0KGUlOU1RBTE'
    'xfU0VUVElOR19LSU5EX1RFWFQQBBIjCh9JTlNUQUxMX1NFVFRJTkdfS0lORF9TT1VORF9DQVJE'
    'EAU=');

@$core.Deprecated('Use bluetoothEventTypeDescriptor instead')
const BluetoothEventType$json = {
  '1': 'BluetoothEventType',
  '2': [
    {'1': 'BLUETOOTH_EVENT_TYPE_UNSPECIFIED', '2': 0},
    {'1': 'BLUETOOTH_STATUS_SNAPSHOT', '2': 1},
    {'1': 'BLUETOOTH_PAIRING_WINDOW_OPENED', '2': 2},
    {'1': 'BLUETOOTH_CONFIRM_PASSKEY', '2': 3},
    {'1': 'BLUETOOTH_PAIRED', '2': 4},
    {'1': 'BLUETOOTH_PAIRING_FAILED', '2': 5},
    {'1': 'BLUETOOTH_PAIRING_WINDOW_CLOSED', '2': 6},
    {'1': 'BLUETOOTH_DEVICE_CONNECTED', '2': 7},
    {'1': 'BLUETOOTH_DEVICE_DISCONNECTED', '2': 8},
    {'1': 'BLUETOOTH_ADAPTER_UNAVAILABLE', '2': 9},
    {'1': 'BLUETOOTH_ADAPTER_AVAILABLE', '2': 10},
    {'1': 'BLUETOOTH_ENABLED_CHANGED', '2': 11},
    {'1': 'BLUETOOTH_PHONE_TRACK_CHANGED', '2': 12},
  ],
};

/// Descriptor for `BluetoothEventType`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List bluetoothEventTypeDescriptor = $convert.base64Decode(
    'ChJCbHVldG9vdGhFdmVudFR5cGUSJAogQkxVRVRPT1RIX0VWRU5UX1RZUEVfVU5TUEVDSUZJRU'
    'QQABIdChlCTFVFVE9PVEhfU1RBVFVTX1NOQVBTSE9UEAESIwofQkxVRVRPT1RIX1BBSVJJTkdf'
    'V0lORE9XX09QRU5FRBACEh0KGUJMVUVUT09USF9DT05GSVJNX1BBU1NLRVkQAxIUChBCTFVFVE'
    '9PVEhfUEFJUkVEEAQSHAoYQkxVRVRPT1RIX1BBSVJJTkdfRkFJTEVEEAUSIwofQkxVRVRPT1RI'
    'X1BBSVJJTkdfV0lORE9XX0NMT1NFRBAGEh4KGkJMVUVUT09USF9ERVZJQ0VfQ09OTkVDVEVEEA'
    'cSIQodQkxVRVRPT1RIX0RFVklDRV9ESVNDT05ORUNURUQQCBIhCh1CTFVFVE9PVEhfQURBUFRF'
    'Ul9VTkFWQUlMQUJMRRAJEh8KG0JMVUVUT09USF9BREFQVEVSX0FWQUlMQUJMRRAKEh0KGUJMVU'
    'VUT09USF9FTkFCTEVEX0NIQU5HRUQQCxIhCh1CTFVFVE9PVEhfUEhPTkVfVFJBQ0tfQ0hBTkdF'
    'RBAM');

@$core.Deprecated('Use pairingFailureDescriptor instead')
const PairingFailure$json = {
  '1': 'PairingFailure',
  '2': [
    {'1': 'PAIRING_FAILURE_UNSPECIFIED', '2': 0},
    {'1': 'PAIRING_FAILURE_REJECTED', '2': 1},
    {'1': 'PAIRING_FAILURE_TIMEOUT', '2': 2},
    {'1': 'PAIRING_FAILURE_CANCELLED', '2': 3},
  ],
};

/// Descriptor for `PairingFailure`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List pairingFailureDescriptor = $convert.base64Decode(
    'Cg5QYWlyaW5nRmFpbHVyZRIfChtQQUlSSU5HX0ZBSUxVUkVfVU5TUEVDSUZJRUQQABIcChhQQU'
    'lSSU5HX0ZBSUxVUkVfUkVKRUNURUQQARIbChdQQUlSSU5HX0ZBSUxVUkVfVElNRU9VVBACEh0K'
    'GVBBSVJJTkdfRkFJTFVSRV9DQU5DRUxMRUQQAw==');

@$core.Deprecated('Use phoneCommandDescriptor instead')
const PhoneCommand$json = {
  '1': 'PhoneCommand',
  '2': [
    {'1': 'PHONE_COMMAND_UNSPECIFIED', '2': 0},
    {'1': 'PHONE_COMMAND_PLAY', '2': 1},
    {'1': 'PHONE_COMMAND_PAUSE', '2': 2},
    {'1': 'PHONE_COMMAND_NEXT', '2': 3},
    {'1': 'PHONE_COMMAND_PREVIOUS', '2': 4},
  ],
};

/// Descriptor for `PhoneCommand`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List phoneCommandDescriptor = $convert.base64Decode(
    'CgxQaG9uZUNvbW1hbmQSHQoZUEhPTkVfQ09NTUFORF9VTlNQRUNJRklFRBAAEhYKElBIT05FX0'
    'NPTU1BTkRfUExBWRABEhcKE1BIT05FX0NPTU1BTkRfUEFVU0UQAhIWChJQSE9ORV9DT01NQU5E'
    'X05FWFQQAxIaChZQSE9ORV9DT01NQU5EX1BSRVZJT1VTEAQ=');

@$core.Deprecated('Use audioOutputDescriptor instead')
const AudioOutput$json = {
  '1': 'AudioOutput',
  '2': [
    {'1': 'card_id', '3': 1, '4': 1, '5': 9, '10': 'cardId'},
    {'1': 'index', '3': 2, '4': 1, '5': 13, '10': 'index'},
    {'1': 'name', '3': 3, '4': 1, '5': 9, '10': 'name'},
    {'1': 'configured', '3': 4, '4': 1, '5': 8, '10': 'configured'},
  ],
};

/// Descriptor for `AudioOutput`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List audioOutputDescriptor = $convert.base64Decode(
    'CgtBdWRpb091dHB1dBIXCgdjYXJkX2lkGAEgASgJUgZjYXJkSWQSFAoFaW5kZXgYAiABKA1SBW'
    'luZGV4EhIKBG5hbWUYAyABKAlSBG5hbWUSHgoKY29uZmlndXJlZBgEIAEoCFIKY29uZmlndXJl'
    'ZA==');

@$core.Deprecated('Use audioOutputsDescriptor instead')
const AudioOutputs$json = {
  '1': 'AudioOutputs',
  '2': [
    {
      '1': 'outputs',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.AudioOutput',
      '10': 'outputs'
    },
    {'1': 'configured_card', '3': 2, '4': 1, '5': 9, '10': 'configuredCard'},
    {
      '1': 'configured_card_present',
      '3': 3,
      '4': 1,
      '5': 8,
      '10': 'configuredCardPresent'
    },
    {'1': 'mixer_card', '3': 4, '4': 1, '5': 9, '10': 'mixerCard'},
    {'1': 'mixer_control', '3': 5, '4': 1, '5': 9, '10': 'mixerControl'},
  ],
};

/// Descriptor for `AudioOutputs`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List audioOutputsDescriptor = $convert.base64Decode(
    'CgxBdWRpb091dHB1dHMSLgoHb3V0cHV0cxgBIAMoCzIULmNhcm5pbmUuQXVkaW9PdXRwdXRSB2'
    '91dHB1dHMSJwoPY29uZmlndXJlZF9jYXJkGAIgASgJUg5jb25maWd1cmVkQ2FyZBI2Chdjb25m'
    'aWd1cmVkX2NhcmRfcHJlc2VudBgDIAEoCFIVY29uZmlndXJlZENhcmRQcmVzZW50Eh0KCm1peG'
    'VyX2NhcmQYBCABKAlSCW1peGVyQ2FyZBIjCg1taXhlcl9jb250cm9sGAUgASgJUgxtaXhlckNv'
    'bnRyb2w=');

@$core.Deprecated('Use updateStatusDescriptor instead')
const UpdateStatus$json = {
  '1': 'UpdateStatus',
  '2': [
    {
      '1': 'state',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.UpdateState',
      '10': 'state'
    },
    {
      '1': 'installed_version',
      '3': 2,
      '4': 1,
      '5': 9,
      '10': 'installedVersion'
    },
    {
      '1': 'available_version',
      '3': 3,
      '4': 1,
      '5': 9,
      '10': 'availableVersion'
    },
    {'1': 'notes', '3': 4, '4': 1, '5': 9, '10': 'notes'},
    {'1': 'size_bytes', '3': 5, '4': 1, '5': 4, '10': 'sizeBytes'},
    {'1': 'downloaded_bytes', '3': 6, '4': 1, '5': 4, '10': 'downloadedBytes'},
    {
      '1': 'problem',
      '3': 7,
      '4': 1,
      '5': 14,
      '6': '.carnine.UpdateProblem',
      '10': 'problem'
    },
    {'1': 'detail', '3': 8, '4': 1, '5': 9, '10': 'detail'},
    {'1': 'cached_versions', '3': 9, '4': 3, '5': 9, '10': 'cachedVersions'},
  ],
};

/// Descriptor for `UpdateStatus`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List updateStatusDescriptor = $convert.base64Decode(
    'CgxVcGRhdGVTdGF0dXMSKgoFc3RhdGUYASABKA4yFC5jYXJuaW5lLlVwZGF0ZVN0YXRlUgVzdG'
    'F0ZRIrChFpbnN0YWxsZWRfdmVyc2lvbhgCIAEoCVIQaW5zdGFsbGVkVmVyc2lvbhIrChFhdmFp'
    'bGFibGVfdmVyc2lvbhgDIAEoCVIQYXZhaWxhYmxlVmVyc2lvbhIUCgVub3RlcxgEIAEoCVIFbm'
    '90ZXMSHQoKc2l6ZV9ieXRlcxgFIAEoBFIJc2l6ZUJ5dGVzEikKEGRvd25sb2FkZWRfYnl0ZXMY'
    'BiABKARSD2Rvd25sb2FkZWRCeXRlcxIwCgdwcm9ibGVtGAcgASgOMhYuY2FybmluZS5VcGRhdG'
    'VQcm9ibGVtUgdwcm9ibGVtEhYKBmRldGFpbBgIIAEoCVIGZGV0YWlsEicKD2NhY2hlZF92ZXJz'
    'aW9ucxgJIAMoCVIOY2FjaGVkVmVyc2lvbnM=');

@$core.Deprecated('Use installUpdateRequestDescriptor instead')
const InstallUpdateRequest$json = {
  '1': 'InstallUpdateRequest',
  '2': [
    {'1': 'version', '3': 1, '4': 1, '5': 9, '10': 'version'},
  ],
};

/// Descriptor for `InstallUpdateRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List installUpdateRequestDescriptor =
    $convert.base64Decode(
        'ChRJbnN0YWxsVXBkYXRlUmVxdWVzdBIYCgd2ZXJzaW9uGAEgASgJUgd2ZXJzaW9u');

@$core.Deprecated('Use reverseGearStatusDescriptor instead')
const ReverseGearStatus$json = {
  '1': 'ReverseGearStatus',
  '2': [
    {'1': 'configured', '3': 1, '4': 1, '5': 8, '10': 'configured'},
    {
      '1': 'source',
      '3': 2,
      '4': 1,
      '5': 14,
      '6': '.carnine.ReverseGearSourceKind',
      '10': 'source'
    },
    {
      '1': 'gear',
      '3': 3,
      '4': 1,
      '5': 14,
      '6': '.carnine.ReverseGear',
      '10': 'gear'
    },
    {
      '1': 'changed_at_unix_ms',
      '3': 4,
      '4': 1,
      '5': 3,
      '10': 'changedAtUnixMs'
    },
  ],
};

/// Descriptor for `ReverseGearStatus`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List reverseGearStatusDescriptor = $convert.base64Decode(
    'ChFSZXZlcnNlR2VhclN0YXR1cxIeCgpjb25maWd1cmVkGAEgASgIUgpjb25maWd1cmVkEjYKBn'
    'NvdXJjZRgCIAEoDjIeLmNhcm5pbmUuUmV2ZXJzZUdlYXJTb3VyY2VLaW5kUgZzb3VyY2USKAoE'
    'Z2VhchgDIAEoDjIULmNhcm5pbmUuUmV2ZXJzZUdlYXJSBGdlYXISKwoSY2hhbmdlZF9hdF91bm'
    'l4X21zGAQgASgDUg9jaGFuZ2VkQXRVbml4TXM=');

@$core.Deprecated('Use setReverseGearRequestDescriptor instead')
const SetReverseGearRequest$json = {
  '1': 'SetReverseGearRequest',
  '2': [
    {
      '1': 'gear',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.ReverseGear',
      '10': 'gear'
    },
  ],
};

/// Descriptor for `SetReverseGearRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setReverseGearRequestDescriptor = $convert.base64Decode(
    'ChVTZXRSZXZlcnNlR2VhclJlcXVlc3QSKAoEZ2VhchgBIAEoDjIULmNhcm5pbmUuUmV2ZXJzZU'
    'dlYXJSBGdlYXI=');

@$core.Deprecated('Use displayBrightnessDescriptor instead')
const DisplayBrightness$json = {
  '1': 'DisplayBrightness',
  '2': [
    {'1': 'configured', '3': 1, '4': 1, '5': 8, '10': 'configured'},
    {'1': 'available', '3': 2, '4': 1, '5': 8, '10': 'available'},
    {'1': 'percent', '3': 3, '4': 1, '5': 13, '10': 'percent'},
  ],
};

/// Descriptor for `DisplayBrightness`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List displayBrightnessDescriptor = $convert.base64Decode(
    'ChFEaXNwbGF5QnJpZ2h0bmVzcxIeCgpjb25maWd1cmVkGAEgASgIUgpjb25maWd1cmVkEhwKCW'
    'F2YWlsYWJsZRgCIAEoCFIJYXZhaWxhYmxlEhgKB3BlcmNlbnQYAyABKA1SB3BlcmNlbnQ=');

@$core.Deprecated('Use setDisplayBrightnessRequestDescriptor instead')
const SetDisplayBrightnessRequest$json = {
  '1': 'SetDisplayBrightnessRequest',
  '2': [
    {'1': 'percent', '3': 1, '4': 1, '5': 13, '10': 'percent'},
  ],
};

/// Descriptor for `SetDisplayBrightnessRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setDisplayBrightnessRequestDescriptor =
    $convert.base64Decode(
        'ChtTZXREaXNwbGF5QnJpZ2h0bmVzc1JlcXVlc3QSGAoHcGVyY2VudBgBIAEoDVIHcGVyY2VudA'
        '==');

@$core.Deprecated('Use exitPasswordRequestDescriptor instead')
const ExitPasswordRequest$json = {
  '1': 'ExitPasswordRequest',
  '2': [
    {'1': 'password', '3': 1, '4': 1, '5': 9, '10': 'password'},
  ],
};

/// Descriptor for `ExitPasswordRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List exitPasswordRequestDescriptor =
    $convert.base64Decode(
        'ChNFeGl0UGFzc3dvcmRSZXF1ZXN0EhoKCHBhc3N3b3JkGAEgASgJUghwYXNzd29yZA==');

@$core.Deprecated('Use exitPasswordCheckDescriptor instead')
const ExitPasswordCheck$json = {
  '1': 'ExitPasswordCheck',
  '2': [
    {'1': 'valid', '3': 1, '4': 1, '5': 8, '10': 'valid'},
  ],
};

/// Descriptor for `ExitPasswordCheck`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List exitPasswordCheckDescriptor = $convert
    .base64Decode('ChFFeGl0UGFzc3dvcmRDaGVjaxIUCgV2YWxpZBgBIAEoCFIFdmFsaWQ=');

@$core.Deprecated('Use setExitPasswordRequestDescriptor instead')
const SetExitPasswordRequest$json = {
  '1': 'SetExitPasswordRequest',
  '2': [
    {'1': 'current_password', '3': 1, '4': 1, '5': 9, '10': 'currentPassword'},
    {'1': 'new_password', '3': 2, '4': 1, '5': 9, '10': 'newPassword'},
  ],
};

/// Descriptor for `SetExitPasswordRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setExitPasswordRequestDescriptor =
    $convert.base64Decode(
        'ChZTZXRFeGl0UGFzc3dvcmRSZXF1ZXN0EikKEGN1cnJlbnRfcGFzc3dvcmQYASABKAlSD2N1cn'
        'JlbnRQYXNzd29yZBIhCgxuZXdfcGFzc3dvcmQYAiABKAlSC25ld1Bhc3N3b3Jk');

@$core.Deprecated('Use uiStateDescriptor instead')
const UiState$json = {
  '1': 'UiState',
  '2': [
    {
      '1': 'last_page',
      '3': 1,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'lastPage',
      '17': true
    },
    {
      '1': 'language',
      '3': 2,
      '4': 1,
      '5': 9,
      '9': 1,
      '10': 'language',
      '17': true
    },
    {
      '1': 'map_follow_zoom',
      '3': 3,
      '4': 1,
      '5': 13,
      '9': 2,
      '10': 'mapFollowZoom',
      '17': true
    },
    {
      '1': 'traffic_enabled',
      '3': 4,
      '4': 1,
      '5': 8,
      '9': 3,
      '10': 'trafficEnabled',
      '17': true
    },
    {
      '1': 'lane_guidance_style',
      '3': 5,
      '4': 1,
      '5': 14,
      '6': '.carnine.LaneGuidanceStyle',
      '9': 4,
      '10': 'laneGuidanceStyle',
      '17': true
    },
    {
      '1': 'lane_guidance_meters',
      '3': 6,
      '4': 1,
      '5': 13,
      '9': 5,
      '10': 'laneGuidanceMeters',
      '17': true
    },
  ],
  '8': [
    {'1': '_last_page'},
    {'1': '_language'},
    {'1': '_map_follow_zoom'},
    {'1': '_traffic_enabled'},
    {'1': '_lane_guidance_style'},
    {'1': '_lane_guidance_meters'},
  ],
};

/// Descriptor for `UiState`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List uiStateDescriptor = $convert.base64Decode(
    'CgdVaVN0YXRlEiAKCWxhc3RfcGFnZRgBIAEoCUgAUghsYXN0UGFnZYgBARIfCghsYW5ndWFnZR'
    'gCIAEoCUgBUghsYW5ndWFnZYgBARIrCg9tYXBfZm9sbG93X3pvb20YAyABKA1IAlINbWFwRm9s'
    'bG93Wm9vbYgBARIsCg90cmFmZmljX2VuYWJsZWQYBCABKAhIA1IOdHJhZmZpY0VuYWJsZWSIAQ'
    'ESTwoTbGFuZV9ndWlkYW5jZV9zdHlsZRgFIAEoDjIaLmNhcm5pbmUuTGFuZUd1aWRhbmNlU3R5'
    'bGVIBFIRbGFuZUd1aWRhbmNlU3R5bGWIAQESNQoUbGFuZV9ndWlkYW5jZV9tZXRlcnMYBiABKA'
    '1IBVISbGFuZUd1aWRhbmNlTWV0ZXJziAEBQgwKCl9sYXN0X3BhZ2VCCwoJX2xhbmd1YWdlQhIK'
    'EF9tYXBfZm9sbG93X3pvb21CEgoQX3RyYWZmaWNfZW5hYmxlZEIWChRfbGFuZV9ndWlkYW5jZV'
    '9zdHlsZUIXChVfbGFuZV9ndWlkYW5jZV9tZXRlcnM=');

@$core.Deprecated('Use canDataRequestDescriptor instead')
const CanDataRequest$json = {
  '1': 'CanDataRequest',
  '2': [
    {'1': 'sensor_id', '3': 1, '4': 1, '5': 9, '10': 'sensorId'},
  ],
};

/// Descriptor for `CanDataRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List canDataRequestDescriptor = $convert.base64Decode(
    'Cg5DYW5EYXRhUmVxdWVzdBIbCglzZW5zb3JfaWQYASABKAlSCHNlbnNvcklk');

@$core.Deprecated('Use canDataResponseDescriptor instead')
const CanDataResponse$json = {
  '1': 'CanDataResponse',
  '2': [
    {
      '1': 'data',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.CanData',
      '10': 'data'
    },
  ],
};

/// Descriptor for `CanDataResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List canDataResponseDescriptor = $convert.base64Decode(
    'Cg9DYW5EYXRhUmVzcG9uc2USJAoEZGF0YRgBIAMoCzIQLmNhcm5pbmUuQ2FuRGF0YVIEZGF0YQ'
    '==');

@$core.Deprecated('Use canDataDescriptor instead')
const CanData$json = {
  '1': 'CanData',
  '2': [
    {'1': 'sensor_id', '3': 1, '4': 1, '5': 9, '10': 'sensorId'},
    {'1': 'value', '3': 2, '4': 1, '5': 1, '10': 'value'},
    {'1': 'timestamp', '3': 3, '4': 1, '5': 3, '10': 'timestamp'},
  ],
};

/// Descriptor for `CanData`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List canDataDescriptor = $convert.base64Decode(
    'CgdDYW5EYXRhEhsKCXNlbnNvcl9pZBgBIAEoCVIIc2Vuc29ySWQSFAoFdmFsdWUYAiABKAFSBX'
    'ZhbHVlEhwKCXRpbWVzdGFtcBgDIAEoA1IJdGltZXN0YW1w');

@$core.Deprecated('Use commandResponseDescriptor instead')
const CommandResponse$json = {
  '1': 'CommandResponse',
  '2': [
    {'1': 'success', '3': 1, '4': 1, '5': 8, '10': 'success'},
    {'1': 'message', '3': 2, '4': 1, '5': 9, '10': 'message'},
  ],
};

/// Descriptor for `CommandResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List commandResponseDescriptor = $convert.base64Decode(
    'Cg9Db21tYW5kUmVzcG9uc2USGAoHc3VjY2VzcxgBIAEoCFIHc3VjY2VzcxIYCgdtZXNzYWdlGA'
    'IgASgJUgdtZXNzYWdl');

@$core.Deprecated('Use emptyDescriptor instead')
const Empty$json = {
  '1': 'Empty',
};

/// Descriptor for `Empty`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List emptyDescriptor =
    $convert.base64Decode('CgVFbXB0eQ==');

@$core.Deprecated('Use serviceVersionDescriptor instead')
const ServiceVersion$json = {
  '1': 'ServiceVersion',
  '2': [
    {'1': 'major', '3': 1, '4': 1, '5': 13, '10': 'major'},
    {'1': 'minor', '3': 2, '4': 1, '5': 13, '10': 'minor'},
    {'1': 'patch', '3': 3, '4': 1, '5': 13, '10': 'patch'},
  ],
};

/// Descriptor for `ServiceVersion`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List serviceVersionDescriptor = $convert.base64Decode(
    'Cg5TZXJ2aWNlVmVyc2lvbhIUCgVtYWpvchgBIAEoDVIFbWFqb3ISFAoFbWlub3IYAiABKA1SBW'
    '1pbm9yEhQKBXBhdGNoGAMgASgNUgVwYXRjaA==');

@$core.Deprecated('Use mediaIdDescriptor instead')
const MediaId$json = {
  '1': 'MediaId',
  '2': [
    {'1': 'value', '3': 1, '4': 1, '5': 4, '10': 'value'},
  ],
};

/// Descriptor for `MediaId`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List mediaIdDescriptor =
    $convert.base64Decode('CgdNZWRpYUlkEhQKBXZhbHVlGAEgASgEUgV2YWx1ZQ==');

@$core.Deprecated('Use playlistEntryIdDescriptor instead')
const PlaylistEntryId$json = {
  '1': 'PlaylistEntryId',
  '2': [
    {'1': 'value', '3': 1, '4': 1, '5': 4, '10': 'value'},
  ],
};

/// Descriptor for `PlaylistEntryId`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playlistEntryIdDescriptor = $convert
    .base64Decode('Cg9QbGF5bGlzdEVudHJ5SWQSFAoFdmFsdWUYASABKARSBXZhbHVl');

@$core.Deprecated('Use queueEntryIdDescriptor instead')
const QueueEntryId$json = {
  '1': 'QueueEntryId',
  '2': [
    {'1': 'value', '3': 1, '4': 1, '5': 4, '10': 'value'},
  ],
};

/// Descriptor for `QueueEntryId`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List queueEntryIdDescriptor =
    $convert.base64Decode('CgxRdWV1ZUVudHJ5SWQSFAoFdmFsdWUYASABKARSBXZhbHVl');

@$core.Deprecated('Use sourceIdDescriptor instead')
const SourceId$json = {
  '1': 'SourceId',
  '2': [
    {'1': 'value', '3': 1, '4': 1, '5': 4, '10': 'value'},
  ],
};

/// Descriptor for `SourceId`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List sourceIdDescriptor =
    $convert.base64Decode('CghTb3VyY2VJZBIUCgV2YWx1ZRgBIAEoBFIFdmFsdWU=');

@$core.Deprecated('Use scanIdDescriptor instead')
const ScanId$json = {
  '1': 'ScanId',
  '2': [
    {'1': 'value', '3': 1, '4': 1, '5': 4, '10': 'value'},
  ],
};

/// Descriptor for `ScanId`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List scanIdDescriptor =
    $convert.base64Decode('CgZTY2FuSWQSFAoFdmFsdWUYASABKARSBXZhbHVl');

@$core.Deprecated('Use playRequestDescriptor instead')
const PlayRequest$json = {
  '1': 'PlayRequest',
  '2': [
    {'1': 'media_path', '3': 1, '4': 1, '5': 9, '10': 'mediaPath'},
  ],
};

/// Descriptor for `PlayRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playRequestDescriptor = $convert.base64Decode(
    'CgtQbGF5UmVxdWVzdBIdCgptZWRpYV9wYXRoGAEgASgJUgltZWRpYVBhdGg=');

@$core.Deprecated('Use searchMediaRequestDescriptor instead')
const SearchMediaRequest$json = {
  '1': 'SearchMediaRequest',
  '2': [
    {'1': 'query', '3': 1, '4': 1, '5': 9, '10': 'query'},
  ],
};

/// Descriptor for `SearchMediaRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchMediaRequestDescriptor = $convert
    .base64Decode('ChJTZWFyY2hNZWRpYVJlcXVlc3QSFAoFcXVlcnkYASABKAlSBXF1ZXJ5');

@$core.Deprecated('Use searchMediaResponseDescriptor instead')
const SearchMediaResponse$json = {
  '1': 'SearchMediaResponse',
  '2': [
    {
      '1': 'items',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.MediaItem',
      '10': 'items'
    },
  ],
};

/// Descriptor for `SearchMediaResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchMediaResponseDescriptor = $convert.base64Decode(
    'ChNTZWFyY2hNZWRpYVJlc3BvbnNlEigKBWl0ZW1zGAEgAygLMhIuY2FybmluZS5NZWRpYUl0ZW'
    '1SBWl0ZW1z');

@$core.Deprecated('Use rescanMediaRequestDescriptor instead')
const RescanMediaRequest$json = {
  '1': 'RescanMediaRequest',
};

/// Descriptor for `RescanMediaRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List rescanMediaRequestDescriptor =
    $convert.base64Decode('ChJSZXNjYW5NZWRpYVJlcXVlc3Q=');

@$core.Deprecated('Use importMusicVolumeRequestDescriptor instead')
const ImportMusicVolumeRequest$json = {
  '1': 'ImportMusicVolumeRequest',
  '2': [
    {'1': 'source_path', '3': 1, '4': 1, '5': 9, '10': 'sourcePath'},
  ],
};

/// Descriptor for `ImportMusicVolumeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List importMusicVolumeRequestDescriptor =
    $convert.base64Decode(
        'ChhJbXBvcnRNdXNpY1ZvbHVtZVJlcXVlc3QSHwoLc291cmNlX3BhdGgYASABKAlSCnNvdXJjZV'
        'BhdGg=');

@$core.Deprecated('Use libraryEventDescriptor instead')
const LibraryEvent$json = {
  '1': 'LibraryEvent',
  '2': [
    {
      '1': 'event',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.LibraryEventType',
      '10': 'event'
    },
    {'1': 'scan_id', '3': 2, '4': 1, '5': 4, '10': 'scanId'},
    {'1': 'processed', '3': 3, '4': 1, '5': 4, '10': 'processed'},
    {'1': 'imported', '3': 4, '4': 1, '5': 4, '10': 'imported'},
    {'1': 'path', '3': 5, '4': 1, '5': 9, '10': 'path'},
    {'1': 'message', '3': 6, '4': 1, '5': 9, '10': 'message'},
    {'1': 'source_label', '3': 7, '4': 1, '5': 9, '10': 'sourceLabel'},
    {'1': 'source_path', '3': 8, '4': 1, '5': 9, '10': 'sourcePath'},
    {'1': 'matching_files', '3': 9, '4': 1, '5': 4, '10': 'matchingFiles'},
    {'1': 'playlist_id', '3': 10, '4': 1, '5': 4, '10': 'playlistId'},
    {'1': 'playlist_name', '3': 11, '4': 1, '5': 9, '10': 'playlistName'},
  ],
};

/// Descriptor for `LibraryEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List libraryEventDescriptor = $convert.base64Decode(
    'CgxMaWJyYXJ5RXZlbnQSLwoFZXZlbnQYASABKA4yGS5jYXJuaW5lLkxpYnJhcnlFdmVudFR5cG'
    'VSBWV2ZW50EhcKB3NjYW5faWQYAiABKARSBnNjYW5JZBIcCglwcm9jZXNzZWQYAyABKARSCXBy'
    'b2Nlc3NlZBIaCghpbXBvcnRlZBgEIAEoBFIIaW1wb3J0ZWQSEgoEcGF0aBgFIAEoCVIEcGF0aB'
    'IYCgdtZXNzYWdlGAYgASgJUgdtZXNzYWdlEiEKDHNvdXJjZV9sYWJlbBgHIAEoCVILc291cmNl'
    'TGFiZWwSHwoLc291cmNlX3BhdGgYCCABKAlSCnNvdXJjZVBhdGgSJQoObWF0Y2hpbmdfZmlsZX'
    'MYCSABKARSDW1hdGNoaW5nRmlsZXMSHwoLcGxheWxpc3RfaWQYCiABKARSCnBsYXlsaXN0SWQS'
    'IwoNcGxheWxpc3RfbmFtZRgLIAEoCVIMcGxheWxpc3ROYW1l');

@$core.Deprecated('Use mediaItemDescriptor instead')
const MediaItem$json = {
  '1': 'MediaItem',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 4, '10': 'id'},
    {'1': 'source_id', '3': 2, '4': 1, '5': 4, '10': 'sourceId'},
    {'1': 'path', '3': 3, '4': 1, '5': 9, '10': 'path'},
    {'1': 'title', '3': 4, '4': 1, '5': 9, '10': 'title'},
    {'1': 'artist', '3': 5, '4': 1, '5': 9, '10': 'artist'},
    {'1': 'duration_ms', '3': 6, '4': 1, '5': 3, '10': 'durationMs'},
    {'1': 'status', '3': 7, '4': 1, '5': 9, '10': 'status'},
    {'1': 'has_cover_art', '3': 8, '4': 1, '5': 8, '10': 'hasCoverArt'},
  ],
};

/// Descriptor for `MediaItem`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List mediaItemDescriptor = $convert.base64Decode(
    'CglNZWRpYUl0ZW0SDgoCaWQYASABKARSAmlkEhsKCXNvdXJjZV9pZBgCIAEoBFIIc291cmNlSW'
    'QSEgoEcGF0aBgDIAEoCVIEcGF0aBIUCgV0aXRsZRgEIAEoCVIFdGl0bGUSFgoGYXJ0aXN0GAUg'
    'ASgJUgZhcnRpc3QSHwoLZHVyYXRpb25fbXMYBiABKANSCmR1cmF0aW9uTXMSFgoGc3RhdHVzGA'
    'cgASgJUgZzdGF0dXMSIgoNaGFzX2NvdmVyX2FydBgIIAEoCFILaGFzQ292ZXJBcnQ=');

@$core.Deprecated('Use playlistDescriptor instead')
const Playlist$json = {
  '1': 'Playlist',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 4, '10': 'id'},
    {'1': 'name', '3': 2, '4': 1, '5': 9, '10': 'name'},
    {
      '1': 'entries',
      '3': 3,
      '4': 3,
      '5': 11,
      '6': '.carnine.PlaylistEntry',
      '10': 'entries'
    },
    {'1': 'has_cover_art', '3': 4, '4': 1, '5': 8, '10': 'hasCoverArt'},
  ],
};

/// Descriptor for `Playlist`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playlistDescriptor = $convert.base64Decode(
    'CghQbGF5bGlzdBIOCgJpZBgBIAEoBFICaWQSEgoEbmFtZRgCIAEoCVIEbmFtZRIwCgdlbnRyaW'
    'VzGAMgAygLMhYuY2FybmluZS5QbGF5bGlzdEVudHJ5UgdlbnRyaWVzEiIKDWhhc19jb3Zlcl9h'
    'cnQYBCABKAhSC2hhc0NvdmVyQXJ0');

@$core.Deprecated('Use getCoverArtRequestDescriptor instead')
const GetCoverArtRequest$json = {
  '1': 'GetCoverArtRequest',
  '2': [
    {'1': 'media_id', '3': 1, '4': 1, '5': 4, '9': 0, '10': 'mediaId'},
    {'1': 'playlist_id', '3': 2, '4': 1, '5': 4, '9': 0, '10': 'playlistId'},
  ],
  '8': [
    {'1': 'target'},
  ],
};

/// Descriptor for `GetCoverArtRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getCoverArtRequestDescriptor = $convert.base64Decode(
    'ChJHZXRDb3ZlckFydFJlcXVlc3QSGwoIbWVkaWFfaWQYASABKARIAFIHbWVkaWFJZBIhCgtwbG'
    'F5bGlzdF9pZBgCIAEoBEgAUgpwbGF5bGlzdElkQggKBnRhcmdldA==');

@$core.Deprecated('Use getCoverArtResponseDescriptor instead')
const GetCoverArtResponse$json = {
  '1': 'GetCoverArtResponse',
  '2': [
    {'1': 'data', '3': 1, '4': 1, '5': 12, '10': 'data'},
    {'1': 'mime_type', '3': 2, '4': 1, '5': 9, '10': 'mimeType'},
  ],
};

/// Descriptor for `GetCoverArtResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getCoverArtResponseDescriptor = $convert.base64Decode(
    'ChNHZXRDb3ZlckFydFJlc3BvbnNlEhIKBGRhdGEYASABKAxSBGRhdGESGwoJbWltZV90eXBlGA'
    'IgASgJUghtaW1lVHlwZQ==');

@$core.Deprecated('Use playlistEntryDescriptor instead')
const PlaylistEntry$json = {
  '1': 'PlaylistEntry',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 4, '10': 'id'},
    {'1': 'playlist_id', '3': 2, '4': 1, '5': 4, '10': 'playlistId'},
    {'1': 'media_id', '3': 3, '4': 1, '5': 4, '10': 'mediaId'},
    {'1': 'position', '3': 4, '4': 1, '5': 4, '10': 'position'},
  ],
};

/// Descriptor for `PlaylistEntry`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playlistEntryDescriptor = $convert.base64Decode(
    'Cg1QbGF5bGlzdEVudHJ5Eg4KAmlkGAEgASgEUgJpZBIfCgtwbGF5bGlzdF9pZBgCIAEoBFIKcG'
    'xheWxpc3RJZBIZCghtZWRpYV9pZBgDIAEoBFIHbWVkaWFJZBIaCghwb3NpdGlvbhgEIAEoBFII'
    'cG9zaXRpb24=');

@$core.Deprecated('Use playPlaylistRequestDescriptor instead')
const PlayPlaylistRequest$json = {
  '1': 'PlayPlaylistRequest',
  '2': [
    {'1': 'playlist_id', '3': 1, '4': 1, '5': 4, '10': 'playlistId'},
  ],
};

/// Descriptor for `PlayPlaylistRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playPlaylistRequestDescriptor = $convert.base64Decode(
    'ChNQbGF5UGxheWxpc3RSZXF1ZXN0Eh8KC3BsYXlsaXN0X2lkGAEgASgEUgpwbGF5bGlzdElk');

@$core.Deprecated('Use seekRequestDescriptor instead')
const SeekRequest$json = {
  '1': 'SeekRequest',
  '2': [
    {'1': 'delta_ms', '3': 1, '4': 1, '5': 3, '10': 'deltaMs'},
  ],
};

/// Descriptor for `SeekRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List seekRequestDescriptor = $convert
    .base64Decode('CgtTZWVrUmVxdWVzdBIZCghkZWx0YV9tcxgBIAEoA1IHZGVsdGFNcw==');

@$core.Deprecated('Use playQueueEntryRequestDescriptor instead')
const PlayQueueEntryRequest$json = {
  '1': 'PlayQueueEntryRequest',
  '2': [
    {'1': 'index', '3': 1, '4': 1, '5': 13, '10': 'index'},
    {'1': 'playlist_id', '3': 2, '4': 1, '5': 4, '10': 'playlistId'},
  ],
};

/// Descriptor for `PlayQueueEntryRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playQueueEntryRequestDescriptor = $convert.base64Decode(
    'ChVQbGF5UXVldWVFbnRyeVJlcXVlc3QSFAoFaW5kZXgYASABKA1SBWluZGV4Eh8KC3BsYXlsaX'
    'N0X2lkGAIgASgEUgpwbGF5bGlzdElk');

@$core.Deprecated('Use createPlaylistRequestDescriptor instead')
const CreatePlaylistRequest$json = {
  '1': 'CreatePlaylistRequest',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
  ],
};

/// Descriptor for `CreatePlaylistRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List createPlaylistRequestDescriptor =
    $convert.base64Decode(
        'ChVDcmVhdGVQbGF5bGlzdFJlcXVlc3QSEgoEbmFtZRgBIAEoCVIEbmFtZQ==');

@$core.Deprecated('Use listPlaylistsResponseDescriptor instead')
const ListPlaylistsResponse$json = {
  '1': 'ListPlaylistsResponse',
  '2': [
    {
      '1': 'playlists',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.Playlist',
      '10': 'playlists'
    },
  ],
};

/// Descriptor for `ListPlaylistsResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List listPlaylistsResponseDescriptor = $convert.base64Decode(
    'ChVMaXN0UGxheWxpc3RzUmVzcG9uc2USLwoJcGxheWxpc3RzGAEgAygLMhEuY2FybmluZS5QbG'
    'F5bGlzdFIJcGxheWxpc3Rz');

@$core.Deprecated('Use addPlaylistEntryRequestDescriptor instead')
const AddPlaylistEntryRequest$json = {
  '1': 'AddPlaylistEntryRequest',
  '2': [
    {'1': 'playlist_id', '3': 1, '4': 1, '5': 4, '10': 'playlistId'},
    {'1': 'media_id', '3': 2, '4': 1, '5': 4, '10': 'mediaId'},
  ],
};

/// Descriptor for `AddPlaylistEntryRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List addPlaylistEntryRequestDescriptor =
    $convert.base64Decode(
        'ChdBZGRQbGF5bGlzdEVudHJ5UmVxdWVzdBIfCgtwbGF5bGlzdF9pZBgBIAEoBFIKcGxheWxpc3'
        'RJZBIZCghtZWRpYV9pZBgCIAEoBFIHbWVkaWFJZA==');

@$core.Deprecated('Use getPlaylistRequestDescriptor instead')
const GetPlaylistRequest$json = {
  '1': 'GetPlaylistRequest',
  '2': [
    {'1': 'playlist_id', '3': 1, '4': 1, '5': 4, '10': 'playlistId'},
  ],
};

/// Descriptor for `GetPlaylistRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getPlaylistRequestDescriptor = $convert.base64Decode(
    'ChJHZXRQbGF5bGlzdFJlcXVlc3QSHwoLcGxheWxpc3RfaWQYASABKARSCnBsYXlsaXN0SWQ=');

@$core.Deprecated('Use renamePlaylistRequestDescriptor instead')
const RenamePlaylistRequest$json = {
  '1': 'RenamePlaylistRequest',
  '2': [
    {'1': 'playlist_id', '3': 1, '4': 1, '5': 4, '10': 'playlistId'},
    {'1': 'name', '3': 2, '4': 1, '5': 9, '10': 'name'},
  ],
};

/// Descriptor for `RenamePlaylistRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List renamePlaylistRequestDescriptor = $convert.base64Decode(
    'ChVSZW5hbWVQbGF5bGlzdFJlcXVlc3QSHwoLcGxheWxpc3RfaWQYASABKARSCnBsYXlsaXN0SW'
    'QSEgoEbmFtZRgCIAEoCVIEbmFtZQ==');

@$core.Deprecated('Use deletePlaylistRequestDescriptor instead')
const DeletePlaylistRequest$json = {
  '1': 'DeletePlaylistRequest',
  '2': [
    {'1': 'playlist_id', '3': 1, '4': 1, '5': 4, '10': 'playlistId'},
  ],
};

/// Descriptor for `DeletePlaylistRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List deletePlaylistRequestDescriptor = $convert.base64Decode(
    'ChVEZWxldGVQbGF5bGlzdFJlcXVlc3QSHwoLcGxheWxpc3RfaWQYASABKARSCnBsYXlsaXN0SW'
    'Q=');

@$core.Deprecated('Use removePlaylistEntryRequestDescriptor instead')
const RemovePlaylistEntryRequest$json = {
  '1': 'RemovePlaylistEntryRequest',
  '2': [
    {'1': 'entry_id', '3': 1, '4': 1, '5': 4, '10': 'entryId'},
  ],
};

/// Descriptor for `RemovePlaylistEntryRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List removePlaylistEntryRequestDescriptor =
    $convert.base64Decode(
        'ChpSZW1vdmVQbGF5bGlzdEVudHJ5UmVxdWVzdBIZCghlbnRyeV9pZBgBIAEoBFIHZW50cnlJZA'
        '==');

@$core.Deprecated('Use playerStateDescriptor instead')
const PlayerState$json = {
  '1': 'PlayerState',
  '2': [
    {'1': 'status', '3': 1, '4': 1, '5': 9, '10': 'status'},
    {'1': 'media_path', '3': 2, '4': 1, '5': 9, '10': 'mediaPath'},
    {'1': 'position_ms', '3': 3, '4': 1, '5': 3, '10': 'positionMs'},
    {'1': 'duration_ms', '3': 4, '4': 1, '5': 3, '10': 'durationMs'},
    {'1': 'playlist_id', '3': 5, '4': 1, '5': 4, '10': 'playlistId'},
    {
      '1': 'repeat_mode',
      '3': 6,
      '4': 1,
      '5': 14,
      '6': '.carnine.RepeatMode',
      '10': 'repeatMode'
    },
    {'1': 'shuffle_enabled', '3': 7, '4': 1, '5': 8, '10': 'shuffleEnabled'},
    {
      '1': 'source',
      '3': 8,
      '4': 1,
      '5': 14,
      '6': '.carnine.PlaybackSource',
      '10': 'source'
    },
    {'1': 'phone_name', '3': 9, '4': 1, '5': 9, '10': 'phoneName'},
  ],
};

/// Descriptor for `PlayerState`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playerStateDescriptor = $convert.base64Decode(
    'CgtQbGF5ZXJTdGF0ZRIWCgZzdGF0dXMYASABKAlSBnN0YXR1cxIdCgptZWRpYV9wYXRoGAIgAS'
    'gJUgltZWRpYVBhdGgSHwoLcG9zaXRpb25fbXMYAyABKANSCnBvc2l0aW9uTXMSHwoLZHVyYXRp'
    'b25fbXMYBCABKANSCmR1cmF0aW9uTXMSHwoLcGxheWxpc3RfaWQYBSABKARSCnBsYXlsaXN0SW'
    'QSNAoLcmVwZWF0X21vZGUYBiABKA4yEy5jYXJuaW5lLlJlcGVhdE1vZGVSCnJlcGVhdE1vZGUS'
    'JwoPc2h1ZmZsZV9lbmFibGVkGAcgASgIUg5zaHVmZmxlRW5hYmxlZBIvCgZzb3VyY2UYCCABKA'
    '4yFy5jYXJuaW5lLlBsYXliYWNrU291cmNlUgZzb3VyY2USHQoKcGhvbmVfbmFtZRgJIAEoCVIJ'
    'cGhvbmVOYW1l');

@$core.Deprecated('Use playerEventDescriptor instead')
const PlayerEvent$json = {
  '1': 'PlayerEvent',
  '2': [
    {
      '1': 'event',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.PlayerEventType',
      '10': 'event'
    },
    {
      '1': 'state',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.carnine.PlayerState',
      '10': 'state'
    },
    {'1': 'message', '3': 3, '4': 1, '5': 9, '10': 'message'},
  ],
};

/// Descriptor for `PlayerEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List playerEventDescriptor = $convert.base64Decode(
    'CgtQbGF5ZXJFdmVudBIuCgVldmVudBgBIAEoDjIYLmNhcm5pbmUuUGxheWVyRXZlbnRUeXBlUg'
    'VldmVudBIqCgVzdGF0ZRgCIAEoCzIULmNhcm5pbmUuUGxheWVyU3RhdGVSBXN0YXRlEhgKB21l'
    'c3NhZ2UYAyABKAlSB21lc3NhZ2U=');

@$core.Deprecated('Use setRepeatModeRequestDescriptor instead')
const SetRepeatModeRequest$json = {
  '1': 'SetRepeatModeRequest',
  '2': [
    {
      '1': 'mode',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.RepeatMode',
      '10': 'mode'
    },
  ],
};

/// Descriptor for `SetRepeatModeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setRepeatModeRequestDescriptor = $convert.base64Decode(
    'ChRTZXRSZXBlYXRNb2RlUmVxdWVzdBInCgRtb2RlGAEgASgOMhMuY2FybmluZS5SZXBlYXRNb2'
    'RlUgRtb2Rl');

@$core.Deprecated('Use setShuffleModeRequestDescriptor instead')
const SetShuffleModeRequest$json = {
  '1': 'SetShuffleModeRequest',
  '2': [
    {'1': 'enabled', '3': 1, '4': 1, '5': 8, '10': 'enabled'},
  ],
};

/// Descriptor for `SetShuffleModeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setShuffleModeRequestDescriptor =
    $convert.base64Decode(
        'ChVTZXRTaHVmZmxlTW9kZVJlcXVlc3QSGAoHZW5hYmxlZBgBIAEoCFIHZW5hYmxlZA==');

@$core.Deprecated('Use audioEventDescriptor instead')
const AudioEvent$json = {
  '1': 'AudioEvent',
  '2': [
    {
      '1': 'event',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.AudioEventType',
      '10': 'event'
    },
    {'1': 'message', '3': 2, '4': 1, '5': 9, '10': 'message'},
  ],
};

/// Descriptor for `AudioEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List audioEventDescriptor = $convert.base64Decode(
    'CgpBdWRpb0V2ZW50Ei0KBWV2ZW50GAEgASgOMhcuY2FybmluZS5BdWRpb0V2ZW50VHlwZVIFZX'
    'ZlbnQSGAoHbWVzc2FnZRgCIAEoCVIHbWVzc2FnZQ==');

@$core.Deprecated('Use setVolumeRequestDescriptor instead')
const SetVolumeRequest$json = {
  '1': 'SetVolumeRequest',
  '2': [
    {'1': 'percent', '3': 1, '4': 1, '5': 13, '10': 'percent'},
  ],
};

/// Descriptor for `SetVolumeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setVolumeRequestDescriptor = $convert.base64Decode(
    'ChBTZXRWb2x1bWVSZXF1ZXN0EhgKB3BlcmNlbnQYASABKA1SB3BlcmNlbnQ=');

@$core.Deprecated('Use volumeResponseDescriptor instead')
const VolumeResponse$json = {
  '1': 'VolumeResponse',
  '2': [
    {'1': 'percent', '3': 1, '4': 1, '5': 13, '10': 'percent'},
  ],
};

/// Descriptor for `VolumeResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List volumeResponseDescriptor = $convert
    .base64Decode('Cg5Wb2x1bWVSZXNwb25zZRIYCgdwZXJjZW50GAEgASgNUgdwZXJjZW50');

@$core.Deprecated('Use configurationDescriptor instead')
const Configuration$json = {
  '1': 'Configuration',
  '2': [
    {'1': 'socket_path', '3': 1, '4': 1, '5': 9, '10': 'socketPath'},
    {'1': 'database_path', '3': 2, '4': 1, '5': 9, '10': 'databasePath'},
    {'1': 'media_folders', '3': 3, '4': 3, '5': 9, '10': 'mediaFolders'},
    {
      '1': 'supported_formats',
      '3': 4,
      '4': 3,
      '5': 9,
      '10': 'supportedFormats'
    },
    {'1': 'rescan_on_start', '3': 5, '4': 1, '5': 8, '10': 'rescanOnStart'},
    {'1': 'resume_mode', '3': 6, '4': 1, '5': 9, '10': 'resumeMode'},
    {'1': 'log_directory', '3': 12, '4': 1, '5': 9, '10': 'logDirectory'},
    {'1': 'log_level', '3': 13, '4': 1, '5': 9, '10': 'logLevel'},
    {'1': 'cover_cache_dir', '3': 14, '4': 1, '5': 9, '10': 'coverCacheDir'},
    {'1': 'tcp_address', '3': 15, '4': 1, '5': 9, '10': 'tcpAddress'},
    {'1': 'socket_mode', '3': 19, '4': 1, '5': 9, '10': 'socketMode'},
    {
      '1': 'metrics_interval_seconds',
      '3': 16,
      '4': 1,
      '5': 4,
      '10': 'metricsIntervalSeconds'
    },
    {
      '1': 'disk_metrics_interval_seconds',
      '3': 17,
      '4': 1,
      '5': 4,
      '10': 'diskMetricsIntervalSeconds'
    },
    {'1': 'disk_paths', '3': 18, '4': 3, '5': 9, '10': 'diskPaths'},
  ],
  '9': [
    {'1': 11, '2': 12},
  ],
  '10': ['navigation_interrupt'],
};

/// Descriptor for `Configuration`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List configurationDescriptor = $convert.base64Decode(
    'Cg1Db25maWd1cmF0aW9uEh8KC3NvY2tldF9wYXRoGAEgASgJUgpzb2NrZXRQYXRoEiMKDWRhdG'
    'FiYXNlX3BhdGgYAiABKAlSDGRhdGFiYXNlUGF0aBIjCg1tZWRpYV9mb2xkZXJzGAMgAygJUgxt'
    'ZWRpYUZvbGRlcnMSKwoRc3VwcG9ydGVkX2Zvcm1hdHMYBCADKAlSEHN1cHBvcnRlZEZvcm1hdH'
    'MSJgoPcmVzY2FuX29uX3N0YXJ0GAUgASgIUg1yZXNjYW5PblN0YXJ0Eh8KC3Jlc3VtZV9tb2Rl'
    'GAYgASgJUgpyZXN1bWVNb2RlEiMKDWxvZ19kaXJlY3RvcnkYDCABKAlSDGxvZ0RpcmVjdG9yeR'
    'IbCglsb2dfbGV2ZWwYDSABKAlSCGxvZ0xldmVsEiYKD2NvdmVyX2NhY2hlX2RpchgOIAEoCVIN'
    'Y292ZXJDYWNoZURpchIfCgt0Y3BfYWRkcmVzcxgPIAEoCVIKdGNwQWRkcmVzcxIfCgtzb2NrZX'
    'RfbW9kZRgTIAEoCVIKc29ja2V0TW9kZRI4ChhtZXRyaWNzX2ludGVydmFsX3NlY29uZHMYECAB'
    'KARSFm1ldHJpY3NJbnRlcnZhbFNlY29uZHMSQQodZGlza19tZXRyaWNzX2ludGVydmFsX3NlY2'
    '9uZHMYESABKARSGmRpc2tNZXRyaWNzSW50ZXJ2YWxTZWNvbmRzEh0KCmRpc2tfcGF0aHMYEiAD'
    'KAlSCWRpc2tQYXRoc0oECAsQDFIUbmF2aWdhdGlvbl9pbnRlcnJ1cHQ=');

@$core.Deprecated('Use diskUsageDescriptor instead')
const DiskUsage$json = {
  '1': 'DiskUsage',
  '2': [
    {'1': 'path', '3': 1, '4': 1, '5': 9, '10': 'path'},
    {'1': 'mount_point', '3': 2, '4': 1, '5': 9, '10': 'mountPoint'},
    {'1': 'total_bytes', '3': 3, '4': 1, '5': 4, '10': 'totalBytes'},
    {'1': 'available_bytes', '3': 4, '4': 1, '5': 4, '10': 'availableBytes'},
    {'1': 'used_percent', '3': 5, '4': 1, '5': 1, '10': 'usedPercent'},
  ],
};

/// Descriptor for `DiskUsage`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List diskUsageDescriptor = $convert.base64Decode(
    'CglEaXNrVXNhZ2USEgoEcGF0aBgBIAEoCVIEcGF0aBIfCgttb3VudF9wb2ludBgCIAEoCVIKbW'
    '91bnRQb2ludBIfCgt0b3RhbF9ieXRlcxgDIAEoBFIKdG90YWxCeXRlcxInCg9hdmFpbGFibGVf'
    'Ynl0ZXMYBCABKARSDmF2YWlsYWJsZUJ5dGVzEiEKDHVzZWRfcGVyY2VudBgFIAEoAVILdXNlZF'
    'BlcmNlbnQ=');

@$core.Deprecated('Use systemMetricsDescriptor instead')
const SystemMetrics$json = {
  '1': 'SystemMetrics',
  '2': [
    {
      '1': 'cpu_temperature_celsius',
      '3': 1,
      '4': 1,
      '5': 1,
      '9': 0,
      '10': 'cpuTemperatureCelsius',
      '17': true
    },
    {
      '1': 'cpu_usage_percent',
      '3': 2,
      '4': 1,
      '5': 1,
      '9': 1,
      '10': 'cpuUsagePercent',
      '17': true
    },
    {'1': 'load_average_1m', '3': 3, '4': 1, '5': 1, '10': 'loadAverage1m'},
    {'1': 'load_average_5m', '3': 4, '4': 1, '5': 1, '10': 'loadAverage5m'},
    {'1': 'load_average_15m', '3': 5, '4': 1, '5': 1, '10': 'loadAverage15m'},
    {'1': 'cpu_count', '3': 6, '4': 1, '5': 13, '10': 'cpuCount'},
    {'1': 'uptime_seconds', '3': 7, '4': 1, '5': 4, '10': 'uptimeSeconds'},
    {
      '1': 'sampled_at_unix_ms',
      '3': 8,
      '4': 1,
      '5': 3,
      '10': 'sampledAtUnixMs'
    },
    {
      '1': 'disks',
      '3': 9,
      '4': 3,
      '5': 11,
      '6': '.carnine.DiskUsage',
      '10': 'disks'
    },
    {
      '1': 'disks_sampled_at_unix_ms',
      '3': 10,
      '4': 1,
      '5': 3,
      '10': 'disksSampledAtUnixMs'
    },
  ],
  '8': [
    {'1': '_cpu_temperature_celsius'},
    {'1': '_cpu_usage_percent'},
  ],
};

/// Descriptor for `SystemMetrics`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List systemMetricsDescriptor = $convert.base64Decode(
    'Cg1TeXN0ZW1NZXRyaWNzEjsKF2NwdV90ZW1wZXJhdHVyZV9jZWxzaXVzGAEgASgBSABSFWNwdV'
    'RlbXBlcmF0dXJlQ2Vsc2l1c4gBARIvChFjcHVfdXNhZ2VfcGVyY2VudBgCIAEoAUgBUg9jcHVV'
    'c2FnZVBlcmNlbnSIAQESJgoPbG9hZF9hdmVyYWdlXzFtGAMgASgBUg1sb2FkQXZlcmFnZTFtEi'
    'YKD2xvYWRfYXZlcmFnZV81bRgEIAEoAVINbG9hZEF2ZXJhZ2U1bRIoChBsb2FkX2F2ZXJhZ2Vf'
    'MTVtGAUgASgBUg5sb2FkQXZlcmFnZTE1bRIbCgljcHVfY291bnQYBiABKA1SCGNwdUNvdW50Ei'
    'UKDnVwdGltZV9zZWNvbmRzGAcgASgEUg11cHRpbWVTZWNvbmRzEisKEnNhbXBsZWRfYXRfdW5p'
    'eF9tcxgIIAEoA1IPc2FtcGxlZEF0VW5peE1zEigKBWRpc2tzGAkgAygLMhIuY2FybmluZS5EaX'
    'NrVXNhZ2VSBWRpc2tzEjYKGGRpc2tzX3NhbXBsZWRfYXRfdW5peF9tcxgKIAEoA1IUZGlza3NT'
    'YW1wbGVkQXRVbml4TXNCGgoYX2NwdV90ZW1wZXJhdHVyZV9jZWxzaXVzQhQKEl9jcHVfdXNhZ2'
    'VfcGVyY2VudA==');

@$core.Deprecated('Use thermalStatusDescriptor instead')
const ThermalStatus$json = {
  '1': 'ThermalStatus',
  '2': [
    {'1': 'overheated', '3': 1, '4': 1, '5': 8, '10': 'overheated'},
    {
      '1': 'cpu_temperature_celsius',
      '3': 2,
      '4': 1,
      '5': 1,
      '9': 0,
      '10': 'cpuTemperatureCelsius',
      '17': true
    },
    {'1': 'warn_celsius', '3': 3, '4': 1, '5': 1, '10': 'warnCelsius'},
    {'1': 'clear_celsius', '3': 4, '4': 1, '5': 1, '10': 'clearCelsius'},
    {
      '1': 'changed_at_unix_ms',
      '3': 5,
      '4': 1,
      '5': 3,
      '10': 'changedAtUnixMs'
    },
  ],
  '8': [
    {'1': '_cpu_temperature_celsius'},
  ],
};

/// Descriptor for `ThermalStatus`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List thermalStatusDescriptor = $convert.base64Decode(
    'Cg1UaGVybWFsU3RhdHVzEh4KCm92ZXJoZWF0ZWQYASABKAhSCm92ZXJoZWF0ZWQSOwoXY3B1X3'
    'RlbXBlcmF0dXJlX2NlbHNpdXMYAiABKAFIAFIVY3B1VGVtcGVyYXR1cmVDZWxzaXVziAEBEiEK'
    'DHdhcm5fY2Vsc2l1cxgDIAEoAVILd2FybkNlbHNpdXMSIwoNY2xlYXJfY2Vsc2l1cxgEIAEoAV'
    'IMY2xlYXJDZWxzaXVzEisKEmNoYW5nZWRfYXRfdW5peF9tcxgFIAEoA1IPY2hhbmdlZEF0VW5p'
    'eE1zQhoKGF9jcHVfdGVtcGVyYXR1cmVfY2Vsc2l1cw==');

@$core.Deprecated('Use powerSupplyStatusDescriptor instead')
const PowerSupplyStatus$json = {
  '1': 'PowerSupplyStatus',
  '2': [
    {'1': 'configured', '3': 1, '4': 1, '5': 8, '10': 'configured'},
    {'1': 'connected', '3': 2, '4': 1, '5': 8, '10': 'connected'},
    {
      '1': 'ignition',
      '3': 3,
      '4': 1,
      '5': 8,
      '9': 0,
      '10': 'ignition',
      '17': true
    },
    {
      '1': 'state',
      '3': 4,
      '4': 1,
      '5': 14,
      '6': '.carnine.PowerSupplyState',
      '10': 'state'
    },
    {
      '1': 'input_voltage_volts',
      '3': 5,
      '4': 1,
      '5': 1,
      '9': 1,
      '10': 'inputVoltageVolts',
      '17': true
    },
    {
      '1': 'alive_count',
      '3': 6,
      '4': 1,
      '5': 13,
      '9': 2,
      '10': 'aliveCount',
      '17': true
    },
    {
      '1': 'firmware_version',
      '3': 7,
      '4': 1,
      '5': 9,
      '9': 3,
      '10': 'firmwareVersion',
      '17': true
    },
    {'1': 'service_mode', '3': 8, '4': 1, '5': 8, '10': 'serviceMode'},
    {
      '1': 'board_temperature_celsius',
      '3': 9,
      '4': 1,
      '5': 17,
      '9': 4,
      '10': 'boardTemperatureCelsius',
      '17': true
    },
  ],
  '8': [
    {'1': '_ignition'},
    {'1': '_input_voltage_volts'},
    {'1': '_alive_count'},
    {'1': '_firmware_version'},
    {'1': '_board_temperature_celsius'},
  ],
};

/// Descriptor for `PowerSupplyStatus`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List powerSupplyStatusDescriptor = $convert.base64Decode(
    'ChFQb3dlclN1cHBseVN0YXR1cxIeCgpjb25maWd1cmVkGAEgASgIUgpjb25maWd1cmVkEhwKCW'
    'Nvbm5lY3RlZBgCIAEoCFIJY29ubmVjdGVkEh8KCGlnbml0aW9uGAMgASgISABSCGlnbml0aW9u'
    'iAEBEi8KBXN0YXRlGAQgASgOMhkuY2FybmluZS5Qb3dlclN1cHBseVN0YXRlUgVzdGF0ZRIzCh'
    'NpbnB1dF92b2x0YWdlX3ZvbHRzGAUgASgBSAFSEWlucHV0Vm9sdGFnZVZvbHRziAEBEiQKC2Fs'
    'aXZlX2NvdW50GAYgASgNSAJSCmFsaXZlQ291bnSIAQESLgoQZmlybXdhcmVfdmVyc2lvbhgHIA'
    'EoCUgDUg9maXJtd2FyZVZlcnNpb26IAQESIQoMc2VydmljZV9tb2RlGAggASgIUgtzZXJ2aWNl'
    'TW9kZRI/Chlib2FyZF90ZW1wZXJhdHVyZV9jZWxzaXVzGAkgASgRSARSF2JvYXJkVGVtcGVyYX'
    'R1cmVDZWxzaXVziAEBQgsKCV9pZ25pdGlvbkIWChRfaW5wdXRfdm9sdGFnZV92b2x0c0IOCgxf'
    'YWxpdmVfY291bnRCEwoRX2Zpcm13YXJlX3ZlcnNpb25CHAoaX2JvYXJkX3RlbXBlcmF0dXJlX2'
    'NlbHNpdXM=');

@$core.Deprecated('Use powerSupplyServiceModeRequestDescriptor instead')
const PowerSupplyServiceModeRequest$json = {
  '1': 'PowerSupplyServiceModeRequest',
  '2': [
    {'1': 'enabled', '3': 1, '4': 1, '5': 8, '10': 'enabled'},
  ],
};

/// Descriptor for `PowerSupplyServiceModeRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List powerSupplyServiceModeRequestDescriptor =
    $convert.base64Decode(
        'Ch1Qb3dlclN1cHBseVNlcnZpY2VNb2RlUmVxdWVzdBIYCgdlbmFibGVkGAEgASgIUgdlbmFibG'
        'Vk');

@$core.Deprecated('Use licenseDocumentDescriptor instead')
const LicenseDocument$json = {
  '1': 'LicenseDocument',
  '2': [
    {'1': 'package', '3': 1, '4': 1, '5': 9, '10': 'package'},
    {'1': 'title', '3': 2, '4': 1, '5': 9, '10': 'title'},
    {'1': 'text', '3': 3, '4': 1, '5': 9, '10': 'text'},
  ],
};

/// Descriptor for `LicenseDocument`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List licenseDocumentDescriptor = $convert.base64Decode(
    'Cg9MaWNlbnNlRG9jdW1lbnQSGAoHcGFja2FnZRgBIAEoCVIHcGFja2FnZRIUCgV0aXRsZRgCIA'
    'EoCVIFdGl0bGUSEgoEdGV4dBgDIAEoCVIEdGV4dA==');

@$core.Deprecated('Use licenseListDescriptor instead')
const LicenseList$json = {
  '1': 'LicenseList',
  '2': [
    {
      '1': 'documents',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.LicenseDocument',
      '10': 'documents'
    },
  ],
};

/// Descriptor for `LicenseList`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List licenseListDescriptor = $convert.base64Decode(
    'CgtMaWNlbnNlTGlzdBI2Cglkb2N1bWVudHMYASADKAsyGC5jYXJuaW5lLkxpY2Vuc2VEb2N1bW'
    'VudFIJZG9jdW1lbnRz');

@$core.Deprecated('Use latLonDescriptor instead')
const LatLon$json = {
  '1': 'LatLon',
  '2': [
    {'1': 'latitude', '3': 1, '4': 1, '5': 1, '10': 'latitude'},
    {'1': 'longitude', '3': 2, '4': 1, '5': 1, '10': 'longitude'},
  ],
};

/// Descriptor for `LatLon`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List latLonDescriptor = $convert.base64Decode(
    'CgZMYXRMb24SGgoIbGF0aXR1ZGUYASABKAFSCGxhdGl0dWRlEhwKCWxvbmdpdHVkZRgCIAEoAV'
    'IJbG9uZ2l0dWRl');

@$core.Deprecated('Use positionFixDescriptor instead')
const PositionFix$json = {
  '1': 'PositionFix',
  '2': [
    {
      '1': 'fix_state',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.FixState',
      '10': 'fixState'
    },
    {
      '1': 'location',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.carnine.LatLon',
      '10': 'location'
    },
    {
      '1': 'heading_degrees',
      '3': 3,
      '4': 1,
      '5': 1,
      '9': 0,
      '10': 'headingDegrees',
      '17': true
    },
    {
      '1': 'speed_mps',
      '3': 4,
      '4': 1,
      '5': 1,
      '9': 1,
      '10': 'speedMps',
      '17': true
    },
    {
      '1': 'accuracy_meters',
      '3': 5,
      '4': 1,
      '5': 1,
      '9': 2,
      '10': 'accuracyMeters',
      '17': true
    },
    {
      '1': 'timestamp_utc_ms',
      '3': 6,
      '4': 1,
      '5': 3,
      '9': 3,
      '10': 'timestampUtcMs',
      '17': true
    },
    {
      '1': 'source',
      '3': 7,
      '4': 1,
      '5': 14,
      '6': '.carnine.PositionSourceKind',
      '10': 'source'
    },
  ],
  '8': [
    {'1': '_heading_degrees'},
    {'1': '_speed_mps'},
    {'1': '_accuracy_meters'},
    {'1': '_timestamp_utc_ms'},
  ],
};

/// Descriptor for `PositionFix`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List positionFixDescriptor = $convert.base64Decode(
    'CgtQb3NpdGlvbkZpeBIuCglmaXhfc3RhdGUYASABKA4yES5jYXJuaW5lLkZpeFN0YXRlUghmaX'
    'hTdGF0ZRIrCghsb2NhdGlvbhgCIAEoCzIPLmNhcm5pbmUuTGF0TG9uUghsb2NhdGlvbhIsCg9o'
    'ZWFkaW5nX2RlZ3JlZXMYAyABKAFIAFIOaGVhZGluZ0RlZ3JlZXOIAQESIAoJc3BlZWRfbXBzGA'
    'QgASgBSAFSCHNwZWVkTXBziAEBEiwKD2FjY3VyYWN5X21ldGVycxgFIAEoAUgCUg5hY2N1cmFj'
    'eU1ldGVyc4gBARItChB0aW1lc3RhbXBfdXRjX21zGAYgASgDSANSDnRpbWVzdGFtcFV0Y01ziA'
    'EBEjMKBnNvdXJjZRgHIAEoDjIbLmNhcm5pbmUuUG9zaXRpb25Tb3VyY2VLaW5kUgZzb3VyY2VC'
    'EgoQX2hlYWRpbmdfZGVncmVlc0IMCgpfc3BlZWRfbXBzQhIKEF9hY2N1cmFjeV9tZXRlcnNCEw'
    'oRX3RpbWVzdGFtcF91dGNfbXM=');

@$core.Deprecated('Use navigationStatusDescriptor instead')
const NavigationStatus$json = {
  '1': 'NavigationStatus',
  '2': [
    {
      '1': 'routing_available',
      '3': 1,
      '4': 1,
      '5': 8,
      '10': 'routingAvailable'
    },
    {
      '1': 'position_source',
      '3': 2,
      '4': 1,
      '5': 14,
      '6': '.carnine.PositionSourceKind',
      '10': 'positionSource'
    },
    {
      '1': 'fix_state',
      '3': 3,
      '4': 1,
      '5': 14,
      '6': '.carnine.FixState',
      '10': 'fixState'
    },
    {'1': 'map_region', '3': 4, '4': 1, '5': 9, '10': 'mapRegion'},
    {
      '1': 'track_recording_available',
      '3': 5,
      '4': 1,
      '5': 8,
      '10': 'trackRecordingAvailable'
    },
    {
      '1': 'track_recording_enabled',
      '3': 6,
      '4': 1,
      '5': 8,
      '10': 'trackRecordingEnabled'
    },
    {'1': 'track_file', '3': 7, '4': 1, '5': 9, '10': 'trackFile'},
    {'1': 'replay_lap', '3': 8, '4': 1, '5': 13, '10': 'replayLap'},
    {'1': 'demo_mode', '3': 9, '4': 1, '5': 8, '10': 'demoMode'},
  ],
};

/// Descriptor for `NavigationStatus`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List navigationStatusDescriptor = $convert.base64Decode(
    'ChBOYXZpZ2F0aW9uU3RhdHVzEisKEXJvdXRpbmdfYXZhaWxhYmxlGAEgASgIUhByb3V0aW5nQX'
    'ZhaWxhYmxlEkQKD3Bvc2l0aW9uX3NvdXJjZRgCIAEoDjIbLmNhcm5pbmUuUG9zaXRpb25Tb3Vy'
    'Y2VLaW5kUg5wb3NpdGlvblNvdXJjZRIuCglmaXhfc3RhdGUYAyABKA4yES5jYXJuaW5lLkZpeF'
    'N0YXRlUghmaXhTdGF0ZRIdCgptYXBfcmVnaW9uGAQgASgJUgltYXBSZWdpb24SOgoZdHJhY2tf'
    'cmVjb3JkaW5nX2F2YWlsYWJsZRgFIAEoCFIXdHJhY2tSZWNvcmRpbmdBdmFpbGFibGUSNgoXdH'
    'JhY2tfcmVjb3JkaW5nX2VuYWJsZWQYBiABKAhSFXRyYWNrUmVjb3JkaW5nRW5hYmxlZBIdCgp0'
    'cmFja19maWxlGAcgASgJUgl0cmFja0ZpbGUSHQoKcmVwbGF5X2xhcBgIIAEoDVIJcmVwbGF5TG'
    'FwEhsKCWRlbW9fbW9kZRgJIAEoCFIIZGVtb01vZGU=');

@$core.Deprecated('Use setTrackRecordingRequestDescriptor instead')
const SetTrackRecordingRequest$json = {
  '1': 'SetTrackRecordingRequest',
  '2': [
    {'1': 'enabled', '3': 1, '4': 1, '5': 8, '10': 'enabled'},
  ],
};

/// Descriptor for `SetTrackRecordingRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setTrackRecordingRequestDescriptor =
    $convert.base64Decode(
        'ChhTZXRUcmFja1JlY29yZGluZ1JlcXVlc3QSGAoHZW5hYmxlZBgBIAEoCFIHZW5hYmxlZA==');

@$core.Deprecated('Use placeDescriptor instead')
const Place$json = {
  '1': 'Place',
  '2': [
    {'1': 'name', '3': 1, '4': 1, '5': 9, '10': 'name'},
    {
      '1': 'location',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.carnine.LatLon',
      '10': 'location'
    },
    {'1': 'zoom', '3': 3, '4': 1, '5': 13, '10': 'zoom'},
    {
      '1': 'type',
      '3': 4,
      '4': 1,
      '5': 14,
      '6': '.carnine.PlaceType',
      '10': 'type'
    },
    {'1': 'detail', '3': 5, '4': 1, '5': 9, '9': 0, '10': 'detail', '17': true},
    {'1': 'area', '3': 6, '4': 1, '5': 9, '9': 1, '10': 'area', '17': true},
  ],
  '8': [
    {'1': '_detail'},
    {'1': '_area'},
  ],
};

/// Descriptor for `Place`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List placeDescriptor = $convert.base64Decode(
    'CgVQbGFjZRISCgRuYW1lGAEgASgJUgRuYW1lEisKCGxvY2F0aW9uGAIgASgLMg8uY2FybmluZS'
    '5MYXRMb25SCGxvY2F0aW9uEhIKBHpvb20YAyABKA1SBHpvb20SJgoEdHlwZRgEIAEoDjISLmNh'
    'cm5pbmUuUGxhY2VUeXBlUgR0eXBlEhsKBmRldGFpbBgFIAEoCUgAUgZkZXRhaWyIAQESFwoEYX'
    'JlYRgGIAEoCUgBUgRhcmVhiAEBQgkKB19kZXRhaWxCBwoFX2FyZWE=');

@$core.Deprecated('Use searchPlacesRequestDescriptor instead')
const SearchPlacesRequest$json = {
  '1': 'SearchPlacesRequest',
  '2': [
    {'1': 'query', '3': 1, '4': 1, '5': 9, '10': 'query'},
    {'1': 'limit', '3': 2, '4': 1, '5': 13, '10': 'limit'},
    {
      '1': 'near',
      '3': 3,
      '4': 1,
      '5': 11,
      '6': '.carnine.LatLon',
      '9': 0,
      '10': 'near',
      '17': true
    },
  ],
  '8': [
    {'1': '_near'},
  ],
};

/// Descriptor for `SearchPlacesRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchPlacesRequestDescriptor = $convert.base64Decode(
    'ChNTZWFyY2hQbGFjZXNSZXF1ZXN0EhQKBXF1ZXJ5GAEgASgJUgVxdWVyeRIUCgVsaW1pdBgCIA'
    'EoDVIFbGltaXQSKAoEbmVhchgDIAEoCzIPLmNhcm5pbmUuTGF0TG9uSABSBG5lYXKIAQFCBwoF'
    'X25lYXI=');

@$core.Deprecated('Use searchPlacesResponseDescriptor instead')
const SearchPlacesResponse$json = {
  '1': 'SearchPlacesResponse',
  '2': [
    {
      '1': 'places',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.Place',
      '10': 'places'
    },
  ],
};

/// Descriptor for `SearchPlacesResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List searchPlacesResponseDescriptor = $convert.base64Decode(
    'ChRTZWFyY2hQbGFjZXNSZXNwb25zZRImCgZwbGFjZXMYASADKAsyDi5jYXJuaW5lLlBsYWNlUg'
    'ZwbGFjZXM=');

@$core.Deprecated('Use getLocationNameRequestDescriptor instead')
const GetLocationNameRequest$json = {
  '1': 'GetLocationNameRequest',
  '2': [
    {
      '1': 'position',
      '3': 1,
      '4': 1,
      '5': 11,
      '6': '.carnine.LatLon',
      '9': 0,
      '10': 'position',
      '17': true
    },
  ],
  '8': [
    {'1': '_position'},
  ],
};

/// Descriptor for `GetLocationNameRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getLocationNameRequestDescriptor =
    $convert.base64Decode(
        'ChZHZXRMb2NhdGlvbk5hbWVSZXF1ZXN0EjAKCHBvc2l0aW9uGAEgASgLMg8uY2FybmluZS5MYX'
        'RMb25IAFIIcG9zaXRpb26IAQFCCwoJX3Bvc2l0aW9u');

@$core.Deprecated('Use locationNameDescriptor instead')
const LocationName$json = {
  '1': 'LocationName',
  '2': [
    {'1': 'street', '3': 1, '4': 1, '5': 9, '9': 0, '10': 'street', '17': true},
    {
      '1': 'locality',
      '3': 2,
      '4': 1,
      '5': 9,
      '9': 1,
      '10': 'locality',
      '17': true
    },
    {
      '1': 'district',
      '3': 3,
      '4': 1,
      '5': 9,
      '9': 2,
      '10': 'district',
      '17': true
    },
  ],
  '8': [
    {'1': '_street'},
    {'1': '_locality'},
    {'1': '_district'},
  ],
};

/// Descriptor for `LocationName`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List locationNameDescriptor = $convert.base64Decode(
    'CgxMb2NhdGlvbk5hbWUSGwoGc3RyZWV0GAEgASgJSABSBnN0cmVldIgBARIfCghsb2NhbGl0eR'
    'gCIAEoCUgBUghsb2NhbGl0eYgBARIfCghkaXN0cmljdBgDIAEoCUgCUghkaXN0cmljdIgBAUIJ'
    'Cgdfc3RyZWV0QgsKCV9sb2NhbGl0eUILCglfZGlzdHJpY3Q=');

@$core.Deprecated('Use computeRouteRequestDescriptor instead')
const ComputeRouteRequest$json = {
  '1': 'ComputeRouteRequest',
  '2': [
    {
      '1': 'origin',
      '3': 1,
      '4': 1,
      '5': 11,
      '6': '.carnine.LatLon',
      '9': 0,
      '10': 'origin',
      '17': true
    },
    {
      '1': 'destination',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.carnine.LatLon',
      '10': 'destination'
    },
    {
      '1': 'language',
      '3': 4,
      '4': 1,
      '5': 9,
      '9': 1,
      '10': 'language',
      '17': true
    },
    {
      '1': 'origin_heading_degrees',
      '3': 5,
      '4': 1,
      '5': 1,
      '9': 2,
      '10': 'originHeadingDegrees',
      '17': true
    },
  ],
  '8': [
    {'1': '_origin'},
    {'1': '_language'},
    {'1': '_origin_heading_degrees'},
  ],
  '9': [
    {'1': 3, '2': 4},
  ],
};

/// Descriptor for `ComputeRouteRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List computeRouteRequestDescriptor = $convert.base64Decode(
    'ChNDb21wdXRlUm91dGVSZXF1ZXN0EiwKBm9yaWdpbhgBIAEoCzIPLmNhcm5pbmUuTGF0TG9uSA'
    'BSBm9yaWdpbogBARIxCgtkZXN0aW5hdGlvbhgCIAEoCzIPLmNhcm5pbmUuTGF0TG9uUgtkZXN0'
    'aW5hdGlvbhIfCghsYW5ndWFnZRgEIAEoCUgBUghsYW5ndWFnZYgBARI5ChZvcmlnaW5faGVhZG'
    'luZ19kZWdyZWVzGAUgASgBSAJSFG9yaWdpbkhlYWRpbmdEZWdyZWVziAEBQgkKB19vcmlnaW5C'
    'CwoJX2xhbmd1YWdlQhkKF19vcmlnaW5faGVhZGluZ19kZWdyZWVzSgQIAxAE');

@$core.Deprecated('Use getReplayRouteRequestDescriptor instead')
const GetReplayRouteRequest$json = {
  '1': 'GetReplayRouteRequest',
  '2': [
    {
      '1': 'language',
      '3': 1,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'language',
      '17': true
    },
  ],
  '8': [
    {'1': '_language'},
  ],
};

/// Descriptor for `GetReplayRouteRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getReplayRouteRequestDescriptor = $convert.base64Decode(
    'ChVHZXRSZXBsYXlSb3V0ZVJlcXVlc3QSHwoIbGFuZ3VhZ2UYASABKAlIAFIIbGFuZ3VhZ2WIAQ'
    'FCCwoJX2xhbmd1YWdl');

@$core.Deprecated('Use maneuverDescriptor instead')
const Maneuver$json = {
  '1': 'Maneuver',
  '2': [
    {'1': 'instruction', '3': 1, '4': 1, '5': 9, '10': 'instruction'},
    {'1': 'length_meters', '3': 2, '4': 1, '5': 1, '10': 'lengthMeters'},
    {'1': 'time_seconds', '3': 3, '4': 1, '5': 1, '10': 'timeSeconds'},
    {'1': 'type', '3': 4, '4': 1, '5': 13, '10': 'type'},
    {
      '1': 'begin_shape_index',
      '3': 5,
      '4': 1,
      '5': 13,
      '10': 'beginShapeIndex'
    },
    {'1': 'street_names', '3': 6, '4': 3, '5': 9, '10': 'streetNames'},
    {
      '1': 'verbal_alert',
      '3': 7,
      '4': 1,
      '5': 9,
      '9': 0,
      '10': 'verbalAlert',
      '17': true
    },
    {
      '1': 'verbal_pre',
      '3': 8,
      '4': 1,
      '5': 9,
      '9': 1,
      '10': 'verbalPre',
      '17': true
    },
    {
      '1': 'verbal_post',
      '3': 9,
      '4': 1,
      '5': 9,
      '9': 2,
      '10': 'verbalPost',
      '17': true
    },
    {
      '1': 'lanes',
      '3': 10,
      '4': 3,
      '5': 11,
      '6': '.carnine.Lane',
      '10': 'lanes'
    },
  ],
  '8': [
    {'1': '_verbal_alert'},
    {'1': '_verbal_pre'},
    {'1': '_verbal_post'},
  ],
};

/// Descriptor for `Maneuver`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List maneuverDescriptor = $convert.base64Decode(
    'CghNYW5ldXZlchIgCgtpbnN0cnVjdGlvbhgBIAEoCVILaW5zdHJ1Y3Rpb24SIwoNbGVuZ3RoX2'
    '1ldGVycxgCIAEoAVIMbGVuZ3RoTWV0ZXJzEiEKDHRpbWVfc2Vjb25kcxgDIAEoAVILdGltZVNl'
    'Y29uZHMSEgoEdHlwZRgEIAEoDVIEdHlwZRIqChFiZWdpbl9zaGFwZV9pbmRleBgFIAEoDVIPYm'
    'VnaW5TaGFwZUluZGV4EiEKDHN0cmVldF9uYW1lcxgGIAMoCVILc3RyZWV0TmFtZXMSJgoMdmVy'
    'YmFsX2FsZXJ0GAcgASgJSABSC3ZlcmJhbEFsZXJ0iAEBEiIKCnZlcmJhbF9wcmUYCCABKAlIAV'
    'IJdmVyYmFsUHJliAEBEiQKC3ZlcmJhbF9wb3N0GAkgASgJSAJSCnZlcmJhbFBvc3SIAQESIwoF'
    'bGFuZXMYCiADKAsyDS5jYXJuaW5lLkxhbmVSBWxhbmVzQg8KDV92ZXJiYWxfYWxlcnRCDQoLX3'
    'ZlcmJhbF9wcmVCDgoMX3ZlcmJhbF9wb3N0');

@$core.Deprecated('Use laneDescriptor instead')
const Lane$json = {
  '1': 'Lane',
  '2': [
    {'1': 'directions', '3': 1, '4': 1, '5': 13, '10': 'directions'},
    {'1': 'valid', '3': 2, '4': 1, '5': 13, '10': 'valid'},
    {'1': 'active', '3': 3, '4': 1, '5': 13, '10': 'active'},
  ],
};

/// Descriptor for `Lane`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List laneDescriptor = $convert.base64Decode(
    'CgRMYW5lEh4KCmRpcmVjdGlvbnMYASABKA1SCmRpcmVjdGlvbnMSFAoFdmFsaWQYAiABKA1SBX'
    'ZhbGlkEhYKBmFjdGl2ZRgDIAEoDVIGYWN0aXZl');

@$core.Deprecated('Use prepareAnnouncementsRequestDescriptor instead')
const PrepareAnnouncementsRequest$json = {
  '1': 'PrepareAnnouncementsRequest',
  '2': [
    {'1': 'texts', '3': 1, '4': 3, '5': 9, '10': 'texts'},
  ],
};

/// Descriptor for `PrepareAnnouncementsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List prepareAnnouncementsRequestDescriptor =
    $convert.base64Decode(
        'ChtQcmVwYXJlQW5ub3VuY2VtZW50c1JlcXVlc3QSFAoFdGV4dHMYASADKAlSBXRleHRz');

@$core.Deprecated('Use announceRequestDescriptor instead')
const AnnounceRequest$json = {
  '1': 'AnnounceRequest',
  '2': [
    {'1': 'text', '3': 1, '4': 1, '5': 9, '10': 'text'},
    {
      '1': 'priority',
      '3': 2,
      '4': 1,
      '5': 14,
      '6': '.carnine.AnnouncementPriority',
      '10': 'priority'
    },
  ],
};

/// Descriptor for `AnnounceRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List announceRequestDescriptor = $convert.base64Decode(
    'Cg9Bbm5vdW5jZVJlcXVlc3QSEgoEdGV4dBgBIAEoCVIEdGV4dBI5Cghwcmlvcml0eRgCIAEoDj'
    'IdLmNhcm5pbmUuQW5ub3VuY2VtZW50UHJpb3JpdHlSCHByaW9yaXR5');

@$core.Deprecated('Use voiceSettingsDescriptor instead')
const VoiceSettings$json = {
  '1': 'VoiceSettings',
  '2': [
    {'1': 'available', '3': 1, '4': 1, '5': 8, '10': 'available'},
    {'1': 'enabled', '3': 2, '4': 1, '5': 8, '10': 'enabled'},
    {'1': 'volume_percent', '3': 3, '4': 1, '5': 13, '10': 'volumePercent'},
    {'1': 'voice', '3': 4, '4': 1, '5': 9, '10': 'voice'},
    {
      '1': 'music_under_percent',
      '3': 5,
      '4': 1,
      '5': 13,
      '10': 'musicUnderPercent'
    },
    {'1': 'lane_hints', '3': 6, '4': 1, '5': 8, '10': 'laneHints'},
  ],
};

/// Descriptor for `VoiceSettings`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List voiceSettingsDescriptor = $convert.base64Decode(
    'Cg1Wb2ljZVNldHRpbmdzEhwKCWF2YWlsYWJsZRgBIAEoCFIJYXZhaWxhYmxlEhgKB2VuYWJsZW'
    'QYAiABKAhSB2VuYWJsZWQSJQoOdm9sdW1lX3BlcmNlbnQYAyABKA1SDXZvbHVtZVBlcmNlbnQS'
    'FAoFdm9pY2UYBCABKAlSBXZvaWNlEi4KE211c2ljX3VuZGVyX3BlcmNlbnQYBSABKA1SEW11c2'
    'ljVW5kZXJQZXJjZW50Eh0KCmxhbmVfaGludHMYBiABKAhSCWxhbmVIaW50cw==');

@$core.Deprecated('Use setVoiceSettingsRequestDescriptor instead')
const SetVoiceSettingsRequest$json = {
  '1': 'SetVoiceSettingsRequest',
  '2': [
    {
      '1': 'enabled',
      '3': 1,
      '4': 1,
      '5': 8,
      '9': 0,
      '10': 'enabled',
      '17': true
    },
    {
      '1': 'volume_percent',
      '3': 2,
      '4': 1,
      '5': 13,
      '9': 1,
      '10': 'volumePercent',
      '17': true
    },
    {
      '1': 'music_under_percent',
      '3': 3,
      '4': 1,
      '5': 13,
      '9': 2,
      '10': 'musicUnderPercent',
      '17': true
    },
    {
      '1': 'lane_hints',
      '3': 4,
      '4': 1,
      '5': 8,
      '9': 3,
      '10': 'laneHints',
      '17': true
    },
  ],
  '8': [
    {'1': '_enabled'},
    {'1': '_volume_percent'},
    {'1': '_music_under_percent'},
    {'1': '_lane_hints'},
  ],
};

/// Descriptor for `SetVoiceSettingsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setVoiceSettingsRequestDescriptor = $convert.base64Decode(
    'ChdTZXRWb2ljZVNldHRpbmdzUmVxdWVzdBIdCgdlbmFibGVkGAEgASgISABSB2VuYWJsZWSIAQ'
    'ESKgoOdm9sdW1lX3BlcmNlbnQYAiABKA1IAVINdm9sdW1lUGVyY2VudIgBARIzChNtdXNpY191'
    'bmRlcl9wZXJjZW50GAMgASgNSAJSEW11c2ljVW5kZXJQZXJjZW50iAEBEiIKCmxhbmVfaGludH'
    'MYBCABKAhIA1IJbGFuZUhpbnRziAEBQgoKCF9lbmFibGVkQhEKD192b2x1bWVfcGVyY2VudEIW'
    'ChRfbXVzaWNfdW5kZXJfcGVyY2VudEINCgtfbGFuZV9oaW50cw==');

@$core.Deprecated('Use routeDescriptor instead')
const Route$json = {
  '1': 'Route',
  '2': [
    {'1': 'route_id', '3': 1, '4': 1, '5': 9, '10': 'routeId'},
    {
      '1': 'geometry',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.carnine.LatLon',
      '10': 'geometry'
    },
    {'1': 'distance_meters', '3': 3, '4': 1, '5': 1, '10': 'distanceMeters'},
    {'1': 'duration_seconds', '3': 4, '4': 1, '5': 1, '10': 'durationSeconds'},
    {
      '1': 'maneuvers',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.carnine.Maneuver',
      '10': 'maneuvers'
    },
    {'1': 'destination_name', '3': 6, '4': 1, '5': 9, '10': 'destinationName'},
  ],
};

/// Descriptor for `Route`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List routeDescriptor = $convert.base64Decode(
    'CgVSb3V0ZRIZCghyb3V0ZV9pZBgBIAEoCVIHcm91dGVJZBIrCghnZW9tZXRyeRgCIAMoCzIPLm'
    'Nhcm5pbmUuTGF0TG9uUghnZW9tZXRyeRInCg9kaXN0YW5jZV9tZXRlcnMYAyABKAFSDmRpc3Rh'
    'bmNlTWV0ZXJzEikKEGR1cmF0aW9uX3NlY29uZHMYBCABKAFSD2R1cmF0aW9uU2Vjb25kcxIvCg'
    'ltYW5ldXZlcnMYBSADKAsyES5jYXJuaW5lLk1hbmV1dmVyUgltYW5ldXZlcnMSKQoQZGVzdGlu'
    'YXRpb25fbmFtZRgGIAEoCVIPZGVzdGluYXRpb25OYW1l');

@$core.Deprecated('Use cameraSettingsDescriptor instead')
const CameraSettings$json = {
  '1': 'CameraSettings',
  '2': [
    {'1': 'device', '3': 1, '4': 1, '5': 9, '9': 0, '10': 'device', '17': true},
    {
      '1': 'norm',
      '3': 2,
      '4': 1,
      '5': 14,
      '6': '.carnine.CameraNorm',
      '9': 1,
      '10': 'norm',
      '17': true
    },
    {'1': 'input', '3': 3, '4': 1, '5': 13, '9': 2, '10': 'input', '17': true},
    {'1': 'width', '3': 4, '4': 1, '5': 13, '9': 3, '10': 'width', '17': true},
  ],
  '8': [
    {'1': '_device'},
    {'1': '_norm'},
    {'1': '_input'},
    {'1': '_width'},
  ],
};

/// Descriptor for `CameraSettings`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List cameraSettingsDescriptor = $convert.base64Decode(
    'Cg5DYW1lcmFTZXR0aW5ncxIbCgZkZXZpY2UYASABKAlIAFIGZGV2aWNliAEBEiwKBG5vcm0YAi'
    'ABKA4yEy5jYXJuaW5lLkNhbWVyYU5vcm1IAVIEbm9ybYgBARIZCgVpbnB1dBgDIAEoDUgCUgVp'
    'bnB1dIgBARIZCgV3aWR0aBgEIAEoDUgDUgV3aWR0aIgBAUIJCgdfZGV2aWNlQgcKBV9ub3JtQg'
    'gKBl9pbnB1dEIICgZfd2lkdGg=');

@$core.Deprecated('Use cameraDeviceDescriptor instead')
const CameraDevice$json = {
  '1': 'CameraDevice',
  '2': [
    {'1': 'path', '3': 1, '4': 1, '5': 9, '10': 'path'},
    {'1': 'name', '3': 2, '4': 1, '5': 9, '10': 'name'},
    {'1': 'driver', '3': 3, '4': 1, '5': 9, '10': 'driver'},
  ],
};

/// Descriptor for `CameraDevice`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List cameraDeviceDescriptor = $convert.base64Decode(
    'CgxDYW1lcmFEZXZpY2USEgoEcGF0aBgBIAEoCVIEcGF0aBISCgRuYW1lGAIgASgJUgRuYW1lEh'
    'YKBmRyaXZlchgDIAEoCVIGZHJpdmVy');

@$core.Deprecated('Use listCameraDevicesResponseDescriptor instead')
const ListCameraDevicesResponse$json = {
  '1': 'ListCameraDevicesResponse',
  '2': [
    {
      '1': 'devices',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.CameraDevice',
      '10': 'devices'
    },
  ],
};

/// Descriptor for `ListCameraDevicesResponse`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List listCameraDevicesResponseDescriptor =
    $convert.base64Decode(
        'ChlMaXN0Q2FtZXJhRGV2aWNlc1Jlc3BvbnNlEi8KB2RldmljZXMYASADKAsyFS5jYXJuaW5lLk'
        'NhbWVyYURldmljZVIHZGV2aWNlcw==');

@$core.Deprecated('Use controlDescriptor instead')
const Control$json = {
  '1': 'Control',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 9, '10': 'id'},
    {'1': 'name', '3': 2, '4': 1, '5': 9, '10': 'name'},
    {
      '1': 'type',
      '3': 3,
      '4': 1,
      '5': 14,
      '6': '.carnine.ControlType',
      '10': 'type'
    },
    {'1': 'min', '3': 4, '4': 1, '5': 13, '10': 'min'},
    {'1': 'max', '3': 5, '4': 1, '5': 13, '10': 'max'},
  ],
};

/// Descriptor for `Control`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List controlDescriptor = $convert.base64Decode(
    'CgdDb250cm9sEg4KAmlkGAEgASgJUgJpZBISCgRuYW1lGAIgASgJUgRuYW1lEigKBHR5cGUYAy'
    'ABKA4yFC5jYXJuaW5lLkNvbnRyb2xUeXBlUgR0eXBlEhAKA21pbhgEIAEoDVIDbWluEhAKA21h'
    'eBgFIAEoDVIDbWF4');

@$core.Deprecated('Use controlListDescriptor instead')
const ControlList$json = {
  '1': 'ControlList',
  '2': [
    {
      '1': 'controls',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.Control',
      '10': 'controls'
    },
  ],
};

/// Descriptor for `ControlList`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List controlListDescriptor = $convert.base64Decode(
    'CgtDb250cm9sTGlzdBIsCghjb250cm9scxgBIAMoCzIQLmNhcm5pbmUuQ29udHJvbFIIY29udH'
    'JvbHM=');

@$core.Deprecated('Use controlStateDescriptor instead')
const ControlState$json = {
  '1': 'ControlState',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 9, '10': 'id'},
    {'1': 'on', '3': 2, '4': 1, '5': 8, '9': 0, '10': 'on'},
    {'1': 'level', '3': 3, '4': 1, '5': 13, '9': 0, '10': 'level'},
    {'1': 'available', '3': 4, '4': 1, '5': 8, '10': 'available'},
  ],
  '8': [
    {'1': 'value'},
  ],
};

/// Descriptor for `ControlState`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List controlStateDescriptor = $convert.base64Decode(
    'CgxDb250cm9sU3RhdGUSDgoCaWQYASABKAlSAmlkEhAKAm9uGAIgASgISABSAm9uEhYKBWxldm'
    'VsGAMgASgNSABSBWxldmVsEhwKCWF2YWlsYWJsZRgEIAEoCFIJYXZhaWxhYmxlQgcKBXZhbHVl');

@$core.Deprecated('Use setControlStateRequestDescriptor instead')
const SetControlStateRequest$json = {
  '1': 'SetControlStateRequest',
  '2': [
    {'1': 'id', '3': 1, '4': 1, '5': 9, '10': 'id'},
    {'1': 'on', '3': 2, '4': 1, '5': 8, '9': 0, '10': 'on'},
    {'1': 'level', '3': 3, '4': 1, '5': 13, '9': 0, '10': 'level'},
  ],
  '8': [
    {'1': 'value'},
  ],
};

/// Descriptor for `SetControlStateRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setControlStateRequestDescriptor =
    $convert.base64Decode(
        'ChZTZXRDb250cm9sU3RhdGVSZXF1ZXN0Eg4KAmlkGAEgASgJUgJpZBIQCgJvbhgCIAEoCEgAUg'
        'JvbhIWCgVsZXZlbBgDIAEoDUgAUgVsZXZlbEIHCgV2YWx1ZQ==');

@$core.Deprecated('Use installSettingChoiceDescriptor instead')
const InstallSettingChoice$json = {
  '1': 'InstallSettingChoice',
  '2': [
    {'1': 'value', '3': 1, '4': 1, '5': 9, '10': 'value'},
    {'1': 'label', '3': 2, '4': 1, '5': 9, '10': 'label'},
  ],
};

/// Descriptor for `InstallSettingChoice`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List installSettingChoiceDescriptor = $convert.base64Decode(
    'ChRJbnN0YWxsU2V0dGluZ0Nob2ljZRIUCgV2YWx1ZRgBIAEoCVIFdmFsdWUSFAoFbGFiZWwYAi'
    'ABKAlSBWxhYmVs');

@$core.Deprecated('Use installSettingDescriptor instead')
const InstallSetting$json = {
  '1': 'InstallSetting',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'group', '3': 2, '4': 1, '5': 9, '10': 'group'},
    {'1': 'label', '3': 3, '4': 1, '5': 9, '10': 'label'},
    {'1': 'help', '3': 4, '4': 1, '5': 9, '10': 'help'},
    {
      '1': 'kind',
      '3': 5,
      '4': 1,
      '5': 14,
      '6': '.carnine.InstallSettingKind',
      '10': 'kind'
    },
    {'1': 'min', '3': 6, '4': 1, '5': 3, '10': 'min'},
    {'1': 'max', '3': 7, '4': 1, '5': 3, '10': 'max'},
    {'1': 'unit', '3': 8, '4': 1, '5': 9, '10': 'unit'},
    {'1': 'max_length', '3': 9, '4': 1, '5': 13, '10': 'maxLength'},
    {
      '1': 'choices',
      '3': 10,
      '4': 3,
      '5': 11,
      '6': '.carnine.InstallSettingChoice',
      '10': 'choices'
    },
    {'1': 'default_value', '3': 11, '4': 1, '5': 9, '10': 'defaultValue'},
    {'1': 'optional', '3': 12, '4': 1, '5': 8, '10': 'optional'},
    {'1': 'value', '3': 13, '4': 1, '5': 9, '10': 'value'},
    {'1': 'origin', '3': 14, '4': 1, '5': 9, '10': 'origin'},
    {'1': 'restart_pending', '3': 15, '4': 1, '5': 8, '10': 'restartPending'},
  ],
};

/// Descriptor for `InstallSetting`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List installSettingDescriptor = $convert.base64Decode(
    'Cg5JbnN0YWxsU2V0dGluZxIQCgNrZXkYASABKAlSA2tleRIUCgVncm91cBgCIAEoCVIFZ3JvdX'
    'ASFAoFbGFiZWwYAyABKAlSBWxhYmVsEhIKBGhlbHAYBCABKAlSBGhlbHASLwoEa2luZBgFIAEo'
    'DjIbLmNhcm5pbmUuSW5zdGFsbFNldHRpbmdLaW5kUgRraW5kEhAKA21pbhgGIAEoA1IDbWluEh'
    'AKA21heBgHIAEoA1IDbWF4EhIKBHVuaXQYCCABKAlSBHVuaXQSHQoKbWF4X2xlbmd0aBgJIAEo'
    'DVIJbWF4TGVuZ3RoEjcKB2Nob2ljZXMYCiADKAsyHS5jYXJuaW5lLkluc3RhbGxTZXR0aW5nQ2'
    'hvaWNlUgdjaG9pY2VzEiMKDWRlZmF1bHRfdmFsdWUYCyABKAlSDGRlZmF1bHRWYWx1ZRIaCghv'
    'cHRpb25hbBgMIAEoCFIIb3B0aW9uYWwSFAoFdmFsdWUYDSABKAlSBXZhbHVlEhYKBm9yaWdpbh'
    'gOIAEoCVIGb3JpZ2luEicKD3Jlc3RhcnRfcGVuZGluZxgPIAEoCFIOcmVzdGFydFBlbmRpbmc=');

@$core.Deprecated('Use installSettingsDescriptor instead')
const InstallSettings$json = {
  '1': 'InstallSettings',
  '2': [
    {
      '1': 'settings',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.InstallSetting',
      '10': 'settings'
    },
    {'1': 'restart_required', '3': 2, '4': 1, '5': 8, '10': 'restartRequired'},
    {'1': 'ui_drop_in_error', '3': 3, '4': 1, '5': 9, '10': 'uiDropInError'},
    {'1': 'ui_drop_in_path', '3': 4, '4': 1, '5': 9, '10': 'uiDropInPath'},
    {
      '1': 'config_problems',
      '3': 5,
      '4': 3,
      '5': 11,
      '6': '.carnine.ConfigProblem',
      '10': 'configProblems'
    },
    {'1': 'safe_mode', '3': 6, '4': 1, '5': 8, '10': 'safeMode'},
  ],
};

/// Descriptor for `InstallSettings`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List installSettingsDescriptor = $convert.base64Decode(
    'Cg9JbnN0YWxsU2V0dGluZ3MSMwoIc2V0dGluZ3MYASADKAsyFy5jYXJuaW5lLkluc3RhbGxTZX'
    'R0aW5nUghzZXR0aW5ncxIpChByZXN0YXJ0X3JlcXVpcmVkGAIgASgIUg9yZXN0YXJ0UmVxdWly'
    'ZWQSJwoQdWlfZHJvcF9pbl9lcnJvchgDIAEoCVINdWlEcm9wSW5FcnJvchIlCg91aV9kcm9wX2'
    'luX3BhdGgYBCABKAlSDHVpRHJvcEluUGF0aBI/Cg9jb25maWdfcHJvYmxlbXMYBSADKAsyFi5j'
    'YXJuaW5lLkNvbmZpZ1Byb2JsZW1SDmNvbmZpZ1Byb2JsZW1zEhsKCXNhZmVfbW9kZRgGIAEoCF'
    'IIc2FmZU1vZGU=');

@$core.Deprecated('Use configProblemDescriptor instead')
const ConfigProblem$json = {
  '1': 'ConfigProblem',
  '2': [
    {'1': 'file', '3': 1, '4': 1, '5': 9, '10': 'file'},
    {'1': 'error', '3': 2, '4': 1, '5': 9, '10': 'error'},
  ],
};

/// Descriptor for `ConfigProblem`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List configProblemDescriptor = $convert.base64Decode(
    'Cg1Db25maWdQcm9ibGVtEhIKBGZpbGUYASABKAlSBGZpbGUSFAoFZXJyb3IYAiABKAlSBWVycm'
    '9y');

@$core.Deprecated('Use installSettingChangeDescriptor instead')
const InstallSettingChange$json = {
  '1': 'InstallSettingChange',
  '2': [
    {'1': 'key', '3': 1, '4': 1, '5': 9, '10': 'key'},
    {'1': 'value', '3': 2, '4': 1, '5': 9, '9': 0, '10': 'value'},
    {'1': 'reset', '3': 3, '4': 1, '5': 8, '9': 0, '10': 'reset'},
  ],
  '8': [
    {'1': 'change'},
  ],
};

/// Descriptor for `InstallSettingChange`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List installSettingChangeDescriptor = $convert.base64Decode(
    'ChRJbnN0YWxsU2V0dGluZ0NoYW5nZRIQCgNrZXkYASABKAlSA2tleRIWCgV2YWx1ZRgCIAEoCU'
    'gAUgV2YWx1ZRIWCgVyZXNldBgDIAEoCEgAUgVyZXNldEIICgZjaGFuZ2U=');

@$core.Deprecated('Use getInstallSettingsRequestDescriptor instead')
const GetInstallSettingsRequest$json = {
  '1': 'GetInstallSettingsRequest',
  '2': [
    {'1': 'language', '3': 1, '4': 1, '5': 9, '10': 'language'},
  ],
};

/// Descriptor for `GetInstallSettingsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List getInstallSettingsRequestDescriptor =
    $convert.base64Decode(
        'ChlHZXRJbnN0YWxsU2V0dGluZ3NSZXF1ZXN0EhoKCGxhbmd1YWdlGAEgASgJUghsYW5ndWFnZQ'
        '==');

@$core.Deprecated('Use saveInstallSettingsRequestDescriptor instead')
const SaveInstallSettingsRequest$json = {
  '1': 'SaveInstallSettingsRequest',
  '2': [
    {'1': 'password', '3': 1, '4': 1, '5': 9, '10': 'password'},
    {
      '1': 'changes',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.carnine.InstallSettingChange',
      '10': 'changes'
    },
    {'1': 'language', '3': 3, '4': 1, '5': 9, '10': 'language'},
  ],
};

/// Descriptor for `SaveInstallSettingsRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List saveInstallSettingsRequestDescriptor =
    $convert.base64Decode(
        'ChpTYXZlSW5zdGFsbFNldHRpbmdzUmVxdWVzdBIaCghwYXNzd29yZBgBIAEoCVIIcGFzc3dvcm'
        'QSNwoHY2hhbmdlcxgCIAMoCzIdLmNhcm5pbmUuSW5zdGFsbFNldHRpbmdDaGFuZ2VSB2NoYW5n'
        'ZXMSGgoIbGFuZ3VhZ2UYAyABKAlSCGxhbmd1YWdl');

@$core.Deprecated('Use bluetoothStatusDescriptor instead')
const BluetoothStatus$json = {
  '1': 'BluetoothStatus',
  '2': [
    {'1': 'enabled', '3': 1, '4': 1, '5': 8, '10': 'enabled'},
    {'1': 'available', '3': 2, '4': 1, '5': 8, '10': 'available'},
    {
      '1': 'pairing_seconds_left',
      '3': 3,
      '4': 1,
      '5': 13,
      '10': 'pairingSecondsLeft'
    },
    {'1': 'connected_device', '3': 4, '4': 1, '5': 9, '10': 'connectedDevice'},
  ],
};

/// Descriptor for `BluetoothStatus`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List bluetoothStatusDescriptor = $convert.base64Decode(
    'Cg9CbHVldG9vdGhTdGF0dXMSGAoHZW5hYmxlZBgBIAEoCFIHZW5hYmxlZBIcCglhdmFpbGFibG'
    'UYAiABKAhSCWF2YWlsYWJsZRIwChRwYWlyaW5nX3NlY29uZHNfbGVmdBgDIAEoDVIScGFpcmlu'
    'Z1NlY29uZHNMZWZ0EikKEGNvbm5lY3RlZF9kZXZpY2UYBCABKAlSD2Nvbm5lY3RlZERldmljZQ'
    '==');

@$core.Deprecated('Use setBluetoothEnabledRequestDescriptor instead')
const SetBluetoothEnabledRequest$json = {
  '1': 'SetBluetoothEnabledRequest',
  '2': [
    {'1': 'enabled', '3': 1, '4': 1, '5': 8, '10': 'enabled'},
  ],
};

/// Descriptor for `SetBluetoothEnabledRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List setBluetoothEnabledRequestDescriptor =
    $convert.base64Decode(
        'ChpTZXRCbHVldG9vdGhFbmFibGVkUmVxdWVzdBIYCgdlbmFibGVkGAEgASgIUgdlbmFibGVk');

@$core.Deprecated('Use confirmPairingRequestDescriptor instead')
const ConfirmPairingRequest$json = {
  '1': 'ConfirmPairingRequest',
  '2': [
    {'1': 'accept', '3': 1, '4': 1, '5': 8, '10': 'accept'},
  ],
};

/// Descriptor for `ConfirmPairingRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List confirmPairingRequestDescriptor =
    $convert.base64Decode(
        'ChVDb25maXJtUGFpcmluZ1JlcXVlc3QSFgoGYWNjZXB0GAEgASgIUgZhY2NlcHQ=');

@$core.Deprecated('Use removePairedDeviceRequestDescriptor instead')
const RemovePairedDeviceRequest$json = {
  '1': 'RemovePairedDeviceRequest',
  '2': [
    {'1': 'address', '3': 1, '4': 1, '5': 9, '10': 'address'},
  ],
};

/// Descriptor for `RemovePairedDeviceRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List removePairedDeviceRequestDescriptor =
    $convert.base64Decode(
        'ChlSZW1vdmVQYWlyZWREZXZpY2VSZXF1ZXN0EhgKB2FkZHJlc3MYASABKAlSB2FkZHJlc3M=');

@$core.Deprecated('Use bluetoothDeviceDescriptor instead')
const BluetoothDevice$json = {
  '1': 'BluetoothDevice',
  '2': [
    {'1': 'address', '3': 1, '4': 1, '5': 9, '10': 'address'},
    {'1': 'name', '3': 2, '4': 1, '5': 9, '10': 'name'},
    {'1': 'connected', '3': 3, '4': 1, '5': 8, '10': 'connected'},
  ],
};

/// Descriptor for `BluetoothDevice`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List bluetoothDeviceDescriptor = $convert.base64Decode(
    'Cg9CbHVldG9vdGhEZXZpY2USGAoHYWRkcmVzcxgBIAEoCVIHYWRkcmVzcxISCgRuYW1lGAIgAS'
    'gJUgRuYW1lEhwKCWNvbm5lY3RlZBgDIAEoCFIJY29ubmVjdGVk');

@$core.Deprecated('Use pairedDevicesDescriptor instead')
const PairedDevices$json = {
  '1': 'PairedDevices',
  '2': [
    {
      '1': 'devices',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.carnine.BluetoothDevice',
      '10': 'devices'
    },
    {'1': 'max_devices', '3': 2, '4': 1, '5': 13, '10': 'maxDevices'},
  ],
};

/// Descriptor for `PairedDevices`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List pairedDevicesDescriptor = $convert.base64Decode(
    'Cg1QYWlyZWREZXZpY2VzEjIKB2RldmljZXMYASADKAsyGC5jYXJuaW5lLkJsdWV0b290aERldm'
    'ljZVIHZGV2aWNlcxIfCgttYXhfZGV2aWNlcxgCIAEoDVIKbWF4RGV2aWNlcw==');

@$core.Deprecated('Use bluetoothEventDescriptor instead')
const BluetoothEvent$json = {
  '1': 'BluetoothEvent',
  '2': [
    {
      '1': 'event',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.BluetoothEventType',
      '10': 'event'
    },
    {
      '1': 'status',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.carnine.BluetoothStatus',
      '10': 'status'
    },
    {'1': 'seconds', '3': 3, '4': 1, '5': 13, '10': 'seconds'},
    {'1': 'passkey', '3': 4, '4': 1, '5': 9, '10': 'passkey'},
    {'1': 'device', '3': 5, '4': 1, '5': 9, '10': 'device'},
    {
      '1': 'failure',
      '3': 6,
      '4': 1,
      '5': 14,
      '6': '.carnine.PairingFailure',
      '10': 'failure'
    },
    {
      '1': 'track',
      '3': 7,
      '4': 1,
      '5': 11,
      '6': '.carnine.PhoneTrack',
      '10': 'track'
    },
  ],
};

/// Descriptor for `BluetoothEvent`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List bluetoothEventDescriptor = $convert.base64Decode(
    'Cg5CbHVldG9vdGhFdmVudBIxCgVldmVudBgBIAEoDjIbLmNhcm5pbmUuQmx1ZXRvb3RoRXZlbn'
    'RUeXBlUgVldmVudBIwCgZzdGF0dXMYAiABKAsyGC5jYXJuaW5lLkJsdWV0b290aFN0YXR1c1IG'
    'c3RhdHVzEhgKB3NlY29uZHMYAyABKA1SB3NlY29uZHMSGAoHcGFzc2tleRgEIAEoCVIHcGFzc2'
    'tleRIWCgZkZXZpY2UYBSABKAlSBmRldmljZRIxCgdmYWlsdXJlGAYgASgOMhcuY2FybmluZS5Q'
    'YWlyaW5nRmFpbHVyZVIHZmFpbHVyZRIpCgV0cmFjaxgHIAEoCzITLmNhcm5pbmUuUGhvbmVUcm'
    'Fja1IFdHJhY2s=');

@$core.Deprecated('Use controlPhoneRequestDescriptor instead')
const ControlPhoneRequest$json = {
  '1': 'ControlPhoneRequest',
  '2': [
    {
      '1': 'command',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.carnine.PhoneCommand',
      '10': 'command'
    },
  ],
};

/// Descriptor for `ControlPhoneRequest`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List controlPhoneRequestDescriptor = $convert.base64Decode(
    'ChNDb250cm9sUGhvbmVSZXF1ZXN0Ei8KB2NvbW1hbmQYASABKA4yFS5jYXJuaW5lLlBob25lQ2'
    '9tbWFuZFIHY29tbWFuZA==');

@$core.Deprecated('Use phoneTrackDescriptor instead')
const PhoneTrack$json = {
  '1': 'PhoneTrack',
  '2': [
    {'1': 'address', '3': 1, '4': 1, '5': 9, '10': 'address'},
    {'1': 'title', '3': 2, '4': 1, '5': 9, '10': 'title'},
    {'1': 'artist', '3': 3, '4': 1, '5': 9, '10': 'artist'},
    {'1': 'album', '3': 4, '4': 1, '5': 9, '10': 'album'},
    {'1': 'duration_ms', '3': 5, '4': 1, '5': 13, '10': 'durationMs'},
    {'1': 'position_ms', '3': 6, '4': 1, '5': 13, '10': 'positionMs'},
    {'1': 'status', '3': 7, '4': 1, '5': 9, '10': 'status'},
  ],
};

/// Descriptor for `PhoneTrack`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List phoneTrackDescriptor = $convert.base64Decode(
    'CgpQaG9uZVRyYWNrEhgKB2FkZHJlc3MYASABKAlSB2FkZHJlc3MSFAoFdGl0bGUYAiABKAlSBX'
    'RpdGxlEhYKBmFydGlzdBgDIAEoCVIGYXJ0aXN0EhQKBWFsYnVtGAQgASgJUgVhbGJ1bRIfCgtk'
    'dXJhdGlvbl9tcxgFIAEoDVIKZHVyYXRpb25NcxIfCgtwb3NpdGlvbl9tcxgGIAEoDVIKcG9zaX'
    'Rpb25NcxIWCgZzdGF0dXMYByABKAlSBnN0YXR1cw==');
