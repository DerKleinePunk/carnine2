import 'dart:async';

import 'package:carnine_frontend/core/logging/app_logging.dart';
import 'package:carnine_frontend/core/logging/log_viewer_dialog.dart';
import 'package:carnine_frontend/core/navigation/page_guard.dart';
import 'package:carnine_frontend/core/platform/app_window.dart';
import 'package:carnine_frontend/features/camera/data/camera_settings_store.dart';
import 'package:carnine_frontend/features/dashboard/presentation/power_supply_controller.dart';
import 'package:carnine_frontend/features/maps/domain/track_recording.dart';
import 'package:carnine_frontend/features/maps/presentation/map_follow_zoom_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/lane_guidance_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/traffic_controller.dart';
import 'package:carnine_frontend/features/settings/data/announcement_settings_store.dart';
import 'package:carnine_frontend/features/settings/data/display_brightness_store.dart';
import 'package:carnine_frontend/features/settings/data/exit_password_store.dart';
import 'package:carnine_frontend/features/settings/data/flutter_licenses.dart';
import 'package:carnine_frontend/features/settings/data/install_values_store.dart';
import 'package:carnine_frontend/features/settings/data/license_source.dart';
import 'package:carnine_frontend/features/settings/presentation/display_brightness_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/models/settings_option_item.dart';
import 'package:carnine_frontend/features/settings/presentation/install_values_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/licenses_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/camera_settings_page.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/system_page.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/display_brightness_page.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/exit_password_dialog.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/install_values_page.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/language_flag.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/licenses_page.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/map_settings_page.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/map_tab.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/settings_choice_button.dart';
import 'package:carnine_frontend/l10n/app_language_controller.dart';
import 'package:carnine_frontend/l10n/app_language_option.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/foundation.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/bluetooth_controller.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/widgets/bluetooth_page.dart';
import 'package:flutter/material.dart';

/// Options screen with tile-driven subpages.
class SettingsContent extends StatefulWidget {
  const SettingsContent({
    required this.languageController,
    this.controller,
    this.logLines,
    this.onRestart,
    this.onExit,
    this.cameraSettingsStore,
    this.exitPasswordStore,
    this.announcementSettingsStore,
    this.followZoomController,
    this.trafficController,
    this.laneGuidanceController,
    this.bluetoothController,
    this.trackRecording,
    this.displayBrightnessStore,
    this.onShowCamera,
    this.powerSupplyController,
    this.installValuesStore,
    this.licenseSource,
    this.flutterLicenses,
    this.onPageGuard,
    super.key,
  });

  final AppLanguageController languageController;
  final SettingsController? controller;

  /// Where the camera settings live. Without one (tests, no backend) the
  /// camera row on "Geräte" stays a preview.
  final CameraSettingsStore? cameraSettingsStore;

  /// Where the password for "Beenden" is checked and changed. Without one
  /// (tests, no backend) the exit is refused and the password cannot be
  /// changed.
  final ExitPasswordStore? exitPasswordStore;

  /// Where the settings of the spoken announcements are kept. Without one
  /// (tests, no backend) the map settings stay a placeholder.
  final AnnouncementSettingsStore? announcementSettingsStore;

  /// The zoom of following the car (#131); without one the tab "Karte" stays
  /// a placeholder.
  final MapFollowZoomController? followZoomController;

  /// The switch for traffic from the internet (#179); without one its block
  /// on the tab "Karte" is left out.
  final TrafficController? trafficController;
  final LaneGuidanceController? laneGuidanceController;

  /// Bluetooth (#284); without it the row on "Geräte" stays a preview.
  final BluetoothController? bluetoothController;

  /// Recording the drive (#35); without it its block is left out.
  final TrackRecording? trackRecording;

  /// Where the display brightness is read and set (#102). Without one the
  /// "Display" row on "Geräte" stays a preview.
  final DisplayBrightnessStore? displayBrightnessStore;

  /// Opens the Kamera page, so a changed setting can be looked at.
  final VoidCallback? onShowCamera;

  /// The car power supply, for its firmware on "System" (#154); without one
  /// the version tile shows the interface only.
  final PowerSupplyController? powerSupplyController;

  /// Where the expert page reads and saves the installation values (#207);
  /// without one its tile on "System" only shows.
  final InstallValuesStore? installValuesStore;

  /// The licence texts of the system (#123); without one "Lizenzen" shows
  /// only Flutter's own.
  final LicenseSource? licenseSource;

  /// Flutter's own licences as one text; tests give their own.
  final Future<String> Function()? flutterLicenses;

  /// Tells the dashboard about unsaved changes on the expert page, so a tap
  /// in the side menu asks first; `null` again when this page goes.
  final ValueChanged<PageGuard?>? onPageGuard;
  final ValueListenable<List<String>>? logLines;

  /// Overridable for tests - both default to the real [AppWindow] actions,
  /// which cannot be exercised in a test process (they call `exit(0)`).
  final VoidCallback? onRestart;
  final VoidCallback? onExit;

  @override
  State<SettingsContent> createState() => _SettingsContentState();
}

class _SettingsContentState extends State<SettingsContent> {
  late final SettingsController _controller =
      widget.controller ?? SettingsController();

