import 'package:carnine_frontend/core/platform/grpc_endpoint.dart';
import 'package:carnine_frontend/features/camera/data/camera_settings_store.dart';
import 'package:carnine_frontend/features/camera/domain/video_device.dart';
import 'package:carnine_frontend/features/dashboard/data/ui_state_store.dart';
import 'package:carnine_frontend/features/maps/data/lane_guidance_store.dart';
import 'package:carnine_frontend/features/maps/data/map_follow_zoom_store.dart';
import 'package:carnine_frontend/features/maps/data/traffic_setting_store.dart';
import 'package:carnine_frontend/features/settings/data/exit_password_store.dart';
import 'package:carnine_frontend/features/settings/data/announcement_settings_store.dart';
import 'package:carnine_frontend/features/settings/data/display_brightness_store.dart';
import 'package:carnine_frontend/features/settings/data/install_values_store.dart';
import 'package:carnine_frontend/features/settings/data/license_source.dart';
import 'package:carnine_frontend/lib/carnine.pbgrpc.dart';
import 'package:grpc/grpc.dart';
import 'package:logging/logging.dart';
import 'package:video_grabber/video_grabber.dart';

typedef ClientChannelFactory = ClientChannel Function();

/// Thin gRPC client for backend requests used by the frontend.
///
/// The service keeps transport creation isolated in [GrpcEndpoint] so
/// dashboard widgets don't need to know which transport is active.
class CarnineGrpcService
    implements
        UiStateStore,
        CameraSettingsStore,
        ExitPasswordStore,
        AnnouncementSettingsStore,
        DisplayBrightnessStore,
        MapFollowZoomStore,
        TrafficSettingStore,
        LaneGuidanceStore,
        InstallValuesStore,
        LicenseSource {
  CarnineGrpcService({Logger? logger, ClientChannelFactory? channelFactory})
    : _logger = logger ?? Logger('CarnineGrpcService'),
      _channelFactory = channelFactory ?? _createDefaultChannel;

  final Logger _logger;
  final ClientChannelFactory _channelFactory;

  /// Reports that the UI has rendered its first frame.
  Future<void> reportUiReady() async {
    final channel = _channelFactory();

    try {
      final stub = SystemServiceClient(channel);
      final response = await stub.reportUiReady(Empty());
      if (!response.success) {
        throw StateError(response.message);
      }
      _logger.info('Backend acknowledged UI readiness');
    } finally {
      await channel.shutdown();
    }
  }

  /// Holds the car power supply in its service mode or lets it go (#233).
  /// Answered also without a supply.
  Future<void> setPowerSupplyServiceMode({required bool enabled}) async {
    final channel = _channelFactory();
    try {
      await SystemServiceClient(channel).setPowerSupplyServiceMode(
        PowerSupplyServiceModeRequest(enabled: enabled),
      );
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<List<LicenseText>> loadLicenses() async {
    final channel = _channelFactory();
    try {
      final list = await SystemServiceClient(channel).getLicenses(Empty());
      return [
        for (final d in list.documents)
          LicenseText(package: d.package, title: d.title, text: d.text),
      ];
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<String> loadLastPage() async {
    final channel = _channelFactory();
    try {
      final stub = SystemServiceClient(channel);
      final state = await stub.getUiState(Empty());
      return state.lastPage;
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<void> saveLastPage(String page) async {
    final channel = _channelFactory();
    try {
      final stub = SystemServiceClient(channel);
      final response = await stub.saveUiState(UiState(lastPage: page));
      if (!response.success) {
        throw StateError(response.message);
      }
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<String> loadLanguage() async {
    final channel = _channelFactory();
    try {
      final stub = SystemServiceClient(channel);
      final state = await stub.getUiState(Empty());
      return state.language;
    } finally {
      await channel.shutdown();
    }
  }

  /// Sends only the language, so the saved page stays (and the other way
  /// round in [saveLastPage]).
  @override
  Future<void> saveLanguage(String languageCode) async {
    final channel = _channelFactory();
    try {
      final stub = SystemServiceClient(channel);
      final response = await stub.saveUiState(UiState(language: languageCode));
      if (!response.success) {
        throw StateError(response.message);
      }
    } finally {
      await channel.shutdown();
    }
  }

  /// The camera settings in effect, as the backend keeps them.
  @override
  Future<GrabberConfig> loadCameraSettings() async {
    final channel = _channelFactory();
    try {
      final settings = await CameraServiceClient(
        channel,
      ).getCameraSettings(Empty());
      return grabberConfigFrom(settings);
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<List<VideoDevice>> listCameraDevices() async {
    final channel = _channelFactory();
    try {
      final response = await CameraServiceClient(
        channel,
      ).listCameraDevices(Empty());
      return [
        for (final device in response.devices)
          VideoDevice(
            path: device.path,
            name: device.name,
            driver: device.driver,
          ),
      ];
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<GrabberConfig> saveCameraSettings({
    String? device,
    VideoNorm? norm,
    int? input,
    int? width,
  }) async {
    final channel = _channelFactory();
    try {
      final saved = await CameraServiceClient(channel).saveCameraSettings(
        cameraSettingsRequestFrom(
          device: device,
          norm: norm,
          input: input,
          width: width,
        ),
      );
      return grabberConfigFrom(saved);
    } finally {
      await channel.shutdown();
    }
  }

  /// A request that carries only the fields that are given - the backend
  /// saves just those.
  static CameraSettings cameraSettingsRequestFrom({
    String? device,
    VideoNorm? norm,
    int? input,
    int? width,
  }) {
    final request = CameraSettings();
    if (device != null) {
      request.device = device;
    }
    if (norm != null) {
      request.norm = switch (norm) {
        VideoNorm.pal => CameraNorm.CAMERA_NORM_PAL,
        VideoNorm.ntsc => CameraNorm.CAMERA_NORM_NTSC,
      };
    }
    if (input != null) {
      request.input = input;
    }
    if (width != null) {
      request.width = width;
    }
    return request;
  }

  /// What the grabber needs from the backend's settings; a field the backend
  /// left out keeps the grabber's default.
  static GrabberConfig grabberConfigFrom(CameraSettings settings) {
    const defaults = GrabberConfig();
    return GrabberConfig(
      device: settings.hasDevice() ? settings.device : defaults.device,
      input: settings.hasInput() ? settings.input : defaults.input,
      norm: switch (settings.norm) {
        CameraNorm.CAMERA_NORM_PAL => VideoNorm.pal,
        CameraNorm.CAMERA_NORM_NTSC => VideoNorm.ntsc,
        _ => defaults.norm,
      },
      // The grabber takes only 360 or 720; anything else keeps its default
      // rather than failing the page.
      width: settings.width == 720 || settings.width == 360
          ? settings.width
          : defaults.width,
    );
  }

  @override
  Future<int> loadFollowZoom() async {
    final channel = _channelFactory();
    try {
      final state = await SystemServiceClient(channel).getUiState(Empty());
      return state.hasMapFollowZoom() ? state.mapFollowZoom : 0;
    } finally {
      await channel.shutdown();
    }
  }

  /// Sends only the zoom, so the saved page and language stay.
  @override
  Future<void> saveFollowZoom(int zoom) async {
    final channel = _channelFactory();
    try {
      final response = await SystemServiceClient(
        channel,
      ).saveUiState(UiState(mapFollowZoom: zoom));
      if (!response.success) {
        throw StateError(response.message);
      }
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<bool> loadTrafficEnabled() async {
    final channel = _channelFactory();
    try {
      final state = await SystemServiceClient(channel).getUiState(Empty());
      return state.trafficEnabled;
    } finally {
      await channel.shutdown();
    }
  }

  /// Sends only the switch, so the saved page, language and zoom stay.
  @override
  Future<void> saveTrafficEnabled(bool enabled) async {
    final channel = _channelFactory();
    try {
      final response = await SystemServiceClient(
        channel,
      ).saveUiState(UiState(trafficEnabled: enabled));
      if (!response.success) {
        throw StateError(response.message);
      }
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<LaneGuidanceSetting> loadLaneGuidance() async {
    final channel = _channelFactory();
    try {
      final state = await SystemServiceClient(channel).getUiState(Empty());
      return LaneGuidanceSetting(
        size: switch (state.laneGuidanceStyle) {
          LaneGuidanceStyle.LANE_GUIDANCE_STYLE_BANNER =>
            LaneGuidanceSize.small,
          LaneGuidanceStyle.LANE_GUIDANCE_STYLE_LARGE => LaneGuidanceSize.large,
          _ => null,
        },
        meters: state.laneGuidanceMeters,
      );
    } finally {
      await channel.shutdown();
    }
  }

  /// Sends only the size, so everything else saved stays.
  @override
  Future<void> saveLaneGuidanceSize(LaneGuidanceSize size) async {
    final channel = _channelFactory();
    try {
      final response = await SystemServiceClient(channel).saveUiState(
        UiState(
          laneGuidanceStyle: switch (size) {
            LaneGuidanceSize.small =>
              LaneGuidanceStyle.LANE_GUIDANCE_STYLE_BANNER,
            LaneGuidanceSize.large =>
              LaneGuidanceStyle.LANE_GUIDANCE_STYLE_LARGE,
          },
        ),
      );
      if (!response.success) {
        throw StateError(response.message);
      }
    } finally {
      await channel.shutdown();
    }
  }

  /// Sends only the distance, so everything else saved stays.
  @override
  Future<void> saveLaneGuidanceMeters(int meters) async {
    final channel = _channelFactory();
    try {
      final response = await SystemServiceClient(
        channel,
      ).saveUiState(UiState(laneGuidanceMeters: meters));
      if (!response.success) {
        throw StateError(response.message);
      }
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<DisplayBrightnessSetting> loadDisplayBrightness() async {
    final channel = _channelFactory();
    try {
      final brightness = await SystemServiceClient(channel)
          .getDisplayBrightness(
            Empty(),
            options: CallOptions(timeout: _passwordCallTimeout),
          );
      return displayBrightnessFrom(brightness);
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<DisplayBrightnessSetting> saveDisplayBrightness(int percent) async {
    final channel = _channelFactory();
    try {
      final brightness = await SystemServiceClient(channel)
          .setDisplayBrightness(
            SetDisplayBrightnessRequest(percent: percent),
            options: CallOptions(timeout: _passwordCallTimeout),
          );
      return displayBrightnessFrom(brightness);
    } finally {
      await channel.shutdown();
    }
  }

  static DisplayBrightnessSetting displayBrightnessFrom(
    DisplayBrightness brightness,
  ) {
    return DisplayBrightnessSetting(
      configured: brightness.configured,
      available: brightness.available,
      percent: brightness.percent,
    );
  }

  /// An announcement call that gets no answer in this time failed. A sentence
  /// the voice has not made yet takes several seconds.
  static const Duration _voiceCallTimeout = Duration(seconds: 15);

  @override
  Future<AnnouncementSettings> loadAnnouncementSettings() async {
    final channel = _channelFactory();
    try {
      final settings = await NavigationServiceClient(channel).getVoiceSettings(
        Empty(),
        options: CallOptions(timeout: _voiceCallTimeout),
      );
      return announcementSettingsFrom(settings);
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<AnnouncementSettings> saveAnnouncementSettings({
    bool? enabled,
    int? volumePercent,
    int? musicUnderPercent,
    bool? laneHints,
  }) async {
    final channel = _channelFactory();
    try {
      final saved = await NavigationServiceClient(channel).setVoiceSettings(
        announcementRequestFrom(
          enabled: enabled,
          volumePercent: volumePercent,
          musicUnderPercent: musicUnderPercent,
          laneHints: laneHints,
        ),
        options: CallOptions(timeout: _voiceCallTimeout),
      );
      return announcementSettingsFrom(saved);
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<void> announce(String text) async {
    final channel = _channelFactory();
    try {
      await NavigationServiceClient(channel).announce(
        AnnounceRequest(
          text: text,
          priority: AnnouncementPriority.ANNOUNCEMENT_PRIORITY_MANEUVER,
        ),
        options: CallOptions(timeout: _voiceCallTimeout),
      );
    } finally {
      await channel.shutdown();
    }
  }

  static AnnouncementSettings announcementSettingsFrom(VoiceSettings settings) {
    return AnnouncementSettings(
      available: settings.available,
      enabled: settings.enabled,
      volumePercent: settings.volumePercent,
      musicUnderPercent: settings.musicUnderPercent,
      voice: settings.voice,
      laneHints: settings.laneHints,
    );
  }

  /// A request that carries only the fields that are given - the backend
  /// saves just those.
  static SetVoiceSettingsRequest announcementRequestFrom({
    bool? enabled,
    int? volumePercent,
    int? musicUnderPercent,
    bool? laneHints,
  }) {
    final request = SetVoiceSettingsRequest();
    if (enabled != null) {
      request.enabled = enabled;
    }
    if (volumePercent != null) {
      request.volumePercent = volumePercent;
    }
    if (musicUnderPercent != null) {
      request.musicUnderPercent = musicUnderPercent;
    }
    if (laneHints != null) {
      request.laneHints = laneHints;
    }
    return request;
  }

  /// Saving checks the whole configuration and writes a file: a little
  /// longer than a plain read.
  static const Duration _installCallTimeout = Duration(seconds: 10);

  @override
  Future<InstallValues> loadInstallSettings({String language = ''}) async {
    final channel = _channelFactory();
    try {
      final settings = await ConfigServiceClient(channel).getInstallSettings(
        GetInstallSettingsRequest(language: language),
        options: CallOptions(timeout: _installCallTimeout),
      );
      return installValuesFrom(settings);
    } catch (error) {
      throw installValuesExceptionFrom(error);
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<InstallValues> saveInstallSettings({
    required String password,
    required List<InstallValueChange> changes,
    String language = '',
  }) async {
    final channel = _channelFactory();
    try {
      final settings = await ConfigServiceClient(channel).saveInstallSettings(
        SaveInstallSettingsRequest(
          password: password,
          language: language,
          changes: [
            for (final change in changes)
              change.reset
                  ? InstallSettingChange(key: change.key, reset: true)
                  : InstallSettingChange(key: change.key, value: change.value),
          ],
        ),
        options: CallOptions(timeout: _installCallTimeout),
      );
      return installValuesFrom(settings);
    } catch (error) {
      throw installValuesExceptionFrom(error);
    } finally {
      await channel.shutdown();
    }
  }

  /// The backend's installation values as the expert page uses them.
  static InstallValues installValuesFrom(InstallSettings settings) {
    return InstallValues(
      settings: [
        for (final setting in settings.settings)
          InstallValue(
            key: setting.key,
            group: setting.group,
            label: setting.label,
            help: setting.help,
            kind: switch (setting.kind) {
              InstallSettingKind.INSTALL_SETTING_KIND_BOOL =>
                InstallValueKind.boolean,
              InstallSettingKind.INSTALL_SETTING_KIND_INTEGER =>
                InstallValueKind.integer,
              InstallSettingKind.INSTALL_SETTING_KIND_CHOICE =>
                InstallValueKind.choice,
              InstallSettingKind.INSTALL_SETTING_KIND_TEXT =>
                InstallValueKind.text,
              InstallSettingKind.INSTALL_SETTING_KIND_SOUND_CARD =>
                InstallValueKind.soundCard,
              _ => InstallValueKind.unknown,
            },
            min: setting.min.toInt(),
            max: setting.max.toInt(),
            unit: setting.unit,
            maxLength: setting.maxLength,
            choices: [
              for (final choice in setting.choices)
                InstallValueChoice(value: choice.value, label: choice.label),
            ],
            defaultValue: setting.defaultValue,
            optional: setting.optional,
            value: setting.value,
            origin: setting.origin,
            restartPending: setting.restartPending,
          ),
      ],
      restartRequired: settings.restartRequired,
      uiDropInError: settings.uiDropInError,
      uiDropInPath: settings.uiDropInPath,
    );
  }

  /// What a failed call means for the page. The message of a rejected value
  /// is the backend's own and is shown as it is.
  static InstallValuesException installValuesExceptionFrom(Object error) {
    if (error is GrpcError) {
      final failure = switch (error.code) {
        StatusCode.permissionDenied => InstallValuesFailure.wrongPassword,
        StatusCode.invalidArgument => InstallValuesFailure.rejected,
        StatusCode.unavailable ||
        StatusCode.deadlineExceeded ||
        StatusCode.cancelled => InstallValuesFailure.unreachable,
        _ => InstallValuesFailure.failed,
      };
      return InstallValuesException(failure, error.message ?? '');
    }
    return InstallValuesException(
      InstallValuesFailure.unreachable,
      error.toString(),
    );
  }

  /// A password call that gets no answer in this time did not work.
  static const Duration _passwordCallTimeout = Duration(seconds: 5);

  @override
  Future<bool> verify(String password) async {
    final channel = _channelFactory();
    try {
      final check = await SystemServiceClient(channel).verifyExitPassword(
        ExitPasswordRequest(password: password),
        options: CallOptions(timeout: _passwordCallTimeout),
      );
      return check.valid;
    } catch (error) {
      throw exitPasswordExceptionFrom(error);
    } finally {
      await channel.shutdown();
    }
  }

  @override
  Future<void> change({required String current, required String next}) async {
    final channel = _channelFactory();
    try {
      final response = await SystemServiceClient(channel).setExitPassword(
        SetExitPasswordRequest(currentPassword: current, newPassword: next),
        options: CallOptions(timeout: _passwordCallTimeout),
      );
      if (!response.success) {
        throw ExitPasswordException(
          ExitPasswordFailure.failed,
          response.message,
        );
      }
    } on ExitPasswordException {
      rethrow;
    } catch (error) {
      throw exitPasswordExceptionFrom(error);
    } finally {
      await channel.shutdown();
    }
  }

  /// What a failed password call means for the user. The backend's own
  /// message is kept for the log only, since it is English.
  static ExitPasswordException exitPasswordExceptionFrom(Object error) {
    if (error is GrpcError) {
      final failure = switch (error.code) {
        StatusCode.permissionDenied => ExitPasswordFailure.wrongCurrent,
        StatusCode.invalidArgument => ExitPasswordFailure.rejected,
        StatusCode.unavailable ||
        StatusCode.deadlineExceeded ||
        StatusCode.cancelled => ExitPasswordFailure.unreachable,
        _ => ExitPasswordFailure.failed,
      };
      return ExitPasswordException(failure, error.message ?? '');
    }
    // No answer at all: the socket is not there, or the call was cut off.
    return ExitPasswordException(
      ExitPasswordFailure.unreachable,
      error.toString(),
    );
  }

  /// Fetches engine temperature CAN data through the generated protobuf stub.
  Future<List<CanData>> fetchEngineTemperature() {
    return fetchCanData(sensorId: 'engine_temp');
  }

  /// Fetches CAN data for the requested sensor and always closes the channel.
  Future<List<CanData>> fetchCanData({required String sensorId}) async {
    final channel = _channelFactory();

    try {
      final stub = CarnineServiceClient(channel);
      final response = await stub.getCanData(
        CanDataRequest(sensorId: sensorId),
      );

      _logger.info('Received ${response.data.length} CAN data points');
      return List<CanData>.unmodifiable(response.data);
    } catch (error, stackTrace) {
      _logger.severe(
        'gRPC request failed for sensor $sensorId',
        error,
        stackTrace,
      );
      rethrow;
    } finally {
      await channel.shutdown();
    }
  }

  static ClientChannel _createDefaultChannel() {
    return GrpcEndpoint.createChannel(
      options: const ChannelOptions(
        credentials: ChannelCredentials.insecure(),
        connectionTimeout: GrpcEndpoint.connectionLifetime,
      ),
    );
  }
}
