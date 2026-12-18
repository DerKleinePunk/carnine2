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

import 'package:fixnum/fixnum.dart' as $fixnum;
import 'package:protobuf/protobuf.dart' as $pb;

import 'carnine.pbenum.dart';

export 'package:protobuf/protobuf.dart' show GeneratedMessageGenericExtensions;

export 'carnine.pbenum.dart';

class AudioOutput extends $pb.GeneratedMessage {
  factory AudioOutput({
    $core.String? cardId,
    $core.int? index,
    $core.String? name,
    $core.bool? configured,
  }) {
    final result = create();
    if (cardId != null) result.cardId = cardId;
    if (index != null) result.index = index;
    if (name != null) result.name = name;
    if (configured != null) result.configured = configured;
    return result;
  }

  AudioOutput._();

  factory AudioOutput.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory AudioOutput.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'AudioOutput',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'cardId')
    ..aI(2, _omitFieldNames ? '' : 'index', fieldType: $pb.PbFieldType.OU3)
    ..aOS(3, _omitFieldNames ? '' : 'name')
    ..aOB(4, _omitFieldNames ? '' : 'configured')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AudioOutput clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AudioOutput copyWith(void Function(AudioOutput) updates) =>
      super.copyWith((message) => updates(message as AudioOutput))
          as AudioOutput;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static AudioOutput create() => AudioOutput._();
  @$core.override
  AudioOutput createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static AudioOutput getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<AudioOutput>(create);
  static AudioOutput? _defaultInstance;

  /// ALSA card id, e.g. "Headphones" or "vc4hdmi0": the value for
  /// `[audio] output_card`.
  @$pb.TagNumber(1)
  $core.String get cardId => $_getSZ(0);
  @$pb.TagNumber(1)
  set cardId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasCardId() => $_has(0);
  @$pb.TagNumber(1)
  void clearCardId() => $_clearField(1);

  /// Card number; may change between boots, the id does not.
  @$pb.TagNumber(2)
  $core.int get index => $_getIZ(1);
  @$pb.TagNumber(2)
  set index($core.int value) => $_setUnsignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasIndex() => $_has(1);
  @$pb.TagNumber(2)
  void clearIndex() => $_clearField(2);

  /// Long name, e.g. "bcm2835 Headphones".
  @$pb.TagNumber(3)
  $core.String get name => $_getSZ(2);
  @$pb.TagNumber(3)
  set name($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasName() => $_has(2);
  @$pb.TagNumber(3)
  void clearName() => $_clearField(3);

  /// The configured output_card.
  @$pb.TagNumber(4)
  $core.bool get configured => $_getBF(3);
  @$pb.TagNumber(4)
  set configured($core.bool value) => $_setBool(3, value);
  @$pb.TagNumber(4)
  $core.bool hasConfigured() => $_has(3);
  @$pb.TagNumber(4)
  void clearConfigured() => $_clearField(4);
}

class AudioOutputs extends $pb.GeneratedMessage {
  factory AudioOutputs({
    $core.Iterable<AudioOutput>? outputs,
    $core.String? configuredCard,
    $core.bool? configuredCardPresent,
    $core.String? mixerCard,
    $core.String? mixerControl,
  }) {
    final result = create();
    if (outputs != null) result.outputs.addAll(outputs);
    if (configuredCard != null) result.configuredCard = configuredCard;
    if (configuredCardPresent != null)
      result.configuredCardPresent = configuredCardPresent;
    if (mixerCard != null) result.mixerCard = mixerCard;
    if (mixerControl != null) result.mixerControl = mixerControl;
    return result;
  }

  AudioOutputs._();

  factory AudioOutputs.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory AudioOutputs.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'AudioOutputs',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<AudioOutput>(1, _omitFieldNames ? '' : 'outputs',
        subBuilder: AudioOutput.create)
    ..aOS(2, _omitFieldNames ? '' : 'configuredCard')
    ..aOB(3, _omitFieldNames ? '' : 'configuredCardPresent')
    ..aOS(4, _omitFieldNames ? '' : 'mixerCard')
    ..aOS(5, _omitFieldNames ? '' : 'mixerControl')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AudioOutputs clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AudioOutputs copyWith(void Function(AudioOutputs) updates) =>
      super.copyWith((message) => updates(message as AudioOutputs))
          as AudioOutputs;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static AudioOutputs create() => AudioOutputs._();
  @$core.override
  AudioOutputs createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static AudioOutputs getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<AudioOutputs>(create);
  static AudioOutputs? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<AudioOutput> get outputs => $_getList(0);