  // Owned here, so the list "Geräte" and the page below it share what the
  // backend said about the backlight.
  late final DisplayBrightnessController? _displayController =
      _createDisplayController();

  DisplayBrightnessController? _createDisplayController() {
    final store = widget.displayBrightnessStore;
    return store == null ? null : DisplayBrightnessController(store: store);
  }

  bool get _ownsController => widget.controller == null;
  ValueListenable<List<String>> get _logLines =>
      widget.logLines ?? AppLogging.lines;

  /// The expert page's values and changes, while it is open; it holds the
  /// exit password given on opening, for saving.
  InstallValuesController? _experts;

  bool get _hasUnsavedExperts => _experts?.hasChanges ?? false;

  /// "Lizenzen" while it is open (#123).
  LicensesController? _licenses;

  @override
  void initState() {
    super.initState();
    widget.onPageGuard?.call(
      PageGuard(
        isActive: () => _hasUnsavedExperts,
        confirmLeave: _confirmDiscard,
      ),
    );
  }

  @override
  void dispose() {
    widget.onPageGuard?.call(null);
    _experts?.dispose();
    _licenses?.dispose();
    if (_ownsController) {
      _controller.dispose();
    }
    _displayController?.dispose();

    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: _controller,
      builder: (context, child) {
        return AnimatedBuilder(
          animation: widget.languageController,
          builder: (context, child) {
            return Padding(
              padding: const EdgeInsets.fromLTRB(24, 20, 24, 24),
              child: AnimatedSwitcher(
                duration: _SettingsMotion.duration,
                child: _buildActiveView(),
              ),
            );
          },
        );
      },
    );
  }

  Widget _buildActiveView() {
    final openSection = _controller.openSection;
    if (openSection == null) {
      return _SettingsOverview(
        key: const ValueKey<String>('settings-overview'),
        items: _options,
        onOpenSection: _controller.showSection,
      );
    }

    return _SettingsSectionPage(
      key: ValueKey<SettingsSection>(openSection),
      item: _optionFor(openSection),
      languageController: widget.languageController,
      onBack: _controller.closeSection,
      devicePage: _controller.openDevicePage,
      onOpenDevicePage: _controller.showDevicePage,
      onCloseDevicePage: _controller.closeDevicePage,
      cameraSettingsStore: widget.cameraSettingsStore,
      exitPasswordStore: widget.exitPasswordStore,
      announcementSettingsStore: widget.announcementSettingsStore,
      followZoomController: widget.followZoomController,
      trafficController: widget.trafficController,
      laneGuidanceController: widget.laneGuidanceController,
      bluetoothController: widget.bluetoothController,
      trackRecording: widget.trackRecording,
      displayBrightnessController: _displayController,
      onShowCamera: widget.onShowCamera,
      onOpenLogs: _openLogViewer,
      powerSupplyController: widget.powerSupplyController,
      onRestart: widget.onRestart ?? AppWindow.restartApplication,
      onExit: widget.onExit ?? AppWindow.exitApplication,
      experts: _controller.expertsOpen ? _experts : null,
      onOpenExperts: widget.installValuesStore == null ? null : _openExperts,
      onCloseExperts: _closeExperts,
      licenses: _controller.licensesOpen ? _licenses : null,
      onOpenLicenses: _openLicenses,
      onCloseLicenses: _closeLicenses,
      askPassword: _askPassword,
    );
  }

  void _openLicenses() {
    _licenses?.dispose();
    final licenses = LicensesController(
      source: widget.licenseSource,
      flutterLicenses: widget.flutterLicenses ?? flutterLicenseText,
    )..addListener(_onLicensesChanged);
    _licenses = licenses;
    unawaited(licenses.load());
    _controller.showLicenses();
  }

  /// From a text back to the list, from the list back to "System".
  void _closeLicenses() {
    final licenses = _licenses;
    if (licenses?.selected != null) {
      licenses?.closeEntry();
      return;
    }
    _controller.closeLicenses();
    licenses?.dispose();
    _licenses = null;
  }

  /// The header's back button follows whether a text is open.
  void _onLicensesChanged() => setState(() {});

  Future<String?> _askPassword() =>
      ExitPasswordDialog.askPassword(context, store: widget.exitPasswordStore);

  /// Only after the exit password: the page saves with it.
  Future<void> _openExperts() async {
    final store = widget.installValuesStore;
    if (store == null) {
      return;
    }
    final password = await _askPassword();
    if (password == null || !mounted) {
      return;
    }
    _experts?.dispose();
    _experts = InstallValuesController(
      store: store,
      password: password,
      language: () => widget.languageController.locale.languageCode,
    );
    _controller.showExperts();
  }

  /// Back to "System"; with unsaved changes only after asking.
  Future<void> _closeExperts() async {
    if (_hasUnsavedExperts && !await _confirmDiscard()) {
      return;
    }
    if (!mounted) {
      return;
    }
    _controller.closeExperts();
    _experts?.dispose();
    _experts = null;
  }

  /// "Änderungen verwerfen?" - `true` gives them up.
  Future<bool> _confirmDiscard() async {
    if (!_hasUnsavedExperts || !mounted) {
      return true;
    }
    final l10n = AppLocalizations.of(context);
    final discard = await showDialog<bool>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: Text(l10n.text(AppTextKey.settingsExpertsDiscardTitle)),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(dialogContext).pop(false),
            child: Text(l10n.text(AppTextKey.settingsExitPasswordCancelAction)),
          ),
          TextButton(
            onPressed: () => Navigator.of(dialogContext).pop(true),
            child: Text(l10n.text(AppTextKey.settingsExpertsDiscard)),
          ),
        ],
      ),
    );
    if (discard ?? false) {
      _experts?.discard();
      return true;
    }
    return false;
  }

  void _openLogViewer() {
    _controller.openDiagnosticsLogViewer();
    showDialog<void>(
      context: context,
      builder: (context) => LogViewerDialog(logLines: _logLines),
    );
  }
}

