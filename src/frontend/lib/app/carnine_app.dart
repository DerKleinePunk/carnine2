import 'package:carnine_frontend/features/camera/data/camera_settings_store.dart';
import 'package:carnine_frontend/features/controls/data/controls_repository.dart';
import 'package:carnine_frontend/app/app_theme.dart';
import 'package:carnine_frontend/app/language_persistence.dart';
import 'package:carnine_frontend/core/keyboard/on_screen_keyboard_controller.dart';
import 'package:carnine_frontend/core/keyboard/on_screen_keyboard_overlay.dart';
import 'package:carnine_frontend/core/keyboard/on_screen_keyboard_scope.dart';
import 'package:carnine_frontend/features/dashboard/data/ui_state_store.dart';
import 'package:carnine_frontend/features/dashboard/presentation/dashboard_screen.dart';
import 'package:carnine_frontend/features/maps/data/map_follow_zoom_store.dart';
import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/maps/data/lane_guidance_store.dart';
import 'package:carnine_frontend/features/maps/data/traffic_setting_store.dart';
import 'package:carnine_frontend/features/settings/data/announcement_settings_store.dart';
import 'package:carnine_frontend/features/settings/data/display_brightness_store.dart';
import 'package:carnine_frontend/features/settings/data/install_values_store.dart';
import 'package:carnine_frontend/features/settings/data/license_source.dart';
import 'package:carnine_frontend/features/settings/data/exit_password_store.dart';
import 'package:carnine_frontend/l10n/app_language_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';

/// Root widget for the Carnine frontend.
///
/// The widget owns global Material configuration only. Feature navigation and
/// screen state live below this layer so the application bootstrap stays small.
class CarnineApp extends StatefulWidget {
  const CarnineApp({
    this.uiStateStore,
    this.cameraSettingsStore,
    this.exitPasswordStore,
    this.announcementSettingsStore,
    this.mapFollowZoomStore,
    this.trafficSettingStore,
    this.laneGuidanceStore,
    this.bluetoothBackend,
    this.displayBrightnessStore,
    this.installValuesStore,
    this.licenseSource,
    this.controlsRepository,
    super.key,
  });

  /// Keeps the page shown last across restarts; tests leave it out.
  final UiStateStore? uiStateStore;

  /// Where the camera page gets its settings; tests leave it out.
  final CameraSettingsStore? cameraSettingsStore;

  /// Where the password for "Beenden" is checked and changed; tests leave
  /// it out.
  final ExitPasswordStore? exitPasswordStore;

  /// Where the options keep the settings of the spoken announcements;
  /// tests leave it out.
  final AnnouncementSettingsStore? announcementSettingsStore;

  /// Where the zoom of following the car is kept; tests leave it out.
  final MapFollowZoomStore? mapFollowZoomStore;

  /// Where the switch for traffic from the internet is kept; tests leave it
  /// out, then traffic stays off.
  final TrafficSettingStore? trafficSettingStore;
  final LaneGuidanceStore? laneGuidanceStore;

  /// Bluetooth (#284); `null` in tests, where there is none.
  final BluetoothBackend? bluetoothBackend;

  /// Where the display brightness is read and set; tests leave it out.
  final DisplayBrightnessStore? displayBrightnessStore;

  /// Where the expert page reads and saves the installation values.
  final InstallValuesStore? installValuesStore;

  /// The licence texts of the system for "Lizenzen" (#123).
  final LicenseSource? licenseSource;

  /// Where the Technik page gets its controls from; tests leave it out.
  final ControlsRepository? controlsRepository;

  @override
  State<CarnineApp> createState() => _CarnineAppState();
}

class _CarnineAppState extends State<CarnineApp> {
  late final AppLanguageController _languageController =
      AppLanguageController();

  // Owned at the app root so the keyboard can be reached from - and render
  // above - any screen (dashboard, media, settings, ...), not just the
  // feature that first needed text entry.
  late final OnScreenKeyboardController _keyboardController =
      OnScreenKeyboardController();

  // The language survives a restart like the page shown last (#30).
  LanguagePersistence? _languagePersistence;

  @override
  void initState() {
    super.initState();
    final store = widget.uiStateStore;
    if (store != null) {
      _languagePersistence = LanguagePersistence(
        controller: _languageController,
        store: store,
      )..start();
    }
  }

  @override
  void dispose() {
    _languagePersistence?.dispose();
    _languageController.dispose();
    _keyboardController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: _languageController,
      builder: (context, child) {
        return MaterialApp(
          onGenerateTitle: (context) {
            return AppLocalizations.of(context).text(AppTextKey.appTitle);
          },
          debugShowCheckedModeBanner: false,
          theme: CarnineTheme.dark,
          locale: _languageController.locale,
          supportedLocales: AppLocalizations.supportedLocales,
          localizationsDelegates: const [
            AppLocalizations.delegate,
            GlobalMaterialLocalizations.delegate,
            GlobalWidgetsLocalizations.delegate,
            GlobalCupertinoLocalizations.delegate,
          ],
          builder: (context, child) => OnScreenKeyboardScope(
            controller: _keyboardController,
            child: Stack(
              children: [
                child!,
                OnScreenKeyboardOverlay(controller: _keyboardController),
              ],
            ),
          ),
          home: DashboardScreen(
            languageController: _languageController,
            uiStateStore: widget.uiStateStore,
            cameraSettingsStore: widget.cameraSettingsStore,
            exitPasswordStore: widget.exitPasswordStore,
            announcementSettingsStore: widget.announcementSettingsStore,
            mapFollowZoomStore: widget.mapFollowZoomStore,
            trafficSettingStore: widget.trafficSettingStore,
            laneGuidanceStore: widget.laneGuidanceStore,
            bluetoothBackend: widget.bluetoothBackend,
            displayBrightnessStore: widget.displayBrightnessStore,
            installValuesStore: widget.installValuesStore,
            licenseSource: widget.licenseSource,
            controlsRepository: widget.controlsRepository,
          ),
        );
      },
    );
  }
}