  /// `[audio] output_card`; empty for the system default.
  @$pb.TagNumber(2)
  $core.String get configuredCard => $_getSZ(1);
  @$pb.TagNumber(2)
  set configuredCard($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasConfiguredCard() => $_has(1);
  @$pb.TagNumber(2)
  void clearConfiguredCard() => $_clearField(2);

  /// False when output_card names a card that is not there: the backend then
  /// plays on the system default.
  @$pb.TagNumber(3)
  $core.bool get configuredCardPresent => $_getBF(2);
  @$pb.TagNumber(3)
  set configuredCardPresent($core.bool value) => $_setBool(2, value);
  @$pb.TagNumber(3)
  $core.bool hasConfiguredCardPresent() => $_has(2);
  @$pb.TagNumber(3)
  void clearConfiguredCardPresent() => $_clearField(3);

  /// The card and mixer control the volume is set on.
  @$pb.TagNumber(4)
  $core.String get mixerCard => $_getSZ(3);
  @$pb.TagNumber(4)
  set mixerCard($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasMixerCard() => $_has(3);
  @$pb.TagNumber(4)
  void clearMixerCard() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.String get mixerControl => $_getSZ(4);
  @$pb.TagNumber(5)
  set mixerControl($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasMixerControl() => $_has(4);
  @$pb.TagNumber(5)
  void clearMixerControl() => $_clearField(5);
}

class UpdateStatus extends $pb.GeneratedMessage {
  factory UpdateStatus({
    UpdateState? state,
    $core.String? installedVersion,
    $core.String? availableVersion,
    $core.String? notes,
    $fixnum.Int64? sizeBytes,
    $fixnum.Int64? downloadedBytes,
    UpdateProblem? problem,
    $core.String? detail,
    $core.Iterable<$core.String>? cachedVersions,
  }) {
    final result = create();
    if (state != null) result.state = state;
    if (installedVersion != null) result.installedVersion = installedVersion;
    if (availableVersion != null) result.availableVersion = availableVersion;
    if (notes != null) result.notes = notes;
    if (sizeBytes != null) result.sizeBytes = sizeBytes;
    if (downloadedBytes != null) result.downloadedBytes = downloadedBytes;
    if (problem != null) result.problem = problem;
    if (detail != null) result.detail = detail;
    if (cachedVersions != null) result.cachedVersions.addAll(cachedVersions);
    return result;
  }

  UpdateStatus._();

  factory UpdateStatus.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory UpdateStatus.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'UpdateStatus',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<UpdateState>(1, _omitFieldNames ? '' : 'state',
        enumValues: UpdateState.values)
    ..aOS(2, _omitFieldNames ? '' : 'installedVersion')
    ..aOS(3, _omitFieldNames ? '' : 'availableVersion')
    ..aOS(4, _omitFieldNames ? '' : 'notes')
    ..a<$fixnum.Int64>(
        5, _omitFieldNames ? '' : 'sizeBytes', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        6, _omitFieldNames ? '' : 'downloadedBytes', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aE<UpdateProblem>(7, _omitFieldNames ? '' : 'problem',
        enumValues: UpdateProblem.values)
    ..aOS(8, _omitFieldNames ? '' : 'detail')
    ..pPS(9, _omitFieldNames ? '' : 'cachedVersions')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  UpdateStatus clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  UpdateStatus copyWith(void Function(UpdateStatus) updates) =>
      super.copyWith((message) => updates(message as UpdateStatus))
          as UpdateStatus;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static UpdateStatus create() => UpdateStatus._();
  @$core.override
  UpdateStatus createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static UpdateStatus getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<UpdateStatus>(create);
  static UpdateStatus? _defaultInstance;

  @$pb.TagNumber(1)
  UpdateState get state => $_getN(0);
  @$pb.TagNumber(1)
  set state(UpdateState value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasState() => $_has(0);
  @$pb.TagNumber(1)
  void clearState() => $_clearField(1);

  /// CARNINE_VERSION of the running backend, e.g. "0.25.0".
  @$pb.TagNumber(2)
  $core.String get installedVersion => $_getSZ(1);
  @$pb.TagNumber(2)
  set installedVersion($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasInstalledVersion() => $_has(1);
  @$pb.TagNumber(2)
  void clearInstalledVersion() => $_clearField(2);

  /// The newer release a check found; empty when none.
  @$pb.TagNumber(3)
  $core.String get availableVersion => $_getSZ(2);
  @$pb.TagNumber(3)
  set availableVersion($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasAvailableVersion() => $_has(2);
  @$pb.TagNumber(3)
  void clearAvailableVersion() => $_clearField(3);

  /// The release text, shown as change notes.
  @$pb.TagNumber(4)
  $core.String get notes => $_getSZ(3);
  @$pb.TagNumber(4)
  set notes($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasNotes() => $_has(3);
  @$pb.TagNumber(4)
  void clearNotes() => $_clearField(4);

  /// Download size of the packages.
  @$pb.TagNumber(5)
  $fixnum.Int64 get sizeBytes => $_getI64(4);
  @$pb.TagNumber(5)
  set sizeBytes($fixnum.Int64 value) => $_setInt64(4, value);
  @$pb.TagNumber(5)
  $core.bool hasSizeBytes() => $_has(4);
  @$pb.TagNumber(5)
  void clearSizeBytes() => $_clearField(5);

  @$pb.TagNumber(6)
  $fixnum.Int64 get downloadedBytes => $_getI64(5);
  @$pb.TagNumber(6)
  set downloadedBytes($fixnum.Int64 value) => $_setInt64(5, value);
  @$pb.TagNumber(6)
  $core.bool hasDownloadedBytes() => $_has(5);
  @$pb.TagNumber(6)
  void clearDownloadedBytes() => $_clearField(6);

  @$pb.TagNumber(7)
  UpdateProblem get problem => $_getN(6);
  @$pb.TagNumber(7)
  set problem(UpdateProblem value) => $_setField(7, value);
  @$pb.TagNumber(7)
  $core.bool hasProblem() => $_has(6);
  @$pb.TagNumber(7)
  void clearProblem() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.String get detail => $_getSZ(7);
  @$pb.TagNumber(8)
  set detail($core.String value) => $_setString(7, value);
  @$pb.TagNumber(8)
  $core.bool hasDetail() => $_has(7);
  @$pb.TagNumber(8)
  void clearDetail() => $_clearField(8);

  /// Complete releases in the cache, newest first; InstallUpdate takes any
  /// of them (going back).
  @$pb.TagNumber(9)
  $pb.PbList<$core.String> get cachedVersions => $_getList(8);
}

class InstallUpdateRequest extends $pb.GeneratedMessage {
  factory InstallUpdateRequest({
    $core.String? version,
  }) {
    final result = create();
    if (version != null) result.version = version;
    return result;
  }

  InstallUpdateRequest._();

  factory InstallUpdateRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory InstallUpdateRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'InstallUpdateRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'version')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallUpdateRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallUpdateRequest copyWith(void Function(InstallUpdateRequest) updates) =>
      super.copyWith((message) => updates(message as InstallUpdateRequest))
          as InstallUpdateRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static InstallUpdateRequest create() => InstallUpdateRequest._();
  @$core.override
  InstallUpdateRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static InstallUpdateRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<InstallUpdateRequest>(create);
  static InstallUpdateRequest? _defaultInstance;

  /// Empty: the downloaded newer release. Otherwise one of cached_versions.
  @$pb.TagNumber(1)
  $core.String get version => $_getSZ(0);
  @$pb.TagNumber(1)
  set version($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasVersion() => $_has(0);
  @$pb.TagNumber(1)
  void clearVersion() => $_clearField(1);
}

class ReverseGearStatus extends $pb.GeneratedMessage {
  factory ReverseGearStatus({
    $core.bool? configured,
    ReverseGearSourceKind? source,
    ReverseGear? gear,
    $fixnum.Int64? changedAtUnixMs,
  }) {
    final result = create();
    if (configured != null) result.configured = configured;
    if (source != null) result.source = source;
    if (gear != null) result.gear = gear;
    if (changedAtUnixMs != null) result.changedAtUnixMs = changedAtUnixMs;
    return result;
  }

  ReverseGearStatus._();

  factory ReverseGearStatus.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ReverseGearStatus.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ReverseGearStatus',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'configured')
    ..aE<ReverseGearSourceKind>(2, _omitFieldNames ? '' : 'source',
        enumValues: ReverseGearSourceKind.values)
    ..aE<ReverseGear>(3, _omitFieldNames ? '' : 'gear',
        enumValues: ReverseGear.values)
    ..aInt64(4, _omitFieldNames ? '' : 'changedAtUnixMs')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ReverseGearStatus clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ReverseGearStatus copyWith(void Function(ReverseGearStatus) updates) =>
      super.copyWith((message) => updates(message as ReverseGearStatus))
          as ReverseGearStatus;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ReverseGearStatus create() => ReverseGearStatus._();
  @$core.override
  ReverseGearStatus createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ReverseGearStatus getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ReverseGearStatus>(create);
  static ReverseGearStatus? _defaultInstance;

  /// A source other than "none" is set in the configuration.
  @$pb.TagNumber(1)
  $core.bool get configured => $_getBF(0);
  @$pb.TagNumber(1)
  set configured($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasConfigured() => $_has(0);
  @$pb.TagNumber(1)
  void clearConfigured() => $_clearField(1);

  @$pb.TagNumber(2)
  ReverseGearSourceKind get source => $_getN(1);
  @$pb.TagNumber(2)
  set source(ReverseGearSourceKind value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasSource() => $_has(1);
  @$pb.TagNumber(2)
  void clearSource() => $_clearField(2);

  @$pb.TagNumber(3)
  ReverseGear get gear => $_getN(2);
  @$pb.TagNumber(3)
  set gear(ReverseGear value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasGear() => $_has(2);
  @$pb.TagNumber(3)
  void clearGear() => $_clearField(3);

  /// When gear last changed, 0 while it never has.
  @$pb.TagNumber(4)
  $fixnum.Int64 get changedAtUnixMs => $_getI64(3);
  @$pb.TagNumber(4)
  set changedAtUnixMs($fixnum.Int64 value) => $_setInt64(3, value);
  @$pb.TagNumber(4)
  $core.bool hasChangedAtUnixMs() => $_has(3);
  @$pb.TagNumber(4)
  void clearChangedAtUnixMs() => $_clearField(4);
}

class SetReverseGearRequest extends $pb.GeneratedMessage {
  factory SetReverseGearRequest({
    ReverseGear? gear,
  }) {
    final result = create();
    if (gear != null) result.gear = gear;
    return result;
  }

  SetReverseGearRequest._();

  factory SetReverseGearRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetReverseGearRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetReverseGearRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<ReverseGear>(1, _omitFieldNames ? '' : 'gear',
        enumValues: ReverseGear.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetReverseGearRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetReverseGearRequest copyWith(
          void Function(SetReverseGearRequest) updates) =>
      super.copyWith((message) => updates(message as SetReverseGearRequest))
          as SetReverseGearRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetReverseGearRequest create() => SetReverseGearRequest._();
  @$core.override
  SetReverseGearRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetReverseGearRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetReverseGearRequest>(create);
  static SetReverseGearRequest? _defaultInstance;

  @$pb.TagNumber(1)
  ReverseGear get gear => $_getN(0);
  @$pb.TagNumber(1)
  set gear(ReverseGear value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasGear() => $_has(0);
  @$pb.TagNumber(1)
  void clearGear() => $_clearField(1);
}

class DisplayBrightness extends $pb.GeneratedMessage {
  factory DisplayBrightness({
    $core.bool? configured,
    $core.bool? available,
    $core.int? percent,
  }) {
    final result = create();
    if (configured != null) result.configured = configured;
    if (available != null) result.available = available;
    if (percent != null) result.percent = percent;
    return result;
  }

  DisplayBrightness._();

  factory DisplayBrightness.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory DisplayBrightness.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'DisplayBrightness',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'configured')
    ..aOB(2, _omitFieldNames ? '' : 'available')
    ..aI(3, _omitFieldNames ? '' : 'percent', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  DisplayBrightness clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  DisplayBrightness copyWith(void Function(DisplayBrightness) updates) =>
      super.copyWith((message) => updates(message as DisplayBrightness))
          as DisplayBrightness;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static DisplayBrightness create() => DisplayBrightness._();
  @$core.override
  DisplayBrightness createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static DisplayBrightness getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<DisplayBrightness>(create);
  static DisplayBrightness? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get configured => $_getBF(0);
  @$pb.TagNumber(1)
  set configured($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasConfigured() => $_has(0);
  @$pb.TagNumber(1)
  void clearConfigured() => $_clearField(1);

  /// False while the PWM channel cannot be driven (no overlay, no chip).
  @$pb.TagNumber(2)
  $core.bool get available => $_getBF(1);
  @$pb.TagNumber(2)
  set available($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasAvailable() => $_has(1);
  @$pb.TagNumber(2)
  void clearAvailable() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get percent => $_getIZ(2);
  @$pb.TagNumber(3)
  set percent($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPercent() => $_has(2);
  @$pb.TagNumber(3)
  void clearPercent() => $_clearField(3);
}

class SetDisplayBrightnessRequest extends $pb.GeneratedMessage {
  factory SetDisplayBrightnessRequest({
    $core.int? percent,
  }) {
    final result = create();
    if (percent != null) result.percent = percent;
    return result;
  }

  SetDisplayBrightnessRequest._();

  factory SetDisplayBrightnessRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetDisplayBrightnessRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetDisplayBrightnessRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'percent', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetDisplayBrightnessRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetDisplayBrightnessRequest copyWith(
          void Function(SetDisplayBrightnessRequest) updates) =>
      super.copyWith(
              (message) => updates(message as SetDisplayBrightnessRequest))
          as SetDisplayBrightnessRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetDisplayBrightnessRequest create() =>
      SetDisplayBrightnessRequest._();
  @$core.override
  SetDisplayBrightnessRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetDisplayBrightnessRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetDisplayBrightnessRequest>(create);
  static SetDisplayBrightnessRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get percent => $_getIZ(0);
  @$pb.TagNumber(1)
  set percent($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPercent() => $_has(0);
  @$pb.TagNumber(1)
  void clearPercent() => $_clearField(1);
}

class ExitPasswordRequest extends $pb.GeneratedMessage {
  factory ExitPasswordRequest({
    $core.String? password,
  }) {
    final result = create();
    if (password != null) result.password = password;
    return result;
  }

  ExitPasswordRequest._();

  factory ExitPasswordRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ExitPasswordRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ExitPasswordRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'password')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ExitPasswordRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ExitPasswordRequest copyWith(void Function(ExitPasswordRequest) updates) =>
      super.copyWith((message) => updates(message as ExitPasswordRequest))
          as ExitPasswordRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ExitPasswordRequest create() => ExitPasswordRequest._();
  @$core.override
  ExitPasswordRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ExitPasswordRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ExitPasswordRequest>(create);
  static ExitPasswordRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get password => $_getSZ(0);
  @$pb.TagNumber(1)
  set password($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPassword() => $_has(0);
  @$pb.TagNumber(1)
  void clearPassword() => $_clearField(1);
}

class ExitPasswordCheck extends $pb.GeneratedMessage {
  factory ExitPasswordCheck({
    $core.bool? valid,
  }) {
    final result = create();
    if (valid != null) result.valid = valid;
    return result;
  }

  ExitPasswordCheck._();

  factory ExitPasswordCheck.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ExitPasswordCheck.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ExitPasswordCheck',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'valid')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ExitPasswordCheck clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ExitPasswordCheck copyWith(void Function(ExitPasswordCheck) updates) =>
      super.copyWith((message) => updates(message as ExitPasswordCheck))
          as ExitPasswordCheck;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ExitPasswordCheck create() => ExitPasswordCheck._();
  @$core.override
  ExitPasswordCheck createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ExitPasswordCheck getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ExitPasswordCheck>(create);
  static ExitPasswordCheck? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get valid => $_getBF(0);
  @$pb.TagNumber(1)
  set valid($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValid() => $_has(0);
  @$pb.TagNumber(1)
  void clearValid() => $_clearField(1);
}

class SetExitPasswordRequest extends $pb.GeneratedMessage {
  factory SetExitPasswordRequest({
    $core.String? currentPassword,
    $core.String? newPassword,
  }) {
    final result = create();
    if (currentPassword != null) result.currentPassword = currentPassword;
    if (newPassword != null) result.newPassword = newPassword;
    return result;
  }

  SetExitPasswordRequest._();

  factory SetExitPasswordRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetExitPasswordRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetExitPasswordRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'currentPassword')
    ..aOS(2, _omitFieldNames ? '' : 'newPassword')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetExitPasswordRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetExitPasswordRequest copyWith(
          void Function(SetExitPasswordRequest) updates) =>
      super.copyWith((message) => updates(message as SetExitPasswordRequest))
          as SetExitPasswordRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetExitPasswordRequest create() => SetExitPasswordRequest._();
  @$core.override
  SetExitPasswordRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetExitPasswordRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetExitPasswordRequest>(create);
  static SetExitPasswordRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get currentPassword => $_getSZ(0);
  @$pb.TagNumber(1)
  set currentPassword($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasCurrentPassword() => $_has(0);
  @$pb.TagNumber(1)
  void clearCurrentPassword() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get newPassword => $_getSZ(1);
  @$pb.TagNumber(2)
  set newPassword($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasNewPassword() => $_has(1);
  @$pb.TagNumber(2)
  void clearNewPassword() => $_clearField(2);
}

class UiState extends $pb.GeneratedMessage {
  factory UiState({
    $core.String? lastPage,
    $core.String? language,
    $core.int? mapFollowZoom,
    $core.bool? trafficEnabled,
    LaneGuidanceStyle? laneGuidanceStyle,
    $core.int? laneGuidanceMeters,
  }) {
    final result = create();
    if (lastPage != null) result.lastPage = lastPage;
    if (language != null) result.language = language;
    if (mapFollowZoom != null) result.mapFollowZoom = mapFollowZoom;
    if (trafficEnabled != null) result.trafficEnabled = trafficEnabled;
    if (laneGuidanceStyle != null) result.laneGuidanceStyle = laneGuidanceStyle;
    if (laneGuidanceMeters != null)
      result.laneGuidanceMeters = laneGuidanceMeters;
    return result;
  }

  UiState._();

  factory UiState.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory UiState.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'UiState',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'lastPage')
    ..aOS(2, _omitFieldNames ? '' : 'language')
    ..aI(3, _omitFieldNames ? '' : 'mapFollowZoom',
        fieldType: $pb.PbFieldType.OU3)
    ..aOB(4, _omitFieldNames ? '' : 'trafficEnabled')
    ..aE<LaneGuidanceStyle>(5, _omitFieldNames ? '' : 'laneGuidanceStyle',
        enumValues: LaneGuidanceStyle.values)
    ..aI(6, _omitFieldNames ? '' : 'laneGuidanceMeters',
        fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  UiState clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  UiState copyWith(void Function(UiState) updates) =>
      super.copyWith((message) => updates(message as UiState)) as UiState;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static UiState create() => UiState._();
  @$core.override
  UiState createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static UiState getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<UiState>(create);
  static UiState? _defaultInstance;

  /// Dashboard page shown last, by its name (e.g. "maps"); empty when none
  /// was saved yet. SaveUiState writes only the fields that are set, so a
  /// page save keeps the language and the other way round; an empty value
  /// that is set clears it.
  @$pb.TagNumber(1)
  $core.String get lastPage => $_getSZ(0);
  @$pb.TagNumber(1)
  set lastPage($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasLastPage() => $_has(0);
  @$pb.TagNumber(1)
  void clearLastPage() => $_clearField(1);

  /// Display language chosen last, as its code (e.g. "de"); empty when none
  /// was saved yet (#30).
  @$pb.TagNumber(2)
  $core.String get language => $_getSZ(1);
  @$pb.TagNumber(2)
  set language($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasLanguage() => $_has(1);
  @$pb.TagNumber(2)
  void clearLanguage() => $_clearField(2);

  /// Zoom of the map while it follows the car, set in the options (#131);
  /// unset while none was saved, then the frontend's default (16). Saving 0
  /// goes back to that default; above 22 is refused.
  @$pb.TagNumber(3)
  $core.int get mapFollowZoom => $_getIZ(2);
  @$pb.TagNumber(3)
  set mapFollowZoom($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasMapFollowZoom() => $_has(2);
  @$pb.TagNumber(3)
  void clearMapFollowZoom() => $_clearField(3);

  /// Traffic from the internet on the map (Autobahn GmbH), the only part of
  /// CarNine that sends data out of the car; off until the user turns it on.
  /// GetUiState always sets it (false while never saved).
  @$pb.TagNumber(4)
  $core.bool get trafficEnabled => $_getBF(3);
  @$pb.TagNumber(4)
  set trafficEnabled($core.bool value) => $_setBool(3, value);
  @$pb.TagNumber(4)
  $core.bool hasTrafficEnabled() => $_has(3);
  @$pb.TagNumber(4)
  void clearTrafficEnabled() => $_clearField(4);

  /// How the lanes before a maneuver are shown (#159, #304); unset while none
  /// was saved, then small in the turn card. Saving UNSPECIFIED goes back to
  /// that default; a value this backend does not know is refused.
  @$pb.TagNumber(5)
  LaneGuidanceStyle get laneGuidanceStyle => $_getN(4);
  @$pb.TagNumber(5)
  set laneGuidanceStyle(LaneGuidanceStyle value) => $_setField(5, value);
  @$pb.TagNumber(5)
  $core.bool hasLaneGuidanceStyle() => $_has(4);
  @$pb.TagNumber(5)
  void clearLaneGuidanceStyle() => $_clearField(5);

  /// From how many meters before a maneuver the lanes are shown (#304); unset
  /// while none was saved, then the frontend's default (2000). Saving 0 goes
  /// back to that default; below 200 or above 5000 is refused.
  @$pb.TagNumber(6)
  $core.int get laneGuidanceMeters => $_getIZ(5);
  @$pb.TagNumber(6)
  set laneGuidanceMeters($core.int value) => $_setUnsignedInt32(5, value);
  @$pb.TagNumber(6)
  $core.bool hasLaneGuidanceMeters() => $_has(5);
  @$pb.TagNumber(6)
  void clearLaneGuidanceMeters() => $_clearField(6);
}

class CanDataRequest extends $pb.GeneratedMessage {
  factory CanDataRequest({
    $core.String? sensorId,
  }) {
    final result = create();
    if (sensorId != null) result.sensorId = sensorId;
    return result;
  }

  CanDataRequest._();

  factory CanDataRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CanDataRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CanDataRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'sensorId')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CanDataRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CanDataRequest copyWith(void Function(CanDataRequest) updates) =>
      super.copyWith((message) => updates(message as CanDataRequest))
          as CanDataRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CanDataRequest create() => CanDataRequest._();
  @$core.override
  CanDataRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CanDataRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<CanDataRequest>(create);
  static CanDataRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get sensorId => $_getSZ(0);
  @$pb.TagNumber(1)
  set sensorId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSensorId() => $_has(0);
  @$pb.TagNumber(1)
  void clearSensorId() => $_clearField(1);
}

class CanDataResponse extends $pb.GeneratedMessage {
  factory CanDataResponse({
    $core.Iterable<CanData>? data,
  }) {
    final result = create();
    if (data != null) result.data.addAll(data);
    return result;
  }

  CanDataResponse._();

  factory CanDataResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CanDataResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CanDataResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<CanData>(1, _omitFieldNames ? '' : 'data', subBuilder: CanData.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CanDataResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CanDataResponse copyWith(void Function(CanDataResponse) updates) =>
      super.copyWith((message) => updates(message as CanDataResponse))
          as CanDataResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CanDataResponse create() => CanDataResponse._();
  @$core.override
  CanDataResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CanDataResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<CanDataResponse>(create);
  static CanDataResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<CanData> get data => $_getList(0);
}

class CanData extends $pb.GeneratedMessage {
  factory CanData({
    $core.String? sensorId,
    $core.double? value,
    $fixnum.Int64? timestamp,
  }) {
    final result = create();
    if (sensorId != null) result.sensorId = sensorId;
    if (value != null) result.value = value;
    if (timestamp != null) result.timestamp = timestamp;
    return result;
  }

  CanData._();

  factory CanData.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CanData.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CanData',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'sensorId')
    ..aD(2, _omitFieldNames ? '' : 'value')
    ..aInt64(3, _omitFieldNames ? '' : 'timestamp')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CanData clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CanData copyWith(void Function(CanData) updates) =>
      super.copyWith((message) => updates(message as CanData)) as CanData;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CanData create() => CanData._();
  @$core.override
  CanData createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CanData getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<CanData>(create);
  static CanData? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get sensorId => $_getSZ(0);
  @$pb.TagNumber(1)
  set sensorId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSensorId() => $_has(0);
  @$pb.TagNumber(1)
  void clearSensorId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.double get value => $_getN(1);
  @$pb.TagNumber(2)
  set value($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasValue() => $_has(1);
  @$pb.TagNumber(2)
  void clearValue() => $_clearField(2);

  @$pb.TagNumber(3)
  $fixnum.Int64 get timestamp => $_getI64(2);
  @$pb.TagNumber(3)
  set timestamp($fixnum.Int64 value) => $_setInt64(2, value);
  @$pb.TagNumber(3)
  $core.bool hasTimestamp() => $_has(2);
  @$pb.TagNumber(3)
  void clearTimestamp() => $_clearField(3);
}

class CommandResponse extends $pb.GeneratedMessage {
  factory CommandResponse({
    $core.bool? success,
    $core.String? message,
  }) {
    final result = create();
    if (success != null) result.success = success;
    if (message != null) result.message = message;
    return result;
  }

  CommandResponse._();

  factory CommandResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CommandResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CommandResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'success')
    ..aOS(2, _omitFieldNames ? '' : 'message')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CommandResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CommandResponse copyWith(void Function(CommandResponse) updates) =>
      super.copyWith((message) => updates(message as CommandResponse))
          as CommandResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CommandResponse create() => CommandResponse._();
  @$core.override
  CommandResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CommandResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<CommandResponse>(create);
  static CommandResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get success => $_getBF(0);
  @$pb.TagNumber(1)
  set success($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSuccess() => $_has(0);
  @$pb.TagNumber(1)
  void clearSuccess() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get message => $_getSZ(1);
  @$pb.TagNumber(2)
  set message($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMessage() => $_has(1);
  @$pb.TagNumber(2)
  void clearMessage() => $_clearField(2);
}

class Empty extends $pb.GeneratedMessage {
  factory Empty() => create();

  Empty._();

  factory Empty.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Empty.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Empty',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Empty clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Empty copyWith(void Function(Empty) updates) =>
      super.copyWith((message) => updates(message as Empty)) as Empty;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Empty create() => Empty._();
  @$core.override
  Empty createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Empty getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Empty>(create);
  static Empty? _defaultInstance;
}

class ServiceVersion extends $pb.GeneratedMessage {
  factory ServiceVersion({
    $core.int? major,
    $core.int? minor,
    $core.int? patch,
  }) {
    final result = create();
    if (major != null) result.major = major;
    if (minor != null) result.minor = minor;
    if (patch != null) result.patch = patch;
    return result;
  }

  ServiceVersion._();

  factory ServiceVersion.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ServiceVersion.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ServiceVersion',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'major', fieldType: $pb.PbFieldType.OU3)
    ..aI(2, _omitFieldNames ? '' : 'minor', fieldType: $pb.PbFieldType.OU3)
    ..aI(3, _omitFieldNames ? '' : 'patch', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ServiceVersion clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ServiceVersion copyWith(void Function(ServiceVersion) updates) =>
      super.copyWith((message) => updates(message as ServiceVersion))
          as ServiceVersion;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ServiceVersion create() => ServiceVersion._();
  @$core.override
  ServiceVersion createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ServiceVersion getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ServiceVersion>(create);
  static ServiceVersion? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get major => $_getIZ(0);
  @$pb.TagNumber(1)
  set major($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasMajor() => $_has(0);
  @$pb.TagNumber(1)
  void clearMajor() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.int get minor => $_getIZ(1);
  @$pb.TagNumber(2)
  set minor($core.int value) => $_setUnsignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMinor() => $_has(1);
  @$pb.TagNumber(2)
  void clearMinor() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get patch => $_getIZ(2);
  @$pb.TagNumber(3)
  set patch($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPatch() => $_has(2);
  @$pb.TagNumber(3)
  void clearPatch() => $_clearField(3);
}

class MediaId extends $pb.GeneratedMessage {
  factory MediaId({
    $fixnum.Int64? value,
  }) {
    final result = create();
    if (value != null) result.value = value;
    return result;
  }

  MediaId._();

  factory MediaId.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory MediaId.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'MediaId',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'value', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  MediaId clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  MediaId copyWith(void Function(MediaId) updates) =>
      super.copyWith((message) => updates(message as MediaId)) as MediaId;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static MediaId create() => MediaId._();
  @$core.override
  MediaId createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static MediaId getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<MediaId>(create);
  static MediaId? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get value => $_getI64(0);
  @$pb.TagNumber(1)
  set value($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValue() => $_has(0);
  @$pb.TagNumber(1)
  void clearValue() => $_clearField(1);
}

class PlaylistEntryId extends $pb.GeneratedMessage {
  factory PlaylistEntryId({
    $fixnum.Int64? value,
  }) {
    final result = create();
    if (value != null) result.value = value;
    return result;
  }

  PlaylistEntryId._();

  factory PlaylistEntryId.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlaylistEntryId.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlaylistEntryId',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'value', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlaylistEntryId clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlaylistEntryId copyWith(void Function(PlaylistEntryId) updates) =>
      super.copyWith((message) => updates(message as PlaylistEntryId))
          as PlaylistEntryId;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlaylistEntryId create() => PlaylistEntryId._();
  @$core.override
  PlaylistEntryId createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlaylistEntryId getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlaylistEntryId>(create);
  static PlaylistEntryId? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get value => $_getI64(0);
  @$pb.TagNumber(1)
  set value($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValue() => $_has(0);
  @$pb.TagNumber(1)
  void clearValue() => $_clearField(1);
}

class QueueEntryId extends $pb.GeneratedMessage {
  factory QueueEntryId({
    $fixnum.Int64? value,
  }) {
    final result = create();
    if (value != null) result.value = value;
    return result;
  }

  QueueEntryId._();

  factory QueueEntryId.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory QueueEntryId.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'QueueEntryId',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'value', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  QueueEntryId clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  QueueEntryId copyWith(void Function(QueueEntryId) updates) =>
      super.copyWith((message) => updates(message as QueueEntryId))
          as QueueEntryId;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static QueueEntryId create() => QueueEntryId._();
  @$core.override
  QueueEntryId createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static QueueEntryId getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<QueueEntryId>(create);
  static QueueEntryId? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get value => $_getI64(0);
  @$pb.TagNumber(1)
  set value($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValue() => $_has(0);
  @$pb.TagNumber(1)
  void clearValue() => $_clearField(1);
}

class SourceId extends $pb.GeneratedMessage {
  factory SourceId({
    $fixnum.Int64? value,
  }) {
    final result = create();
    if (value != null) result.value = value;
    return result;
  }

  SourceId._();

  factory SourceId.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SourceId.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SourceId',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'value', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SourceId clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SourceId copyWith(void Function(SourceId) updates) =>
      super.copyWith((message) => updates(message as SourceId)) as SourceId;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SourceId create() => SourceId._();
  @$core.override
  SourceId createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SourceId getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<SourceId>(create);
  static SourceId? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get value => $_getI64(0);
  @$pb.TagNumber(1)
  set value($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValue() => $_has(0);
  @$pb.TagNumber(1)
  void clearValue() => $_clearField(1);
}

class ScanId extends $pb.GeneratedMessage {
  factory ScanId({
    $fixnum.Int64? value,
  }) {
    final result = create();
    if (value != null) result.value = value;
    return result;
  }

  ScanId._();

  factory ScanId.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ScanId.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ScanId',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'value', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ScanId clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ScanId copyWith(void Function(ScanId) updates) =>
      super.copyWith((message) => updates(message as ScanId)) as ScanId;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ScanId create() => ScanId._();
  @$core.override
  ScanId createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ScanId getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<ScanId>(create);
  static ScanId? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get value => $_getI64(0);
  @$pb.TagNumber(1)
  set value($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValue() => $_has(0);
  @$pb.TagNumber(1)
  void clearValue() => $_clearField(1);
}

class PlayRequest extends $pb.GeneratedMessage {
  factory PlayRequest({
    $core.String? mediaPath,
  }) {
    final result = create();
    if (mediaPath != null) result.mediaPath = mediaPath;
    return result;
  }

  PlayRequest._();

  factory PlayRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlayRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlayRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'mediaPath')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayRequest copyWith(void Function(PlayRequest) updates) =>
      super.copyWith((message) => updates(message as PlayRequest))
          as PlayRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlayRequest create() => PlayRequest._();
  @$core.override
  PlayRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlayRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlayRequest>(create);
  static PlayRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get mediaPath => $_getSZ(0);
  @$pb.TagNumber(1)
  set mediaPath($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasMediaPath() => $_has(0);
  @$pb.TagNumber(1)
  void clearMediaPath() => $_clearField(1);
}

class SearchMediaRequest extends $pb.GeneratedMessage {
  factory SearchMediaRequest({
    $core.String? query,
  }) {
    final result = create();
    if (query != null) result.query = query;
    return result;
  }

  SearchMediaRequest._();

  factory SearchMediaRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SearchMediaRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SearchMediaRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'query')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchMediaRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchMediaRequest copyWith(void Function(SearchMediaRequest) updates) =>
      super.copyWith((message) => updates(message as SearchMediaRequest))
          as SearchMediaRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SearchMediaRequest create() => SearchMediaRequest._();
  @$core.override
  SearchMediaRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SearchMediaRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SearchMediaRequest>(create);
  static SearchMediaRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get query => $_getSZ(0);
  @$pb.TagNumber(1)
  set query($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasQuery() => $_has(0);
  @$pb.TagNumber(1)
  void clearQuery() => $_clearField(1);
}

class SearchMediaResponse extends $pb.GeneratedMessage {
  factory SearchMediaResponse({
    $core.Iterable<MediaItem>? items,
  }) {
    final result = create();
    if (items != null) result.items.addAll(items);
    return result;
  }

  SearchMediaResponse._();

  factory SearchMediaResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SearchMediaResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SearchMediaResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<MediaItem>(1, _omitFieldNames ? '' : 'items',
        subBuilder: MediaItem.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchMediaResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchMediaResponse copyWith(void Function(SearchMediaResponse) updates) =>
      super.copyWith((message) => updates(message as SearchMediaResponse))
          as SearchMediaResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SearchMediaResponse create() => SearchMediaResponse._();
  @$core.override
  SearchMediaResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SearchMediaResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SearchMediaResponse>(create);
  static SearchMediaResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<MediaItem> get items => $_getList(0);
}

class RescanMediaRequest extends $pb.GeneratedMessage {
  factory RescanMediaRequest() => create();

  RescanMediaRequest._();

  factory RescanMediaRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory RescanMediaRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'RescanMediaRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RescanMediaRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RescanMediaRequest copyWith(void Function(RescanMediaRequest) updates) =>
      super.copyWith((message) => updates(message as RescanMediaRequest))
          as RescanMediaRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static RescanMediaRequest create() => RescanMediaRequest._();
  @$core.override
  RescanMediaRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static RescanMediaRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<RescanMediaRequest>(create);
  static RescanMediaRequest? _defaultInstance;
}

class ImportMusicVolumeRequest extends $pb.GeneratedMessage {
  factory ImportMusicVolumeRequest({
    $core.String? sourcePath,
  }) {
    final result = create();
    if (sourcePath != null) result.sourcePath = sourcePath;
    return result;
  }

  ImportMusicVolumeRequest._();

  factory ImportMusicVolumeRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ImportMusicVolumeRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ImportMusicVolumeRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'sourcePath')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ImportMusicVolumeRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ImportMusicVolumeRequest copyWith(
          void Function(ImportMusicVolumeRequest) updates) =>
      super.copyWith((message) => updates(message as ImportMusicVolumeRequest))
          as ImportMusicVolumeRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ImportMusicVolumeRequest create() => ImportMusicVolumeRequest._();
  @$core.override
  ImportMusicVolumeRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ImportMusicVolumeRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ImportMusicVolumeRequest>(create);
  static ImportMusicVolumeRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get sourcePath => $_getSZ(0);
  @$pb.TagNumber(1)
  set sourcePath($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSourcePath() => $_has(0);
  @$pb.TagNumber(1)
  void clearSourcePath() => $_clearField(1);
}

class LibraryEvent extends $pb.GeneratedMessage {
  factory LibraryEvent({
    LibraryEventType? event,
    $fixnum.Int64? scanId,
    $fixnum.Int64? processed,
    $fixnum.Int64? imported,
    $core.String? path,
    $core.String? message,
    $core.String? sourceLabel,
    $core.String? sourcePath,
    $fixnum.Int64? matchingFiles,
    $fixnum.Int64? playlistId,
    $core.String? playlistName,
  }) {
    final result = create();
    if (event != null) result.event = event;
    if (scanId != null) result.scanId = scanId;
    if (processed != null) result.processed = processed;
    if (imported != null) result.imported = imported;
    if (path != null) result.path = path;
    if (message != null) result.message = message;
    if (sourceLabel != null) result.sourceLabel = sourceLabel;
    if (sourcePath != null) result.sourcePath = sourcePath;
    if (matchingFiles != null) result.matchingFiles = matchingFiles;
    if (playlistId != null) result.playlistId = playlistId;
    if (playlistName != null) result.playlistName = playlistName;
    return result;
  }

  LibraryEvent._();

  factory LibraryEvent.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory LibraryEvent.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'LibraryEvent',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<LibraryEventType>(1, _omitFieldNames ? '' : 'event',
        enumValues: LibraryEventType.values)
    ..a<$fixnum.Int64>(2, _omitFieldNames ? '' : 'scanId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        3, _omitFieldNames ? '' : 'processed', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        4, _omitFieldNames ? '' : 'imported', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aOS(5, _omitFieldNames ? '' : 'path')
    ..aOS(6, _omitFieldNames ? '' : 'message')
    ..aOS(7, _omitFieldNames ? '' : 'sourceLabel')
    ..aOS(8, _omitFieldNames ? '' : 'sourcePath')
    ..a<$fixnum.Int64>(
        9, _omitFieldNames ? '' : 'matchingFiles', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        10, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aOS(11, _omitFieldNames ? '' : 'playlistName')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LibraryEvent clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LibraryEvent copyWith(void Function(LibraryEvent) updates) =>
      super.copyWith((message) => updates(message as LibraryEvent))
          as LibraryEvent;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static LibraryEvent create() => LibraryEvent._();
  @$core.override
  LibraryEvent createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static LibraryEvent getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<LibraryEvent>(create);
  static LibraryEvent? _defaultInstance;

  @$pb.TagNumber(1)
  LibraryEventType get event => $_getN(0);
  @$pb.TagNumber(1)
  set event(LibraryEventType value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasEvent() => $_has(0);
  @$pb.TagNumber(1)
  void clearEvent() => $_clearField(1);

  @$pb.TagNumber(2)
  $fixnum.Int64 get scanId => $_getI64(1);
  @$pb.TagNumber(2)
  set scanId($fixnum.Int64 value) => $_setInt64(1, value);
  @$pb.TagNumber(2)
  $core.bool hasScanId() => $_has(1);
  @$pb.TagNumber(2)
  void clearScanId() => $_clearField(2);

  @$pb.TagNumber(3)
  $fixnum.Int64 get processed => $_getI64(2);
  @$pb.TagNumber(3)
  set processed($fixnum.Int64 value) => $_setInt64(2, value);
  @$pb.TagNumber(3)
  $core.bool hasProcessed() => $_has(2);
  @$pb.TagNumber(3)
  void clearProcessed() => $_clearField(3);

  @$pb.TagNumber(4)
  $fixnum.Int64 get imported => $_getI64(3);
  @$pb.TagNumber(4)
  set imported($fixnum.Int64 value) => $_setInt64(3, value);
  @$pb.TagNumber(4)
  $core.bool hasImported() => $_has(3);
  @$pb.TagNumber(4)
  void clearImported() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.String get path => $_getSZ(4);
  @$pb.TagNumber(5)
  set path($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasPath() => $_has(4);
  @$pb.TagNumber(5)
  void clearPath() => $_clearField(5);

  @$pb.TagNumber(6)
  $core.String get message => $_getSZ(5);
  @$pb.TagNumber(6)
  set message($core.String value) => $_setString(5, value);
  @$pb.TagNumber(6)
  $core.bool hasMessage() => $_has(5);
  @$pb.TagNumber(6)
  void clearMessage() => $_clearField(6);

  @$pb.TagNumber(7)
  $core.String get sourceLabel => $_getSZ(6);
  @$pb.TagNumber(7)
  set sourceLabel($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasSourceLabel() => $_has(6);
  @$pb.TagNumber(7)
  void clearSourceLabel() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.String get sourcePath => $_getSZ(7);
  @$pb.TagNumber(8)
  set sourcePath($core.String value) => $_setString(7, value);
  @$pb.TagNumber(8)
  $core.bool hasSourcePath() => $_has(7);
  @$pb.TagNumber(8)
  void clearSourcePath() => $_clearField(8);

  @$pb.TagNumber(9)
  $fixnum.Int64 get matchingFiles => $_getI64(8);
  @$pb.TagNumber(9)
  set matchingFiles($fixnum.Int64 value) => $_setInt64(8, value);
  @$pb.TagNumber(9)
  $core.bool hasMatchingFiles() => $_has(8);
  @$pb.TagNumber(9)
  void clearMatchingFiles() => $_clearField(9);

  @$pb.TagNumber(10)
  $fixnum.Int64 get playlistId => $_getI64(9);
  @$pb.TagNumber(10)
  set playlistId($fixnum.Int64 value) => $_setInt64(9, value);
  @$pb.TagNumber(10)
  $core.bool hasPlaylistId() => $_has(9);
  @$pb.TagNumber(10)
  void clearPlaylistId() => $_clearField(10);

  @$pb.TagNumber(11)
  $core.String get playlistName => $_getSZ(10);
  @$pb.TagNumber(11)
  set playlistName($core.String value) => $_setString(10, value);
  @$pb.TagNumber(11)
  $core.bool hasPlaylistName() => $_has(10);
  @$pb.TagNumber(11)
  void clearPlaylistName() => $_clearField(11);
}

class MediaItem extends $pb.GeneratedMessage {
  factory MediaItem({
    $fixnum.Int64? id,
    $fixnum.Int64? sourceId,
    $core.String? path,
    $core.String? title,
    $core.String? artist,
    $fixnum.Int64? durationMs,
    $core.String? status,
    $core.bool? hasCoverArt,
  }) {
    final result = create();
    if (id != null) result.id = id;
    if (sourceId != null) result.sourceId = sourceId;
    if (path != null) result.path = path;
    if (title != null) result.title = title;
    if (artist != null) result.artist = artist;
    if (durationMs != null) result.durationMs = durationMs;
    if (status != null) result.status = status;
    if (hasCoverArt != null) result.hasCoverArt = hasCoverArt;
    return result;
  }

  MediaItem._();

  factory MediaItem.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory MediaItem.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'MediaItem',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'id', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        2, _omitFieldNames ? '' : 'sourceId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aOS(3, _omitFieldNames ? '' : 'path')
    ..aOS(4, _omitFieldNames ? '' : 'title')
    ..aOS(5, _omitFieldNames ? '' : 'artist')
    ..aInt64(6, _omitFieldNames ? '' : 'durationMs')
    ..aOS(7, _omitFieldNames ? '' : 'status')
    ..aOB(8, _omitFieldNames ? '' : 'hasCoverArt')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  MediaItem clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  MediaItem copyWith(void Function(MediaItem) updates) =>
      super.copyWith((message) => updates(message as MediaItem)) as MediaItem;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static MediaItem create() => MediaItem._();
  @$core.override
  MediaItem createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static MediaItem getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<MediaItem>(create);
  static MediaItem? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get id => $_getI64(0);
  @$pb.TagNumber(1)
  set id($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasId() => $_has(0);
  @$pb.TagNumber(1)
  void clearId() => $_clearField(1);

  @$pb.TagNumber(2)
  $fixnum.Int64 get sourceId => $_getI64(1);
  @$pb.TagNumber(2)
  set sourceId($fixnum.Int64 value) => $_setInt64(1, value);
  @$pb.TagNumber(2)
  $core.bool hasSourceId() => $_has(1);
  @$pb.TagNumber(2)
  void clearSourceId() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get path => $_getSZ(2);
  @$pb.TagNumber(3)
  set path($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPath() => $_has(2);
  @$pb.TagNumber(3)
  void clearPath() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get title => $_getSZ(3);
  @$pb.TagNumber(4)
  set title($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasTitle() => $_has(3);
  @$pb.TagNumber(4)
  void clearTitle() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.String get artist => $_getSZ(4);
  @$pb.TagNumber(5)
  set artist($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasArtist() => $_has(4);
  @$pb.TagNumber(5)
  void clearArtist() => $_clearField(5);

  @$pb.TagNumber(6)
  $fixnum.Int64 get durationMs => $_getI64(5);
  @$pb.TagNumber(6)
  set durationMs($fixnum.Int64 value) => $_setInt64(5, value);
  @$pb.TagNumber(6)
  $core.bool hasDurationMs() => $_has(5);
  @$pb.TagNumber(6)
  void clearDurationMs() => $_clearField(6);

  @$pb.TagNumber(7)
  $core.String get status => $_getSZ(6);
  @$pb.TagNumber(7)
  set status($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasStatus() => $_has(6);
  @$pb.TagNumber(7)
  void clearStatus() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.bool get hasCoverArt => $_getBF(7);
  @$pb.TagNumber(8)
  set hasCoverArt($core.bool value) => $_setBool(7, value);
  @$pb.TagNumber(8)
  $core.bool hasHasCoverArt() => $_has(7);
  @$pb.TagNumber(8)
  void clearHasCoverArt() => $_clearField(8);
}

class Playlist extends $pb.GeneratedMessage {
  factory Playlist({
    $fixnum.Int64? id,
    $core.String? name,
    $core.Iterable<PlaylistEntry>? entries,
    $core.bool? hasCoverArt,
  }) {
    final result = create();
    if (id != null) result.id = id;
    if (name != null) result.name = name;
    if (entries != null) result.entries.addAll(entries);
    if (hasCoverArt != null) result.hasCoverArt = hasCoverArt;
    return result;
  }

  Playlist._();

  factory Playlist.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Playlist.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Playlist',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'id', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aOS(2, _omitFieldNames ? '' : 'name')
    ..pPM<PlaylistEntry>(3, _omitFieldNames ? '' : 'entries',
        subBuilder: PlaylistEntry.create)
    ..aOB(4, _omitFieldNames ? '' : 'hasCoverArt')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Playlist clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Playlist copyWith(void Function(Playlist) updates) =>
      super.copyWith((message) => updates(message as Playlist)) as Playlist;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Playlist create() => Playlist._();
  @$core.override
  Playlist createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Playlist getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Playlist>(create);
  static Playlist? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get id => $_getI64(0);
  @$pb.TagNumber(1)
  set id($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasId() => $_has(0);
  @$pb.TagNumber(1)
  void clearId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get name => $_getSZ(1);
  @$pb.TagNumber(2)
  set name($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasName() => $_has(1);
  @$pb.TagNumber(2)
  void clearName() => $_clearField(2);

  @$pb.TagNumber(3)
  $pb.PbList<PlaylistEntry> get entries => $_getList(2);

  @$pb.TagNumber(4)
  $core.bool get hasCoverArt => $_getBF(3);
  @$pb.TagNumber(4)
  set hasCoverArt($core.bool value) => $_setBool(3, value);
  @$pb.TagNumber(4)
  $core.bool hasHasCoverArt() => $_has(3);
  @$pb.TagNumber(4)
  void clearHasCoverArt() => $_clearField(4);
}

enum GetCoverArtRequest_Target { mediaId, playlistId, notSet }

class GetCoverArtRequest extends $pb.GeneratedMessage {
  factory GetCoverArtRequest({
    $fixnum.Int64? mediaId,
    $fixnum.Int64? playlistId,
  }) {
    final result = create();
    if (mediaId != null) result.mediaId = mediaId;
    if (playlistId != null) result.playlistId = playlistId;
    return result;
  }

  GetCoverArtRequest._();

  factory GetCoverArtRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory GetCoverArtRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static const $core.Map<$core.int, GetCoverArtRequest_Target>
      _GetCoverArtRequest_TargetByTag = {
    1: GetCoverArtRequest_Target.mediaId,
    2: GetCoverArtRequest_Target.playlistId,
    0: GetCoverArtRequest_Target.notSet
  };
  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'GetCoverArtRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..oo(0, [1, 2])
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'mediaId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        2, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetCoverArtRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetCoverArtRequest copyWith(void Function(GetCoverArtRequest) updates) =>
      super.copyWith((message) => updates(message as GetCoverArtRequest))
          as GetCoverArtRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static GetCoverArtRequest create() => GetCoverArtRequest._();
  @$core.override
  GetCoverArtRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static GetCoverArtRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<GetCoverArtRequest>(create);
  static GetCoverArtRequest? _defaultInstance;

  @$pb.TagNumber(1)
  @$pb.TagNumber(2)
  GetCoverArtRequest_Target whichTarget() =>
      _GetCoverArtRequest_TargetByTag[$_whichOneof(0)]!;
  @$pb.TagNumber(1)
  @$pb.TagNumber(2)
  void clearTarget() => $_clearField($_whichOneof(0));

  @$pb.TagNumber(1)
  $fixnum.Int64 get mediaId => $_getI64(0);
  @$pb.TagNumber(1)
  set mediaId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasMediaId() => $_has(0);
  @$pb.TagNumber(1)
  void clearMediaId() => $_clearField(1);

  @$pb.TagNumber(2)
  $fixnum.Int64 get playlistId => $_getI64(1);
  @$pb.TagNumber(2)
  set playlistId($fixnum.Int64 value) => $_setInt64(1, value);
  @$pb.TagNumber(2)
  $core.bool hasPlaylistId() => $_has(1);
  @$pb.TagNumber(2)
  void clearPlaylistId() => $_clearField(2);
}

class GetCoverArtResponse extends $pb.GeneratedMessage {
  factory GetCoverArtResponse({
    $core.List<$core.int>? data,
    $core.String? mimeType,
  }) {
    final result = create();
    if (data != null) result.data = data;
    if (mimeType != null) result.mimeType = mimeType;
    return result;
  }

  GetCoverArtResponse._();

  factory GetCoverArtResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory GetCoverArtResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'GetCoverArtResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$core.List<$core.int>>(
        1, _omitFieldNames ? '' : 'data', $pb.PbFieldType.OY)
    ..aOS(2, _omitFieldNames ? '' : 'mimeType')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetCoverArtResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetCoverArtResponse copyWith(void Function(GetCoverArtResponse) updates) =>
      super.copyWith((message) => updates(message as GetCoverArtResponse))
          as GetCoverArtResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static GetCoverArtResponse create() => GetCoverArtResponse._();
  @$core.override
  GetCoverArtResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static GetCoverArtResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<GetCoverArtResponse>(create);
  static GetCoverArtResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $core.List<$core.int> get data => $_getN(0);
  @$pb.TagNumber(1)
  set data($core.List<$core.int> value) => $_setBytes(0, value);
  @$pb.TagNumber(1)
  $core.bool hasData() => $_has(0);
  @$pb.TagNumber(1)
  void clearData() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get mimeType => $_getSZ(1);
  @$pb.TagNumber(2)
  set mimeType($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMimeType() => $_has(1);
  @$pb.TagNumber(2)
  void clearMimeType() => $_clearField(2);
}

class PlaylistEntry extends $pb.GeneratedMessage {
  factory PlaylistEntry({
    $fixnum.Int64? id,
    $fixnum.Int64? playlistId,
    $fixnum.Int64? mediaId,
    $fixnum.Int64? position,
  }) {
    final result = create();
    if (id != null) result.id = id;
    if (playlistId != null) result.playlistId = playlistId;
    if (mediaId != null) result.mediaId = mediaId;
    if (position != null) result.position = position;
    return result;
  }

  PlaylistEntry._();

  factory PlaylistEntry.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlaylistEntry.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlaylistEntry',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'id', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        2, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(3, _omitFieldNames ? '' : 'mediaId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        4, _omitFieldNames ? '' : 'position', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlaylistEntry clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlaylistEntry copyWith(void Function(PlaylistEntry) updates) =>
      super.copyWith((message) => updates(message as PlaylistEntry))
          as PlaylistEntry;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlaylistEntry create() => PlaylistEntry._();
  @$core.override
  PlaylistEntry createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlaylistEntry getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlaylistEntry>(create);
  static PlaylistEntry? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get id => $_getI64(0);
  @$pb.TagNumber(1)
  set id($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasId() => $_has(0);
  @$pb.TagNumber(1)
  void clearId() => $_clearField(1);

  @$pb.TagNumber(2)
  $fixnum.Int64 get playlistId => $_getI64(1);
  @$pb.TagNumber(2)
  set playlistId($fixnum.Int64 value) => $_setInt64(1, value);
  @$pb.TagNumber(2)
  $core.bool hasPlaylistId() => $_has(1);
  @$pb.TagNumber(2)
  void clearPlaylistId() => $_clearField(2);

  @$pb.TagNumber(3)
  $fixnum.Int64 get mediaId => $_getI64(2);
  @$pb.TagNumber(3)
  set mediaId($fixnum.Int64 value) => $_setInt64(2, value);
  @$pb.TagNumber(3)
  $core.bool hasMediaId() => $_has(2);
  @$pb.TagNumber(3)
  void clearMediaId() => $_clearField(3);

  @$pb.TagNumber(4)
  $fixnum.Int64 get position => $_getI64(3);
  @$pb.TagNumber(4)
  set position($fixnum.Int64 value) => $_setInt64(3, value);
  @$pb.TagNumber(4)
  $core.bool hasPosition() => $_has(3);
  @$pb.TagNumber(4)
  void clearPosition() => $_clearField(4);
}

class PlayPlaylistRequest extends $pb.GeneratedMessage {
  factory PlayPlaylistRequest({
    $fixnum.Int64? playlistId,
  }) {
    final result = create();
    if (playlistId != null) result.playlistId = playlistId;
    return result;
  }

  PlayPlaylistRequest._();

  factory PlayPlaylistRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlayPlaylistRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlayPlaylistRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(
        1, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayPlaylistRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayPlaylistRequest copyWith(void Function(PlayPlaylistRequest) updates) =>
      super.copyWith((message) => updates(message as PlayPlaylistRequest))
          as PlayPlaylistRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlayPlaylistRequest create() => PlayPlaylistRequest._();
  @$core.override
  PlayPlaylistRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlayPlaylistRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlayPlaylistRequest>(create);
  static PlayPlaylistRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get playlistId => $_getI64(0);
  @$pb.TagNumber(1)
  set playlistId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPlaylistId() => $_has(0);
  @$pb.TagNumber(1)
  void clearPlaylistId() => $_clearField(1);
}

class SeekRequest extends $pb.GeneratedMessage {
  factory SeekRequest({
    $fixnum.Int64? deltaMs,
  }) {
    final result = create();
    if (deltaMs != null) result.deltaMs = deltaMs;
    return result;
  }

  SeekRequest._();

  factory SeekRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SeekRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SeekRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aInt64(1, _omitFieldNames ? '' : 'deltaMs')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SeekRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SeekRequest copyWith(void Function(SeekRequest) updates) =>
      super.copyWith((message) => updates(message as SeekRequest))
          as SeekRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SeekRequest create() => SeekRequest._();
  @$core.override
  SeekRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SeekRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SeekRequest>(create);
  static SeekRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get deltaMs => $_getI64(0);
  @$pb.TagNumber(1)
  set deltaMs($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasDeltaMs() => $_has(0);
  @$pb.TagNumber(1)
  void clearDeltaMs() => $_clearField(1);
}

class PlayQueueEntryRequest extends $pb.GeneratedMessage {
  factory PlayQueueEntryRequest({
    $core.int? index,
    $fixnum.Int64? playlistId,
  }) {
    final result = create();
    if (index != null) result.index = index;
    if (playlistId != null) result.playlistId = playlistId;
    return result;
  }

  PlayQueueEntryRequest._();

  factory PlayQueueEntryRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlayQueueEntryRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlayQueueEntryRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'index', fieldType: $pb.PbFieldType.OU3)
    ..a<$fixnum.Int64>(
        2, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayQueueEntryRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayQueueEntryRequest copyWith(
          void Function(PlayQueueEntryRequest) updates) =>
      super.copyWith((message) => updates(message as PlayQueueEntryRequest))
          as PlayQueueEntryRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlayQueueEntryRequest create() => PlayQueueEntryRequest._();
  @$core.override
  PlayQueueEntryRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlayQueueEntryRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlayQueueEntryRequest>(create);
  static PlayQueueEntryRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get index => $_getIZ(0);
  @$pb.TagNumber(1)
  set index($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasIndex() => $_has(0);
  @$pb.TagNumber(1)
  void clearIndex() => $_clearField(1);

  /// The playlist the caller's list shows (#251). When it is set (not 0) and
  /// the backend's queue is another one - a loose track or another playlist
  /// started in between - the call fails with FAILED_PRECONDITION instead of
  /// playing whatever sits at that index now. 0 skips the check.
  @$pb.TagNumber(2)
  $fixnum.Int64 get playlistId => $_getI64(1);
  @$pb.TagNumber(2)
  set playlistId($fixnum.Int64 value) => $_setInt64(1, value);
  @$pb.TagNumber(2)
  $core.bool hasPlaylistId() => $_has(1);
  @$pb.TagNumber(2)
  void clearPlaylistId() => $_clearField(2);
}

class CreatePlaylistRequest extends $pb.GeneratedMessage {
  factory CreatePlaylistRequest({
    $core.String? name,
  }) {
    final result = create();
    if (name != null) result.name = name;
    return result;
  }

  CreatePlaylistRequest._();

  factory CreatePlaylistRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CreatePlaylistRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CreatePlaylistRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'name')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CreatePlaylistRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CreatePlaylistRequest copyWith(
          void Function(CreatePlaylistRequest) updates) =>
      super.copyWith((message) => updates(message as CreatePlaylistRequest))
          as CreatePlaylistRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CreatePlaylistRequest create() => CreatePlaylistRequest._();
  @$core.override
  CreatePlaylistRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CreatePlaylistRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<CreatePlaylistRequest>(create);
  static CreatePlaylistRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get name => $_getSZ(0);
  @$pb.TagNumber(1)
  set name($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasName() => $_has(0);
  @$pb.TagNumber(1)
  void clearName() => $_clearField(1);
}

class ListPlaylistsResponse extends $pb.GeneratedMessage {
  factory ListPlaylistsResponse({
    $core.Iterable<Playlist>? playlists,
  }) {
    final result = create();
    if (playlists != null) result.playlists.addAll(playlists);
    return result;
  }

  ListPlaylistsResponse._();

  factory ListPlaylistsResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ListPlaylistsResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ListPlaylistsResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<Playlist>(1, _omitFieldNames ? '' : 'playlists',
        subBuilder: Playlist.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ListPlaylistsResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ListPlaylistsResponse copyWith(
          void Function(ListPlaylistsResponse) updates) =>
      super.copyWith((message) => updates(message as ListPlaylistsResponse))
          as ListPlaylistsResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ListPlaylistsResponse create() => ListPlaylistsResponse._();
  @$core.override
  ListPlaylistsResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ListPlaylistsResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ListPlaylistsResponse>(create);
  static ListPlaylistsResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<Playlist> get playlists => $_getList(0);
}

class AddPlaylistEntryRequest extends $pb.GeneratedMessage {
  factory AddPlaylistEntryRequest({
    $fixnum.Int64? playlistId,
    $fixnum.Int64? mediaId,
  }) {
    final result = create();
    if (playlistId != null) result.playlistId = playlistId;
    if (mediaId != null) result.mediaId = mediaId;
    return result;
  }

  AddPlaylistEntryRequest._();

  factory AddPlaylistEntryRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory AddPlaylistEntryRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'AddPlaylistEntryRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(
        1, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(2, _omitFieldNames ? '' : 'mediaId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AddPlaylistEntryRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AddPlaylistEntryRequest copyWith(
          void Function(AddPlaylistEntryRequest) updates) =>
      super.copyWith((message) => updates(message as AddPlaylistEntryRequest))
          as AddPlaylistEntryRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static AddPlaylistEntryRequest create() => AddPlaylistEntryRequest._();
  @$core.override
  AddPlaylistEntryRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static AddPlaylistEntryRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<AddPlaylistEntryRequest>(create);
  static AddPlaylistEntryRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get playlistId => $_getI64(0);
  @$pb.TagNumber(1)
  set playlistId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPlaylistId() => $_has(0);
  @$pb.TagNumber(1)
  void clearPlaylistId() => $_clearField(1);

  @$pb.TagNumber(2)
  $fixnum.Int64 get mediaId => $_getI64(1);
  @$pb.TagNumber(2)
  set mediaId($fixnum.Int64 value) => $_setInt64(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMediaId() => $_has(1);
  @$pb.TagNumber(2)
  void clearMediaId() => $_clearField(2);
}

class GetPlaylistRequest extends $pb.GeneratedMessage {
  factory GetPlaylistRequest({
    $fixnum.Int64? playlistId,
  }) {
    final result = create();
    if (playlistId != null) result.playlistId = playlistId;
    return result;
  }

  GetPlaylistRequest._();

  factory GetPlaylistRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory GetPlaylistRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'GetPlaylistRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(
        1, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetPlaylistRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetPlaylistRequest copyWith(void Function(GetPlaylistRequest) updates) =>
      super.copyWith((message) => updates(message as GetPlaylistRequest))
          as GetPlaylistRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static GetPlaylistRequest create() => GetPlaylistRequest._();
  @$core.override
  GetPlaylistRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static GetPlaylistRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<GetPlaylistRequest>(create);
  static GetPlaylistRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get playlistId => $_getI64(0);
  @$pb.TagNumber(1)
  set playlistId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPlaylistId() => $_has(0);
  @$pb.TagNumber(1)
  void clearPlaylistId() => $_clearField(1);
}

class RenamePlaylistRequest extends $pb.GeneratedMessage {
  factory RenamePlaylistRequest({
    $fixnum.Int64? playlistId,
    $core.String? name,
  }) {
    final result = create();
    if (playlistId != null) result.playlistId = playlistId;
    if (name != null) result.name = name;
    return result;
  }

  RenamePlaylistRequest._();

  factory RenamePlaylistRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory RenamePlaylistRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'RenamePlaylistRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(
        1, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aOS(2, _omitFieldNames ? '' : 'name')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RenamePlaylistRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RenamePlaylistRequest copyWith(
          void Function(RenamePlaylistRequest) updates) =>
      super.copyWith((message) => updates(message as RenamePlaylistRequest))
          as RenamePlaylistRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static RenamePlaylistRequest create() => RenamePlaylistRequest._();
  @$core.override
  RenamePlaylistRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static RenamePlaylistRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<RenamePlaylistRequest>(create);
  static RenamePlaylistRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get playlistId => $_getI64(0);
  @$pb.TagNumber(1)
  set playlistId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPlaylistId() => $_has(0);
  @$pb.TagNumber(1)
  void clearPlaylistId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get name => $_getSZ(1);
  @$pb.TagNumber(2)
  set name($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasName() => $_has(1);
  @$pb.TagNumber(2)
  void clearName() => $_clearField(2);
}

class DeletePlaylistRequest extends $pb.GeneratedMessage {
  factory DeletePlaylistRequest({
    $fixnum.Int64? playlistId,
  }) {
    final result = create();
    if (playlistId != null) result.playlistId = playlistId;
    return result;
  }

  DeletePlaylistRequest._();

  factory DeletePlaylistRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory DeletePlaylistRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'DeletePlaylistRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(
        1, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  DeletePlaylistRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  DeletePlaylistRequest copyWith(
          void Function(DeletePlaylistRequest) updates) =>
      super.copyWith((message) => updates(message as DeletePlaylistRequest))
          as DeletePlaylistRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static DeletePlaylistRequest create() => DeletePlaylistRequest._();
  @$core.override
  DeletePlaylistRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static DeletePlaylistRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<DeletePlaylistRequest>(create);
  static DeletePlaylistRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get playlistId => $_getI64(0);
  @$pb.TagNumber(1)
  set playlistId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPlaylistId() => $_has(0);
  @$pb.TagNumber(1)
  void clearPlaylistId() => $_clearField(1);
}

class RemovePlaylistEntryRequest extends $pb.GeneratedMessage {
  factory RemovePlaylistEntryRequest({
    $fixnum.Int64? entryId,
  }) {
    final result = create();
    if (entryId != null) result.entryId = entryId;
    return result;
  }

  RemovePlaylistEntryRequest._();

  factory RemovePlaylistEntryRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory RemovePlaylistEntryRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'RemovePlaylistEntryRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..a<$fixnum.Int64>(1, _omitFieldNames ? '' : 'entryId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RemovePlaylistEntryRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RemovePlaylistEntryRequest copyWith(
          void Function(RemovePlaylistEntryRequest) updates) =>
      super.copyWith(
              (message) => updates(message as RemovePlaylistEntryRequest))
          as RemovePlaylistEntryRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static RemovePlaylistEntryRequest create() => RemovePlaylistEntryRequest._();
  @$core.override
  RemovePlaylistEntryRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static RemovePlaylistEntryRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<RemovePlaylistEntryRequest>(create);
  static RemovePlaylistEntryRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $fixnum.Int64 get entryId => $_getI64(0);
  @$pb.TagNumber(1)
  set entryId($fixnum.Int64 value) => $_setInt64(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEntryId() => $_has(0);
  @$pb.TagNumber(1)
  void clearEntryId() => $_clearField(1);
}

class PlayerState extends $pb.GeneratedMessage {
  factory PlayerState({
    $core.String? status,
    $core.String? mediaPath,
    $fixnum.Int64? positionMs,
    $fixnum.Int64? durationMs,
    $fixnum.Int64? playlistId,
    RepeatMode? repeatMode,
    $core.bool? shuffleEnabled,
    PlaybackSource? source,
    $core.String? phoneName,
  }) {
    final result = create();
    if (status != null) result.status = status;
    if (mediaPath != null) result.mediaPath = mediaPath;
    if (positionMs != null) result.positionMs = positionMs;
    if (durationMs != null) result.durationMs = durationMs;
    if (playlistId != null) result.playlistId = playlistId;
    if (repeatMode != null) result.repeatMode = repeatMode;
    if (shuffleEnabled != null) result.shuffleEnabled = shuffleEnabled;
    if (source != null) result.source = source;
    if (phoneName != null) result.phoneName = phoneName;
    return result;
  }

  PlayerState._();

  factory PlayerState.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlayerState.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlayerState',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'status')
    ..aOS(2, _omitFieldNames ? '' : 'mediaPath')
    ..aInt64(3, _omitFieldNames ? '' : 'positionMs')
    ..aInt64(4, _omitFieldNames ? '' : 'durationMs')
    ..a<$fixnum.Int64>(
        5, _omitFieldNames ? '' : 'playlistId', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aE<RepeatMode>(6, _omitFieldNames ? '' : 'repeatMode',
        enumValues: RepeatMode.values)
    ..aOB(7, _omitFieldNames ? '' : 'shuffleEnabled')
    ..aE<PlaybackSource>(8, _omitFieldNames ? '' : 'source',
        enumValues: PlaybackSource.values)
    ..aOS(9, _omitFieldNames ? '' : 'phoneName')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayerState clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayerState copyWith(void Function(PlayerState) updates) =>
      super.copyWith((message) => updates(message as PlayerState))
          as PlayerState;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlayerState create() => PlayerState._();
  @$core.override
  PlayerState createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlayerState getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlayerState>(create);
  static PlayerState? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get status => $_getSZ(0);
  @$pb.TagNumber(1)
  set status($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasStatus() => $_has(0);
  @$pb.TagNumber(1)
  void clearStatus() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get mediaPath => $_getSZ(1);
  @$pb.TagNumber(2)
  set mediaPath($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMediaPath() => $_has(1);
  @$pb.TagNumber(2)
  void clearMediaPath() => $_clearField(2);

  @$pb.TagNumber(3)
  $fixnum.Int64 get positionMs => $_getI64(2);
  @$pb.TagNumber(3)
  set positionMs($fixnum.Int64 value) => $_setInt64(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPositionMs() => $_has(2);
  @$pb.TagNumber(3)
  void clearPositionMs() => $_clearField(3);

  @$pb.TagNumber(4)
  $fixnum.Int64 get durationMs => $_getI64(3);
  @$pb.TagNumber(4)
  set durationMs($fixnum.Int64 value) => $_setInt64(3, value);
  @$pb.TagNumber(4)
  $core.bool hasDurationMs() => $_has(3);
  @$pb.TagNumber(4)
  void clearDurationMs() => $_clearField(4);

  @$pb.TagNumber(5)
  $fixnum.Int64 get playlistId => $_getI64(4);
  @$pb.TagNumber(5)
  set playlistId($fixnum.Int64 value) => $_setInt64(4, value);
  @$pb.TagNumber(5)
  $core.bool hasPlaylistId() => $_has(4);
  @$pb.TagNumber(5)
  void clearPlaylistId() => $_clearField(5);

  @$pb.TagNumber(6)
  RepeatMode get repeatMode => $_getN(5);
  @$pb.TagNumber(6)
  set repeatMode(RepeatMode value) => $_setField(6, value);
  @$pb.TagNumber(6)
  $core.bool hasRepeatMode() => $_has(5);
  @$pb.TagNumber(6)
  void clearRepeatMode() => $_clearField(6);

  @$pb.TagNumber(7)
  $core.bool get shuffleEnabled => $_getBF(6);
  @$pb.TagNumber(7)
  set shuffleEnabled($core.bool value) => $_setBool(6, value);
  @$pb.TagNumber(7)
  $core.bool hasShuffleEnabled() => $_has(6);
  @$pb.TagNumber(7)
  void clearShuffleEnabled() => $_clearField(7);

  /// What plays: the own music or the phone (#225). While the phone plays,
  /// status and position above are the own music's, paused. A change of the
  /// source comes as PLAYER_SNAPSHOT with the new state.
  @$pb.TagNumber(8)
  PlaybackSource get source => $_getN(7);
  @$pb.TagNumber(8)
  set source(PlaybackSource value) => $_setField(8, value);
  @$pb.TagNumber(8)
  $core.bool hasSource() => $_has(7);
  @$pb.TagNumber(8)
  void clearSource() => $_clearField(8);

  /// The phone's name while source is PLAYBACK_SOURCE_PHONE.
  @$pb.TagNumber(9)
  $core.String get phoneName => $_getSZ(8);
  @$pb.TagNumber(9)
  set phoneName($core.String value) => $_setString(8, value);
  @$pb.TagNumber(9)
  $core.bool hasPhoneName() => $_has(8);
  @$pb.TagNumber(9)
  void clearPhoneName() => $_clearField(9);
}

class PlayerEvent extends $pb.GeneratedMessage {
  factory PlayerEvent({
    PlayerEventType? event,
    PlayerState? state,
    $core.String? message,
  }) {
    final result = create();
    if (event != null) result.event = event;
    if (state != null) result.state = state;
    if (message != null) result.message = message;
    return result;
  }

  PlayerEvent._();

  factory PlayerEvent.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PlayerEvent.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PlayerEvent',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<PlayerEventType>(1, _omitFieldNames ? '' : 'event',
        enumValues: PlayerEventType.values)
    ..aOM<PlayerState>(2, _omitFieldNames ? '' : 'state',
        subBuilder: PlayerState.create)
    ..aOS(3, _omitFieldNames ? '' : 'message')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayerEvent clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PlayerEvent copyWith(void Function(PlayerEvent) updates) =>
      super.copyWith((message) => updates(message as PlayerEvent))
          as PlayerEvent;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PlayerEvent create() => PlayerEvent._();
  @$core.override
  PlayerEvent createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PlayerEvent getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PlayerEvent>(create);
  static PlayerEvent? _defaultInstance;

  @$pb.TagNumber(1)
  PlayerEventType get event => $_getN(0);
  @$pb.TagNumber(1)
  set event(PlayerEventType value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasEvent() => $_has(0);
  @$pb.TagNumber(1)
  void clearEvent() => $_clearField(1);

  @$pb.TagNumber(2)
  PlayerState get state => $_getN(1);
  @$pb.TagNumber(2)
  set state(PlayerState value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasState() => $_has(1);
  @$pb.TagNumber(2)
  void clearState() => $_clearField(2);
  @$pb.TagNumber(2)
  PlayerState ensureState() => $_ensure(1);

  @$pb.TagNumber(3)
  $core.String get message => $_getSZ(2);
  @$pb.TagNumber(3)
  set message($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasMessage() => $_has(2);
  @$pb.TagNumber(3)
  void clearMessage() => $_clearField(3);
}

class SetRepeatModeRequest extends $pb.GeneratedMessage {
  factory SetRepeatModeRequest({
    RepeatMode? mode,
  }) {
    final result = create();
    if (mode != null) result.mode = mode;
    return result;
  }

  SetRepeatModeRequest._();

  factory SetRepeatModeRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetRepeatModeRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetRepeatModeRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<RepeatMode>(1, _omitFieldNames ? '' : 'mode',
        enumValues: RepeatMode.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetRepeatModeRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetRepeatModeRequest copyWith(void Function(SetRepeatModeRequest) updates) =>
      super.copyWith((message) => updates(message as SetRepeatModeRequest))
          as SetRepeatModeRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetRepeatModeRequest create() => SetRepeatModeRequest._();
  @$core.override
  SetRepeatModeRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetRepeatModeRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetRepeatModeRequest>(create);
  static SetRepeatModeRequest? _defaultInstance;

  @$pb.TagNumber(1)
  RepeatMode get mode => $_getN(0);
  @$pb.TagNumber(1)
  set mode(RepeatMode value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasMode() => $_has(0);
  @$pb.TagNumber(1)
  void clearMode() => $_clearField(1);
}

class SetShuffleModeRequest extends $pb.GeneratedMessage {
  factory SetShuffleModeRequest({
    $core.bool? enabled,
  }) {
    final result = create();
    if (enabled != null) result.enabled = enabled;
    return result;
  }

  SetShuffleModeRequest._();

  factory SetShuffleModeRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetShuffleModeRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetShuffleModeRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'enabled')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetShuffleModeRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetShuffleModeRequest copyWith(
          void Function(SetShuffleModeRequest) updates) =>
      super.copyWith((message) => updates(message as SetShuffleModeRequest))
          as SetShuffleModeRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetShuffleModeRequest create() => SetShuffleModeRequest._();
  @$core.override
  SetShuffleModeRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetShuffleModeRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetShuffleModeRequest>(create);
  static SetShuffleModeRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get enabled => $_getBF(0);
  @$pb.TagNumber(1)
  set enabled($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEnabled() => $_has(0);
  @$pb.TagNumber(1)
  void clearEnabled() => $_clearField(1);
}

class AudioEvent extends $pb.GeneratedMessage {
  factory AudioEvent({
    AudioEventType? event,
    $core.String? message,
  }) {
    final result = create();
    if (event != null) result.event = event;
    if (message != null) result.message = message;
    return result;
  }

  AudioEvent._();

  factory AudioEvent.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory AudioEvent.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'AudioEvent',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<AudioEventType>(1, _omitFieldNames ? '' : 'event',
        enumValues: AudioEventType.values)
    ..aOS(2, _omitFieldNames ? '' : 'message')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AudioEvent clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AudioEvent copyWith(void Function(AudioEvent) updates) =>
      super.copyWith((message) => updates(message as AudioEvent)) as AudioEvent;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static AudioEvent create() => AudioEvent._();
  @$core.override
  AudioEvent createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static AudioEvent getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<AudioEvent>(create);
  static AudioEvent? _defaultInstance;

  @$pb.TagNumber(1)
  AudioEventType get event => $_getN(0);
  @$pb.TagNumber(1)
  set event(AudioEventType value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasEvent() => $_has(0);
  @$pb.TagNumber(1)
  void clearEvent() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get message => $_getSZ(1);
  @$pb.TagNumber(2)
  set message($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMessage() => $_has(1);
  @$pb.TagNumber(2)
  void clearMessage() => $_clearField(2);
}

class SetVolumeRequest extends $pb.GeneratedMessage {
  factory SetVolumeRequest({
    $core.int? percent,
  }) {
    final result = create();
    if (percent != null) result.percent = percent;
    return result;
  }

  SetVolumeRequest._();

  factory SetVolumeRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetVolumeRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetVolumeRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'percent', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetVolumeRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetVolumeRequest copyWith(void Function(SetVolumeRequest) updates) =>
      super.copyWith((message) => updates(message as SetVolumeRequest))
          as SetVolumeRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetVolumeRequest create() => SetVolumeRequest._();
  @$core.override
  SetVolumeRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetVolumeRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetVolumeRequest>(create);
  static SetVolumeRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get percent => $_getIZ(0);
  @$pb.TagNumber(1)
  set percent($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPercent() => $_has(0);
  @$pb.TagNumber(1)
  void clearPercent() => $_clearField(1);
}

class VolumeResponse extends $pb.GeneratedMessage {
  factory VolumeResponse({
    $core.int? percent,
  }) {
    final result = create();
    if (percent != null) result.percent = percent;
    return result;
  }

  VolumeResponse._();

  factory VolumeResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory VolumeResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'VolumeResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'percent', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  VolumeResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  VolumeResponse copyWith(void Function(VolumeResponse) updates) =>
      super.copyWith((message) => updates(message as VolumeResponse))
          as VolumeResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static VolumeResponse create() => VolumeResponse._();
  @$core.override
  VolumeResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static VolumeResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<VolumeResponse>(create);
  static VolumeResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get percent => $_getIZ(0);
  @$pb.TagNumber(1)
  set percent($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPercent() => $_has(0);
  @$pb.TagNumber(1)
  void clearPercent() => $_clearField(1);
}

class Configuration extends $pb.GeneratedMessage {
  factory Configuration({
    $core.String? socketPath,
    $core.String? databasePath,
    $core.Iterable<$core.String>? mediaFolders,
    $core.Iterable<$core.String>? supportedFormats,
    $core.bool? rescanOnStart,
    $core.String? resumeMode,
    $core.String? logDirectory,
    $core.String? logLevel,
    $core.String? coverCacheDir,
    $core.String? tcpAddress,
    $fixnum.Int64? metricsIntervalSeconds,
    $fixnum.Int64? diskMetricsIntervalSeconds,
    $core.Iterable<$core.String>? diskPaths,
    $core.String? socketMode,
  }) {
    final result = create();
    if (socketPath != null) result.socketPath = socketPath;
    if (databasePath != null) result.databasePath = databasePath;
    if (mediaFolders != null) result.mediaFolders.addAll(mediaFolders);
    if (supportedFormats != null)
      result.supportedFormats.addAll(supportedFormats);
    if (rescanOnStart != null) result.rescanOnStart = rescanOnStart;
    if (resumeMode != null) result.resumeMode = resumeMode;
    if (logDirectory != null) result.logDirectory = logDirectory;
    if (logLevel != null) result.logLevel = logLevel;
    if (coverCacheDir != null) result.coverCacheDir = coverCacheDir;
    if (tcpAddress != null) result.tcpAddress = tcpAddress;
    if (metricsIntervalSeconds != null)
      result.metricsIntervalSeconds = metricsIntervalSeconds;
    if (diskMetricsIntervalSeconds != null)
      result.diskMetricsIntervalSeconds = diskMetricsIntervalSeconds;
    if (diskPaths != null) result.diskPaths.addAll(diskPaths);
    if (socketMode != null) result.socketMode = socketMode;
    return result;
  }

  Configuration._();

  factory Configuration.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Configuration.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Configuration',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'socketPath')
    ..aOS(2, _omitFieldNames ? '' : 'databasePath')
    ..pPS(3, _omitFieldNames ? '' : 'mediaFolders')
    ..pPS(4, _omitFieldNames ? '' : 'supportedFormats')
    ..aOB(5, _omitFieldNames ? '' : 'rescanOnStart')
    ..aOS(6, _omitFieldNames ? '' : 'resumeMode')
    ..aOS(12, _omitFieldNames ? '' : 'logDirectory')
    ..aOS(13, _omitFieldNames ? '' : 'logLevel')
    ..aOS(14, _omitFieldNames ? '' : 'coverCacheDir')
    ..aOS(15, _omitFieldNames ? '' : 'tcpAddress')
    ..a<$fixnum.Int64>(16, _omitFieldNames ? '' : 'metricsIntervalSeconds',
        $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(17, _omitFieldNames ? '' : 'diskMetricsIntervalSeconds',
        $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..pPS(18, _omitFieldNames ? '' : 'diskPaths')
    ..aOS(19, _omitFieldNames ? '' : 'socketMode')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Configuration clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Configuration copyWith(void Function(Configuration) updates) =>
      super.copyWith((message) => updates(message as Configuration))
          as Configuration;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Configuration create() => Configuration._();
  @$core.override
  Configuration createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Configuration getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Configuration>(create);
  static Configuration? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get socketPath => $_getSZ(0);
  @$pb.TagNumber(1)
  set socketPath($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSocketPath() => $_has(0);
  @$pb.TagNumber(1)
  void clearSocketPath() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get databasePath => $_getSZ(1);
  @$pb.TagNumber(2)
  set databasePath($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasDatabasePath() => $_has(1);
  @$pb.TagNumber(2)
  void clearDatabasePath() => $_clearField(2);

  @$pb.TagNumber(3)
  $pb.PbList<$core.String> get mediaFolders => $_getList(2);

  @$pb.TagNumber(4)
  $pb.PbList<$core.String> get supportedFormats => $_getList(3);

  @$pb.TagNumber(5)
  $core.bool get rescanOnStart => $_getBF(4);
  @$pb.TagNumber(5)
  set rescanOnStart($core.bool value) => $_setBool(4, value);
  @$pb.TagNumber(5)
  $core.bool hasRescanOnStart() => $_has(4);
  @$pb.TagNumber(5)
  void clearRescanOnStart() => $_clearField(5);

  @$pb.TagNumber(6)
  $core.String get resumeMode => $_getSZ(5);
  @$pb.TagNumber(6)
  set resumeMode($core.String value) => $_setString(5, value);
  @$pb.TagNumber(6)
  $core.bool hasResumeMode() => $_has(5);
  @$pb.TagNumber(6)
  void clearResumeMode() => $_clearField(6);

  @$pb.TagNumber(12)
  $core.String get logDirectory => $_getSZ(6);
  @$pb.TagNumber(12)
  set logDirectory($core.String value) => $_setString(6, value);
  @$pb.TagNumber(12)
  $core.bool hasLogDirectory() => $_has(6);
  @$pb.TagNumber(12)
  void clearLogDirectory() => $_clearField(12);

  @$pb.TagNumber(13)
  $core.String get logLevel => $_getSZ(7);
  @$pb.TagNumber(13)
  set logLevel($core.String value) => $_setString(7, value);
  @$pb.TagNumber(13)
  $core.bool hasLogLevel() => $_has(7);
  @$pb.TagNumber(13)
  void clearLogLevel() => $_clearField(13);

  @$pb.TagNumber(14)
  $core.String get coverCacheDir => $_getSZ(8);
  @$pb.TagNumber(14)
  set coverCacheDir($core.String value) => $_setString(8, value);
  @$pb.TagNumber(14)
  $core.bool hasCoverCacheDir() => $_has(8);
  @$pb.TagNumber(14)
  void clearCoverCacheDir() => $_clearField(14);

  /// Optional TCP loopback fallback (ADR-002); empty means unset. Must stay
  /// unset in production - see docs/07-deployment.md §7.4.
  @$pb.TagNumber(15)
  $core.String get tcpAddress => $_getSZ(9);
  @$pb.TagNumber(15)
  set tcpAddress($core.String value) => $_setString(9, value);
  @$pb.TagNumber(15)
  $core.bool hasTcpAddress() => $_has(9);
  @$pb.TagNumber(15)
  void clearTcpAddress() => $_clearField(15);

  /// Health sampling, see SystemService.GetSystemMetrics.
  @$pb.TagNumber(16)
  $fixnum.Int64 get metricsIntervalSeconds => $_getI64(10);
  @$pb.TagNumber(16)
  set metricsIntervalSeconds($fixnum.Int64 value) => $_setInt64(10, value);
  @$pb.TagNumber(16)
  $core.bool hasMetricsIntervalSeconds() => $_has(10);
  @$pb.TagNumber(16)
  void clearMetricsIntervalSeconds() => $_clearField(16);

  @$pb.TagNumber(17)
  $fixnum.Int64 get diskMetricsIntervalSeconds => $_getI64(11);
  @$pb.TagNumber(17)
  set diskMetricsIntervalSeconds($fixnum.Int64 value) => $_setInt64(11, value);
  @$pb.TagNumber(17)
  $core.bool hasDiskMetricsIntervalSeconds() => $_has(11);
  @$pb.TagNumber(17)
  void clearDiskMetricsIntervalSeconds() => $_clearField(17);

  /// Empty means the default: root filesystem plus every media folder.
  @$pb.TagNumber(18)
  $pb.PbList<$core.String> get diskPaths => $_getList(12);

  /// Octal socket permissions such as "0660"; empty means the production
  /// default 0600. See docs/07-deployment.md §7.4.
  @$pb.TagNumber(19)
  $core.String get socketMode => $_getSZ(13);
  @$pb.TagNumber(19)
  set socketMode($core.String value) => $_setString(13, value);
  @$pb.TagNumber(19)
  $core.bool hasSocketMode() => $_has(13);
  @$pb.TagNumber(19)
  void clearSocketMode() => $_clearField(19);
}

class DiskUsage extends $pb.GeneratedMessage {
  factory DiskUsage({
    $core.String? path,
    $core.String? mountPoint,
    $fixnum.Int64? totalBytes,
    $fixnum.Int64? availableBytes,
    $core.double? usedPercent,
  }) {
    final result = create();
    if (path != null) result.path = path;
    if (mountPoint != null) result.mountPoint = mountPoint;
    if (totalBytes != null) result.totalBytes = totalBytes;
    if (availableBytes != null) result.availableBytes = availableBytes;
    if (usedPercent != null) result.usedPercent = usedPercent;
    return result;
  }

  DiskUsage._();

  factory DiskUsage.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory DiskUsage.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'DiskUsage',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'path')
    ..aOS(2, _omitFieldNames ? '' : 'mountPoint')
    ..a<$fixnum.Int64>(
        3, _omitFieldNames ? '' : 'totalBytes', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..a<$fixnum.Int64>(
        4, _omitFieldNames ? '' : 'availableBytes', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aD(5, _omitFieldNames ? '' : 'usedPercent')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  DiskUsage clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  DiskUsage copyWith(void Function(DiskUsage) updates) =>
      super.copyWith((message) => updates(message as DiskUsage)) as DiskUsage;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static DiskUsage create() => DiskUsage._();
  @$core.override
  DiskUsage createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static DiskUsage getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<DiskUsage>(create);
  static DiskUsage? _defaultInstance;

  /// Path that was probed, as configured in system.disk_paths.
  @$pb.TagNumber(1)
  $core.String get path => $_getSZ(0);
  @$pb.TagNumber(1)
  set path($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPath() => $_has(0);
  @$pb.TagNumber(1)
  void clearPath() => $_clearField(1);

  /// Mount point the path resolves to; several configured paths can share one.
  @$pb.TagNumber(2)
  $core.String get mountPoint => $_getSZ(1);
  @$pb.TagNumber(2)
  set mountPoint($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMountPoint() => $_has(1);
  @$pb.TagNumber(2)
  void clearMountPoint() => $_clearField(2);

  @$pb.TagNumber(3)
  $fixnum.Int64 get totalBytes => $_getI64(2);
  @$pb.TagNumber(3)
  set totalBytes($fixnum.Int64 value) => $_setInt64(2, value);
  @$pb.TagNumber(3)
  $core.bool hasTotalBytes() => $_has(2);
  @$pb.TagNumber(3)
  void clearTotalBytes() => $_clearField(3);

  @$pb.TagNumber(4)
  $fixnum.Int64 get availableBytes => $_getI64(3);
  @$pb.TagNumber(4)
  set availableBytes($fixnum.Int64 value) => $_setInt64(3, value);
  @$pb.TagNumber(4)
  $core.bool hasAvailableBytes() => $_has(3);
  @$pb.TagNumber(4)
  void clearAvailableBytes() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.double get usedPercent => $_getN(4);
  @$pb.TagNumber(5)
  set usedPercent($core.double value) => $_setDouble(4, value);
  @$pb.TagNumber(5)
  $core.bool hasUsedPercent() => $_has(4);
  @$pb.TagNumber(5)
  void clearUsedPercent() => $_clearField(5);
}

class SystemMetrics extends $pb.GeneratedMessage {
  factory SystemMetrics({
    $core.double? cpuTemperatureCelsius,
    $core.double? cpuUsagePercent,
    $core.double? loadAverage1m,
    $core.double? loadAverage5m,
    $core.double? loadAverage15m,
    $core.int? cpuCount,
    $fixnum.Int64? uptimeSeconds,
    $fixnum.Int64? sampledAtUnixMs,
    $core.Iterable<DiskUsage>? disks,
    $fixnum.Int64? disksSampledAtUnixMs,
  }) {
    final result = create();
    if (cpuTemperatureCelsius != null)
      result.cpuTemperatureCelsius = cpuTemperatureCelsius;
    if (cpuUsagePercent != null) result.cpuUsagePercent = cpuUsagePercent;
    if (loadAverage1m != null) result.loadAverage1m = loadAverage1m;
    if (loadAverage5m != null) result.loadAverage5m = loadAverage5m;
    if (loadAverage15m != null) result.loadAverage15m = loadAverage15m;
    if (cpuCount != null) result.cpuCount = cpuCount;
    if (uptimeSeconds != null) result.uptimeSeconds = uptimeSeconds;
    if (sampledAtUnixMs != null) result.sampledAtUnixMs = sampledAtUnixMs;
    if (disks != null) result.disks.addAll(disks);
    if (disksSampledAtUnixMs != null)
      result.disksSampledAtUnixMs = disksSampledAtUnixMs;
    return result;
  }

  SystemMetrics._();

  factory SystemMetrics.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SystemMetrics.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SystemMetrics',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aD(1, _omitFieldNames ? '' : 'cpuTemperatureCelsius')
    ..aD(2, _omitFieldNames ? '' : 'cpuUsagePercent')
    ..aD(3, _omitFieldNames ? '' : 'loadAverage1m',
        protoName: 'load_average_1m')
    ..aD(4, _omitFieldNames ? '' : 'loadAverage5m',
        protoName: 'load_average_5m')
    ..aD(5, _omitFieldNames ? '' : 'loadAverage15m',
        protoName: 'load_average_15m')
    ..aI(6, _omitFieldNames ? '' : 'cpuCount', fieldType: $pb.PbFieldType.OU3)
    ..a<$fixnum.Int64>(
        7, _omitFieldNames ? '' : 'uptimeSeconds', $pb.PbFieldType.OU6,
        defaultOrMaker: $fixnum.Int64.ZERO)
    ..aInt64(8, _omitFieldNames ? '' : 'sampledAtUnixMs')
    ..pPM<DiskUsage>(9, _omitFieldNames ? '' : 'disks',
        subBuilder: DiskUsage.create)
    ..aInt64(10, _omitFieldNames ? '' : 'disksSampledAtUnixMs')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SystemMetrics clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SystemMetrics copyWith(void Function(SystemMetrics) updates) =>
      super.copyWith((message) => updates(message as SystemMetrics))
          as SystemMetrics;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SystemMetrics create() => SystemMetrics._();
  @$core.override
  SystemMetrics createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SystemMetrics getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SystemMetrics>(create);
  static SystemMetrics? _defaultInstance;

  /// CPU package temperature. Absent when the board exposes no thermal zone.
  @$pb.TagNumber(1)
  $core.double get cpuTemperatureCelsius => $_getN(0);
  @$pb.TagNumber(1)
  set cpuTemperatureCelsius($core.double value) => $_setDouble(0, value);
  @$pb.TagNumber(1)
  $core.bool hasCpuTemperatureCelsius() => $_has(0);
  @$pb.TagNumber(1)
  void clearCpuTemperatureCelsius() => $_clearField(1);

  /// CPU utilisation across all cores between the last two samples, 0..100.
  /// Absent for the very first sample, which has no predecessor to diff.
  @$pb.TagNumber(2)
  $core.double get cpuUsagePercent => $_getN(1);
  @$pb.TagNumber(2)
  set cpuUsagePercent($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasCpuUsagePercent() => $_has(1);
  @$pb.TagNumber(2)
  void clearCpuUsagePercent() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.double get loadAverage1m => $_getN(2);
  @$pb.TagNumber(3)
  set loadAverage1m($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasLoadAverage1m() => $_has(2);
  @$pb.TagNumber(3)
  void clearLoadAverage1m() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.double get loadAverage5m => $_getN(3);
  @$pb.TagNumber(4)
  set loadAverage5m($core.double value) => $_setDouble(3, value);
  @$pb.TagNumber(4)
  $core.bool hasLoadAverage5m() => $_has(3);
  @$pb.TagNumber(4)
  void clearLoadAverage5m() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.double get loadAverage15m => $_getN(4);
  @$pb.TagNumber(5)
  set loadAverage15m($core.double value) => $_setDouble(4, value);
  @$pb.TagNumber(5)
  $core.bool hasLoadAverage15m() => $_has(4);
  @$pb.TagNumber(5)
  void clearLoadAverage15m() => $_clearField(5);

  @$pb.TagNumber(6)
  $core.int get cpuCount => $_getIZ(5);
  @$pb.TagNumber(6)
  set cpuCount($core.int value) => $_setUnsignedInt32(5, value);
  @$pb.TagNumber(6)
  $core.bool hasCpuCount() => $_has(5);
  @$pb.TagNumber(6)
  void clearCpuCount() => $_clearField(6);

  @$pb.TagNumber(7)
  $fixnum.Int64 get uptimeSeconds => $_getI64(6);
  @$pb.TagNumber(7)
  set uptimeSeconds($fixnum.Int64 value) => $_setInt64(6, value);
  @$pb.TagNumber(7)
  $core.bool hasUptimeSeconds() => $_has(6);
  @$pb.TagNumber(7)
  void clearUptimeSeconds() => $_clearField(7);

  /// When the CPU values above were sampled.
  @$pb.TagNumber(8)
  $fixnum.Int64 get sampledAtUnixMs => $_getI64(7);
  @$pb.TagNumber(8)
  set sampledAtUnixMs($fixnum.Int64 value) => $_setInt64(7, value);
  @$pb.TagNumber(8)
  $core.bool hasSampledAtUnixMs() => $_has(7);
  @$pb.TagNumber(8)
  void clearSampledAtUnixMs() => $_clearField(8);

  /// Disk usage is sampled on its own, slower cadence
  /// (system.disk_metrics_interval_seconds), so it carries its own timestamp
  /// and repeats unchanged across several CPU samples.
  @$pb.TagNumber(9)
  $pb.PbList<DiskUsage> get disks => $_getList(8);

  @$pb.TagNumber(10)
  $fixnum.Int64 get disksSampledAtUnixMs => $_getI64(9);
  @$pb.TagNumber(10)
  set disksSampledAtUnixMs($fixnum.Int64 value) => $_setInt64(9, value);
  @$pb.TagNumber(10)
  $core.bool hasDisksSampledAtUnixMs() => $_has(9);
  @$pb.TagNumber(10)
  void clearDisksSampledAtUnixMs() => $_clearField(10);
}

class ThermalStatus extends $pb.GeneratedMessage {
  factory ThermalStatus({
    $core.bool? overheated,
    $core.double? cpuTemperatureCelsius,
    $core.double? warnCelsius,
    $core.double? clearCelsius,
    $fixnum.Int64? changedAtUnixMs,
  }) {
    final result = create();
    if (overheated != null) result.overheated = overheated;
    if (cpuTemperatureCelsius != null)
      result.cpuTemperatureCelsius = cpuTemperatureCelsius;
    if (warnCelsius != null) result.warnCelsius = warnCelsius;
    if (clearCelsius != null) result.clearCelsius = clearCelsius;
    if (changedAtUnixMs != null) result.changedAtUnixMs = changedAtUnixMs;
    return result;
  }

  ThermalStatus._();

  factory ThermalStatus.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ThermalStatus.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ThermalStatus',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'overheated')
    ..aD(2, _omitFieldNames ? '' : 'cpuTemperatureCelsius')
    ..aD(3, _omitFieldNames ? '' : 'warnCelsius')
    ..aD(4, _omitFieldNames ? '' : 'clearCelsius')
    ..aInt64(5, _omitFieldNames ? '' : 'changedAtUnixMs')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ThermalStatus clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ThermalStatus copyWith(void Function(ThermalStatus) updates) =>
      super.copyWith((message) => updates(message as ThermalStatus))
          as ThermalStatus;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ThermalStatus create() => ThermalStatus._();
  @$core.override
  ThermalStatus createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ThermalStatus getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ThermalStatus>(create);
  static ThermalStatus? _defaultInstance;

  /// Set at warn_celsius, cleared only once below clear_celsius again.
  @$pb.TagNumber(1)
  $core.bool get overheated => $_getBF(0);
  @$pb.TagNumber(1)
  set overheated($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasOverheated() => $_has(0);
  @$pb.TagNumber(1)
  void clearOverheated() => $_clearField(1);

  /// The reading that caused the last change. Absent without a thermal zone.
  @$pb.TagNumber(2)
  $core.double get cpuTemperatureCelsius => $_getN(1);
  @$pb.TagNumber(2)
  set cpuTemperatureCelsius($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasCpuTemperatureCelsius() => $_has(1);
  @$pb.TagNumber(2)
  void clearCpuTemperatureCelsius() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.double get warnCelsius => $_getN(2);
  @$pb.TagNumber(3)
  set warnCelsius($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasWarnCelsius() => $_has(2);
  @$pb.TagNumber(3)
  void clearWarnCelsius() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.double get clearCelsius => $_getN(3);
  @$pb.TagNumber(4)
  set clearCelsius($core.double value) => $_setDouble(3, value);
  @$pb.TagNumber(4)
  $core.bool hasClearCelsius() => $_has(3);
  @$pb.TagNumber(4)
  void clearClearCelsius() => $_clearField(4);

  /// When overheated last changed; 0 while it never has.
  @$pb.TagNumber(5)
  $fixnum.Int64 get changedAtUnixMs => $_getI64(4);
  @$pb.TagNumber(5)
  set changedAtUnixMs($fixnum.Int64 value) => $_setInt64(4, value);
  @$pb.TagNumber(5)
  $core.bool hasChangedAtUnixMs() => $_has(4);
  @$pb.TagNumber(5)
  void clearChangedAtUnixMs() => $_clearField(5);
}

class PowerSupplyStatus extends $pb.GeneratedMessage {
  factory PowerSupplyStatus({
    $core.bool? configured,
    $core.bool? connected,
    $core.bool? ignition,
    PowerSupplyState? state,
    $core.double? inputVoltageVolts,
    $core.int? aliveCount,
    $core.String? firmwareVersion,
    $core.bool? serviceMode,
    $core.int? boardTemperatureCelsius,
  }) {
    final result = create();
    if (configured != null) result.configured = configured;
    if (connected != null) result.connected = connected;
    if (ignition != null) result.ignition = ignition;
    if (state != null) result.state = state;
    if (inputVoltageVolts != null) result.inputVoltageVolts = inputVoltageVolts;
    if (aliveCount != null) result.aliveCount = aliveCount;
    if (firmwareVersion != null) result.firmwareVersion = firmwareVersion;
    if (serviceMode != null) result.serviceMode = serviceMode;
    if (boardTemperatureCelsius != null)
      result.boardTemperatureCelsius = boardTemperatureCelsius;
    return result;
  }

  PowerSupplyStatus._();

  factory PowerSupplyStatus.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PowerSupplyStatus.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PowerSupplyStatus',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'configured')
    ..aOB(2, _omitFieldNames ? '' : 'connected')
    ..aOB(3, _omitFieldNames ? '' : 'ignition')
    ..aE<PowerSupplyState>(4, _omitFieldNames ? '' : 'state',
        enumValues: PowerSupplyState.values)
    ..aD(5, _omitFieldNames ? '' : 'inputVoltageVolts')
    ..aI(6, _omitFieldNames ? '' : 'aliveCount', fieldType: $pb.PbFieldType.OU3)
    ..aOS(7, _omitFieldNames ? '' : 'firmwareVersion')
    ..aOB(8, _omitFieldNames ? '' : 'serviceMode')
    ..aI(9, _omitFieldNames ? '' : 'boardTemperatureCelsius',
        fieldType: $pb.PbFieldType.OS3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PowerSupplyStatus clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PowerSupplyStatus copyWith(void Function(PowerSupplyStatus) updates) =>
      super.copyWith((message) => updates(message as PowerSupplyStatus))
          as PowerSupplyStatus;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PowerSupplyStatus create() => PowerSupplyStatus._();
  @$core.override
  PowerSupplyStatus createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PowerSupplyStatus getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PowerSupplyStatus>(create);
  static PowerSupplyStatus? _defaultInstance;

  /// power_supply.enabled in the configuration. Without it every other field
  /// stays unset.
  @$pb.TagNumber(1)
  $core.bool get configured => $_getBF(0);
  @$pb.TagNumber(1)
  set configured($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasConfigured() => $_has(0);
  @$pb.TagNumber(1)
  void clearConfigured() => $_clearField(1);

  /// The supply sent a telegram within the last three seconds.
  @$pb.TagNumber(2)
  $core.bool get connected => $_getBF(1);
  @$pb.TagNumber(2)
  set connected($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasConnected() => $_has(1);
  @$pb.TagNumber(2)
  void clearConnected() => $_clearField(2);

  /// Ignition (KL15). Absent until the supply has reported it.
  @$pb.TagNumber(3)
  $core.bool get ignition => $_getBF(2);
  @$pb.TagNumber(3)
  set ignition($core.bool value) => $_setBool(2, value);
  @$pb.TagNumber(3)
  $core.bool hasIgnition() => $_has(2);
  @$pb.TagNumber(3)
  void clearIgnition() => $_clearField(3);

  @$pb.TagNumber(4)
  PowerSupplyState get state => $_getN(3);
  @$pb.TagNumber(4)
  set state(PowerSupplyState value) => $_setField(4, value);
  @$pb.TagNumber(4)
  $core.bool hasState() => $_has(3);
  @$pb.TagNumber(4)
  void clearState() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.double get inputVoltageVolts => $_getN(4);
  @$pb.TagNumber(5)
  set inputVoltageVolts($core.double value) => $_setDouble(4, value);
  @$pb.TagNumber(5)
  $core.bool hasInputVoltageVolts() => $_has(4);
  @$pb.TagNumber(5)
  void clearInputVoltageVolts() => $_clearField(5);

  /// The watchdog's alive counter, 0..3; in RUN normally 2.
  @$pb.TagNumber(6)
  $core.int get aliveCount => $_getIZ(5);
  @$pb.TagNumber(6)
  set aliveCount($core.int value) => $_setUnsignedInt32(5, value);
  @$pb.TagNumber(6)
  $core.bool hasAliveCount() => $_has(5);
  @$pb.TagNumber(6)
  void clearAliveCount() => $_clearField(6);

  /// Firmware version as the supply reports it ("V2.4.1"); asked once per
  /// connection, absent until it answered.
  @$pb.TagNumber(7)
  $core.String get firmwareVersion => $_getSZ(6);
  @$pb.TagNumber(7)
  set firmwareVersion($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasFirmwareVersion() => $_has(6);
  @$pb.TagNumber(7)
  void clearFirmwareVersion() => $_clearField(7);

  /// The backend holds the supply in its service mode (SetPowerSupplyServiceMode).
  @$pb.TagNumber(8)
  $core.bool get serviceMode => $_getBF(7);
  @$pb.TagNumber(8)
  set serviceMode($core.bool value) => $_setBool(7, value);
  @$pb.TagNumber(8)
  $core.bool hasServiceMode() => $_has(7);
  @$pb.TagNumber(8)
  void clearServiceMode() => $_clearField(8);

  /// Board temperature in whole degrees Celsius from the motherboard's NTC
  /// (firmware V2.4.2, telegram 0x16). Absent on the AuPrV1_1 module, with
  /// older firmware, and while the firmware reports a sensor fault.
  @$pb.TagNumber(9)
  $core.int get boardTemperatureCelsius => $_getIZ(8);
  @$pb.TagNumber(9)
  set boardTemperatureCelsius($core.int value) => $_setSignedInt32(8, value);
  @$pb.TagNumber(9)
  $core.bool hasBoardTemperatureCelsius() => $_has(8);
  @$pb.TagNumber(9)
  void clearBoardTemperatureCelsius() => $_clearField(9);
}

class PowerSupplyServiceModeRequest extends $pb.GeneratedMessage {
  factory PowerSupplyServiceModeRequest({
    $core.bool? enabled,
  }) {
    final result = create();
    if (enabled != null) result.enabled = enabled;
    return result;
  }

  PowerSupplyServiceModeRequest._();

  factory PowerSupplyServiceModeRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PowerSupplyServiceModeRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PowerSupplyServiceModeRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'enabled')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PowerSupplyServiceModeRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PowerSupplyServiceModeRequest copyWith(
          void Function(PowerSupplyServiceModeRequest) updates) =>
      super.copyWith(
              (message) => updates(message as PowerSupplyServiceModeRequest))
          as PowerSupplyServiceModeRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PowerSupplyServiceModeRequest create() =>
      PowerSupplyServiceModeRequest._();
  @$core.override
  PowerSupplyServiceModeRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PowerSupplyServiceModeRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PowerSupplyServiceModeRequest>(create);
  static PowerSupplyServiceModeRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get enabled => $_getBF(0);
  @$pb.TagNumber(1)
  set enabled($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEnabled() => $_has(0);
  @$pb.TagNumber(1)
  void clearEnabled() => $_clearField(1);
}

class LicenseDocument extends $pb.GeneratedMessage {
  factory LicenseDocument({
    $core.String? package,
    $core.String? title,
    $core.String? text,
  }) {
    final result = create();
    if (package != null) result.package = package;
    if (title != null) result.title = title;
    if (text != null) result.text = text;
    return result;
  }

  LicenseDocument._();

  factory LicenseDocument.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory LicenseDocument.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'LicenseDocument',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'package')
    ..aOS(2, _omitFieldNames ? '' : 'title')
    ..aOS(3, _omitFieldNames ? '' : 'text')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LicenseDocument clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LicenseDocument copyWith(void Function(LicenseDocument) updates) =>
      super.copyWith((message) => updates(message as LicenseDocument))
          as LicenseDocument;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static LicenseDocument create() => LicenseDocument._();
  @$core.override
  LicenseDocument createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static LicenseDocument getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<LicenseDocument>(create);
  static LicenseDocument? _defaultInstance;

  /// The Debian package the text belongs to, e.g. "carnine-backend".
  @$pb.TagNumber(1)
  $core.String get package => $_getSZ(0);
  @$pb.TagNumber(1)
  set package($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPackage() => $_has(0);
  @$pb.TagNumber(1)
  void clearPackage() => $_clearField(1);

  /// A heading for the UI (German), e.g. "Rust-Bibliotheken im Backend".
  @$pb.TagNumber(2)
  $core.String get title => $_getSZ(1);
  @$pb.TagNumber(2)
  set title($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasTitle() => $_has(1);
  @$pb.TagNumber(2)
  void clearTitle() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get text => $_getSZ(2);
  @$pb.TagNumber(3)
  set text($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasText() => $_has(2);
  @$pb.TagNumber(3)
  void clearText() => $_clearField(3);
}

class LicenseList extends $pb.GeneratedMessage {
  factory LicenseList({
    $core.Iterable<LicenseDocument>? documents,
  }) {
    final result = create();
    if (documents != null) result.documents.addAll(documents);
    return result;
  }

  LicenseList._();

  factory LicenseList.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory LicenseList.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'LicenseList',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<LicenseDocument>(1, _omitFieldNames ? '' : 'documents',
        subBuilder: LicenseDocument.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LicenseList clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LicenseList copyWith(void Function(LicenseList) updates) =>
      super.copyWith((message) => updates(message as LicenseList))
          as LicenseList;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static LicenseList create() => LicenseList._();
  @$core.override
  LicenseList createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static LicenseList getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<LicenseList>(create);
  static LicenseList? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<LicenseDocument> get documents => $_getList(0);
}

class LatLon extends $pb.GeneratedMessage {
  factory LatLon({
    $core.double? latitude,
    $core.double? longitude,
  }) {
    final result = create();
    if (latitude != null) result.latitude = latitude;
    if (longitude != null) result.longitude = longitude;
    return result;
  }

  LatLon._();

  factory LatLon.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory LatLon.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'LatLon',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aD(1, _omitFieldNames ? '' : 'latitude')
    ..aD(2, _omitFieldNames ? '' : 'longitude')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LatLon clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LatLon copyWith(void Function(LatLon) updates) =>
      super.copyWith((message) => updates(message as LatLon)) as LatLon;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static LatLon create() => LatLon._();
  @$core.override
  LatLon createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static LatLon getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<LatLon>(create);
  static LatLon? _defaultInstance;

  @$pb.TagNumber(1)
  $core.double get latitude => $_getN(0);
  @$pb.TagNumber(1)
  set latitude($core.double value) => $_setDouble(0, value);
  @$pb.TagNumber(1)
  $core.bool hasLatitude() => $_has(0);
  @$pb.TagNumber(1)
  void clearLatitude() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.double get longitude => $_getN(1);
  @$pb.TagNumber(2)
  set longitude($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasLongitude() => $_has(1);
  @$pb.TagNumber(2)
  void clearLongitude() => $_clearField(2);
}

class PositionFix extends $pb.GeneratedMessage {
  factory PositionFix({
    FixState? fixState,
    LatLon? location,
    $core.double? headingDegrees,
    $core.double? speedMps,
    $core.double? accuracyMeters,
    $fixnum.Int64? timestampUtcMs,
    PositionSourceKind? source,
  }) {
    final result = create();
    if (fixState != null) result.fixState = fixState;
    if (location != null) result.location = location;
    if (headingDegrees != null) result.headingDegrees = headingDegrees;
    if (speedMps != null) result.speedMps = speedMps;
    if (accuracyMeters != null) result.accuracyMeters = accuracyMeters;
    if (timestampUtcMs != null) result.timestampUtcMs = timestampUtcMs;
    if (source != null) result.source = source;
    return result;
  }

  PositionFix._();

  factory PositionFix.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PositionFix.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PositionFix',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<FixState>(1, _omitFieldNames ? '' : 'fixState',
        enumValues: FixState.values)
    ..aOM<LatLon>(2, _omitFieldNames ? '' : 'location',
        subBuilder: LatLon.create)
    ..aD(3, _omitFieldNames ? '' : 'headingDegrees')
    ..aD(4, _omitFieldNames ? '' : 'speedMps')
    ..aD(5, _omitFieldNames ? '' : 'accuracyMeters')
    ..aInt64(6, _omitFieldNames ? '' : 'timestampUtcMs')
    ..aE<PositionSourceKind>(7, _omitFieldNames ? '' : 'source',
        enumValues: PositionSourceKind.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PositionFix clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PositionFix copyWith(void Function(PositionFix) updates) =>
      super.copyWith((message) => updates(message as PositionFix))
          as PositionFix;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PositionFix create() => PositionFix._();
  @$core.override
  PositionFix createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PositionFix getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PositionFix>(create);
  static PositionFix? _defaultInstance;

  @$pb.TagNumber(1)
  FixState get fixState => $_getN(0);
  @$pb.TagNumber(1)
  set fixState(FixState value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasFixState() => $_has(0);
  @$pb.TagNumber(1)
  void clearFixState() => $_clearField(1);

  @$pb.TagNumber(2)
  LatLon get location => $_getN(1);
  @$pb.TagNumber(2)
  set location(LatLon value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasLocation() => $_has(1);
  @$pb.TagNumber(2)
  void clearLocation() => $_clearField(2);
  @$pb.TagNumber(2)
  LatLon ensureLocation() => $_ensure(1);

  /// Course over ground, 0 = north, clockwise. Raw: the map smooths it and
  /// freezes it at standstill, smoothing here as well would lag behind turns.
  @$pb.TagNumber(3)
  $core.double get headingDegrees => $_getN(2);
  @$pb.TagNumber(3)
  set headingDegrees($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasHeadingDegrees() => $_has(2);
  @$pb.TagNumber(3)
  void clearHeadingDegrees() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.double get speedMps => $_getN(3);
  @$pb.TagNumber(4)
  set speedMps($core.double value) => $_setDouble(3, value);
  @$pb.TagNumber(4)
  $core.bool hasSpeedMps() => $_has(3);
  @$pb.TagNumber(4)
  void clearSpeedMps() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.double get accuracyMeters => $_getN(4);
  @$pb.TagNumber(5)
  set accuracyMeters($core.double value) => $_setDouble(4, value);
  @$pb.TagNumber(5)
  $core.bool hasAccuracyMeters() => $_has(4);
  @$pb.TagNumber(5)
  void clearAccuracyMeters() => $_clearField(5);

  /// GPS time from the fix, not the Pi's clock (no RTC).
  @$pb.TagNumber(6)
  $fixnum.Int64 get timestampUtcMs => $_getI64(5);
  @$pb.TagNumber(6)
  set timestampUtcMs($fixnum.Int64 value) => $_setInt64(5, value);
  @$pb.TagNumber(6)
  $core.bool hasTimestampUtcMs() => $_has(5);
  @$pb.TagNumber(6)
  void clearTimestampUtcMs() => $_clearField(6);

  @$pb.TagNumber(7)
  PositionSourceKind get source => $_getN(6);
  @$pb.TagNumber(7)
  set source(PositionSourceKind value) => $_setField(7, value);
  @$pb.TagNumber(7)
  $core.bool hasSource() => $_has(6);
  @$pb.TagNumber(7)
  void clearSource() => $_clearField(7);
}

class NavigationStatus extends $pb.GeneratedMessage {
  factory NavigationStatus({
    $core.bool? routingAvailable,
    PositionSourceKind? positionSource,
    FixState? fixState,
    $core.String? mapRegion,
    $core.bool? trackRecordingAvailable,
    $core.bool? trackRecordingEnabled,
    $core.String? trackFile,
    $core.int? replayLap,
    $core.bool? demoMode,
  }) {
    final result = create();
    if (routingAvailable != null) result.routingAvailable = routingAvailable;
    if (positionSource != null) result.positionSource = positionSource;
    if (fixState != null) result.fixState = fixState;
    if (mapRegion != null) result.mapRegion = mapRegion;
    if (trackRecordingAvailable != null)
      result.trackRecordingAvailable = trackRecordingAvailable;
    if (trackRecordingEnabled != null)
      result.trackRecordingEnabled = trackRecordingEnabled;
    if (trackFile != null) result.trackFile = trackFile;
    if (replayLap != null) result.replayLap = replayLap;
    if (demoMode != null) result.demoMode = demoMode;
    return result;
  }

  NavigationStatus._();

  factory NavigationStatus.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory NavigationStatus.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'NavigationStatus',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'routingAvailable')
    ..aE<PositionSourceKind>(2, _omitFieldNames ? '' : 'positionSource',
        enumValues: PositionSourceKind.values)
    ..aE<FixState>(3, _omitFieldNames ? '' : 'fixState',
        enumValues: FixState.values)
    ..aOS(4, _omitFieldNames ? '' : 'mapRegion')
    ..aOB(5, _omitFieldNames ? '' : 'trackRecordingAvailable')
    ..aOB(6, _omitFieldNames ? '' : 'trackRecordingEnabled')
    ..aOS(7, _omitFieldNames ? '' : 'trackFile')
    ..aI(8, _omitFieldNames ? '' : 'replayLap', fieldType: $pb.PbFieldType.OU3)
    ..aOB(9, _omitFieldNames ? '' : 'demoMode')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  NavigationStatus clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  NavigationStatus copyWith(void Function(NavigationStatus) updates) =>
      super.copyWith((message) => updates(message as NavigationStatus))
          as NavigationStatus;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static NavigationStatus create() => NavigationStatus._();
  @$core.override
  NavigationStatus createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static NavigationStatus getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<NavigationStatus>(create);
  static NavigationStatus? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get routingAvailable => $_getBF(0);
  @$pb.TagNumber(1)
  set routingAvailable($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasRoutingAvailable() => $_has(0);
  @$pb.TagNumber(1)
  void clearRoutingAvailable() => $_clearField(1);

  @$pb.TagNumber(2)
  PositionSourceKind get positionSource => $_getN(1);
  @$pb.TagNumber(2)
  set positionSource(PositionSourceKind value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasPositionSource() => $_has(1);
  @$pb.TagNumber(2)
  void clearPositionSource() => $_clearField(2);

  @$pb.TagNumber(3)
  FixState get fixState => $_getN(2);
  @$pb.TagNumber(3)
  set fixState(FixState value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasFixState() => $_has(2);
  @$pb.TagNumber(3)
  void clearFixState() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get mapRegion => $_getSZ(3);
  @$pb.TagNumber(4)
  set mapRegion($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasMapRegion() => $_has(3);
  @$pb.TagNumber(4)
  void clearMapRegion() => $_clearField(4);

  /// A track directory is configured, so SetTrackRecording can be used.
  @$pb.TagNumber(5)
  $core.bool get trackRecordingAvailable => $_getBF(4);
  @$pb.TagNumber(5)
  set trackRecordingAvailable($core.bool value) => $_setBool(4, value);
  @$pb.TagNumber(5)
  $core.bool hasTrackRecordingAvailable() => $_has(4);
  @$pb.TagNumber(5)
  void clearTrackRecordingAvailable() => $_clearField(5);

  /// Recording is switched on. Only the serial source writes anything.
  @$pb.TagNumber(6)
  $core.bool get trackRecordingEnabled => $_getBF(5);
  @$pb.TagNumber(6)
  set trackRecordingEnabled($core.bool value) => $_setBool(5, value);
  @$pb.TagNumber(6)
  $core.bool hasTrackRecordingEnabled() => $_has(5);
  @$pb.TagNumber(6)
  void clearTrackRecordingEnabled() => $_clearField(6);

  /// File being written right now; empty while nothing is written.
  @$pb.TagNumber(7)
  $core.String get trackFile => $_getSZ(6);
  @$pb.TagNumber(7)
  set trackFile($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasTrackFile() => $_has(6);
  @$pb.TagNumber(7)
  void clearTrackFile() => $_clearField(7);

  /// Round of the replay tour now driving, from 1; 0 without a replay. Rises
  /// by one each time the tour starts again, so a map that dropped the
  /// tour's route can take it up with the next round (trade fair mode, #126).
  @$pb.TagNumber(8)
  $core.int get replayLap => $_getIZ(7);
  @$pb.TagNumber(8)
  set replayLap($core.int value) => $_setUnsignedInt32(7, value);
  @$pb.TagNumber(8)
  $core.bool hasReplayLap() => $_has(7);
  @$pb.TagNumber(8)
  void clearReplayLap() => $_clearField(8);

  /// Trade fair mode ([navigation] demo_mode): the frontend goes back to the
  /// map after 60 s without a touch (#128).
  @$pb.TagNumber(9)
  $core.bool get demoMode => $_getBF(8);
  @$pb.TagNumber(9)
  set demoMode($core.bool value) => $_setBool(8, value);
  @$pb.TagNumber(9)
  $core.bool hasDemoMode() => $_has(8);
  @$pb.TagNumber(9)
  void clearDemoMode() => $_clearField(9);
}

class SetTrackRecordingRequest extends $pb.GeneratedMessage {
  factory SetTrackRecordingRequest({
    $core.bool? enabled,
  }) {
    final result = create();
    if (enabled != null) result.enabled = enabled;
    return result;
  }

  SetTrackRecordingRequest._();

  factory SetTrackRecordingRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetTrackRecordingRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetTrackRecordingRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'enabled')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetTrackRecordingRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetTrackRecordingRequest copyWith(
          void Function(SetTrackRecordingRequest) updates) =>
      super.copyWith((message) => updates(message as SetTrackRecordingRequest))
          as SetTrackRecordingRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetTrackRecordingRequest create() => SetTrackRecordingRequest._();
  @$core.override
  SetTrackRecordingRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetTrackRecordingRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetTrackRecordingRequest>(create);
  static SetTrackRecordingRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get enabled => $_getBF(0);
  @$pb.TagNumber(1)
  set enabled($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEnabled() => $_has(0);
  @$pb.TagNumber(1)
  void clearEnabled() => $_clearField(1);
}

class Place extends $pb.GeneratedMessage {
  factory Place({
    $core.String? name,
    LatLon? location,
    $core.int? zoom,
    PlaceType? type,
    $core.String? detail,
    $core.String? area,
  }) {
    final result = create();
    if (name != null) result.name = name;
    if (location != null) result.location = location;
    if (zoom != null) result.zoom = zoom;
    if (type != null) result.type = type;
    if (detail != null) result.detail = detail;
    if (area != null) result.area = area;
    return result;
  }

  Place._();

  factory Place.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Place.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Place',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'name')
    ..aOM<LatLon>(2, _omitFieldNames ? '' : 'location',
        subBuilder: LatLon.create)
    ..aI(3, _omitFieldNames ? '' : 'zoom', fieldType: $pb.PbFieldType.OU3)
    ..aE<PlaceType>(4, _omitFieldNames ? '' : 'type',
        enumValues: PlaceType.values)
    ..aOS(5, _omitFieldNames ? '' : 'detail')
    ..aOS(6, _omitFieldNames ? '' : 'area')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Place clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Place copyWith(void Function(Place) updates) =>
      super.copyWith((message) => updates(message as Place)) as Place;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Place create() => Place._();
  @$core.override
  Place createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Place getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Place>(create);
  static Place? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get name => $_getSZ(0);
  @$pb.TagNumber(1)
  set name($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasName() => $_has(0);
  @$pb.TagNumber(1)
  void clearName() => $_clearField(1);

  @$pb.TagNumber(2)
  LatLon get location => $_getN(1);
  @$pb.TagNumber(2)
  set location(LatLon value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasLocation() => $_has(1);
  @$pb.TagNumber(2)
  void clearLocation() => $_clearField(2);
  @$pb.TagNumber(2)
  LatLon ensureLocation() => $_ensure(1);

  @$pb.TagNumber(3)
  $core.int get zoom => $_getIZ(2);
  @$pb.TagNumber(3)
  set zoom($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasZoom() => $_has(2);
  @$pb.TagNumber(3)
  void clearZoom() => $_clearField(3);

  @$pb.TagNumber(4)
  PlaceType get type => $_getN(3);
  @$pb.TagNumber(4)
  set type(PlaceType value) => $_setField(4, value);
  @$pb.TagNumber(4)
  $core.bool hasType() => $_has(3);
  @$pb.TagNumber(4)
  void clearType() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.String get detail => $_getSZ(4);
  @$pb.TagNumber(5)
  set detail($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasDetail() => $_has(4);
  @$pb.TagNumber(5)
  void clearDetail() => $_clearField(5);

  /// Locality the hit belongs to ("Hauptstraße" in "Alsfeld"; for a place the
  /// larger one nearby). Unset for regions and with older names databases.
  @$pb.TagNumber(6)
  $core.String get area => $_getSZ(5);
  @$pb.TagNumber(6)
  set area($core.String value) => $_setString(5, value);
  @$pb.TagNumber(6)
  $core.bool hasArea() => $_has(5);
  @$pb.TagNumber(6)
  void clearArea() => $_clearField(6);
}

class SearchPlacesRequest extends $pb.GeneratedMessage {
  factory SearchPlacesRequest({
    $core.String? query,
    $core.int? limit,
    LatLon? near,
  }) {
    final result = create();
    if (query != null) result.query = query;
    if (limit != null) result.limit = limit;
    if (near != null) result.near = near;
    return result;
  }

  SearchPlacesRequest._();

  factory SearchPlacesRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SearchPlacesRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SearchPlacesRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'query')
    ..aI(2, _omitFieldNames ? '' : 'limit', fieldType: $pb.PbFieldType.OU3)
    ..aOM<LatLon>(3, _omitFieldNames ? '' : 'near', subBuilder: LatLon.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchPlacesRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchPlacesRequest copyWith(void Function(SearchPlacesRequest) updates) =>
      super.copyWith((message) => updates(message as SearchPlacesRequest))
          as SearchPlacesRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SearchPlacesRequest create() => SearchPlacesRequest._();
  @$core.override
  SearchPlacesRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SearchPlacesRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SearchPlacesRequest>(create);
  static SearchPlacesRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get query => $_getSZ(0);
  @$pb.TagNumber(1)
  set query($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasQuery() => $_has(0);
  @$pb.TagNumber(1)
  void clearQuery() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.int get limit => $_getIZ(1);
  @$pb.TagNumber(2)
  set limit($core.int value) => $_setUnsignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasLimit() => $_has(1);
  @$pb.TagNumber(2)
  void clearLimit() => $_clearField(2);

  @$pb.TagNumber(3)
  LatLon get near => $_getN(2);
  @$pb.TagNumber(3)
  set near(LatLon value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasNear() => $_has(2);
  @$pb.TagNumber(3)
  void clearNear() => $_clearField(3);
  @$pb.TagNumber(3)
  LatLon ensureNear() => $_ensure(2);
}

class SearchPlacesResponse extends $pb.GeneratedMessage {
  factory SearchPlacesResponse({
    $core.Iterable<Place>? places,
  }) {
    final result = create();
    if (places != null) result.places.addAll(places);
    return result;
  }

  SearchPlacesResponse._();

  factory SearchPlacesResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SearchPlacesResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SearchPlacesResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<Place>(1, _omitFieldNames ? '' : 'places', subBuilder: Place.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchPlacesResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SearchPlacesResponse copyWith(void Function(SearchPlacesResponse) updates) =>
      super.copyWith((message) => updates(message as SearchPlacesResponse))
          as SearchPlacesResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SearchPlacesResponse create() => SearchPlacesResponse._();
  @$core.override
  SearchPlacesResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SearchPlacesResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SearchPlacesResponse>(create);
  static SearchPlacesResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<Place> get places => $_getList(0);
}

class GetLocationNameRequest extends $pb.GeneratedMessage {
  factory GetLocationNameRequest({
    LatLon? position,
  }) {
    final result = create();
    if (position != null) result.position = position;
    return result;
  }

  GetLocationNameRequest._();

  factory GetLocationNameRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory GetLocationNameRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'GetLocationNameRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOM<LatLon>(1, _omitFieldNames ? '' : 'position',
        subBuilder: LatLon.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetLocationNameRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetLocationNameRequest copyWith(
          void Function(GetLocationNameRequest) updates) =>
      super.copyWith((message) => updates(message as GetLocationNameRequest))
          as GetLocationNameRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static GetLocationNameRequest create() => GetLocationNameRequest._();
  @$core.override
  GetLocationNameRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static GetLocationNameRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<GetLocationNameRequest>(create);
  static GetLocationNameRequest? _defaultInstance;

  @$pb.TagNumber(1)
  LatLon get position => $_getN(0);
  @$pb.TagNumber(1)
  set position(LatLon value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasPosition() => $_has(0);
  @$pb.TagNumber(1)
  void clearPosition() => $_clearField(1);
  @$pb.TagNumber(1)
  LatLon ensurePosition() => $_ensure(0);
}

class LocationName extends $pb.GeneratedMessage {
  factory LocationName({
    $core.String? street,
    $core.String? locality,
    $core.String? district,
  }) {
    final result = create();
    if (street != null) result.street = street;
    if (locality != null) result.locality = locality;
    if (district != null) result.district = district;
    return result;
  }

  LocationName._();

  factory LocationName.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory LocationName.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'LocationName',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'street')
    ..aOS(2, _omitFieldNames ? '' : 'locality')
    ..aOS(3, _omitFieldNames ? '' : 'district')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LocationName clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  LocationName copyWith(void Function(LocationName) updates) =>
      super.copyWith((message) => updates(message as LocationName))
          as LocationName;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static LocationName create() => LocationName._();
  @$core.override
  LocationName createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static LocationName getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<LocationName>(create);
  static LocationName? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get street => $_getSZ(0);
  @$pb.TagNumber(1)
  set street($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasStreet() => $_has(0);
  @$pb.TagNumber(1)
  void clearStreet() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get locality => $_getSZ(1);
  @$pb.TagNumber(2)
  set locality($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasLocality() => $_has(1);
  @$pb.TagNumber(2)
  void clearLocality() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get district => $_getSZ(2);
  @$pb.TagNumber(3)
  set district($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasDistrict() => $_has(2);
  @$pb.TagNumber(3)
  void clearDistrict() => $_clearField(3);
}

class ComputeRouteRequest extends $pb.GeneratedMessage {
  factory ComputeRouteRequest({
    LatLon? origin,
    LatLon? destination,
    $core.String? language,
    $core.double? originHeadingDegrees,
  }) {
    final result = create();
    if (origin != null) result.origin = origin;
    if (destination != null) result.destination = destination;
    if (language != null) result.language = language;
    if (originHeadingDegrees != null)
      result.originHeadingDegrees = originHeadingDegrees;
    return result;
  }

  ComputeRouteRequest._();

  factory ComputeRouteRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ComputeRouteRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ComputeRouteRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOM<LatLon>(1, _omitFieldNames ? '' : 'origin', subBuilder: LatLon.create)
    ..aOM<LatLon>(2, _omitFieldNames ? '' : 'destination',
        subBuilder: LatLon.create)
    ..aOS(4, _omitFieldNames ? '' : 'language')
    ..aD(5, _omitFieldNames ? '' : 'originHeadingDegrees')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ComputeRouteRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ComputeRouteRequest copyWith(void Function(ComputeRouteRequest) updates) =>
      super.copyWith((message) => updates(message as ComputeRouteRequest))
          as ComputeRouteRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ComputeRouteRequest create() => ComputeRouteRequest._();
  @$core.override
  ComputeRouteRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ComputeRouteRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ComputeRouteRequest>(create);
  static ComputeRouteRequest? _defaultInstance;

  @$pb.TagNumber(1)
  LatLon get origin => $_getN(0);
  @$pb.TagNumber(1)
  set origin(LatLon value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasOrigin() => $_has(0);
  @$pb.TagNumber(1)
  void clearOrigin() => $_clearField(1);
  @$pb.TagNumber(1)
  LatLon ensureOrigin() => $_ensure(0);

  @$pb.TagNumber(2)
  LatLon get destination => $_getN(1);
  @$pb.TagNumber(2)
  set destination(LatLon value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasDestination() => $_has(1);
  @$pb.TagNumber(2)
  void clearDestination() => $_clearField(2);
  @$pb.TagNumber(2)
  LatLon ensureDestination() => $_ensure(1);

  @$pb.TagNumber(4)
  $core.String get language => $_getSZ(2);
  @$pb.TagNumber(4)
  set language($core.String value) => $_setString(2, value);
  @$pb.TagNumber(4)
  $core.bool hasLanguage() => $_has(2);
  @$pb.TagNumber(4)
  void clearLanguage() => $_clearField(4);

  /// Course at the origin, 0 = north, clockwise. Valhalla then starts on a
  /// road leaving that way (±45°) instead of sending a driver who left the
  /// route back to turn. Unset with origin unset: the course of the
  /// backend's own fix while it moves.
  @$pb.TagNumber(5)
  $core.double get originHeadingDegrees => $_getN(3);
  @$pb.TagNumber(5)
  set originHeadingDegrees($core.double value) => $_setDouble(3, value);
  @$pb.TagNumber(5)
  $core.bool hasOriginHeadingDegrees() => $_has(3);
  @$pb.TagNumber(5)
  void clearOriginHeadingDegrees() => $_clearField(5);
}

class GetReplayRouteRequest extends $pb.GeneratedMessage {
  factory GetReplayRouteRequest({
    $core.String? language,
  }) {
    final result = create();
    if (language != null) result.language = language;
    return result;
  }

  GetReplayRouteRequest._();

  factory GetReplayRouteRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory GetReplayRouteRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'GetReplayRouteRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'language')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetReplayRouteRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetReplayRouteRequest copyWith(
          void Function(GetReplayRouteRequest) updates) =>
      super.copyWith((message) => updates(message as GetReplayRouteRequest))
          as GetReplayRouteRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static GetReplayRouteRequest create() => GetReplayRouteRequest._();
  @$core.override
  GetReplayRouteRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static GetReplayRouteRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<GetReplayRouteRequest>(create);
  static GetReplayRouteRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get language => $_getSZ(0);
  @$pb.TagNumber(1)
  set language($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasLanguage() => $_has(0);
  @$pb.TagNumber(1)
  void clearLanguage() => $_clearField(1);
}

class Maneuver extends $pb.GeneratedMessage {
  factory Maneuver({
    $core.String? instruction,
    $core.double? lengthMeters,
    $core.double? timeSeconds,
    $core.int? type,
    $core.int? beginShapeIndex,
    $core.Iterable<$core.String>? streetNames,
    $core.String? verbalAlert,
    $core.String? verbalPre,
    $core.String? verbalPost,
    $core.Iterable<Lane>? lanes,
  }) {
    final result = create();
    if (instruction != null) result.instruction = instruction;
    if (lengthMeters != null) result.lengthMeters = lengthMeters;
    if (timeSeconds != null) result.timeSeconds = timeSeconds;
    if (type != null) result.type = type;
    if (beginShapeIndex != null) result.beginShapeIndex = beginShapeIndex;
    if (streetNames != null) result.streetNames.addAll(streetNames);
    if (verbalAlert != null) result.verbalAlert = verbalAlert;
    if (verbalPre != null) result.verbalPre = verbalPre;
    if (verbalPost != null) result.verbalPost = verbalPost;
    if (lanes != null) result.lanes.addAll(lanes);
    return result;
  }

  Maneuver._();

  factory Maneuver.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Maneuver.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Maneuver',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'instruction')
    ..aD(2, _omitFieldNames ? '' : 'lengthMeters')
    ..aD(3, _omitFieldNames ? '' : 'timeSeconds')
    ..aI(4, _omitFieldNames ? '' : 'type', fieldType: $pb.PbFieldType.OU3)
    ..aI(5, _omitFieldNames ? '' : 'beginShapeIndex',
        fieldType: $pb.PbFieldType.OU3)
    ..pPS(6, _omitFieldNames ? '' : 'streetNames')
    ..aOS(7, _omitFieldNames ? '' : 'verbalAlert')
    ..aOS(8, _omitFieldNames ? '' : 'verbalPre')
    ..aOS(9, _omitFieldNames ? '' : 'verbalPost')
    ..pPM<Lane>(10, _omitFieldNames ? '' : 'lanes', subBuilder: Lane.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Maneuver clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Maneuver copyWith(void Function(Maneuver) updates) =>
      super.copyWith((message) => updates(message as Maneuver)) as Maneuver;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Maneuver create() => Maneuver._();
  @$core.override
  Maneuver createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Maneuver getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Maneuver>(create);
  static Maneuver? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get instruction => $_getSZ(0);
  @$pb.TagNumber(1)
  set instruction($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasInstruction() => $_has(0);
  @$pb.TagNumber(1)
  void clearInstruction() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.double get lengthMeters => $_getN(1);
  @$pb.TagNumber(2)
  set lengthMeters($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasLengthMeters() => $_has(1);
  @$pb.TagNumber(2)
  void clearLengthMeters() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.double get timeSeconds => $_getN(2);
  @$pb.TagNumber(3)
  set timeSeconds($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasTimeSeconds() => $_has(2);
  @$pb.TagNumber(3)
  void clearTimeSeconds() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.int get type => $_getIZ(3);
  @$pb.TagNumber(4)
  set type($core.int value) => $_setUnsignedInt32(3, value);
  @$pb.TagNumber(4)
  $core.bool hasType() => $_has(3);
  @$pb.TagNumber(4)
  void clearType() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.int get beginShapeIndex => $_getIZ(4);
  @$pb.TagNumber(5)
  set beginShapeIndex($core.int value) => $_setUnsignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasBeginShapeIndex() => $_has(4);
  @$pb.TagNumber(5)
  void clearBeginShapeIndex() => $_clearField(5);

  @$pb.TagNumber(6)
  $pb.PbList<$core.String> get streetNames => $_getList(5);

  /// Valhalla's spoken texts in the route's language, ready for speech
  /// output: the alert before the maneuver (verbal_transition_alert_instruction),
  /// the one at it (verbal_pre_transition_instruction) and the one after it
  /// (verbal_post_transition_instruction). Absent when Valhalla gives none.
  @$pb.TagNumber(7)
  $core.String get verbalAlert => $_getSZ(6);
  @$pb.TagNumber(7)
  set verbalAlert($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasVerbalAlert() => $_has(6);
  @$pb.TagNumber(7)
  void clearVerbalAlert() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.String get verbalPre => $_getSZ(7);
  @$pb.TagNumber(8)
  set verbalPre($core.String value) => $_setString(7, value);
  @$pb.TagNumber(8)
  $core.bool hasVerbalPre() => $_has(7);
  @$pb.TagNumber(8)
  void clearVerbalPre() => $_clearField(8);

  @$pb.TagNumber(9)
  $core.String get verbalPost => $_getSZ(8);
  @$pb.TagNumber(9)
  set verbalPost($core.String value) => $_setString(8, value);
  @$pb.TagNumber(9)
  $core.bool hasVerbalPost() => $_has(8);
  @$pb.TagNumber(9)
  void clearVerbalPost() => $_clearField(9);

  /// The lanes before the maneuver, left to right, as Valhalla gives them
  /// (turn_lanes, #159). Empty where the map knows no lanes. Which lane to
  /// light up is the display's rule, see Lane.
  @$pb.TagNumber(10)
  $pb.PbList<Lane> get lanes => $_getList(9);
}

/// One lane before a maneuver, raw from Valhalla. Each field is a bit mask of
/// arrows: 1 none, 2 through, 4 sharp left, 8 left, 16 slight left,
/// 32 slight right, 64 right, 128 sharp right, 256 U-turn, 512 merge left,
/// 1024 merge right; 0 = not set. Lanes without arrows are not sent.
class Lane extends $pb.GeneratedMessage {
  factory Lane({
    $core.int? directions,
    $core.int? valid,
    $core.int? active,
  }) {
    final result = create();
    if (directions != null) result.directions = directions;
    if (valid != null) result.valid = valid;
    if (active != null) result.active = active;
    return result;
  }

  Lane._();

  factory Lane.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Lane.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Lane',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'directions', fieldType: $pb.PbFieldType.OU3)
    ..aI(2, _omitFieldNames ? '' : 'valid', fieldType: $pb.PbFieldType.OU3)
    ..aI(3, _omitFieldNames ? '' : 'active', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Lane clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Lane copyWith(void Function(Lane) updates) =>
      super.copyWith((message) => updates(message as Lane)) as Lane;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Lane create() => Lane._();
  @$core.override
  Lane createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Lane getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Lane>(create);
  static Lane? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get directions => $_getIZ(0);
  @$pb.TagNumber(1)
  set directions($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasDirections() => $_has(0);
  @$pb.TagNumber(1)
  void clearDirections() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.int get valid => $_getIZ(1);
  @$pb.TagNumber(2)
  set valid($core.int value) => $_setUnsignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasValid() => $_has(1);
  @$pb.TagNumber(2)
  void clearValid() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get active => $_getIZ(2);
  @$pb.TagNumber(3)
  set active($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasActive() => $_has(2);
  @$pb.TagNumber(3)
  void clearActive() => $_clearField(3);
}

class PrepareAnnouncementsRequest extends $pb.GeneratedMessage {
  factory PrepareAnnouncementsRequest({
    $core.Iterable<$core.String>? texts,
  }) {
    final result = create();
    if (texts != null) result.texts.addAll(texts);
    return result;
  }

  PrepareAnnouncementsRequest._();

  factory PrepareAnnouncementsRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PrepareAnnouncementsRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PrepareAnnouncementsRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPS(1, _omitFieldNames ? '' : 'texts')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PrepareAnnouncementsRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PrepareAnnouncementsRequest copyWith(
          void Function(PrepareAnnouncementsRequest) updates) =>
      super.copyWith(
              (message) => updates(message as PrepareAnnouncementsRequest))
          as PrepareAnnouncementsRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PrepareAnnouncementsRequest create() =>
      PrepareAnnouncementsRequest._();
  @$core.override
  PrepareAnnouncementsRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PrepareAnnouncementsRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PrepareAnnouncementsRequest>(create);
  static PrepareAnnouncementsRequest? _defaultInstance;

  /// Spoken exactly as given; Announce finds them by the same text.
  @$pb.TagNumber(1)
  $pb.PbList<$core.String> get texts => $_getList(0);
}

class AnnounceRequest extends $pb.GeneratedMessage {
  factory AnnounceRequest({
    $core.String? text,
    AnnouncementPriority? priority,
  }) {
    final result = create();
    if (text != null) result.text = text;
    if (priority != null) result.priority = priority;
    return result;
  }

  AnnounceRequest._();

  factory AnnounceRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory AnnounceRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'AnnounceRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'text')
    ..aE<AnnouncementPriority>(2, _omitFieldNames ? '' : 'priority',
        enumValues: AnnouncementPriority.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AnnounceRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  AnnounceRequest copyWith(void Function(AnnounceRequest) updates) =>
      super.copyWith((message) => updates(message as AnnounceRequest))
          as AnnounceRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static AnnounceRequest create() => AnnounceRequest._();
  @$core.override
  AnnounceRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static AnnounceRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<AnnounceRequest>(create);
  static AnnounceRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get text => $_getSZ(0);
  @$pb.TagNumber(1)
  set text($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasText() => $_has(0);
  @$pb.TagNumber(1)
  void clearText() => $_clearField(1);

  @$pb.TagNumber(2)
  AnnouncementPriority get priority => $_getN(1);
  @$pb.TagNumber(2)
  set priority(AnnouncementPriority value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasPriority() => $_has(1);
  @$pb.TagNumber(2)
  void clearPriority() => $_clearField(2);
}

class VoiceSettings extends $pb.GeneratedMessage {
  factory VoiceSettings({
    $core.bool? available,
    $core.bool? enabled,
    $core.int? volumePercent,
    $core.String? voice,
    $core.int? musicUnderPercent,
    $core.bool? laneHints,
  }) {
    final result = create();
    if (available != null) result.available = available;
    if (enabled != null) result.enabled = enabled;
    if (volumePercent != null) result.volumePercent = volumePercent;
    if (voice != null) result.voice = voice;
    if (musicUnderPercent != null) result.musicUnderPercent = musicUnderPercent;
    if (laneHints != null) result.laneHints = laneHints;
    return result;
  }

  VoiceSettings._();

  factory VoiceSettings.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory VoiceSettings.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'VoiceSettings',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'available')
    ..aOB(2, _omitFieldNames ? '' : 'enabled')
    ..aI(3, _omitFieldNames ? '' : 'volumePercent',
        fieldType: $pb.PbFieldType.OU3)
    ..aOS(4, _omitFieldNames ? '' : 'voice')
    ..aI(5, _omitFieldNames ? '' : 'musicUnderPercent',
        fieldType: $pb.PbFieldType.OU3)
    ..aOB(6, _omitFieldNames ? '' : 'laneHints')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  VoiceSettings clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  VoiceSettings copyWith(void Function(VoiceSettings) updates) =>
      super.copyWith((message) => updates(message as VoiceSettings))
          as VoiceSettings;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static VoiceSettings create() => VoiceSettings._();
  @$core.override
  VoiceSettings createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static VoiceSettings getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<VoiceSettings>(create);
  static VoiceSettings? _defaultInstance;

  /// A voice is installed and loaded; without one the switch does nothing.
  @$pb.TagNumber(1)
  $core.bool get available => $_getBF(0);
  @$pb.TagNumber(1)
  set available($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAvailable() => $_has(0);
  @$pb.TagNumber(1)
  void clearAvailable() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.bool get enabled => $_getBF(1);
  @$pb.TagNumber(2)
  set enabled($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasEnabled() => $_has(1);
  @$pb.TagNumber(2)
  void clearEnabled() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get volumePercent => $_getIZ(2);
  @$pb.TagNumber(3)
  set volumePercent($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasVolumePercent() => $_has(2);
  @$pb.TagNumber(3)
  void clearVolumePercent() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get voice => $_getSZ(3);
  @$pb.TagNumber(4)
  set voice($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasVoice() => $_has(3);
  @$pb.TagNumber(4)
  void clearVoice() => $_clearField(4);

  /// The music's level while a sentence plays, 0-100 (100 = not turned down).
  /// Saved like the others; until set, [voice] music_under_percent.
  @$pb.TagNumber(5)
  $core.int get musicUnderPercent => $_getIZ(4);
  @$pb.TagNumber(5)
  set musicUnderPercent($core.int value) => $_setUnsignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasMusicUnderPercent() => $_has(4);
  @$pb.TagNumber(5)
  void clearMusicUnderPercent() => $_clearField(5);

  /// Spoken lane hints (#159): a sentence such as "Die rechten zwei Spuren
  /// benutzen." after the maneuver's advance notice, only where the map is
  /// clear about the lanes. Saved like the others; until set,
  /// [voice] lane_hints (on). Takes effect on the next route.
  @$pb.TagNumber(6)
  $core.bool get laneHints => $_getBF(5);
  @$pb.TagNumber(6)
  set laneHints($core.bool value) => $_setBool(5, value);
  @$pb.TagNumber(6)
  $core.bool hasLaneHints() => $_has(5);
  @$pb.TagNumber(6)
  void clearLaneHints() => $_clearField(6);
}

class SetVoiceSettingsRequest extends $pb.GeneratedMessage {
  factory SetVoiceSettingsRequest({
    $core.bool? enabled,
    $core.int? volumePercent,
    $core.int? musicUnderPercent,
    $core.bool? laneHints,
  }) {
    final result = create();
    if (enabled != null) result.enabled = enabled;
    if (volumePercent != null) result.volumePercent = volumePercent;
    if (musicUnderPercent != null) result.musicUnderPercent = musicUnderPercent;
    if (laneHints != null) result.laneHints = laneHints;
    return result;
  }

  SetVoiceSettingsRequest._();

  factory SetVoiceSettingsRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetVoiceSettingsRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetVoiceSettingsRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'enabled')
    ..aI(2, _omitFieldNames ? '' : 'volumePercent',
        fieldType: $pb.PbFieldType.OU3)
    ..aI(3, _omitFieldNames ? '' : 'musicUnderPercent',
        fieldType: $pb.PbFieldType.OU3)
    ..aOB(4, _omitFieldNames ? '' : 'laneHints')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetVoiceSettingsRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetVoiceSettingsRequest copyWith(
          void Function(SetVoiceSettingsRequest) updates) =>
      super.copyWith((message) => updates(message as SetVoiceSettingsRequest))
          as SetVoiceSettingsRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetVoiceSettingsRequest create() => SetVoiceSettingsRequest._();
  @$core.override
  SetVoiceSettingsRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetVoiceSettingsRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetVoiceSettingsRequest>(create);
  static SetVoiceSettingsRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get enabled => $_getBF(0);
  @$pb.TagNumber(1)
  set enabled($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEnabled() => $_has(0);
  @$pb.TagNumber(1)
  void clearEnabled() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.int get volumePercent => $_getIZ(1);
  @$pb.TagNumber(2)
  set volumePercent($core.int value) => $_setUnsignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasVolumePercent() => $_has(1);
  @$pb.TagNumber(2)
  void clearVolumePercent() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get musicUnderPercent => $_getIZ(2);
  @$pb.TagNumber(3)
  set musicUnderPercent($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasMusicUnderPercent() => $_has(2);
  @$pb.TagNumber(3)
  void clearMusicUnderPercent() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.bool get laneHints => $_getBF(3);
  @$pb.TagNumber(4)
  set laneHints($core.bool value) => $_setBool(3, value);
  @$pb.TagNumber(4)
  $core.bool hasLaneHints() => $_has(3);
  @$pb.TagNumber(4)
  void clearLaneHints() => $_clearField(4);
}

class Route extends $pb.GeneratedMessage {
  factory Route({
    $core.String? routeId,
    $core.Iterable<LatLon>? geometry,
    $core.double? distanceMeters,
    $core.double? durationSeconds,
    $core.Iterable<Maneuver>? maneuvers,
    $core.String? destinationName,
  }) {
    final result = create();
    if (routeId != null) result.routeId = routeId;
    if (geometry != null) result.geometry.addAll(geometry);
    if (distanceMeters != null) result.distanceMeters = distanceMeters;
    if (durationSeconds != null) result.durationSeconds = durationSeconds;
    if (maneuvers != null) result.maneuvers.addAll(maneuvers);
    if (destinationName != null) result.destinationName = destinationName;
    return result;
  }

  Route._();

  factory Route.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Route.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Route',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'routeId')
    ..pPM<LatLon>(2, _omitFieldNames ? '' : 'geometry',
        subBuilder: LatLon.create)
    ..aD(3, _omitFieldNames ? '' : 'distanceMeters')
    ..aD(4, _omitFieldNames ? '' : 'durationSeconds')
    ..pPM<Maneuver>(5, _omitFieldNames ? '' : 'maneuvers',
        subBuilder: Maneuver.create)
    ..aOS(6, _omitFieldNames ? '' : 'destinationName')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Route clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Route copyWith(void Function(Route) updates) =>
      super.copyWith((message) => updates(message as Route)) as Route;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Route create() => Route._();
  @$core.override
  Route createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Route getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Route>(create);
  static Route? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get routeId => $_getSZ(0);
  @$pb.TagNumber(1)
  set routeId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasRouteId() => $_has(0);
  @$pb.TagNumber(1)
  void clearRouteId() => $_clearField(1);

  @$pb.TagNumber(2)
  $pb.PbList<LatLon> get geometry => $_getList(1);

  @$pb.TagNumber(3)
  $core.double get distanceMeters => $_getN(2);
  @$pb.TagNumber(3)
  set distanceMeters($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasDistanceMeters() => $_has(2);
  @$pb.TagNumber(3)
  void clearDistanceMeters() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.double get durationSeconds => $_getN(3);
  @$pb.TagNumber(4)
  set durationSeconds($core.double value) => $_setDouble(3, value);
  @$pb.TagNumber(4)
  $core.bool hasDurationSeconds() => $_has(3);
  @$pb.TagNumber(4)
  void clearDurationSeconds() => $_clearField(4);

  @$pb.TagNumber(5)
  $pb.PbList<Maneuver> get maneuvers => $_getList(4);

  /// Where the route ends, for the search field; set on the replay route
  /// ([navigation] replay_destination_name, else street and locality from
  /// the names database), empty otherwise (#127).
  @$pb.TagNumber(6)
  $core.String get destinationName => $_getSZ(5);
  @$pb.TagNumber(6)
  set destinationName($core.String value) => $_setString(5, value);
  @$pb.TagNumber(6)
  $core.bool hasDestinationName() => $_has(5);
  @$pb.TagNumber(6)
  void clearDestinationName() => $_clearField(6);
}

class CameraSettings extends $pb.GeneratedMessage {
  factory CameraSettings({
    $core.String? device,
    CameraNorm? norm,
    $core.int? input,
    $core.int? width,
  }) {
    final result = create();
    if (device != null) result.device = device;
    if (norm != null) result.norm = norm;
    if (input != null) result.input = input;
    if (width != null) result.width = width;
    return result;
  }

  CameraSettings._();

  factory CameraSettings.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CameraSettings.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CameraSettings',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'device')
    ..aE<CameraNorm>(2, _omitFieldNames ? '' : 'norm',
        enumValues: CameraNorm.values)
    ..aI(3, _omitFieldNames ? '' : 'input', fieldType: $pb.PbFieldType.OU3)
    ..aI(4, _omitFieldNames ? '' : 'width', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CameraSettings clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CameraSettings copyWith(void Function(CameraSettings) updates) =>
      super.copyWith((message) => updates(message as CameraSettings))
          as CameraSettings;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CameraSettings create() => CameraSettings._();
  @$core.override
  CameraSettings createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CameraSettings getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<CameraSettings>(create);
  static CameraSettings? _defaultInstance;

  /// Video device, e.g. "/dev/video0".
  @$pb.TagNumber(1)
  $core.String get device => $_getSZ(0);
  @$pb.TagNumber(1)
  set device($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasDevice() => $_has(0);
  @$pb.TagNumber(1)
  void clearDevice() => $_clearField(1);

  @$pb.TagNumber(2)
  CameraNorm get norm => $_getN(1);
  @$pb.TagNumber(2)
  set norm(CameraNorm value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasNorm() => $_has(1);
  @$pb.TagNumber(2)
  void clearNorm() => $_clearField(2);

  /// Input of the grabber; on the STK1160 0-3 are composite 0-3, 4 S-Video.
  @$pb.TagNumber(3)
  $core.int get input => $_getIZ(2);
  @$pb.TagNumber(3)
  set input($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasInput() => $_has(2);
  @$pb.TagNumber(3)
  void clearInput() => $_clearField(3);

  /// Picture width from the grabber, 360 or 720. At 720 the STK1160 fills
  /// USB 2 and about two thirds of the frames come incomplete; 360 brings
  /// all 30 per second.
  @$pb.TagNumber(4)
  $core.int get width => $_getIZ(3);
  @$pb.TagNumber(4)
  set width($core.int value) => $_setUnsignedInt32(3, value);
  @$pb.TagNumber(4)
  $core.bool hasWidth() => $_has(3);
  @$pb.TagNumber(4)
  void clearWidth() => $_clearField(4);
}

class CameraDevice extends $pb.GeneratedMessage {
  factory CameraDevice({
    $core.String? path,
    $core.String? name,
    $core.String? driver,
  }) {
    final result = create();
    if (path != null) result.path = path;
    if (name != null) result.name = name;
    if (driver != null) result.driver = driver;
    return result;
  }

  CameraDevice._();

  factory CameraDevice.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory CameraDevice.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'CameraDevice',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'path')
    ..aOS(2, _omitFieldNames ? '' : 'name')
    ..aOS(3, _omitFieldNames ? '' : 'driver')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CameraDevice clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  CameraDevice copyWith(void Function(CameraDevice) updates) =>
      super.copyWith((message) => updates(message as CameraDevice))
          as CameraDevice;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static CameraDevice create() => CameraDevice._();
  @$core.override
  CameraDevice createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static CameraDevice getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<CameraDevice>(create);
  static CameraDevice? _defaultInstance;

  /// Device node, e.g. "/dev/video0".
  @$pb.TagNumber(1)
  $core.String get path => $_getSZ(0);
  @$pb.TagNumber(1)
  set path($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPath() => $_has(0);
  @$pb.TagNumber(1)
  void clearPath() => $_clearField(1);

  /// The driver's name for it, e.g. "stk1160".
  @$pb.TagNumber(2)
  $core.String get name => $_getSZ(1);
  @$pb.TagNumber(2)
  set name($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasName() => $_has(1);
  @$pb.TagNumber(2)
  void clearName() => $_clearField(2);

  /// The kernel driver bound to it, e.g. "stk1160" for the grabber or
  /// "uvcvideo" for a USB camera; empty when sysfs does not say. A USB camera
  /// takes neither norm, input nor width, so the UI can grey them out.
  @$pb.TagNumber(3)
  $core.String get driver => $_getSZ(2);
  @$pb.TagNumber(3)
  set driver($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasDriver() => $_has(2);
  @$pb.TagNumber(3)
  void clearDriver() => $_clearField(3);
}

class ListCameraDevicesResponse extends $pb.GeneratedMessage {
  factory ListCameraDevicesResponse({
    $core.Iterable<CameraDevice>? devices,
  }) {
    final result = create();
    if (devices != null) result.devices.addAll(devices);
    return result;
  }

  ListCameraDevicesResponse._();

  factory ListCameraDevicesResponse.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ListCameraDevicesResponse.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ListCameraDevicesResponse',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<CameraDevice>(1, _omitFieldNames ? '' : 'devices',
        subBuilder: CameraDevice.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ListCameraDevicesResponse clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ListCameraDevicesResponse copyWith(
          void Function(ListCameraDevicesResponse) updates) =>
      super.copyWith((message) => updates(message as ListCameraDevicesResponse))
          as ListCameraDevicesResponse;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ListCameraDevicesResponse create() => ListCameraDevicesResponse._();
  @$core.override
  ListCameraDevicesResponse createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ListCameraDevicesResponse getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ListCameraDevicesResponse>(create);
  static ListCameraDevicesResponse? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<CameraDevice> get devices => $_getList(0);
}

class Control extends $pb.GeneratedMessage {
  factory Control({
    $core.String? id,
    $core.String? name,
    ControlType? type,
    $core.int? min,
    $core.int? max,
  }) {
    final result = create();
    if (id != null) result.id = id;
    if (name != null) result.name = name;
    if (type != null) result.type = type;
    if (min != null) result.min = min;
    if (max != null) result.max = max;
    return result;
  }

  Control._();

  factory Control.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory Control.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Control',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'id')
    ..aOS(2, _omitFieldNames ? '' : 'name')
    ..aE<ControlType>(3, _omitFieldNames ? '' : 'type',
        enumValues: ControlType.values)
    ..aI(4, _omitFieldNames ? '' : 'min', fieldType: $pb.PbFieldType.OU3)
    ..aI(5, _omitFieldNames ? '' : 'max', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Control clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Control copyWith(void Function(Control) updates) =>
      super.copyWith((message) => updates(message as Control)) as Control;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static Control create() => Control._();
  @$core.override
  Control createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static Control getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Control>(create);
  static Control? _defaultInstance;

  /// Stable identifier from the configuration, e.g. "interior_light".
  @$pb.TagNumber(1)
  $core.String get id => $_getSZ(0);
  @$pb.TagNumber(1)
  set id($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasId() => $_has(0);
  @$pb.TagNumber(1)
  void clearId() => $_clearField(1);

  /// What the user named it in the configuration, e.g. "Innenlicht". Shown
  /// as it is, never translated.
  @$pb.TagNumber(2)
  $core.String get name => $_getSZ(1);
  @$pb.TagNumber(2)
  set name($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasName() => $_has(1);
  @$pb.TagNumber(2)
  void clearName() => $_clearField(2);

  @$pb.TagNumber(3)
  ControlType get type => $_getN(2);
  @$pb.TagNumber(3)
  set type(ControlType value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasType() => $_has(2);
  @$pb.TagNumber(3)
  void clearType() => $_clearField(3);

  /// Sliders only: the range of level, 0 to 100.
  @$pb.TagNumber(4)
  $core.int get min => $_getIZ(3);
  @$pb.TagNumber(4)
  set min($core.int value) => $_setUnsignedInt32(3, value);
  @$pb.TagNumber(4)
  $core.bool hasMin() => $_has(3);
  @$pb.TagNumber(4)
  void clearMin() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.int get max => $_getIZ(4);
  @$pb.TagNumber(5)
  set max($core.int value) => $_setUnsignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasMax() => $_has(4);
  @$pb.TagNumber(5)
  void clearMax() => $_clearField(5);
}

class ControlList extends $pb.GeneratedMessage {
  factory ControlList({
    $core.Iterable<Control>? controls,
  }) {
    final result = create();
    if (controls != null) result.controls.addAll(controls);
    return result;
  }

  ControlList._();

  factory ControlList.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ControlList.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ControlList',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<Control>(1, _omitFieldNames ? '' : 'controls',
        subBuilder: Control.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ControlList clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ControlList copyWith(void Function(ControlList) updates) =>
      super.copyWith((message) => updates(message as ControlList))
          as ControlList;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ControlList create() => ControlList._();
  @$core.override
  ControlList createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ControlList getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ControlList>(create);
  static ControlList? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<Control> get controls => $_getList(0);
}

enum ControlState_Value { on, level, notSet }

class ControlState extends $pb.GeneratedMessage {
  factory ControlState({
    $core.String? id,
    $core.bool? on,
    $core.int? level,
    $core.bool? available,
  }) {
    final result = create();
    if (id != null) result.id = id;
    if (on != null) result.on = on;
    if (level != null) result.level = level;
    if (available != null) result.available = available;
    return result;
  }

  ControlState._();

  factory ControlState.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ControlState.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static const $core.Map<$core.int, ControlState_Value>
      _ControlState_ValueByTag = {
    2: ControlState_Value.on,
    3: ControlState_Value.level,
    0: ControlState_Value.notSet
  };
  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ControlState',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..oo(0, [2, 3])
    ..aOS(1, _omitFieldNames ? '' : 'id')
    ..aOB(2, _omitFieldNames ? '' : 'on')
    ..aI(3, _omitFieldNames ? '' : 'level', fieldType: $pb.PbFieldType.OU3)
    ..aOB(4, _omitFieldNames ? '' : 'available')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ControlState clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ControlState copyWith(void Function(ControlState) updates) =>
      super.copyWith((message) => updates(message as ControlState))
          as ControlState;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ControlState create() => ControlState._();
  @$core.override
  ControlState createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ControlState getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ControlState>(create);
  static ControlState? _defaultInstance;

  @$pb.TagNumber(2)
  @$pb.TagNumber(3)
  ControlState_Value whichValue() => _ControlState_ValueByTag[$_whichOneof(0)]!;
  @$pb.TagNumber(2)
  @$pb.TagNumber(3)
  void clearValue() => $_clearField($_whichOneof(0));

  @$pb.TagNumber(1)
  $core.String get id => $_getSZ(0);
  @$pb.TagNumber(1)
  set id($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasId() => $_has(0);
  @$pb.TagNumber(1)
  void clearId() => $_clearField(1);

  /// SWITCH.
  @$pb.TagNumber(2)
  $core.bool get on => $_getBF(1);
  @$pb.TagNumber(2)
  set on($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasOn() => $_has(1);
  @$pb.TagNumber(2)
  void clearOn() => $_clearField(2);

  /// SLIDER, min..max.
  @$pb.TagNumber(3)
  $core.int get level => $_getIZ(2);
  @$pb.TagNumber(3)
  set level($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasLevel() => $_has(2);
  @$pb.TagNumber(3)
  void clearLevel() => $_clearField(3);

  /// False while the chip behind this control does not answer; the UI shows
  /// the control greyed out. The value is the last one that was set.
  @$pb.TagNumber(4)
  $core.bool get available => $_getBF(3);
  @$pb.TagNumber(4)
  set available($core.bool value) => $_setBool(3, value);
  @$pb.TagNumber(4)
  $core.bool hasAvailable() => $_has(3);
  @$pb.TagNumber(4)
  void clearAvailable() => $_clearField(4);
}

enum SetControlStateRequest_Value { on, level, notSet }

class SetControlStateRequest extends $pb.GeneratedMessage {
  factory SetControlStateRequest({
    $core.String? id,
    $core.bool? on,
    $core.int? level,
  }) {
    final result = create();
    if (id != null) result.id = id;
    if (on != null) result.on = on;
    if (level != null) result.level = level;
    return result;
  }

  SetControlStateRequest._();

  factory SetControlStateRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetControlStateRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static const $core.Map<$core.int, SetControlStateRequest_Value>
      _SetControlStateRequest_ValueByTag = {
    2: SetControlStateRequest_Value.on,
    3: SetControlStateRequest_Value.level,
    0: SetControlStateRequest_Value.notSet
  };
  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetControlStateRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..oo(0, [2, 3])
    ..aOS(1, _omitFieldNames ? '' : 'id')
    ..aOB(2, _omitFieldNames ? '' : 'on')
    ..aI(3, _omitFieldNames ? '' : 'level', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetControlStateRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetControlStateRequest copyWith(
          void Function(SetControlStateRequest) updates) =>
      super.copyWith((message) => updates(message as SetControlStateRequest))
          as SetControlStateRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetControlStateRequest create() => SetControlStateRequest._();
  @$core.override
  SetControlStateRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetControlStateRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetControlStateRequest>(create);
  static SetControlStateRequest? _defaultInstance;

  @$pb.TagNumber(2)
  @$pb.TagNumber(3)
  SetControlStateRequest_Value whichValue() =>
      _SetControlStateRequest_ValueByTag[$_whichOneof(0)]!;
  @$pb.TagNumber(2)
  @$pb.TagNumber(3)
  void clearValue() => $_clearField($_whichOneof(0));

  @$pb.TagNumber(1)
  $core.String get id => $_getSZ(0);
  @$pb.TagNumber(1)
  set id($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasId() => $_has(0);
  @$pb.TagNumber(1)
  void clearId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.bool get on => $_getBF(1);
  @$pb.TagNumber(2)
  set on($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasOn() => $_has(1);
  @$pb.TagNumber(2)
  void clearOn() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get level => $_getIZ(2);
  @$pb.TagNumber(3)
  set level($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasLevel() => $_has(2);
  @$pb.TagNumber(3)
  void clearLevel() => $_clearField(3);
}

class InstallSettingChoice extends $pb.GeneratedMessage {
  factory InstallSettingChoice({
    $core.String? value,
    $core.String? label,
  }) {
    final result = create();
    if (value != null) result.value = value;
    if (label != null) result.label = label;
    return result;
  }

  InstallSettingChoice._();

  factory InstallSettingChoice.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory InstallSettingChoice.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'InstallSettingChoice',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'value')
    ..aOS(2, _omitFieldNames ? '' : 'label')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSettingChoice clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSettingChoice copyWith(void Function(InstallSettingChoice) updates) =>
      super.copyWith((message) => updates(message as InstallSettingChoice))
          as InstallSettingChoice;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static InstallSettingChoice create() => InstallSettingChoice._();
  @$core.override
  InstallSettingChoice createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static InstallSettingChoice getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<InstallSettingChoice>(create);
  static InstallSettingChoice? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get value => $_getSZ(0);
  @$pb.TagNumber(1)
  set value($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasValue() => $_has(0);
  @$pb.TagNumber(1)
  void clearValue() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get label => $_getSZ(1);
  @$pb.TagNumber(2)
  set label($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasLabel() => $_has(1);
  @$pb.TagNumber(2)
  void clearLabel() => $_clearField(2);
}

class InstallSetting extends $pb.GeneratedMessage {
  factory InstallSetting({
    $core.String? key,
    $core.String? group,
    $core.String? label,
    $core.String? help,
    InstallSettingKind? kind,
    $fixnum.Int64? min,
    $fixnum.Int64? max,
    $core.String? unit,
    $core.int? maxLength,
    $core.Iterable<InstallSettingChoice>? choices,
    $core.String? defaultValue,
    $core.bool? optional,
    $core.String? value,
    $core.String? origin,
    $core.bool? restartPending,
  }) {
    final result = create();
    if (key != null) result.key = key;
    if (group != null) result.group = group;
    if (label != null) result.label = label;
    if (help != null) result.help = help;
    if (kind != null) result.kind = kind;
    if (min != null) result.min = min;
    if (max != null) result.max = max;
    if (unit != null) result.unit = unit;
    if (maxLength != null) result.maxLength = maxLength;
    if (choices != null) result.choices.addAll(choices);
    if (defaultValue != null) result.defaultValue = defaultValue;
    if (optional != null) result.optional = optional;
    if (value != null) result.value = value;
    if (origin != null) result.origin = origin;
    if (restartPending != null) result.restartPending = restartPending;
    return result;
  }

  InstallSetting._();

  factory InstallSetting.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory InstallSetting.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'InstallSetting',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'key')
    ..aOS(2, _omitFieldNames ? '' : 'group')
    ..aOS(3, _omitFieldNames ? '' : 'label')
    ..aOS(4, _omitFieldNames ? '' : 'help')
    ..aE<InstallSettingKind>(5, _omitFieldNames ? '' : 'kind',
        enumValues: InstallSettingKind.values)
    ..aInt64(6, _omitFieldNames ? '' : 'min')
    ..aInt64(7, _omitFieldNames ? '' : 'max')
    ..aOS(8, _omitFieldNames ? '' : 'unit')
    ..aI(9, _omitFieldNames ? '' : 'maxLength', fieldType: $pb.PbFieldType.OU3)
    ..pPM<InstallSettingChoice>(10, _omitFieldNames ? '' : 'choices',
        subBuilder: InstallSettingChoice.create)
    ..aOS(11, _omitFieldNames ? '' : 'defaultValue')
    ..aOB(12, _omitFieldNames ? '' : 'optional')
    ..aOS(13, _omitFieldNames ? '' : 'value')
    ..aOS(14, _omitFieldNames ? '' : 'origin')
    ..aOB(15, _omitFieldNames ? '' : 'restartPending')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSetting clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSetting copyWith(void Function(InstallSetting) updates) =>
      super.copyWith((message) => updates(message as InstallSetting))
          as InstallSetting;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static InstallSetting create() => InstallSetting._();
  @$core.override
  InstallSetting createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static InstallSetting getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<InstallSetting>(create);
  static InstallSetting? _defaultInstance;

  /// Dotted key as in the configuration file, e.g. "reverse_gear.gpio_line".
  @$pb.TagNumber(1)
  $core.String get key => $_getSZ(0);
  @$pb.TagNumber(1)
  set key($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasKey() => $_has(0);
  @$pb.TagNumber(1)
  void clearKey() => $_clearField(1);

  /// Heading, label and help text for the page, in the requested language.
  @$pb.TagNumber(2)
  $core.String get group => $_getSZ(1);
  @$pb.TagNumber(2)
  set group($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasGroup() => $_has(1);
  @$pb.TagNumber(2)
  void clearGroup() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get label => $_getSZ(2);
  @$pb.TagNumber(3)
  set label($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasLabel() => $_has(2);
  @$pb.TagNumber(3)
  void clearLabel() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get help => $_getSZ(3);
  @$pb.TagNumber(4)
  set help($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasHelp() => $_has(3);
  @$pb.TagNumber(4)
  void clearHelp() => $_clearField(4);

  @$pb.TagNumber(5)
  InstallSettingKind get kind => $_getN(4);
  @$pb.TagNumber(5)
  set kind(InstallSettingKind value) => $_setField(5, value);
  @$pb.TagNumber(5)
  $core.bool hasKind() => $_has(4);
  @$pb.TagNumber(5)
  void clearKind() => $_clearField(5);

  @$pb.TagNumber(6)
  $fixnum.Int64 get min => $_getI64(5);
  @$pb.TagNumber(6)
  set min($fixnum.Int64 value) => $_setInt64(5, value);
  @$pb.TagNumber(6)
  $core.bool hasMin() => $_has(5);
  @$pb.TagNumber(6)
  void clearMin() => $_clearField(6);

  @$pb.TagNumber(7)
  $fixnum.Int64 get max => $_getI64(6);
  @$pb.TagNumber(7)
  set max($fixnum.Int64 value) => $_setInt64(6, value);
  @$pb.TagNumber(7)
  $core.bool hasMax() => $_has(6);
  @$pb.TagNumber(7)
  void clearMax() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.String get unit => $_getSZ(7);
  @$pb.TagNumber(8)
  set unit($core.String value) => $_setString(7, value);
  @$pb.TagNumber(8)
  $core.bool hasUnit() => $_has(7);
  @$pb.TagNumber(8)
  void clearUnit() => $_clearField(8);

  @$pb.TagNumber(9)
  $core.int get maxLength => $_getIZ(8);
  @$pb.TagNumber(9)
  set maxLength($core.int value) => $_setUnsignedInt32(8, value);
  @$pb.TagNumber(9)
  $core.bool hasMaxLength() => $_has(8);
  @$pb.TagNumber(9)
  void clearMaxLength() => $_clearField(9);

  @$pb.TagNumber(10)
  $pb.PbList<InstallSettingChoice> get choices => $_getList(9);

  /// What applies without any file setting it; empty when it is then unset.
  @$pb.TagNumber(11)
  $core.String get defaultValue => $_getSZ(10);
  @$pb.TagNumber(11)
  set defaultValue($core.String value) => $_setString(10, value);
  @$pb.TagNumber(11)
  $core.bool hasDefaultValue() => $_has(10);
  @$pb.TagNumber(11)
  void clearDefaultValue() => $_clearField(11);

  /// May be unset: resetting it leaves it empty.
  @$pb.TagNumber(12)
  $core.bool get optional => $_getBF(11);
  @$pb.TagNumber(12)
  set optional($core.bool value) => $_setBool(11, value);
  @$pb.TagNumber(12)
  $core.bool hasOptional() => $_has(11);
  @$pb.TagNumber(12)
  void clearOptional() => $_clearField(12);

  /// What the configuration files say, as text; the default when none does.
  @$pb.TagNumber(13)
  $core.String get value => $_getSZ(12);
  @$pb.TagNumber(13)
  set value($core.String value) => $_setString(12, value);
  @$pb.TagNumber(13)
  $core.bool hasValue() => $_has(12);
  @$pb.TagNumber(13)
  void clearValue() => $_clearField(13);

  /// The file that sets the value; empty for the default.
  @$pb.TagNumber(14)
  $core.String get origin => $_getSZ(13);
  @$pb.TagNumber(14)
  set origin($core.String value) => $_setString(13, value);
  @$pb.TagNumber(14)
  $core.bool hasOrigin() => $_has(13);
  @$pb.TagNumber(14)
  void clearOrigin() => $_clearField(14);

  /// value differs from what the running backend uses.
  @$pb.TagNumber(15)
  $core.bool get restartPending => $_getBF(14);
  @$pb.TagNumber(15)
  set restartPending($core.bool value) => $_setBool(14, value);
  @$pb.TagNumber(15)
  $core.bool hasRestartPending() => $_has(14);
  @$pb.TagNumber(15)
  void clearRestartPending() => $_clearField(15);
}

class InstallSettings extends $pb.GeneratedMessage {
  factory InstallSettings({
    $core.Iterable<InstallSetting>? settings,
    $core.bool? restartRequired,
    $core.String? uiDropInError,
    $core.String? uiDropInPath,
    $core.Iterable<ConfigProblem>? configProblems,
    $core.bool? safeMode,
  }) {
    final result = create();
    if (settings != null) result.settings.addAll(settings);
    if (restartRequired != null) result.restartRequired = restartRequired;
    if (uiDropInError != null) result.uiDropInError = uiDropInError;
    if (uiDropInPath != null) result.uiDropInPath = uiDropInPath;
    if (configProblems != null) result.configProblems.addAll(configProblems);
    if (safeMode != null) result.safeMode = safeMode;
    return result;
  }

  InstallSettings._();

  factory InstallSettings.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory InstallSettings.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'InstallSettings',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<InstallSetting>(1, _omitFieldNames ? '' : 'settings',
        subBuilder: InstallSetting.create)
    ..aOB(2, _omitFieldNames ? '' : 'restartRequired')
    ..aOS(3, _omitFieldNames ? '' : 'uiDropInError')
    ..aOS(4, _omitFieldNames ? '' : 'uiDropInPath')
    ..pPM<ConfigProblem>(5, _omitFieldNames ? '' : 'configProblems',
        subBuilder: ConfigProblem.create)
    ..aOB(6, _omitFieldNames ? '' : 'safeMode')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSettings clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSettings copyWith(void Function(InstallSettings) updates) =>
      super.copyWith((message) => updates(message as InstallSettings))
          as InstallSettings;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static InstallSettings create() => InstallSettings._();
  @$core.override
  InstallSettings createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static InstallSettings getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<InstallSettings>(create);
  static InstallSettings? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<InstallSetting> get settings => $_getList(0);

  /// Some value waits for the backend to start again.
  @$pb.TagNumber(2)
  $core.bool get restartRequired => $_getBF(1);
  @$pb.TagNumber(2)
  set restartRequired($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasRestartRequired() => $_has(1);
  @$pb.TagNumber(2)
  void clearRestartRequired() => $_clearField(2);

  /// Set when the backend left out 99-ui.toml at start because the
  /// configuration was invalid with it; the values before it are active.
  @$pb.TagNumber(3)
  $core.String get uiDropInError => $_getSZ(2);
  @$pb.TagNumber(3)
  set uiDropInError($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasUiDropInError() => $_has(2);
  @$pb.TagNumber(3)
  void clearUiDropInError() => $_clearField(3);

  /// Where the page's values are written.
  @$pb.TagNumber(4)
  $core.String get uiDropInPath => $_getSZ(3);
  @$pb.TagNumber(4)
  set uiDropInPath($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasUiDropInPath() => $_has(3);
  @$pb.TagNumber(4)
  void clearUiDropInPath() => $_clearField(4);

  /// Every configuration file the backend left out at start because it could
  /// not be read or made the configuration invalid (#410), 99-ui.toml
  /// included. Empty when all were used.
  @$pb.TagNumber(5)
  $pb.PbList<ConfigProblem> get configProblems => $_getList(4);

  /// config.toml itself could not be used: the backend runs on its built-in
  /// defaults with the drop-ins over them (#410).
  @$pb.TagNumber(6)
  $core.bool get safeMode => $_getBF(5);
  @$pb.TagNumber(6)
  set safeMode($core.bool value) => $_setBool(5, value);
  @$pb.TagNumber(6)
  $core.bool hasSafeMode() => $_has(5);
  @$pb.TagNumber(6)
  void clearSafeMode() => $_clearField(6);
}

/// A configuration file left out at start, and why (#410).
class ConfigProblem extends $pb.GeneratedMessage {
  factory ConfigProblem({
    $core.String? file,
    $core.String? error,
  }) {
    final result = create();
    if (file != null) result.file = file;
    if (error != null) result.error = error;
    return result;
  }

  ConfigProblem._();

  factory ConfigProblem.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ConfigProblem.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ConfigProblem',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'file')
    ..aOS(2, _omitFieldNames ? '' : 'error')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ConfigProblem clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ConfigProblem copyWith(void Function(ConfigProblem) updates) =>
      super.copyWith((message) => updates(message as ConfigProblem))
          as ConfigProblem;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ConfigProblem create() => ConfigProblem._();
  @$core.override
  ConfigProblem createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ConfigProblem getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ConfigProblem>(create);
  static ConfigProblem? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get file => $_getSZ(0);
  @$pb.TagNumber(1)
  set file($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasFile() => $_has(0);
  @$pb.TagNumber(1)
  void clearFile() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get error => $_getSZ(1);
  @$pb.TagNumber(2)
  set error($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasError() => $_has(1);
  @$pb.TagNumber(2)
  void clearError() => $_clearField(2);
}

enum InstallSettingChange_Change { value, reset, notSet }

class InstallSettingChange extends $pb.GeneratedMessage {
  factory InstallSettingChange({
    $core.String? key,
    $core.String? value,
    $core.bool? reset,
  }) {
    final result = create();
    if (key != null) result.key = key;
    if (value != null) result.value = value;
    if (reset != null) result.reset = reset;
    return result;
  }

  InstallSettingChange._();

  factory InstallSettingChange.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory InstallSettingChange.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static const $core.Map<$core.int, InstallSettingChange_Change>
      _InstallSettingChange_ChangeByTag = {
    2: InstallSettingChange_Change.value,
    3: InstallSettingChange_Change.reset,
    0: InstallSettingChange_Change.notSet
  };
  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'InstallSettingChange',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..oo(0, [2, 3])
    ..aOS(1, _omitFieldNames ? '' : 'key')
    ..aOS(2, _omitFieldNames ? '' : 'value')
    ..aOB(3, _omitFieldNames ? '' : 'reset')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSettingChange clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InstallSettingChange copyWith(void Function(InstallSettingChange) updates) =>
      super.copyWith((message) => updates(message as InstallSettingChange))
          as InstallSettingChange;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static InstallSettingChange create() => InstallSettingChange._();
  @$core.override
  InstallSettingChange createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static InstallSettingChange getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<InstallSettingChange>(create);
  static InstallSettingChange? _defaultInstance;

  @$pb.TagNumber(2)
  @$pb.TagNumber(3)
  InstallSettingChange_Change whichChange() =>
      _InstallSettingChange_ChangeByTag[$_whichOneof(0)]!;
  @$pb.TagNumber(2)
  @$pb.TagNumber(3)
  void clearChange() => $_clearField($_whichOneof(0));

  @$pb.TagNumber(1)
  $core.String get key => $_getSZ(0);
  @$pb.TagNumber(1)
  set key($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasKey() => $_has(0);
  @$pb.TagNumber(1)
  void clearKey() => $_clearField(1);

  /// The new value as text, as InstallSetting.value shows it.
  @$pb.TagNumber(2)
  $core.String get value => $_getSZ(1);
  @$pb.TagNumber(2)
  set value($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasValue() => $_has(1);
  @$pb.TagNumber(2)
  void clearValue() => $_clearField(2);

  /// Remove the value from the page's file: the other files or the
  /// default apply again.
  @$pb.TagNumber(3)
  $core.bool get reset => $_getBF(2);
  @$pb.TagNumber(3)
  set reset($core.bool value) => $_setBool(2, value);
  @$pb.TagNumber(3)
  $core.bool hasReset() => $_has(2);
  @$pb.TagNumber(3)
  void clearReset() => $_clearField(3);
}

class GetInstallSettingsRequest extends $pb.GeneratedMessage {
  factory GetInstallSettingsRequest({
    $core.String? language,
  }) {
    final result = create();
    if (language != null) result.language = language;
    return result;
  }

  GetInstallSettingsRequest._();

  factory GetInstallSettingsRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory GetInstallSettingsRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'GetInstallSettingsRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'language')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetInstallSettingsRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  GetInstallSettingsRequest copyWith(
          void Function(GetInstallSettingsRequest) updates) =>
      super.copyWith((message) => updates(message as GetInstallSettingsRequest))
          as GetInstallSettingsRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static GetInstallSettingsRequest create() => GetInstallSettingsRequest._();
  @$core.override
  GetInstallSettingsRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static GetInstallSettingsRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<GetInstallSettingsRequest>(create);
  static GetInstallSettingsRequest? _defaultInstance;

  /// Language of the interface, e.g. "en" or "en-US" (only the first part
  /// counts). Empty or unknown: German. Replaces Empty, which sent nothing,
  /// so older clients still get German.
  @$pb.TagNumber(1)
  $core.String get language => $_getSZ(0);
  @$pb.TagNumber(1)
  set language($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasLanguage() => $_has(0);
  @$pb.TagNumber(1)
  void clearLanguage() => $_clearField(1);
}

class SaveInstallSettingsRequest extends $pb.GeneratedMessage {
  factory SaveInstallSettingsRequest({
    $core.String? password,
    $core.Iterable<InstallSettingChange>? changes,
    $core.String? language,
  }) {
    final result = create();
    if (password != null) result.password = password;
    if (changes != null) result.changes.addAll(changes);
    if (language != null) result.language = language;
    return result;
  }

  SaveInstallSettingsRequest._();

  factory SaveInstallSettingsRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SaveInstallSettingsRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SaveInstallSettingsRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'password')
    ..pPM<InstallSettingChange>(2, _omitFieldNames ? '' : 'changes',
        subBuilder: InstallSettingChange.create)
    ..aOS(3, _omitFieldNames ? '' : 'language')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SaveInstallSettingsRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SaveInstallSettingsRequest copyWith(
          void Function(SaveInstallSettingsRequest) updates) =>
      super.copyWith(
              (message) => updates(message as SaveInstallSettingsRequest))
          as SaveInstallSettingsRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SaveInstallSettingsRequest create() => SaveInstallSettingsRequest._();
  @$core.override
  SaveInstallSettingsRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SaveInstallSettingsRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SaveInstallSettingsRequest>(create);
  static SaveInstallSettingsRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get password => $_getSZ(0);
  @$pb.TagNumber(1)
  set password($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPassword() => $_has(0);
  @$pb.TagNumber(1)
  void clearPassword() => $_clearField(1);

  @$pb.TagNumber(2)
  $pb.PbList<InstallSettingChange> get changes => $_getList(1);

  /// Language of the texts in the answer, as in GetInstallSettingsRequest.
  /// Error messages of the configuration check stay as they are.
  @$pb.TagNumber(3)
  $core.String get language => $_getSZ(2);
  @$pb.TagNumber(3)
  set language($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasLanguage() => $_has(2);
  @$pb.TagNumber(3)
  void clearLanguage() => $_clearField(3);
}

class BluetoothStatus extends $pb.GeneratedMessage {
  factory BluetoothStatus({
    $core.bool? enabled,
    $core.bool? available,
    $core.int? pairingSecondsLeft,
    $core.String? connectedDevice,
  }) {
    final result = create();
    if (enabled != null) result.enabled = enabled;
    if (available != null) result.available = available;
    if (pairingSecondsLeft != null)
      result.pairingSecondsLeft = pairingSecondsLeft;
    if (connectedDevice != null) result.connectedDevice = connectedDevice;
    return result;
  }

  BluetoothStatus._();

  factory BluetoothStatus.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory BluetoothStatus.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'BluetoothStatus',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'enabled')
    ..aOB(2, _omitFieldNames ? '' : 'available')
    ..aI(3, _omitFieldNames ? '' : 'pairingSecondsLeft',
        fieldType: $pb.PbFieldType.OU3)
    ..aOS(4, _omitFieldNames ? '' : 'connectedDevice')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BluetoothStatus clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BluetoothStatus copyWith(void Function(BluetoothStatus) updates) =>
      super.copyWith((message) => updates(message as BluetoothStatus))
          as BluetoothStatus;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static BluetoothStatus create() => BluetoothStatus._();
  @$core.override
  BluetoothStatus createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static BluetoothStatus getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<BluetoothStatus>(create);
  static BluetoothStatus? _defaultInstance;

  /// Switched on (saved, else [bluetooth] enabled).
  @$pb.TagNumber(1)
  $core.bool get enabled => $_getBF(0);
  @$pb.TagNumber(1)
  set enabled($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEnabled() => $_has(0);
  @$pb.TagNumber(1)
  void clearEnabled() => $_clearField(1);

  /// An adapter is there and bluetoothd answers.
  @$pb.TagNumber(2)
  $core.bool get available => $_getBF(1);
  @$pb.TagNumber(2)
  set available($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasAvailable() => $_has(1);
  @$pb.TagNumber(2)
  void clearAvailable() => $_clearField(2);

  /// 0 while the pairing window is closed.
  @$pb.TagNumber(3)
  $core.int get pairingSecondsLeft => $_getIZ(2);
  @$pb.TagNumber(3)
  set pairingSecondsLeft($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPairingSecondsLeft() => $_has(2);
  @$pb.TagNumber(3)
  void clearPairingSecondsLeft() => $_clearField(3);

  /// Name of the phone connected now, empty without one.
  @$pb.TagNumber(4)
  $core.String get connectedDevice => $_getSZ(3);
  @$pb.TagNumber(4)
  set connectedDevice($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasConnectedDevice() => $_has(3);
  @$pb.TagNumber(4)
  void clearConnectedDevice() => $_clearField(4);
}

class SetBluetoothEnabledRequest extends $pb.GeneratedMessage {
  factory SetBluetoothEnabledRequest({
    $core.bool? enabled,
  }) {
    final result = create();
    if (enabled != null) result.enabled = enabled;
    return result;
  }

  SetBluetoothEnabledRequest._();

  factory SetBluetoothEnabledRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SetBluetoothEnabledRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SetBluetoothEnabledRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'enabled')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetBluetoothEnabledRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SetBluetoothEnabledRequest copyWith(
          void Function(SetBluetoothEnabledRequest) updates) =>
      super.copyWith(
              (message) => updates(message as SetBluetoothEnabledRequest))
          as SetBluetoothEnabledRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SetBluetoothEnabledRequest create() => SetBluetoothEnabledRequest._();
  @$core.override
  SetBluetoothEnabledRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SetBluetoothEnabledRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SetBluetoothEnabledRequest>(create);
  static SetBluetoothEnabledRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get enabled => $_getBF(0);
  @$pb.TagNumber(1)
  set enabled($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEnabled() => $_has(0);
  @$pb.TagNumber(1)
  void clearEnabled() => $_clearField(1);
}

class ConfirmPairingRequest extends $pb.GeneratedMessage {
  factory ConfirmPairingRequest({
    $core.bool? accept,
  }) {
    final result = create();
    if (accept != null) result.accept = accept;
    return result;
  }

  ConfirmPairingRequest._();

  factory ConfirmPairingRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ConfirmPairingRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ConfirmPairingRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOB(1, _omitFieldNames ? '' : 'accept')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ConfirmPairingRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ConfirmPairingRequest copyWith(
          void Function(ConfirmPairingRequest) updates) =>
      super.copyWith((message) => updates(message as ConfirmPairingRequest))
          as ConfirmPairingRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ConfirmPairingRequest create() => ConfirmPairingRequest._();
  @$core.override
  ConfirmPairingRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ConfirmPairingRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ConfirmPairingRequest>(create);
  static ConfirmPairingRequest? _defaultInstance;

  @$pb.TagNumber(1)
  $core.bool get accept => $_getBF(0);
  @$pb.TagNumber(1)
  set accept($core.bool value) => $_setBool(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAccept() => $_has(0);
  @$pb.TagNumber(1)
  void clearAccept() => $_clearField(1);
}

class RemovePairedDeviceRequest extends $pb.GeneratedMessage {
  factory RemovePairedDeviceRequest({
    $core.String? address,
  }) {
    final result = create();
    if (address != null) result.address = address;
    return result;
  }

  RemovePairedDeviceRequest._();

  factory RemovePairedDeviceRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory RemovePairedDeviceRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'RemovePairedDeviceRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'address')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RemovePairedDeviceRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RemovePairedDeviceRequest copyWith(
          void Function(RemovePairedDeviceRequest) updates) =>
      super.copyWith((message) => updates(message as RemovePairedDeviceRequest))
          as RemovePairedDeviceRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static RemovePairedDeviceRequest create() => RemovePairedDeviceRequest._();
  @$core.override
  RemovePairedDeviceRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static RemovePairedDeviceRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<RemovePairedDeviceRequest>(create);
  static RemovePairedDeviceRequest? _defaultInstance;

  /// AA:BB:CC:DD:EE:FF, as ListPairedDevices gives it.
  @$pb.TagNumber(1)
  $core.String get address => $_getSZ(0);
  @$pb.TagNumber(1)
  set address($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAddress() => $_has(0);
  @$pb.TagNumber(1)
  void clearAddress() => $_clearField(1);
}

class BluetoothDevice extends $pb.GeneratedMessage {
  factory BluetoothDevice({
    $core.String? address,
    $core.String? name,
    $core.bool? connected,
  }) {
    final result = create();
    if (address != null) result.address = address;
    if (name != null) result.name = name;
    if (connected != null) result.connected = connected;
    return result;
  }

  BluetoothDevice._();

  factory BluetoothDevice.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory BluetoothDevice.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'BluetoothDevice',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'address')
    ..aOS(2, _omitFieldNames ? '' : 'name')
    ..aOB(3, _omitFieldNames ? '' : 'connected')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BluetoothDevice clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BluetoothDevice copyWith(void Function(BluetoothDevice) updates) =>
      super.copyWith((message) => updates(message as BluetoothDevice))
          as BluetoothDevice;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static BluetoothDevice create() => BluetoothDevice._();
  @$core.override
  BluetoothDevice createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static BluetoothDevice getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<BluetoothDevice>(create);
  static BluetoothDevice? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get address => $_getSZ(0);
  @$pb.TagNumber(1)
  set address($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAddress() => $_has(0);
  @$pb.TagNumber(1)
  void clearAddress() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get name => $_getSZ(1);
  @$pb.TagNumber(2)
  set name($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasName() => $_has(1);
  @$pb.TagNumber(2)
  void clearName() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.bool get connected => $_getBF(2);
  @$pb.TagNumber(3)
  set connected($core.bool value) => $_setBool(2, value);
  @$pb.TagNumber(3)
  $core.bool hasConnected() => $_has(2);
  @$pb.TagNumber(3)
  void clearConnected() => $_clearField(3);
}

class PairedDevices extends $pb.GeneratedMessage {
  factory PairedDevices({
    $core.Iterable<BluetoothDevice>? devices,
    $core.int? maxDevices,
  }) {
    final result = create();
    if (devices != null) result.devices.addAll(devices);
    if (maxDevices != null) result.maxDevices = maxDevices;
    return result;
  }

  PairedDevices._();

  factory PairedDevices.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PairedDevices.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PairedDevices',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..pPM<BluetoothDevice>(1, _omitFieldNames ? '' : 'devices',
        subBuilder: BluetoothDevice.create)
    ..aI(2, _omitFieldNames ? '' : 'maxDevices', fieldType: $pb.PbFieldType.OU3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PairedDevices clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PairedDevices copyWith(void Function(PairedDevices) updates) =>
      super.copyWith((message) => updates(message as PairedDevices))
          as PairedDevices;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PairedDevices create() => PairedDevices._();
  @$core.override
  PairedDevices createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PairedDevices getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PairedDevices>(create);
  static PairedDevices? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<BluetoothDevice> get devices => $_getList(0);

  /// [bluetooth] max_paired_devices.
  @$pb.TagNumber(2)
  $core.int get maxDevices => $_getIZ(1);
  @$pb.TagNumber(2)
  set maxDevices($core.int value) => $_setUnsignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMaxDevices() => $_has(1);
  @$pb.TagNumber(2)
  void clearMaxDevices() => $_clearField(2);
}

class BluetoothEvent extends $pb.GeneratedMessage {
  factory BluetoothEvent({
    BluetoothEventType? event,
    BluetoothStatus? status,
    $core.int? seconds,
    $core.String? passkey,
    $core.String? device,
    PairingFailure? failure,
    PhoneTrack? track,
  }) {
    final result = create();
    if (event != null) result.event = event;
    if (status != null) result.status = status;
    if (seconds != null) result.seconds = seconds;
    if (passkey != null) result.passkey = passkey;
    if (device != null) result.device = device;
    if (failure != null) result.failure = failure;
    if (track != null) result.track = track;
    return result;
  }

  BluetoothEvent._();

  factory BluetoothEvent.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory BluetoothEvent.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'BluetoothEvent',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<BluetoothEventType>(1, _omitFieldNames ? '' : 'event',
        enumValues: BluetoothEventType.values)
    ..aOM<BluetoothStatus>(2, _omitFieldNames ? '' : 'status',
        subBuilder: BluetoothStatus.create)
    ..aI(3, _omitFieldNames ? '' : 'seconds', fieldType: $pb.PbFieldType.OU3)
    ..aOS(4, _omitFieldNames ? '' : 'passkey')
    ..aOS(5, _omitFieldNames ? '' : 'device')
    ..aE<PairingFailure>(6, _omitFieldNames ? '' : 'failure',
        enumValues: PairingFailure.values)
    ..aOM<PhoneTrack>(7, _omitFieldNames ? '' : 'track',
        subBuilder: PhoneTrack.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BluetoothEvent clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BluetoothEvent copyWith(void Function(BluetoothEvent) updates) =>
      super.copyWith((message) => updates(message as BluetoothEvent))
          as BluetoothEvent;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static BluetoothEvent create() => BluetoothEvent._();
  @$core.override
  BluetoothEvent createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static BluetoothEvent getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<BluetoothEvent>(create);
  static BluetoothEvent? _defaultInstance;

  @$pb.TagNumber(1)
  BluetoothEventType get event => $_getN(0);
  @$pb.TagNumber(1)
  set event(BluetoothEventType value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasEvent() => $_has(0);
  @$pb.TagNumber(1)
  void clearEvent() => $_clearField(1);

  /// The status after the event.
  @$pb.TagNumber(2)
  BluetoothStatus get status => $_getN(1);
  @$pb.TagNumber(2)
  set status(BluetoothStatus value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasStatus() => $_has(1);
  @$pb.TagNumber(2)
  void clearStatus() => $_clearField(2);
  @$pb.TagNumber(2)
  BluetoothStatus ensureStatus() => $_ensure(1);

  @$pb.TagNumber(3)
  $core.int get seconds => $_getIZ(2);
  @$pb.TagNumber(3)
  set seconds($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasSeconds() => $_has(2);
  @$pb.TagNumber(3)
  void clearSeconds() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get passkey => $_getSZ(3);
  @$pb.TagNumber(4)
  set passkey($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasPasskey() => $_has(3);
  @$pb.TagNumber(4)
  void clearPasskey() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.String get device => $_getSZ(4);
  @$pb.TagNumber(5)
  set device($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasDevice() => $_has(4);
  @$pb.TagNumber(5)
  void clearDevice() => $_clearField(5);

  @$pb.TagNumber(6)
  PairingFailure get failure => $_getN(5);
  @$pb.TagNumber(6)
  set failure(PairingFailure value) => $_setField(6, value);
  @$pb.TagNumber(6)
  $core.bool hasFailure() => $_has(5);
  @$pb.TagNumber(6)
  void clearFailure() => $_clearField(6);

  @$pb.TagNumber(7)
  PhoneTrack get track => $_getN(6);
  @$pb.TagNumber(7)
  set track(PhoneTrack value) => $_setField(7, value);
  @$pb.TagNumber(7)
  $core.bool hasTrack() => $_has(6);
  @$pb.TagNumber(7)
  void clearTrack() => $_clearField(7);
  @$pb.TagNumber(7)
  PhoneTrack ensureTrack() => $_ensure(6);
}

class ControlPhoneRequest extends $pb.GeneratedMessage {
  factory ControlPhoneRequest({
    PhoneCommand? command,
  }) {
    final result = create();
    if (command != null) result.command = command;
    return result;
  }

  ControlPhoneRequest._();

  factory ControlPhoneRequest.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ControlPhoneRequest.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ControlPhoneRequest',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aE<PhoneCommand>(1, _omitFieldNames ? '' : 'command',
        enumValues: PhoneCommand.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ControlPhoneRequest clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ControlPhoneRequest copyWith(void Function(ControlPhoneRequest) updates) =>
      super.copyWith((message) => updates(message as ControlPhoneRequest))
          as ControlPhoneRequest;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ControlPhoneRequest create() => ControlPhoneRequest._();
  @$core.override
  ControlPhoneRequest createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ControlPhoneRequest getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ControlPhoneRequest>(create);
  static ControlPhoneRequest? _defaultInstance;

  @$pb.TagNumber(1)
  PhoneCommand get command => $_getN(0);
  @$pb.TagNumber(1)
  set command(PhoneCommand value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasCommand() => $_has(0);
  @$pb.TagNumber(1)
  void clearCommand() => $_clearField(1);
}

class PhoneTrack extends $pb.GeneratedMessage {
  factory PhoneTrack({
    $core.String? address,
    $core.String? title,
    $core.String? artist,
    $core.String? album,
    $core.int? durationMs,
    $core.int? positionMs,
    $core.String? status,
  }) {
    final result = create();
    if (address != null) result.address = address;
    if (title != null) result.title = title;
    if (artist != null) result.artist = artist;
    if (album != null) result.album = album;
    if (durationMs != null) result.durationMs = durationMs;
    if (positionMs != null) result.positionMs = positionMs;
    if (status != null) result.status = status;
    return result;
  }

  PhoneTrack._();

  factory PhoneTrack.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory PhoneTrack.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PhoneTrack',
      package: const $pb.PackageName(_omitMessageNames ? '' : 'carnine'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'address')
    ..aOS(2, _omitFieldNames ? '' : 'title')
    ..aOS(3, _omitFieldNames ? '' : 'artist')
    ..aOS(4, _omitFieldNames ? '' : 'album')
    ..aI(5, _omitFieldNames ? '' : 'durationMs', fieldType: $pb.PbFieldType.OU3)
    ..aI(6, _omitFieldNames ? '' : 'positionMs', fieldType: $pb.PbFieldType.OU3)
    ..aOS(7, _omitFieldNames ? '' : 'status')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PhoneTrack clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PhoneTrack copyWith(void Function(PhoneTrack) updates) =>
      super.copyWith((message) => updates(message as PhoneTrack)) as PhoneTrack;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static PhoneTrack create() => PhoneTrack._();
  @$core.override
  PhoneTrack createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static PhoneTrack getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PhoneTrack>(create);
  static PhoneTrack? _defaultInstance;

  /// The phone's address; empty without a phone.
  @$pb.TagNumber(1)
  $core.String get address => $_getSZ(0);
  @$pb.TagNumber(1)
  set address($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAddress() => $_has(0);
  @$pb.TagNumber(1)
  void clearAddress() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get title => $_getSZ(1);
  @$pb.TagNumber(2)
  set title($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasTitle() => $_has(1);
  @$pb.TagNumber(2)
  void clearTitle() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get artist => $_getSZ(2);
  @$pb.TagNumber(3)
  set artist($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasArtist() => $_has(2);
  @$pb.TagNumber(3)
  void clearArtist() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get album => $_getSZ(3);
  @$pb.TagNumber(4)
  set album($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasAlbum() => $_has(3);
  @$pb.TagNumber(4)
  void clearAlbum() => $_clearField(4);

  /// 0 when the phone does not tell.
  @$pb.TagNumber(5)
  $core.int get durationMs => $_getIZ(4);
  @$pb.TagNumber(5)
  set durationMs($core.int value) => $_setUnsignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasDurationMs() => $_has(4);
  @$pb.TagNumber(5)
  void clearDurationMs() => $_clearField(5);

  /// As of this message; the phone reports it on changes only.
  @$pb.TagNumber(6)
  $core.int get positionMs => $_getIZ(5);
  @$pb.TagNumber(6)
  set positionMs($core.int value) => $_setUnsignedInt32(5, value);
  @$pb.TagNumber(6)
  $core.bool hasPositionMs() => $_has(5);
  @$pb.TagNumber(6)
  void clearPositionMs() => $_clearField(6);

  /// "playing", "paused", "stopped", "forward-seek", "reverse-seek",
  /// "error", or empty.
  @$pb.TagNumber(7)
  $core.String get status => $_getSZ(6);
  @$pb.TagNumber(7)
  set status($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasStatus() => $_has(6);
  @$pb.TagNumber(7)
  void clearStatus() => $_clearField(7);
}

const $core.bool _omitFieldNames =
    $core.bool.fromEnvironment('protobuf.omit_field_names');
const $core.bool _omitMessageNames =
    $core.bool.fromEnvironment('protobuf.omit_message_names');