const List<SettingsOptionItem> _options = <SettingsOptionItem>[
  SettingsOptionItem(
    section: SettingsSection.maps,
    icon: Icons.map,
    titleKey: AppTextKey.settingsMapTitle,
    subtitleKey: AppTextKey.settingsMapSubtitle,
    semanticLabelKey: AppTextKey.settingsMapSemantic,
  ),
  SettingsOptionItem(
    section: SettingsSection.appearance,
    icon: Icons.palette,
    titleKey: AppTextKey.settingsAppearanceTitle,
    subtitleKey: AppTextKey.settingsAppearanceSubtitle,
    semanticLabelKey: AppTextKey.settingsAppearanceSemantic,
  ),
  SettingsOptionItem(
    section: SettingsSection.devices,
    icon: Icons.devices_other,
    titleKey: AppTextKey.settingsDevicesTitle,
    subtitleKey: AppTextKey.settingsDevicesSubtitle,
    semanticLabelKey: AppTextKey.settingsDevicesSemantic,
  ),
  SettingsOptionItem(
    section: SettingsSection.diagnostics,
    icon: Icons.build,
    titleKey: AppTextKey.settingsDiagnosticsTitle,
    subtitleKey: AppTextKey.settingsDiagnosticsSubtitle,
    semanticLabelKey: AppTextKey.settingsDiagnosticsSemantic,
  ),
];

/// Header of the display page below "Geräte" (#102).
const SettingsOptionItem _displayPageItem = SettingsOptionItem(
  section: SettingsSection.devices,
  icon: Icons.brightness_6,
  titleKey: AppTextKey.settingsDevicesDisplayTitle,
  subtitleKey: AppTextKey.settingsDevicesDisplaySubtitle,
  semanticLabelKey: AppTextKey.settingsDevicesDisplayTitle,
);

/// Header of the expert page below "System" (#207).
const SettingsOptionItem _expertsPageItem = SettingsOptionItem(
  section: SettingsSection.diagnostics,
  icon: Icons.engineering,
  titleKey: AppTextKey.settingsDiagnosticsExperts,
  subtitleKey: AppTextKey.settingsExpertsPageSubtitle,
  semanticLabelKey: AppTextKey.settingsDiagnosticsExperts,
);

/// Header of "Lizenzen" below "System" (#123).
const SettingsOptionItem _licensesPageItem = SettingsOptionItem(
  section: SettingsSection.diagnostics,
  icon: Icons.gavel,
  titleKey: AppTextKey.settingsDiagnosticsLicenses,
  subtitleKey: AppTextKey.settingsLicensesPageSubtitle,
  semanticLabelKey: AppTextKey.settingsDiagnosticsLicenses,
);

/// Header of the camera page below "Geräte".
/// Header of the Bluetooth page below "Geräte" (#284).
const SettingsOptionItem _bluetoothPageItem = SettingsOptionItem(
  section: SettingsSection.devices,
  icon: Icons.bluetooth,
  titleKey: AppTextKey.settingsDevicesBluetoothTitle,
  subtitleKey: AppTextKey.settingsDevicesBluetoothSubtitle,
  semanticLabelKey: AppTextKey.settingsDevicesBluetoothTitle,
);

const SettingsOptionItem _cameraPageItem = SettingsOptionItem(
  section: SettingsSection.devices,
  icon: Icons.videocam,
  titleKey: AppTextKey.settingsDevicesCameraTitle,
  subtitleKey: AppTextKey.settingsDevicesCameraSubtitle,
  semanticLabelKey: AppTextKey.settingsDevicesCameraTitle,
);

SettingsOptionItem _optionFor(SettingsSection section) {
  return _options.firstWhere((item) => item.section == section);
}

class _SettingsOverview extends StatelessWidget {
  const _SettingsOverview({
    required this.items,
    required this.onOpenSection,
    super.key,
  });

  final List<SettingsOptionItem> items;
  final ValueChanged<SettingsSection> onOpenSection;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Expanded(
          child: _SettingsTileGrid(items: items, onOpenSection: onOpenSection),
        ),
      ],
    );
  }
}

class _SettingsTileGrid extends StatelessWidget {
  const _SettingsTileGrid({required this.items, required this.onOpenSection});

  static const int _columns = 2;
  static const double _gap = 16;

  final List<SettingsOptionItem> items;
  final ValueChanged<SettingsSection> onOpenSection;

  @override
  Widget build(BuildContext context) {
    final rows = _chunkedRows();

    return Column(
      children: [
        for (final row in rows.indexed) ...[
          Expanded(
            child: _SettingsTileRow(row: row.$2, onTap: onOpenSection),
          ),
          if (row.$1 < rows.length - 1) const SizedBox(height: _gap),
        ],
      ],
    );
  }

  List<List<SettingsOptionItem>> _chunkedRows() {
    final rows = <List<SettingsOptionItem>>[];
    for (var index = 0; index < items.length; index += _columns) {
      final end = index + _columns > items.length
          ? items.length
          : index + _columns;
      rows.add(items.sublist(index, end));
    }

    return rows;
  }
}

class _SettingsTileRow extends StatelessWidget {
  const _SettingsTileRow({required this.row, required this.onTap});

  final List<SettingsOptionItem> row;
  final ValueChanged<SettingsSection> onTap;

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        for (final entry in row.indexed) ...[
          Expanded(
            child: _SettingsOptionTile(
              item: entry.$2,
              onTap: () => onTap(entry.$2.section),
            ),
          ),
          if (entry.$1 < row.length - 1)
            const SizedBox(width: _SettingsTileGrid._gap),
        ],
      ],
    );
  }
}

class _SettingsOptionTile extends StatelessWidget {
  const _SettingsOptionTile({required this.item, required this.onTap});

  final SettingsOptionItem item;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    const accentColor = AppColors.primary;

    return Semantics(
      button: true,
      label: l10n.text(item.semanticLabelKey),
      child: Material(
        color: Colors.transparent,
        borderRadius: BorderRadius.circular(8),
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(8),
          splashColor: AppColors.primary20,
          highlightColor: AppColors.surfaceContainerHigh,
          child: DecoratedBox(
            decoration: _tileDecoration,
            child: Padding(
              padding: const EdgeInsets.all(22),
              child: _SettingsOptionTileContent(
                item: item,
                accentColor: accentColor,
                l10n: l10n,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _SettingsOptionTileContent extends StatelessWidget {
  const _SettingsOptionTileContent({
    required this.item,
    required this.accentColor,
    required this.l10n,
  });

  final SettingsOptionItem item;
  final Color accentColor;
  final AppLocalizations l10n;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        _SettingsOptionTileTop(item: item, accentColor: accentColor),
        const Spacer(),
        Text(
          l10n.text(item.titleKey),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: AppTextStyles.headlineLarge.copyWith(
            color: accentColor,
            fontSize: 24,
          ),
        ),
        const SizedBox(height: 8),
        Text(
          l10n.text(item.subtitleKey),
          maxLines: 2,
          overflow: TextOverflow.ellipsis,
          style: AppTextStyles.bodyLarge.copyWith(
            color: AppColors.onSurfaceVariant,
          ),
        ),
      ],
    );
  }
}

class _SettingsOptionTileTop extends StatelessWidget {
  const _SettingsOptionTileTop({required this.item, required this.accentColor});

  final SettingsOptionItem item;
  final Color accentColor;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Icon(item.icon, color: accentColor, size: 36),
        Icon(Icons.chevron_right, color: AppColors.onSurfaceVariant, size: 30),
      ],
    );
  }
}

class _SettingsSectionPage extends StatelessWidget {
  const _SettingsSectionPage({
    required this.item,
    required this.languageController,
    required this.onBack,
    required this.devicePage,
    required this.onOpenDevicePage,
    required this.onCloseDevicePage,
    required this.cameraSettingsStore,
    required this.exitPasswordStore,
    required this.announcementSettingsStore,
    required this.followZoomController,
    required this.trafficController,
    required this.laneGuidanceController,
    required this.bluetoothController,
    required this.trackRecording,
    required this.displayBrightnessController,
    required this.onShowCamera,
    required this.onOpenLogs,
    required this.powerSupplyController,
    required this.onRestart,
    required this.onExit,
    required this.experts,
    required this.onOpenExperts,
    required this.onCloseExperts,
    required this.licenses,
    required this.onOpenLicenses,
    required this.onCloseLicenses,
    required this.askPassword,
    super.key,
  });

  final SettingsOptionItem item;
  final AppLanguageController languageController;
  final VoidCallback onBack;
  final SettingsDevicePage? devicePage;
  final ValueChanged<SettingsDevicePage> onOpenDevicePage;
  final VoidCallback onCloseDevicePage;
  final CameraSettingsStore? cameraSettingsStore;
  final ExitPasswordStore? exitPasswordStore;
  final AnnouncementSettingsStore? announcementSettingsStore;
  final MapFollowZoomController? followZoomController;
  final TrafficController? trafficController;
  final LaneGuidanceController? laneGuidanceController;
  final BluetoothController? bluetoothController;
  final TrackRecording? trackRecording;
  final DisplayBrightnessController? displayBrightnessController;
  final VoidCallback? onShowCamera;
  final VoidCallback onOpenLogs;
  final PowerSupplyController? powerSupplyController;
  final VoidCallback onRestart;
  final VoidCallback onExit;

  /// The expert page's controller while it is open below "System" (#207).
  final InstallValuesController? experts;
  final VoidCallback? onOpenExperts;
  final VoidCallback onCloseExperts;

  /// "Lizenzen" while it is open below "System" (#123).
  final LicensesController? licenses;
  final VoidCallback onOpenLicenses;
  final VoidCallback onCloseLicenses;
  final Future<String?> Function() askPassword;

  @override
  Widget build(BuildContext context) {
    final onDevicePage = devicePage != null;
    final onExperts = experts != null;
    final openLicenses = licenses;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (openLicenses != null)
          _licensesHeader(openLicenses)
        else
          _SettingsPageHeader(
            item: onExperts
                ? _expertsPageItem
                : switch (devicePage) {
                    SettingsDevicePage.camera => _cameraPageItem,
                    SettingsDevicePage.display => _displayPageItem,
                    SettingsDevicePage.bluetooth => _bluetoothPageItem,
                    null => item,
                  },
            onBack: onExperts
                ? onCloseExperts
                : (onDevicePage ? onCloseDevicePage : onBack),
            backLabelKey: onExperts
                ? AppTextKey.settingsBackToSystem
                : (onDevicePage
                      ? AppTextKey.settingsBackToDevices
                      : AppTextKey.settingsBackToOptions),
          ),
        const SizedBox(height: 18),
        Expanded(child: _SettingsPageBody(child: _bodyForSection())),
      ],
    );
  }

  /// Back from a text to the list, from the list to "System".
  Widget _licensesHeader(LicensesController open) => _SettingsPageHeader(
    item: _licensesPageItem,
    onBack: onCloseLicenses,
    backLabelKey: open.selected == null
        ? AppTextKey.settingsBackToSystem
        : AppTextKey.settingsBackToLicenses,
  );

  /// The "Geräte" list, or the camera page below it. The camera row opens
  /// only when there is a backend to keep the settings.
  Widget _devicesBody() {
    final store = cameraSettingsStore;
    final display = displayBrightnessController;
    if (devicePage == SettingsDevicePage.display && display != null) {
      return DisplayBrightnessPage(controller: display);
    }
    final bluetooth = bluetoothController;
    if (devicePage == SettingsDevicePage.bluetooth && bluetooth != null) {
      return BluetoothPage(controller: bluetooth);
    }
    if (devicePage == SettingsDevicePage.camera && store != null) {
      return CameraSettingsPage(
        store: store,
        onShowCamera: onShowCamera ?? () {},
      );
    }

    return _DevicesPage(
      onOpenCamera: store == null
          ? null
          : () => onOpenDevicePage(SettingsDevicePage.camera),
      displayController: display,
      onOpenDisplay: () => onOpenDevicePage(SettingsDevicePage.display),
      onOpenBluetooth: bluetooth == null
          ? null
          : () => onOpenDevicePage(SettingsDevicePage.bluetooth),
    );
  }

  /// "Karteneinstellungen": the tabs when there is a backend that keeps the
  /// settings of the announcements, else the old placeholder.
  Widget _mapBody() {
    const placeholder = _PlannedPage(
      icon: Icons.map,
      titleKey: AppTextKey.settingsMapComingSoonTitle,
      bodyKey: AppTextKey.settingsMapComingSoonDescription,
    );
    final store = announcementSettingsStore;
    if (store == null) {
      return placeholder;
    }

    final mapTab = MapTab(
      traffic: trafficController,
      laneGuidance: laneGuidanceController,
      recording: trackRecording,
      followZoom: followZoomController,
    );

    return MapSettingsPage(
      announcementSettingsStore: store,
      mapTab: mapTab.hasContent ? mapTab : placeholder,
    );
  }

  /// "System", or the expert page or the licences below it.
  Widget _diagnosticsBody() {
    final openLicenses = licenses;
    if (openLicenses != null) {
      return LicensesPage(controller: openLicenses);
    }
    final open = experts;
    if (open != null) {
      return InstallValuesPage(
        controller: open,
        askPassword: askPassword,
        languageChanges: languageController,
      );
    }
    return SystemPage(
      exitPasswordStore: exitPasswordStore,
      onOpenLogs: onOpenLogs,
      powerSupplyController: powerSupplyController,
      onRestart: onRestart,
      onExit: onExit,
      onOpenExperts: onOpenExperts,
      onOpenLicenses: onOpenLicenses,
    );
  }

  Widget _bodyForSection() {
    return switch (item.section) {
      SettingsSection.appearance => _AppearanceLanguagePage(
        languageController: languageController,
      ),
      SettingsSection.devices => _devicesBody(),
      SettingsSection.diagnostics => _diagnosticsBody(),
      SettingsSection.maps => _mapBody(),
    };
  }
}

class _SettingsPageHeader extends StatelessWidget {
  const _SettingsPageHeader({
    required this.item,
    required this.onBack,
    required this.backLabelKey,
  });

  final SettingsOptionItem item;
  final VoidCallback onBack;
  final AppTextKey backLabelKey;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    const accentColor = AppColors.primary;

    return Row(
      children: [
        _BackButton(onBack: onBack, l10n: l10n, labelKey: backLabelKey),
        const SizedBox(width: 16),
        Icon(item.icon, color: accentColor, size: 32),
        const SizedBox(width: 14),
        Expanded(
          child: _SettingsPageTitle(item: item, l10n: l10n),
        ),
      ],
    );
  }
}

class _BackButton extends StatelessWidget {
  const _BackButton({
    required this.onBack,
    required this.l10n,
    required this.labelKey,
  });

  final VoidCallback onBack;
  final AppLocalizations l10n;
  final AppTextKey labelKey;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      button: true,
      label: l10n.text(labelKey),
      child: SizedBox(
        width: 56,
        height: 56,
        child: IconButton(
          onPressed: onBack,
          icon: const Icon(Icons.arrow_back, size: 26),
          color: AppColors.primary,
          tooltip: l10n.text(labelKey),
          style: IconButton.styleFrom(
            backgroundColor: AppColors.surfaceContainerHighest,
            side: const BorderSide(color: AppColors.primary20),
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(8),
            ),
          ),
        ),
      ),
    );
  }
}

class _SettingsPageTitle extends StatelessWidget {
  const _SettingsPageTitle({required this.item, required this.l10n});

  final SettingsOptionItem item;
  final AppLocalizations l10n;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          l10n.text(item.titleKey),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: AppTextStyles.headlineLarge.copyWith(
            color: AppColors.onSurface,
          ),
        ),
        const SizedBox(height: 4),
        Text(
          l10n.text(item.subtitleKey),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: AppTextStyles.bodyLarge.copyWith(
            color: AppColors.onSurfaceVariant,
          ),
        ),
      ],
    );
  }
}

class _SettingsPageBody extends StatelessWidget {
  const _SettingsPageBody({required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: AppColors.surfaceContainerLow,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: AppColors.outlineVariant20),
        boxShadow: const [
          BoxShadow(color: AppColors.primary20, blurRadius: 18),
        ],
      ),
      child: Padding(padding: const EdgeInsets.all(22), child: child),
    );
  }
}

/// "Darstellung & Sprache": two tabs. It opens on the language, the one part
/// that works today; the appearance tab is a placeholder for colors and
/// typography.
class _AppearanceLanguagePage extends StatefulWidget {
  const _AppearanceLanguagePage({required this.languageController});

  final AppLanguageController languageController;

  @override
  State<_AppearanceLanguagePage> createState() =>
      _AppearanceLanguagePageState();
}

enum _AppearanceTab { appearance, language }

class _AppearanceLanguagePageState extends State<_AppearanceLanguagePage> {
  _AppearanceTab _tab = _AppearanceTab.language;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        _AppearanceTabs(
          selected: _tab,
          onSelect: (tab) => setState(() => _tab = tab),
        ),
        const SizedBox(height: 18),
        Expanded(
          child: switch (_tab) {
            _AppearanceTab.appearance => const _PlannedPage(
              icon: Icons.palette,
              titleKey: AppTextKey.settingsAppearanceComingSoonTitle,
              bodyKey: AppTextKey.settingsAppearanceComingSoonDescription,
            ),
            _AppearanceTab.language => _LanguagePage(
              languageController: widget.languageController,
            ),
          },
        ),
      ],
    );
  }
}

class _AppearanceTabs extends StatelessWidget {
  const _AppearanceTabs({required this.selected, required this.onSelect});

  final _AppearanceTab selected;
  final ValueChanged<_AppearanceTab> onSelect;

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        Expanded(
          child: _SettingsTab(
            icon: Icons.palette,
            labelKey: AppTextKey.settingsAppearanceTabTitle,
            isSelected: selected == _AppearanceTab.appearance,
            onTap: () => onSelect(_AppearanceTab.appearance),
          ),
        ),
        const SizedBox(width: 12),
        Expanded(
          child: _SettingsTab(
            icon: Icons.language,
            labelKey: AppTextKey.settingsLanguageTitle,
            isSelected: selected == _AppearanceTab.language,
            onTap: () => onSelect(_AppearanceTab.language),
          ),
        ),
      ],
    );
  }
}

class _SettingsTab extends StatelessWidget {
  const _SettingsTab({
    required this.icon,
    required this.labelKey,
    required this.isSelected,
    required this.onTap,
  });

  final IconData icon;
  final AppTextKey labelKey;
  final bool isSelected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return SettingsChoiceButton(
      icon: icon,
      label: AppLocalizations.of(context).text(labelKey),
      isSelected: isSelected,
      onTap: onTap,
    );
  }
}

/// One area of the "Geräte" page: camera (#79), audio output (#48),
/// Bluetooth (#284, instead of the phone app of #72), power supply (#36). Only the camera has a [page] so far; the
/// others stay a mockup until they get one.
class _DeviceMockup {
  const _DeviceMockup({
    required this.icon,
    required this.titleKey,
    required this.subtitleKey,
    this.page,
  });

  final IconData icon;
  final AppTextKey titleKey;
  final AppTextKey subtitleKey;
  final SettingsDevicePage? page;
}

const List<_DeviceMockup> _deviceMockups = <_DeviceMockup>[
  _DeviceMockup(
    icon: Icons.videocam,
    titleKey: AppTextKey.settingsDevicesCameraTitle,
    subtitleKey: AppTextKey.settingsDevicesCameraSubtitle,
    page: SettingsDevicePage.camera,
  ),
  _DeviceMockup(
    icon: Icons.brightness_6,
    titleKey: AppTextKey.settingsDevicesDisplayTitle,
    subtitleKey: AppTextKey.settingsDevicesDisplaySubtitle,
    page: SettingsDevicePage.display,
  ),
  _DeviceMockup(
    icon: Icons.speaker,
    titleKey: AppTextKey.settingsDevicesAudioTitle,
    subtitleKey: AppTextKey.settingsDevicesAudioSubtitle,
  ),
  _DeviceMockup(
    icon: Icons.bluetooth,
    titleKey: AppTextKey.settingsDevicesBluetoothTitle,
    subtitleKey: AppTextKey.settingsDevicesBluetoothSubtitle,
    page: SettingsDevicePage.bluetooth,
  ),
  _DeviceMockup(
    icon: Icons.power,
    titleKey: AppTextKey.settingsDevicesPowerTitle,
    subtitleKey: AppTextKey.settingsDevicesPowerSubtitle,
  ),
];

/// "Geräte": the areas that get their settings here. A row with a page
/// opens it; the others only show what is coming - greyed out, without an
/// arrow, and not tappable.
class _DevicesPage extends StatefulWidget {
  const _DevicesPage({
    required this.onOpenCamera,
    required this.displayController,
    required this.onOpenDisplay,
    required this.onOpenBluetooth,
  });

  /// `null` without a backend that keeps the camera settings: the camera row
  /// is then a preview like the rest.
  final VoidCallback? onOpenCamera;

  /// What the backend says about the display backlight; `null` without a
  /// backend, where the display row is a preview.
  final DisplayBrightnessController? displayController;
  final VoidCallback onOpenDisplay;

  /// `null` without a backend: the Bluetooth row is then a preview.
  final VoidCallback? onOpenBluetooth;

  @override
  State<_DevicesPage> createState() => _DevicesPageState();
}

class _DevicesPageState extends State<_DevicesPage> {
  @override
  void initState() {
    super.initState();
    // The display row needs to know whether the display can be set at all.
    unawaited(widget.displayController?.load());
  }

  @override
  Widget build(BuildContext context) {
    final display = widget.displayController;

    return ListenableBuilder(
      listenable: display ?? const _NeverChanges(),
      builder: (context, child) => ListView.separated(
        itemCount: _deviceMockups.length,
        separatorBuilder: (context, index) => const SizedBox(height: 12),
        itemBuilder: (context, index) {
          final mockup = _deviceMockups[index];
          return switch (mockup.page) {
            SettingsDevicePage.camera => _DeviceRow(
              mockup: mockup,
              onTap: widget.onOpenCamera,
            ),
            // Tappable once the backend said the display can be set; a display
            // that is not set up says so in the row and stays grey.
            SettingsDevicePage.display => _DeviceRow(
              mockup: mockup,
              subtitleKey: display?.isNotConfigured == true
                  ? AppTextKey.settingsDevicesDisplayNotConfigured
                  : null,
              onTap: display?.setting?.configured == true
                  ? widget.onOpenDisplay
                  : null,
            ),
            SettingsDevicePage.bluetooth => _DeviceRow(
              mockup: mockup,
              onTap: widget.onOpenBluetooth,
            ),
            null => _DeviceRow(mockup: mockup, onTap: null),
          };
        },
      ),
    );
  }
}

/// A [Listenable] that never fires, for a list that has nothing to listen to.
class _NeverChanges implements Listenable {
  const _NeverChanges();

  @override
  void addListener(VoidCallback listener) {}

  @override
  void removeListener(VoidCallback listener) {}
}

class _DeviceRow extends StatelessWidget {
  const _DeviceRow({
    required this.mockup,
    required this.onTap,
    this.subtitleKey,
  });

  final _DeviceMockup mockup;

  /// Another line under the title than the one of [mockup], e.g. for a display
  /// that is not set up.
  final AppTextKey? subtitleKey;

  /// `null`: a preview, not tappable.
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final title = l10n.text(mockup.titleKey);
    final subtitle = l10n.text(subtitleKey ?? mockup.subtitleKey);
    final isActive = onTap != null;

    return Semantics(
      button: isActive,
      enabled: isActive,
      label: '$title, $subtitle',
      excludeSemantics: true,
      child: Material(
        color: AppColors.surfaceContainer,
        borderRadius: BorderRadius.circular(8),
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(8),
          splashColor: AppColors.primary20,
          child: DecoratedBox(
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(8),
              border: Border.all(
                color: isActive
                    ? AppColors.primary20
                    : AppColors.outlineVariant20,
              ),
            ),
            child: Padding(
              padding: const EdgeInsets.all(14),
              child: Row(
                children: [
                  Container(
                    width: 40,
                    height: 40,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      color: AppColors.surface,
                      borderRadius: BorderRadius.circular(6),
                    ),
                    child: Icon(
                      mockup.icon,
                      color: isActive ? AppColors.primary : AppColors.outline,
                      size: 22,
                    ),
                  ),
                  const SizedBox(width: 16),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          title,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: AppTextStyles.labelLarge.copyWith(
                            color: isActive
                                ? AppColors.onSurface
                                : AppColors.onSurfaceVariant,
                            fontWeight: FontWeight.w700,
                          ),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          subtitle,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: AppTextStyles.bodyLarge.copyWith(
                            color: AppColors.onSurfaceVariant,
                            fontSize: 12,
                          ),
                        ),
                      ],
                    ),
                  ),
                  if (isActive)
                    const Icon(
                      Icons.chevron_right,
                      color: AppColors.onSurfaceVariant,
                      size: 30,
                    ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _LanguagePage extends StatelessWidget {
  const _LanguagePage({required this.languageController});

  final AppLanguageController languageController;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final selectedOption = AppLanguageOptions.byLocale(
      languageController.locale,
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        _SectionLabel(text: l10n.text(AppTextKey.settingsCurrentLanguage)),
        const SizedBox(height: 12),
        _SelectedLanguageDisplay(option: selectedOption, l10n: l10n),
        const SizedBox(height: 22),
        Expanded(
          child: _LanguageGrid(
            languageController: languageController,
            selectedOption: selectedOption,
          ),
        ),
      ],
    );
  }
}

class _SectionLabel extends StatelessWidget {
  const _SectionLabel({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    return Text(
      text,
      style: AppTextStyles.labelLarge.copyWith(
        color: AppColors.primary,
        fontWeight: FontWeight.w700,
      ),
    );
  }
}

class _SelectedLanguageDisplay extends StatelessWidget {
  const _SelectedLanguageDisplay({required this.option, required this.l10n});

  final AppLanguageOption option;
  final AppLocalizations l10n;

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: AppColors.surfaceContainer,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: AppColors.primary20),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 16),
        child: Row(
          children: [
            LanguageFlag(flag: option.flag),
            const SizedBox(width: 14),
            Expanded(
              child: Text(
                l10n.text(option.labelKey),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AppTextStyles.headlineLarge.copyWith(
                  color: AppColors.onSurface,
                  fontSize: 24,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _LanguageGrid extends StatelessWidget {
  const _LanguageGrid({
    required this.languageController,
    required this.selectedOption,
  });

  final AppLanguageController languageController;
  final AppLanguageOption selectedOption;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return LayoutBuilder(
      builder: (context, constraints) {
        final crossAxisCount = constraints.maxWidth < 620 ? 2 : 3;
        final options = sortedLanguageOptions(l10n);

        return GridView.builder(
          gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
            crossAxisCount: crossAxisCount,
            crossAxisSpacing: 12,
            mainAxisSpacing: 12,
            childAspectRatio: crossAxisCount == 2 ? 2.75 : 3.3,
          ),
          itemCount: options.length,
          itemBuilder: (context, index) {
            final option = options[index];
            final isSelected =
                option.locale.languageCode ==
                selectedOption.locale.languageCode;

            return _LanguageOptionTile(
              option: option,
              l10n: l10n,
              isSelected: isSelected,
              onTap: () => languageController.setLocale(option.locale),
            );
          },
        );
      },
    );
  }
}

class _LanguageOptionTile extends StatelessWidget {
  const _LanguageOptionTile({
    required this.option,
    required this.l10n,
    required this.isSelected,
    required this.onTap,
  });

  final AppLanguageOption option;
  final AppLocalizations l10n;
  final bool isSelected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      button: true,
      selected: isSelected,
      label: l10n.text(option.labelKey),
      child: Material(
        color: AppColors.surfaceContainer,
        borderRadius: BorderRadius.circular(8),
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(8),
          splashColor: AppColors.primary20,
          highlightColor: AppColors.surfaceContainerHigh,
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: isSelected
                  ? AppColors.surfaceContainerHighest
                  : AppColors.surfaceContainer,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(
                color: isSelected ? AppColors.primary : AppColors.primary20,
              ),
              boxShadow: isSelected
                  ? const [
                      BoxShadow(color: AppColors.primary20, blurRadius: 18),
                    ]
                  : null,
            ),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
              child: Row(
                children: [
                  LanguageFlag(flag: option.flag),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      l10n.text(option.labelKey),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AppTextStyles.bodyLarge.copyWith(
                        color: isSelected
                            ? AppColors.primary
                            : AppColors.onSurface,
                        fontWeight: isSelected
                            ? FontWeight.w700
                            : FontWeight.w400,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _PlannedPage extends StatelessWidget {
  const _PlannedPage({
    required this.icon,
    required this.titleKey,
    required this.bodyKey,
  });

  final IconData icon;
  final AppTextKey titleKey;
  final AppTextKey bodyKey;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, color: AppColors.onSurfaceVariant, size: 54),
          const SizedBox(height: 18),
          Text(
            l10n.text(titleKey),
            textAlign: TextAlign.center,
            style: AppTextStyles.headlineLarge.copyWith(
              color: AppColors.onSurface,
              fontSize: 24,
            ),
          ),
          const SizedBox(height: 10),
          Text(
            l10n.text(bodyKey),
            textAlign: TextAlign.center,
            style: AppTextStyles.bodyLarge.copyWith(
              color: AppColors.onSurfaceVariant,
            ),
          ),
        ],
      ),
    );
  }
}

/// Every area in the blue of the rest of the interface (#310).
final BoxDecoration _tileDecoration = _buildTileDecoration();

BoxDecoration _buildTileDecoration() {
  return BoxDecoration(
    color: AppColors.surfaceContainer,
    borderRadius: BorderRadius.circular(8),
    border: Border.all(color: AppColors.primary),
    boxShadow: [
      BoxShadow(
        color: AppColors.primary20,
        blurRadius: 34,
        spreadRadius: -10,
      ),
      BoxShadow(
        color: AppColors.primary40,
        blurRadius: 16,
        spreadRadius: -12,
      ),
    ],
  );
}

abstract final class _SettingsMotion {
  const _SettingsMotion._();

  static const Duration duration = Duration(milliseconds: 180);
}
